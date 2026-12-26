//! Le canal des réponses : une demande de Claude Code, et la réponse de l'utilisateur, sur la même
//! connexion. macOS seulement ; ailleurs, refus ([`IpcError::Unavailable`]).
//!
//! À part du canal des événements, qui reste à sens unique et inchangé : cette socket-ci n'existe
//! que quand l'utilisateur a allumé cette fonction. Le hook s'y connecte, écrit une ligne (la
//! demande), et attend une ligne (la réponse) ou la fin de la connexion. Celle-ci **est** le lien
//! entre la demande et sa réponse : répondre à une autre demande est impossible, et une demande dont
//! le hook est parti ne peut plus recevoir de réponse.
//!
//! **Qui parle ?** Chacun regarde l'autre avant d'écrire ou de lire quoi que ce soit : le même
//! utilisateur (`getpeereid`), et le programme attendu, rangé à côté de lui (son processus,
//! `LOCAL_PEERPID` de `<sys/un.h>`, puis son fichier, `proc_pidpath` de `<libproc.h>`).
//!
//! Ce que cela arrête : un autre compte, une erreur (une autre Capri, un autre programme sur cette
//! socket), une imitation simple. **Ce que cela n'arrête pas : un programme malveillant du même
//! compte.** Il peut ouvrir la socket, devenir ensuite le vrai `capri` (`exec`) et laisser un processus
//! fils répondre à sa place : le hook voit alors le bon programme en face (démontré). Il peut aussi
//! lancer `capri-hook` avec une fausse demande, et, sans passer par ici, lancer la commande lui-même ou
//! modifier les programmes et les réglages. macOS ne sépare pas les programmes d'un même utilisateur.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::{Endpoint, IpcError};

/// Le canal des réponses qui va avec ce canal d'événements : le fichier voisin, `…-answers.sock`.
pub fn answers_endpoint(events: &Endpoint) -> Endpoint {
    let stem = events.path().file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    Endpoint(events.path().with_file_name(format!("{stem}-answers.sock")))
}

/// Ce que devient l'autre bout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    Line(String),
    /// Il a raccroché, ou dit autre chose que ce qu'on attend.
    Gone,
    /// Rien encore.
    Nothing,
}

/// Le côté de Capri.
pub struct AskListener(imp::Listener);

impl AskListener {
    /// Ouvre le canal, pour ce programme-là seulement. Les lignes de plus de `max` octets sont
    /// refusées.
    pub fn bind(endpoint: &Endpoint, program: PathBuf, max: usize) -> Result<Self, IpcError> {
        imp::Listener::bind(endpoint.path(), program, max).map(Self)
    }

    /// Attend la prochaine demande d'un programme reconnu. Les autres connexions sont refermées
    /// sans un mot.
    pub fn next_ask(&mut self) -> Result<(String, AskLine), IpcError> {
        self.0.next_ask().map(|(line, stream)| (line, AskLine(stream)))
    }
}

/// Par où répondre à une demande. La lâcher raccroche : la demande reste dans Claude.
pub struct AskLine(imp::Stream);

impl AskLine {
    /// Le hook est-il parti ? Sans attendre.
    pub fn is_gone(&mut self) -> bool {
        imp::hear(&mut self.0, Duration::ZERO, 0) != Heard::Nothing
    }

    /// Répond, et raccroche.
    pub fn reply(mut self, line: &str) -> Result<(), IpcError> {
        if self.is_gone() {
            return Err(IpcError::NotRunning);
        }
        imp::write(&mut self.0, line, Duration::from_millis(200))
    }
}

/// Le côté du hook.
pub struct AskClient(imp::Stream);

impl AskClient {
    /// Envoie la demande à Capri, si c'est bien elle (`program`) qui écoute.
    pub fn send(
        endpoint: &Endpoint,
        program: &Path,
        line: &str,
        timeout: Duration,
    ) -> Result<Self, IpcError> {
        imp::connect(endpoint.path(), program, line, timeout).map(Self)
    }

    /// Attend sa réponse, `wait` au plus.
    pub fn hear(&mut self, wait: Duration, max: usize) -> Heard {
        imp::hear(&mut self.0, wait, max)
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;

    pub enum Stream {}
    pub struct Listener(Stream);

    impl Listener {
        pub fn bind(_path: &Path, _program: PathBuf, _max: usize) -> Result<Self, IpcError> {
            Err(IpcError::Unavailable)
        }

        pub fn next_ask(&mut self) -> Result<(String, Stream), IpcError> {
            match self.0 {}
        }
    }

    pub fn connect(
        _path: &Path,
        _program: &Path,
        _line: &str,
        _timeout: Duration,
    ) -> Result<Stream, IpcError> {
        Err(IpcError::Unavailable)
    }

    pub fn hear(stream: &mut Stream, _wait: Duration, _max: usize) -> Heard {
        match *stream {}
    }

    pub fn write(stream: &mut Stream, _line: &str, _timeout: Duration) -> Result<(), IpcError> {
        match *stream {}
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::io::{ErrorKind, Read, Write};
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStringExt;

    use super::*;
    use crate::unix::{accept_ours, bind_socket, connect_ours, peer_uid};

    pub type Stream = std::os::unix::net::UnixStream;

    /// Un client reconnu qui n'écrit rien ne bloque pas les suivants plus longtemps. De la marge : sur une
    /// machine très chargée, le hook peut mettre un moment à vérifier qui l'écoute avant d'écrire.
    const READ_TIMEOUT: Duration = Duration::from_secs(2);

    pub struct Listener {
        listener: std::os::unix::net::UnixListener,
        path: PathBuf,
        program: PathBuf,
        max: usize,
    }

    impl Listener {
        pub fn bind(path: &Path, program: PathBuf, max: usize) -> Result<Self, IpcError> {
            let program = program.canonicalize()?;
            Ok(Self { listener: bind_socket(path)?, path: path.to_owned(), program, max })
        }

        pub fn next_ask(&mut self) -> Result<(String, Stream), IpcError> {
            loop {
                let stream = accept_ours(&self.listener)?;
                if !is_program(&stream, &self.program) {
                    continue;
                }
                let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
                if let Some(line) = crate::read_line(&stream, self.max) {
                    return Ok((line, stream));
                }
            }
        }
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    pub fn connect(path: &Path, program: &Path, line: &str, timeout: Duration) -> Result<Stream, IpcError> {
        let mut stream = connect_ours(path)?;
        let program = program.canonicalize()?;
        let same_user = peer_uid(&stream)? == crate::unix::current_uid();
        if !same_user || !is_program(&stream, &program) {
            return Err(IpcError::NotCapri);
        }
        write(&mut stream, line, timeout)?;
        Ok(stream)
    }

    /// Le processus à l'autre bout exécute-t-il ce fichier ?
    fn is_program(stream: &Stream, program: &Path) -> bool {
        peer_program(stream).and_then(|path| path.canonicalize()).is_ok_and(|path| path == program)
    }

    fn peer_program(stream: &Stream) -> std::io::Result<PathBuf> {
        let mut pid: libc::pid_t = 0;
        let mut length = size_of::<libc::pid_t>() as libc::socklen_t;
        // SAFETY: le descripteur est celui d'une socket ouverte, que `stream` garde en vie pendant
        // l'appel ; `pid` est un entier local du type que rend LOCAL_PEERPID, et `length` sa taille.
        let status = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_LOCAL,
                libc::LOCAL_PEERPID,
                (&raw mut pid).cast(),
                &mut length,
            )
        };
        if status != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut path = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        // SAFETY: le tampon a la taille annoncée, celle que `<libproc.h>` demande ; la fonction n'y
        // écrit pas plus, et rend combien d'octets elle a écrits.
        let written = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
        if written <= 0 {
            return Err(std::io::Error::last_os_error());
        }
        path.truncate(written as usize);
        Ok(PathBuf::from(std::ffi::OsString::from_vec(path)))
    }

    /// `max` nul : on n'attend aucune ligne, tout ce qui arrive veut dire que c'est fini.
    pub fn hear(stream: &mut Stream, wait: Duration, max: usize) -> Heard {
        let ready = if wait.is_zero() {
            stream.set_nonblocking(true)
        } else {
            stream.set_nonblocking(false).and_then(|()| stream.set_read_timeout(Some(wait)))
        };
        // l'autre bout est parti : ces réglages échouent (EINVAL), et la lecture n'attendra pas
        if ready.is_err() && wait.is_zero() {
            return Heard::Gone;
        }
        let mut line = Vec::new();
        let mut byte = [0u8; 1];
        loop {
            match stream.read(&mut byte) {
                Ok(0) => return Heard::Gone,
                Ok(_) if byte[0] == b'\n' && max > 0 => {
                    return String::from_utf8(line).map_or(Heard::Gone, Heard::Line);
                }
                Ok(_) => line.push(byte[0]),
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    // une ligne coupée au milieu ne sera pas reprise : on n'y croit pas
                    return if line.is_empty() { Heard::Nothing } else { Heard::Gone };
                }
                Err(_) => return Heard::Gone,
            }
            if line.len() > max {
                return Heard::Gone;
            }
        }
    }

    pub fn write(stream: &mut Stream, line: &str, timeout: Duration) -> Result<(), IpcError> {
        stream.set_nonblocking(false)?;
        stream.set_write_timeout(Some(timeout))?;
        stream.write_all(line.as_bytes())?;
        Ok(())
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::time::Instant;

    use super::*;
    use crate::tests_support::{endpoint_in, scratch_dir};

    const MAX: usize = 256 * 1024;
    const SOON: Duration = Duration::from_millis(500);

    /// Dans ces essais, les deux bouts sont ce programme-ci.
    fn me() -> PathBuf {
        std::env::current_exe().unwrap()
    }

    #[test]
    fn it_lives_next_to_the_events() {
        let events = Endpoint::at("/a/b/hook.sock");
        assert_eq!(answers_endpoint(&events).path(), Path::new("/a/b/hook-answers.sock"));
    }

    #[test]
    fn a_question_gets_its_own_answer_and_no_other() {
        let dir = scratch_dir("reponse");
        let endpoint = answers_endpoint(&endpoint_in(&dir));
        let mut listener = AskListener::bind(&endpoint, me(), MAX).unwrap();
        let mut hooks: Vec<AskClient> = ["un\n", "deux\n"]
            .iter()
            .map(|line| AskClient::send(&endpoint, &me(), line, SOON).unwrap())
            .collect();
        let (first, one) = listener.next_ask().unwrap();
        let (second, mut two) = listener.next_ask().unwrap();
        assert_eq!((first.as_str(), second.as_str()), ("un", "deux"));
        assert_eq!(hooks[0].hear(Duration::from_millis(20), 100), Heard::Nothing);
        one.reply("oui\n").unwrap();
        assert_eq!(hooks[0].hear(SOON, 100), Heard::Line("oui".to_owned()));
        assert_eq!(
            hooks[1].hear(Duration::from_millis(20), 100),
            Heard::Nothing,
            "la seconde attend toujours"
        );
        assert!(!two.is_gone());
        drop(hooks.pop());
        assert!(two.is_gone(), "son hook est parti");
        assert!(two.reply("oui\n").is_err());
    }

    #[test]
    fn a_long_command_crosses_whole() {
        let dir = scratch_dir("longue");
        let endpoint = answers_endpoint(&endpoint_in(&dir));
        let mut listener = AskListener::bind(&endpoint, me(), MAX).unwrap();
        let long = "é".repeat(100_000);
        let sender = {
            let (endpoint, line) = (endpoint.clone(), format!("{long}\n"));
            std::thread::spawn(move || {
                AskClient::send(&endpoint, &me(), &line, Duration::from_secs(5)).unwrap()
            })
        };
        let (line, _answer) = listener.next_ask().unwrap();
        assert_eq!(line, long);
        drop(sender.join().unwrap());
    }

    #[test]
    fn dropping_the_line_hands_the_request_back() {
        let dir = scratch_dir("lachee");
        let endpoint = answers_endpoint(&endpoint_in(&dir));
        let mut listener = AskListener::bind(&endpoint, me(), MAX).unwrap();
        let mut hook = AskClient::send(&endpoint, &me(), "un\n", SOON).unwrap();
        drop(listener.next_ask().unwrap());
        assert_eq!(hook.hear(SOON, 100), Heard::Gone);
    }

    #[test]
    fn another_program_is_neither_heard_nor_told_anything() {
        let dir = scratch_dir("intrus");
        let endpoint = answers_endpoint(&endpoint_in(&dir));
        // Capri n'attend qu'un autre programme que celui-ci : personne d'ici n'est écouté
        let mut listener = AskListener::bind(&endpoint, PathBuf::from("/bin/cat"), MAX).unwrap();
        let mut intruder = UnixStream::connect(endpoint.path()).unwrap();
        let _ = intruder.write_all(b"{\"fausse\":1}\n");
        std::thread::spawn(move || {
            let _ = listener.next_ask();
            panic!("un intrus a été écouté");
        });
        assert_eq!(imp::hear(&mut intruder, SOON, 100), Heard::Gone, "raccroché sans un mot");

        // et le hook n'écrit pas sa demande à qui n'est pas Capri
        let dir = scratch_dir("imposteur");
        let endpoint = answers_endpoint(&endpoint_in(&dir));
        let _fake = AskListener::bind(&endpoint, me(), MAX).unwrap();
        let refused = AskClient::send(&endpoint, Path::new("/bin/cat"), "la commande\n", SOON);
        assert!(matches!(refused, Err(IpcError::NotCapri)));
    }

    #[test]
    fn without_capri_it_gives_up_at_once() {
        let dir = scratch_dir("personne");
        let endpoint = answers_endpoint(&endpoint_in(&dir));
        let started = Instant::now();
        assert!(matches!(AskClient::send(&endpoint, &me(), "x\n", SOON), Err(IpcError::NotRunning)));
        assert!(started.elapsed() < SOON);
        let listener = AskListener::bind(&endpoint, me(), MAX).unwrap();
        assert!(endpoint.path().exists());
        drop(listener);
        assert!(!endpoint.path().exists());
    }

    #[test]
    fn a_reply_too_long_or_cut_is_not_believed() {
        let (mut a, mut b) = UnixStream::pair().unwrap();
        a.write_all(b"0123456789\n").unwrap();
        assert_eq!(imp::hear(&mut b, SOON, 5), Heard::Gone);
        let (mut a, mut b) = UnixStream::pair().unwrap();
        a.write_all(b"{\"reply\":").unwrap();
        assert_eq!(imp::hear(&mut b, Duration::from_millis(30), 100), Heard::Gone);
    }
}
