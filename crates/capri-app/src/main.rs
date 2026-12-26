//! Capri : elle flotte sur ton bureau, on peut l'attraper, la poser et la lancer (jalon 1), un
//! bandeau au-dessus d'elle dit ce que fait Claude Code (jalon 2), elle s'assoit sur tes fenêtres
//! (jalon 3), et on peut lui parler : elle répond dans une bulle, avec le modèle qu'on lui a donné,
//! local ou chez un fournisseur (jalon 4). Elle vit sa vie : de temps en temps, elle se défait dans
//! un glitch là où elle est et se refait ailleurs (d'un bord à un autre, une fois sur deux, elle
//! s'efface et apparaît par les dessins de son artiste), de préférence assise sur une autre fenêtre
//! (`roam_view`).
//! Au lancement, avant qu'elle n'apparaisse, une intro (`capri_core::intro`) : toujours le film
//! « de tout près », en plein écran avec son glitch (`intro_view`), puis une entrée tirée au sort
//! (elle tombe du ciel, arrive en marchant, se rassemble, ou se matérialise) ; puis elle est à sa
//! place et dit bonjour ; « Intro au démarrage » de son menu la retire (`intro_setup`), « Voir une
//! intro » rejoue le film puis montre les entrées l'une après l'autre. Elle bouge et réagit
//! (`capri_core::look`) : tenue, elle pend ; lâchée, elle se relève ; un clic sur elle (un appui
//! bref, relâché sans la déplacer : `capri_core::input::Hand`) la fait sourire, ou lui donne un
//! éclat assise ; elle sourit quand Claude Code finit son tour ;
//! elle marche d'une place à l'autre en bas de l'écran. Elle se repose : tranquille un moment,
//! elle s'allonge sur son bord, puis s'endort, ou s'endort debout ; on lui parle, on clique sur
//! elle, Claude Code attend une réponse : elle se réveille. Ses planches de repos sont chargées à
//! la demande, hors du thread principal (`on_demand`), et lâchées quand elle ne s'en sert plus.
//!
//! Une seule fenêtre transparente, l'overlay de `capri-platform`, couvre l'écran principal. Elle
//! laisse passer la souris partout, sauf sur Capri elle-même. Le curseur est lu auprès du système
//! 60 fois par seconde (la fenêtre ne reçoit pas les mouvements quand elle se laisse traverser),
//! à chaque rafraîchissement de l'écran quand on la tient, qu'elle vole ou que sa fenêtre bouge
//! (`capri_core::pace`), mais on ne redessine que quand sa pose, sa position ou son bandeau
//! change : 24 fois par seconde au repos (chacun des dessins de ses boucles), 8 ou 6 endormie. Au
//! repos, la boucle se réveille aussi exactement au début de chacun de ses dessins
//! (`pace::rest_wake`), pour qu'ils durent tous le même temps à l'écran.
//!
//! `capri hook install | uninstall | status | mirror … | style …` branche Claude Code sur Capri,
//! règle le miroir et installe son style de sortie,
//! `capri chat use | key | models | status | test | off` lui choisit un cerveau (et range la clé
//! d'un fournisseur dans le trousseau du système),
//! `capri voice on | off | status | list | use | effect | intensity | pitch | rate | test` lui
//! donne une voix et sa façon de parler, et `capri ear status` dit si elle peut écouter, sans
//! lancer la fenêtre.
//! Sur macOS, « Réglages… » dans son menu ouvre une fenêtre qui fait la même chose sans terminal
//! (`settings_view`), et « Se lancer à l'ouverture de session » l'inscrit auprès du système
//! (`login_setup`) ; cochée, elle lance aussi Ollama à chaque lancement s'il est son cerveau sur
//! cette machine et que rien n'y répond (`ollama_view`).
//! Lancée comme app à fenêtre (pas pour ses commandes), elle écrit son journal dans un fichier
//! aussi, borné (`journal`), que « Montrer le journal » de son menu montre dans le Finder.
//! « Chercher les mises à jour » (cochée par défaut) lui fait regarder une fois par jour s'il
//! existe une version plus récente, sur un thread à part (`update_view`), et le dire ;
//! `capri update check` le fait sur demande. D'elle-même, elle ne télécharge ni n'installe rien :
//! sur macOS, « Installer la version … » de son menu la télécharge, la vérifie et refait son app
//! à côté de l'installée, hors du thread principal (`install_view`, `update_install`), et
//! « Redémarrer pour passer à la … » la met en place, par le programme de fin de la nouvelle app
//! (`capri update finish`, `update_finish`).

#[cfg(debug_assertions)]
mod answers_shots;
mod answers_view;
mod assets;
mod banner_view;
mod brain_setup;
mod chat;
mod claude;
mod ear_setup;
#[cfg(test)]
mod fake_server;
mod figure;
mod hook_setup;
#[cfg(any(target_os = "macos", windows))]
mod install_view;
mod intro_setup;
mod intro_view;
mod journal;
mod keys;
mod login_setup;
#[cfg(any(target_os = "macos", windows))]
mod menu;
#[cfg(debug_assertions)]
mod music_rehearsal;
mod music_setup;
mod music_view;
mod ollama_view;
mod on_demand;
#[cfg(debug_assertions)]
mod perch_rehearsal;
mod perch_setup;
mod perch_view;
#[cfg(test)]
mod portraits;
mod roam_setup;
mod roam_view;
#[cfg(any(target_os = "macos", windows, debug_assertions))]
mod settings_look;
#[cfg(debug_assertions)]
mod settings_shots;
#[cfg(any(target_os = "macos", windows))]
mod settings_view;
mod shyness_setup;
mod size_setup;
mod style_setup;
mod update_finish;
#[cfg(target_os = "macos")]
mod update_install;
mod update_setup;
mod update_view;
#[cfg(debug_assertions)]
mod voice_rehearsal;
mod voice_setup;

use std::process::ExitCode;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use banner_view::BannerView;
use capri_claude::answer::Running as Answering;
use capri_core::caress::Touch;
use capri_core::input::{CLICK_SLOP, Hand, Let};
use capri_core::intro::{self, Cut, End, Entry, Missing, Part, Play, Suite};
use capri_core::look::{Gesture, Look, Picture};
use capri_core::{Button, Capri, Press, Rect, Scale, Vec2, frame_at, interpret_press, pace, place_input};
use capri_platform::{Overlay, OverlayEvent};
use capri_render::{ImageId, Renderer, SpriteDraw};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use winit::application::ApplicationHandler;
use winit::event::{MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

/// Écart entre ses pieds et le champ de saisie, en points.
const INPUT_GAP_POINTS: f32 = 10.0;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {}
        Some("hook") => std::process::exit(hook_setup::run_cli(&args[1..])),
        Some("chat") => std::process::exit(brain_setup::run_cli(&args[1..])),
        Some("voice") => std::process::exit(voice_setup::run_cli(&args[1..])),
        Some("ear") => std::process::exit(ear_setup::run_cli(&args[1..])),
        Some("update") => std::process::exit(update_setup::run_cli(&args[1..])),
        // en version de débogage : la vraie liste des fenêtres, sans rien afficher
        #[cfg(debug_assertions)]
        Some("perch") => std::process::exit(perch_rehearsal::run_cli(&args[1..])),
        // en version de débogage : une annonce d'essai d'un lecteur, guettée comme Capri le fait
        #[cfg(debug_assertions)]
        Some("music") => std::process::exit(music_rehearsal::run_cli(&args[1..])),
        // en version de débogage : la bulle où l'on répond à Claude Code, rendue en images
        #[cfg(debug_assertions)]
        Some("answers") => std::process::exit(answers_shots::run_cli(&args[1..])),
        // en version de débogage : la fenêtre de réglages rendue en images, sans la montrer
        #[cfg(debug_assertions)]
        Some("settings") => std::process::exit(settings_shots::run_cli(&args[1..])),
        Some(_) => {
            eprintln!(
                "usage : capri                  lancer Capri\n\
                 \x20       capri hook <action>    brancher Claude Code (voir capri hook)\n\
                 \x20       capri chat <action>    lui choisir un cerveau (voir capri chat)\n\
                 \x20       capri voice <action>   lui donner une voix (voir capri voice)\n\
                 \x20       capri ear status       si elle peut t'écouter au micro\n\
                 \x20       capri update check     s'il existe une version plus récente"
            );
            std::process::exit(2);
        }
    }

    // l'app à fenêtre seulement, avant son journal : sous Windows, la console que l'Explorateur
    // lui a donnée, quittée si elle n'est qu'à elle (ses commandes de terminal, plus haut, la
    // gardent toujours)
    let console = capri_platform::console::detach_if_alone();
    // l'app à fenêtre seulement : ses commandes de terminal, plus haut, n'écrivent aucun fichier
    let journal_file = journal::start();
    // une panique de l'app à fenêtre : son emplacement et son fil au journal, jamais son message
    journal::watch_panics();
    if let Some(line) = console.for_log() {
        let failed = matches!(console, capri_platform::console::Detach::Failed(_));
        log::log!(if failed { log::Level::Warn } else { log::Level::Info }, "{line}");
    }
    match windowed(journal_file) {
        Ok(()) => ExitCode::SUCCESS,
        // sans console (lancée par l'Explorateur), seul son journal garde l'erreur et ses causes
        Err(err) => {
            journal::fatal(&err);
            ExitCode::FAILURE
        }
    }
}

/// L'app à fenêtre, son journal lancé (`journal_file` : la place de son fichier). Une erreur
/// rendue ici l'arrête ; `main` l'écrit dans son journal.
fn windowed(journal_file: Option<std::path::PathBuf>) -> Result<()> {
    // les restes d'une mise à jour interrompue, à côté de son app, s'ils sont à nous
    #[cfg(target_os = "macos")]
    if let Some(app) = login_setup::this_app() {
        update_install::clear_leftovers(std::path::Path::new(&app));
    }
    let loaded = Instant::now();
    let sprite = assets::load_sprite()?;
    // ses planches debout et assise ; sans elles, son dessin d'avant ; et celles de sa vie (elle
    // apparaît, elle s'efface) : sans elles, elle apparaît et disparaît d'un coup
    let (stand, perch, life) = (assets::stand::load(), assets::perch::load(), assets::life::load());
    // ses planches de repos : leurs en-têtes seulement, rien n'est décodé (chargées à la demande)
    let rests = figure::Rests { lying: assets::rest::lying(), sleeping: assets::rest::sleeping() };
    log::info!("images lues en {} ms", loaded.elapsed().as_millis());

    let mut builder = EventLoop::builder();
    capri_platform::configure_event_loop(&mut builder);
    let event_loop = builder.build().context("création de la boucle d'événements")?;

    let mut app = App { images: Some(Images { sprite, stand, perch, life, rests }), ..App::default() };
    #[cfg(any(target_os = "macos", windows))]
    {
        app.journal_file = journal_file;
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    let _ = journal_file; // pas de menu ici pour le montrer
    event_loop.run_app(&mut app)?;
    app.fatal.map_or(Ok(()), Err)
}

/// Ses images lues au lancement, en attendant d'être confiées à la carte graphique.
struct Images {
    sprite: assets::Sprite,
    stand: Option<assets::stand::StandSheets>,
    perch: Option<assets::perch::PerchSheets>,
    life: Option<assets::life::LifeSheets>,
    /// Où sont ses planches de repos, d'après leurs en-têtes (chargées à la demande).
    rests: figure::Rests,
}

#[derive(Default)]
struct App {
    images: Option<Images>,
    running: Option<Running>,
    /// On l'a cachée (son menu le dit tout de suite) ; elle s'efface d'abord, et la fenêtre ne se
    /// cache qu'une fois qu'elle est partie (`Look::is_gone`).
    hidden: bool,
    hotkeys: Option<Hotkeys>,
    /// Ce que répondre à Claude Code depuis Capri est devenu ici, une fois allumé : pour la fenêtre
    /// de réglages.
    answers_running: Answering,
    #[cfg(any(target_os = "macos", windows))]
    menus: Option<menu::Menus>,
    /// La fenêtre de réglages, tant qu'elle est ouverte.
    #[cfg(any(target_os = "macos", windows))]
    settings: Option<settings_view::SettingsView>,
    /// La place du fichier de son journal, que « Montrer le journal » montre s'il est là.
    #[cfg(any(target_os = "macos", windows))]
    journal_file: Option<std::path::PathBuf>,
    /// Une répétition de la fenêtre de réglages, pour les essais (version de débogage).
    #[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
    rehearsal: Option<Rehearsal>,
    /// La répétition du suivi d'une fenêtre (`CAPRI_PERCH_REHEARSAL`, version de débogage).
    #[cfg(debug_assertions)]
    follow: Option<perch_rehearsal::Follow>,
    /// La répétition des annonces de musique (`CAPRI_MUSIC_REHEARSAL`, version de débogage).
    #[cfg(debug_assertions)]
    music_rehearsal: Option<music_rehearsal::InApp>,
    /// Veiller à ce qu'Ollama tourne, au lancement, case « Se lancer à l'ouverture de session »
    /// cochée : ce qu'elle en dira, une fois.
    ollama: Option<ollama_view::OllamaWatch>,
    /// La case « Chercher les mises à jour », telle que retenue.
    updates_enabled: bool,
    /// La case « Intro au démarrage », telle que retenue (elle ne compte qu'au lancement).
    #[cfg(any(target_os = "macos", windows))]
    intro_enabled: bool,
    /// Regarder chaque jour s'il existe une version plus récente, case cochée : son thread.
    updates: Option<update_view::UpdateWatch>,
    /// La version plus récente trouvée, s'il y en a une, et son manifeste : la ligne de menu la
    /// rappelle, et l'installe sur un geste.
    update_found: Option<update_view::Found>,
    /// L'installation d'une version, sur un geste : la préparation, l'app prête, le relais.
    #[cfg(any(target_os = "macos", windows))]
    install: install_view::InstallView,
    fatal: Option<anyhow::Error>,
}

/// En version de débogage, `CAPRI_SETTINGS_REHEARSAL=1` ouvre la fenêtre de réglages au
/// lancement, y choisit chaque fournisseur l'un après l'autre comme le ferait l'utilisateur, puis
/// quitte : de quoi vérifier, sans la toucher, que la fenêtre s'ouvre et se refait sans planter.
/// N'existe pas dans la version livrée.
#[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
struct Rehearsal {
    next: Instant,
    step: usize,
}

/// Les raccourcis globaux : ils répondent depuis n'importe quelle app.
struct Hotkeys {
    /// À garder en vie : les raccourcis disparaissent avec lui.
    manager: GlobalHotKeyManager,
    /// ⌃⌥C : la cacher ou la faire revenir.
    toggle: Option<u32>,
    /// ⌃⌥P : lui parler.
    talk: Option<u32>,
    /// ⌃⌥D, maintenu : lui parler au micro.
    listen: Option<u32>,
    /// ⌃⌥R : donner le clavier à la bulle où l'on répond à Claude Code. Pris seulement tant que
    /// cette fonction est allumée.
    answer: Option<u32>,
}

struct Running {
    overlay: Overlay,
    renderer: Renderer,
    capri: Capri,
    /// Ses dessins : lequel montrer, où, et ce qui l'attrape.
    figure: figure::Figure,
    start: Instant,
    last_step: Instant,
    cursor: Option<Vec2>,
    click_through: bool,
    banner: BannerView,
    /// S'asseoir sur les fenêtres : quand lire leur liste, et ce qu'elle en fait.
    perch: perch_view::PerchView,
    /// Se balancer sur la musique, assise : les annonces des lecteurs, et ce qu'elle en conclut.
    music: music_view::MusicView,
    /// Vivre sa vie : changer d'elle-même de place, et sur un geste.
    roam: roam_view::RoamView,
    /// L'intro, tant qu'elle se joue (au lancement, ou sur « Voir une intro ») : le film prend
    /// l'écran, et Capri n'est pas encore là ; puis l'entrée, sans rien au-dessus de sa tête. Une
    /// fois finie ou coupée, tout ce qu'elle tenait est lâché.
    intro: Option<Showing>,
    /// « Voir une intro » : l'entrée qui se jouera après le film, une fois qu'elle se sera effacée.
    encore: Option<&'static Entry>,
    /// La dernière entrée montrée (son nom court) : « Voir une intro » montre la suivante.
    intro_seen: Option<&'static str>,
    /// La graine de sa vie : ses trajets, son entrée, son bonjour, le glitch du film.
    seed: u64,
    /// Image d'animation courante.
    frame: u64,
    /// Ce qui est à l'écran.
    drawn: Option<Scene>,
    /// Le dernier dessin d'elle était dans le glitch de sa téléportation : une fois fini (ou elle
    /// partie), la carte graphique rend les réglages de ses bandes (`figure::glitch_over`).
    glitched: bool,
    /// La fenêtre vient d'être montrée (au lancement, ou de nouveau après avoir été cachée), et
    /// rien n'y a encore été présenté : sur macOS, wgpu refuse de dessiner tant que le système ne
    /// la voit pas (`Occluded`), et elle montrerait jusque-là ce qu'elle montrait avant d'être
    /// cachée. Tant que c'est vrai, un dessin qui n'a rien présenté est refait au pas suivant.
    awaiting_present: bool,
    /// La fréquence de son écran, telle que le système la dit (relue quand l'écran change).
    refresh: Option<f64>,
    /// Le réveil des pas pressés, là où l'écran ne réveille pas la boucle lui-même.
    clock: pace::Clock,
    /// C'est l'écran qui cadence la boucle ; à défaut de ses nouvelles, un pas est fait quand
    /// même passé `fallback`.
    by_screen: bool,
    fallback: Instant,
    /// Sa taille, choisie par l'utilisateur (`capri_core::scale`).
    scale: Scale,
    /// Changée à la molette et pas encore retenue : depuis quand on n'y a plus touché.
    unsaved_scale: Option<Instant>,
    /// Sa main sur elle : un appui principal pas encore devenu une prise (relâché vite et sans
    /// bouger, c'est un clic), ou une prise faite au relâchement, à lâcher à la fin du pas suivant
    /// (`capri_core::input::Hand`).
    hand: Hand,
    /// Le geste qu'elle jouait au pas précédent, et depuis quand, pour n'écrire au journal que
    /// ceux qui commencent.
    gesture: Option<(Gesture, u64)>,
    /// Une caresse en train de se faire : le curseur en va-et-vient sur ses cheveux, sans bouton
    /// (`capri_core::caress::Touch`), vu de la seule lecture du curseur que fait chaque pas.
    touch: Touch,
    /// Répondre à Claude Code dans une bulle au-dessus d'elle ; `None` : éteint.
    answers: Option<answers_view::AnswersView>,
}

/// Une intro en cours : sa suite (le film, puis l'entrée ; au lancement, son bonjour l'attend), et
/// le film tant qu'il se joue.
struct Showing {
    suite: Suite,
    /// Ses images et leur thread, tant que le film se joue.
    film: Option<intro_view::IntroView>,
    /// Combien de temps la première image du film a mis à arriver, pour le journal.
    first_after: Option<Duration>,
}

/// Cette entrée est-elle possible : ses planches, et assez de place d'où elle est (`capri`) ?
fn intro_possible(entry: &Entry, look: &Look, capri: &Capri) -> bool {
    match entry.play {
        Play::Act(act) => look.can_perform(act, capri),
        Play::Plain => true,
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.running.is_some() {
            return;
        }
        match self.start(event_loop) {
            Ok(running) => {
                self.running = Some(running);
                // répondre à Claude Code depuis une bulle : éteint, sauf si l'utilisateur l'a demandé
                self.set_answers(hook_setup::answers_enabled());
            }
            Err(err) => {
                self.fatal = Some(err);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Là où l'overlay est une fenêtre winit (Windows, Linux), ses événements passent par ici.
        if let Some(r) = &self.running {
            r.overlay.on_window_event(&event);
        }
        self.handle_overlay(event_loop);
    }

    /// La boucle s'arrête (« Quitter », la fenêtre fermée, ou le relais d'une mise à jour pris) :
    /// une installation en cours est abandonnée, et il ne reste rien à côté de son app (sauf ce qui
    /// vient d'être confié au programme de fin).
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        #[cfg(any(target_os = "macos", windows))]
        self.install.abandon();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.handle_menus(event_loop);
        #[cfg(any(target_os = "macos", windows))]
        self.handle_settings(event_loop);
        self.handle_hotkey();
        self.handle_ollama();
        self.handle_updates();
        #[cfg(any(target_os = "macos", windows))]
        self.handle_install(event_loop);
        self.handle_overlay(event_loop);
        if let Some(r) = self.running.as_mut() {
            if r.figure.look.is_gone() {
                r.banner.listen_only(&r.figure.look, r.intro.is_some());
                r.answers_step(false); // cachée, la bulle aussi : la demande attend dans Claude
                r.music.tick(Instant::now(), false); // cachée, elle ne se balance pas
                // cachée, ses planches de repos sont lâchées comme ailleurs, une minute après
                r.figure.sync_rests(&mut r.renderer, Instant::now());
            } else if r.step_due() {
                r.tick();
            }
            r.remember_scale_once_still();
        }
        // sur macOS, le redessin que `tick` vient de demander se fait ici, sans attendre un tour
        self.handle_overlay(event_loop);
        #[cfg(debug_assertions)]
        if let (Some(follow), Some(r)) = (self.follow.as_mut(), self.running.as_mut())
            && follow.step(r)
        {
            event_loop.exit();
        }
        #[cfg(debug_assertions)]
        if let (Some(rehearsal), Some(r)) = (self.music_rehearsal.as_mut(), self.running.as_ref())
            && rehearsal.step(r)
        {
            event_loop.exit();
        }
        let wake = self.running.as_mut().map_or_else(
            || Instant::now() + pace::REST,
            |r| {
                let gone = r.figure.look.is_gone();
                r.next_wake(gone)
            },
        );
        event_loop.set_control_flow(ControlFlow::WaitUntil(wake));
    }
}

impl App {
    fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<Running> {
        let Images { sprite, stand, perch, life, rests } =
            self.images.take().context("démarrage déjà fait")?;
        let overlay = Overlay::new(event_loop)?;

        let (width, height) = overlay.size();
        let mut renderer = Renderer::new(overlay.surface_handle(), width, height)?;
        if !renderer.is_transparent() {
            log::warn!("la fenêtre ne peut pas être transparente sur cette machine");
        }

        let bounds = Rect::new(Vec2::ZERO, Vec2::new(width as f32, height as f32));
        let scale = brain_setup::config_dir().and_then(|directory| size_setup::load(&directory));
        let scale = scale.unwrap_or_else(|err| {
            log::warn!("elle prend sa taille d'origine : {err:#}");
            Scale::ORIGINAL
        });
        // une répétition de la bulle ne montre rien et ne prend aucun clic à qui se sert de ce Mac
        #[cfg(debug_assertions)]
        if std::env::var_os("CAPRI_ANSWERS_REHEARSAL").is_some() {
            overlay.for_rehearsal();
        }
        log::info!("taille : {} %", scale.percent());
        let standing = standing_height(overlay.scale_factor(), scale);
        // ses images confiées à la carte graphique, puis lâchées
        let mut figure =
            figure::Figure::new(sprite, stand, perch, life, standing, |image| renderer.add_image(image))?;
        figure.offer_rests(rests);
        // ses planches tournées (le lot 7) : leurs en-têtes seulement, celles qui retournent ses
        // planches ordinaires présentes ; chargées à la demande
        let moves = figure.look.moves();
        let perch_extras: Vec<capri_core::sheets::Strip> = [
            (capri_core::sheets::Strip::PerchGlitch, moves.perch_glitch),
            (capri_core::sheets::Strip::PerchBlinkGlitch, moves.perch_blink_glitch),
        ]
        .into_iter()
        .filter_map(|(strip, there)| there.then_some(strip))
        .collect();
        let turned = assets::sides::turned(moves.stand_blink_glitch, &perch_extras);
        figure.offer_turned(turned);
        let look = &figure.look;
        let offered = look.offered();
        log::info!(
            "dessins : debout {}, sur les fenêtres {}, elle apparaît {}, ses gestes : {}, son repos : {} ; mémoire graphique : {:.1} Mo",
            if look.has_stand() { "ses planches" } else { "son dessin d'avant" },
            if look.has_perch() { "assise" } else { "debout" },
            if look.has_life() { "par ses planches" } else { "d'un coup" },
            moves_of(look),
            match (offered.lying, offered.sleeping) {
                (true, true) => "allongée et debout, à la demande",
                (true, false) => "allongée, à la demande",
                (false, true) => "debout, à la demande",
                (false, false) => "aucun",
            },
            renderer.image_bytes() as f64 / 1_000_000.0
        );
        let turns = figure.look.turns();
        let poses: Vec<&str> = [(turns.stand, "debout"), (turns.perch, "assise"), (turns.lie, "allongée")]
            .into_iter()
            .filter_map(|(there, pose)| there.then_some(pose))
            .collect();
        log::info!(
            "son côté tourné : {}",
            if poses.is_empty() {
                "aucune pose".to_owned()
            } else {
                format!("{}, à la demande", poses.join(", "))
            }
        );
        let body = figure.look.standing_size();
        // en bas à droite, au-dessus du Dock ou de la barre des tâches
        let start_at = Vec2::new(bounds.size.x - body.x * 1.8, bounds.size.y - body.y * 1.3);
        let mut capri = Capri::new(body, bounds, start_at);
        capri.set_feet(figure.look.standing_feet());
        capri.set_build(figure.look.build());
        capri.set_leave_frames(figure.look.leave_frames());
        // l'intro d'abord, au lancement seulement, case cochée et jamais pendant un essai : le film,
        // puis une entrée tirée au sort parmi celles que ses planches permettent, jamais la même que
        // la dernière fois ; elle sera là quand l'intro finira ; sans intro, elle se matérialise dès
        // l'image 0 (le premier dessin est déjà celui de son arrivée)
        let testing = intro_setup::testing(|name| std::env::var_os(name));
        // la graine de sa vie : ses trajets, son entrée, le glitch du film, et son bonjour, attendu
        // dès que l'intro commence
        let seed = life_seed();
        // et le glitch de sa téléportation, quand elle change de place
        figure.look.set_seed(seed);
        let directory = brain_setup::config_dir()
            .inspect_err(|err| log::warn!("intro : pas de dossier de réglages : {err:#}"))
            .ok();
        let intro_settings = intro_setup::opening(directory.as_deref(), testing, |last| {
            let look = &figure.look;
            intro::draw(seed, |entry| intro_possible(entry, look, &capri), last)
        });
        let opening = intro_settings.entry;
        if opening.is_none() {
            figure.look.enter(&mut capri, 0);
        }
        #[cfg(any(target_os = "macos", windows))]
        {
            self.intro_enabled = intro_settings.enabled;
        }
        let mut banner = BannerView::new();
        if opening.is_some() {
            banner.expect_greeting(capri_chat::greeting::pick(seed));
        }
        let perch_enabled = brain_setup::config_dir().and_then(|directory| perch_setup::load(&directory));
        let perch_enabled = perch_enabled.unwrap_or_else(|err| {
            log::warn!("réglage « S'asseoir sur les fenêtres » illisible, elle s'y assoit : {err:#}");
            true
        });
        let music_enabled = brain_setup::config_dir().and_then(|directory| music_setup::load(&directory));
        let music_enabled = music_enabled.unwrap_or_else(|err| {
            log::warn!("réglage « Se balancer sur la musique » illisible, elle s'y balance : {err:#}");
            true
        });
        let roam_enabled = brain_setup::config_dir().and_then(|directory| roam_setup::load(&directory));
        let roam_enabled = roam_enabled.unwrap_or_else(|err| {
            log::warn!("réglage « Vivre sa vie » illisible, elle vit sa vie : {err:#}");
            true
        });
        let rehearsing = roam_setup::rehearsing(|name| std::env::var_os(name));
        let shyness = brain_setup::config_dir().and_then(|directory| shyness_setup::load(&directory));
        let shyness = shyness.unwrap_or_else(|err| {
            log::warn!("réglage « Timidité » illisible, elle est normale : {err:#}");
            capri_core::roam::Shyness::Normal
        });
        log::info!("timidité : {}", shyness.key());
        log::info!(
            "vivre sa vie : {}",
            match (roam_enabled, rehearsing) {
                (false, _) => "non",
                (true, false) => "oui",
                (true, true) => "pas d'elle-même pendant une répétition",
            }
        );

        overlay.set_click_through(true);
        overlay.set_shown(true);
        overlay.request_redraw();

        self.hotkeys = register_hotkeys();
        // l'inscription à l'ouverture de session, lue dans le système (et réparée si l'app a changé
        // de place), ou dans le dossier d'essai que donne `CAPRI_CONFIG_DIR` ; cochée, Ollama est
        // veillé sur un thread à part
        let registered = login_setup::checked_at_launch(login_setup::this_app().as_deref());
        self.ollama = ollama_view::OllamaWatch::start(registered);
        // case cochée, le thread des mises à jour attend son heure : rien ne part avant
        // `capri_chat::update::schedule::GRACE`, et jamais depuis un essai
        self.updates_enabled = update_setup::enabled();
        if self.updates_enabled {
            self.updates = update_view::UpdateWatch::start().ok();
        }
        #[cfg(any(target_os = "macos", windows))]
        {
            self.menus = Some(menu::Menus::new());
            self.refresh_hook_menu();
            self.refresh_voice_menu();
            if let Some(menus) = &self.menus {
                menus.set_perch_enabled(perch_enabled);
                menus.set_music_enabled(music_enabled);
                menus.set_roam_enabled(roam_enabled);
                menus.set_login_registered(registered);
                menus.set_intro_enabled(intro_settings.enabled);
                menus.set_updates_enabled(self.updates_enabled);
                menus.set_size(scale);
            }
        }
        #[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
        if std::env::var_os("CAPRI_SETTINGS_REHEARSAL").is_some() {
            log::info!("répétition de la fenêtre de réglages");
            self.open_settings();
            self.rehearsal = Some(Rehearsal { next: Instant::now() + Duration::from_millis(800), step: 0 });
        }
        if !capri_platform::INTERACTIVE {
            log::warn!("système pas encore pris en charge : Capri s'affiche mais ne peut pas être attrapée");
        }
        #[cfg(debug_assertions)]
        {
            self.follow = perch_rehearsal::Follow::from_env();
            self.music_rehearsal = music_rehearsal::InApp::from_env();
        }
        // abonnée aux annonces des lecteurs dès le lancement, si c'est permis (sur ce thread)
        #[cfg(debug_assertions)]
        let music = match &self.music_rehearsal {
            Some(rehearsal) => rehearsal.view(music_enabled),
            None => music_view::MusicView::new(music_enabled),
        };
        #[cfg(not(debug_assertions))]
        let music = music_view::MusicView::new(music_enabled);
        let refresh = overlay.refresh_rate();
        log::info!("écran : {refresh:?} Hz");

        let now = Instant::now();
        let mut running = Running {
            overlay,
            renderer,
            capri,
            figure,
            start: now,
            last_step: now,
            cursor: None,
            click_through: true,
            banner,
            perch: perch_view::PerchView::new(perch_enabled),
            music,
            roam: roam_view::RoamView::new(roam_enabled, rehearsing, seed, shyness),
            intro: None,
            encore: None,
            intro_seen: None,
            seed,
            frame: 0,
            drawn: None,
            glitched: false,
            awaiting_present: true,
            refresh,
            clock: pace::Clock::new(),
            by_screen: false,
            fallback: now,
            scale,
            unsaved_scale: None,
            hand: Hand::new(),
            gesture: None,
            touch: Touch::new(),
            answers: None,
        };
        if let Some(entry) = opening {
            running.begin_intro(entry, true);
        }
        Ok(running)
    }

    /// Traite ce que l'overlay a rapporté : clics, changements d'écran, redessin.
    fn handle_overlay(&mut self, event_loop: &ActiveEventLoop) {
        let Some(r) = self.running.as_mut() else { return };
        for event in r.overlay.drain_events() {
            match event {
                OverlayEvent::CloseRequested => event_loop.exit(),
                OverlayEvent::Resized { width, height } => {
                    log::debug!("overlay : {width}×{height} px");
                    r.renderer.resize(width, height);
                    r.capri.set_bounds(Rect::new(Vec2::ZERO, Vec2::new(width as f32, height as f32)));
                    // guettant depuis un bord de l'écran, elle suit le nouvel écran au pas suivant
                    r.perch.wake();
                    r.overlay.request_redraw();
                    r.refresh = r.overlay.refresh_rate();
                }
                OverlayEvent::ScaleFactorChanged(scale) => {
                    log::debug!("overlay : densité {scale}");
                    r.refresh = r.overlay.refresh_rate();
                    r.apply_size(scale);
                    r.banner.rescaled();
                }
                OverlayEvent::Pressed { button, ctrl } => {
                    // un appui sur elle : une caresse en cours ne compte plus
                    r.touch.press();
                    // le curseur le plus frais, même si aucun mouvement n'est arrivé depuis
                    r.read_cursor();
                    let on_her = r.cursor.filter(|&c| r.is_over(c));
                    let press =
                        interpret_press(core_button(button), ctrl, capri_platform::CTRL_CLICK_IS_SECONDARY);
                    log::debug!(
                        "appui {button:?} (Ctrl : {ctrl}, sur elle : {}) → {press:?}",
                        on_her.is_some()
                    );
                    match (press, on_her) {
                        // pas encore une prise : relâché vite et sans bouger, ce sera un clic
                        (Press::Grab, Some(c)) => r.hand.press(c, r.seconds()),
                        (Press::Menu, Some(_)) =>
                        {
                            #[cfg(any(target_os = "macos", windows))]
                            if let Some(menus) = &self.menus {
                                menus.show_context(&r.overlay);
                            }
                        }
                        _ => {}
                    }
                }
                OverlayEvent::Released { button } => {
                    r.touch.press();
                    if button == MouseButton::Left {
                        r.read_cursor();
                        let (now, slop, held) = (r.seconds(), r.click_slop(), r.capri.is_held());
                        match r.hand.release(r.cursor, now, slop, held) {
                            // relâché vite et sans bouger : un clic
                            Let::Click => r.click(),
                            // on la tenait (et un clic la lâche, si elle était restée tenue)
                            Let::Go => r.capri.release(now),
                            // déplacé avant le premier pas : une prise, lâchée à la fin du pas
                            // suivant, pour que tout ce qui suit une prise la voie tenue
                            Let::Grab(grab) => {
                                r.figure.look.hold(&mut r.capri, &grab);
                            }
                        }
                    }
                }
                OverlayEvent::RedrawRequested => {
                    // partie (la fenêtre cachée), rien à dessiner ; en train de s'effacer, si
                    if !r.figure.look.is_gone() {
                        r.draw();
                    }
                }
                OverlayEvent::InputSubmitted(message) => r.banner.say(&message),
                OverlayEvent::InputCancelled => log::debug!("saisie abandonnée"),
                // pas pendant qu'on la tient : elle sauterait sous le curseur
                OverlayEvent::Zoom { steps } if !r.capri.is_held() => {
                    let scale = r.scale.zoomed(steps);
                    if r.resize(scale) {
                        r.unsaved_scale = Some(Instant::now());
                        #[cfg(any(target_os = "macos", windows))]
                        if let Some(menus) = &self.menus {
                            menus.set_size(scale);
                        }
                    }
                }
                OverlayEvent::Zoom { .. } => {}
            }
        }
    }

    /// Ouvre le champ de saisie sous ses pieds pour lui parler, ou le referme s'il est ouvert.
    fn talk(&mut self) {
        if self.hidden {
            self.toggle_hidden(); // on ne parle pas à quelqu'un qu'on ne voit pas
        }
        let Some(r) = self.running.as_mut() else { return };
        // on lui parle : l'intro s'arrête, elle se matérialise tout de suite, et son bonjour est
        // oublié
        r.cut_intro(Cut::Talked);
        r.banner.forget_greeting();
        if r.overlay.input_is_open() {
            return r.overlay.hide_input();
        }
        let (width, height) = r.overlay.size();
        let bounds = Rect::new(Vec2::ZERO, Vec2::new(width as f32, height as f32));
        let shown = r.figure.look.shown(&r.capri);
        let gap = INPUT_GAP_POINTS * r.overlay.scale_factor() as f32;
        let opened = r.overlay.show_input("Dis quelque chose à Capri…", |w, h| {
            let at = place_input(shown, Vec2::new(w as f32, h as f32), bounds, gap);
            (f64::from(at.x), f64::from(at.y))
        });
        if !opened {
            log::warn!("pas encore de champ de saisie sur ce système");
            r.banner.notify("Je ne sais pas encore t'écouter sur ce système", capri_claude::Tone::Failed);
        }
    }

    fn handle_menus(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(any(target_os = "macos", windows))]
        {
            let actions = self.menus.as_ref().map(menu::Menus::pending_actions).unwrap_or_default();
            for action in actions {
                match action {
                    menu::Action::Talk => self.talk(),
                    menu::Action::Listen => {
                        if self.hidden {
                            self.toggle_hidden();
                        }
                        // on lui parle : l'intro s'arrête, elle se matérialise tout de suite
                        if let Some(r) = self.running.as_mut() {
                            r.cut_intro(Cut::Talked);
                        }
                        self.with_banner(BannerView::listen_toggle);
                    }
                    menu::Action::Hush => self.with_banner(BannerView::hush),
                    menu::Action::Forget => self.with_banner(BannerView::forget),
                    menu::Action::ToggleVoice => self.toggle_voice(),
                    menu::Action::ToggleVisible => self.toggle_hidden(),
                    menu::Action::TogglePerch => self.toggle_perch(),
                    menu::Action::ToggleMusic => self.toggle_music(),
                    menu::Action::ToggleRoam => self.toggle_roam(),
                    menu::Action::Wander => self.wander(),
                    menu::Action::SeeIntro => self.see_intro(),
                    menu::Action::Larger => self.choose_size(Scale::larger),
                    menu::Action::Smaller => self.choose_size(Scale::smaller),
                    menu::Action::OriginalSize => self.choose_size(|_| Scale::ORIGINAL),
                    menu::Action::ToggleClaudeHook => self.toggle_claude_hook(),
                    menu::Action::ToggleLogin => self.toggle_login(),
                    menu::Action::ToggleIntro => self.toggle_intro(),
                    menu::Action::ToggleUpdates => self.toggle_updates(),
                    menu::Action::UpdateLine => self.choose_update(),
                    menu::Action::Settings => self.open_settings(),
                    menu::Action::ShowJournal => self.show_journal(),
                    menu::Action::Quit => event_loop.exit(),
                }
            }
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = event_loop;
    }

    /// Ouvre la fenêtre de réglages, ou la ramène devant si elle l'est déjà : une seule à la fois.
    #[cfg(any(target_os = "macos", windows))]
    fn open_settings(&mut self) {
        if let Some(view) = self.settings.as_ref().filter(|view| view.is_open()) {
            return view.show();
        }
        match settings_view::SettingsView::open() {
            Ok(view) => {
                self.settings = Some(view);
                self.tell_settings_about_answers();
            }
            Err(err) => {
                log::warn!("réglages : {err}");
                self.with_banner(|banner| {
                    banner.notify(
                        "Pas encore de réglages ici : capri chat et capri voice",
                        capri_claude::Tone::Failed,
                    )
                });
            }
        }
    }

    /// Montre le fichier de son journal dans le Finder ; s'il n'est pas là (journal en panne), ou
    /// si le montrer échoue, elle le dit dans son bandeau au lieu de ne rien faire.
    #[cfg(any(target_os = "macos", windows))]
    fn show_journal(&mut self) {
        let said = journal::show(self.journal_file.as_deref(), capri_platform::launch::reveal);
        if let Some(text) = said {
            self.with_banner(|banner| banner.notify(text, capri_claude::Tone::Failed));
        }
    }

    /// Ce qui s'est passé dans la fenêtre de réglages ; elle disparaît une fois fermée.
    #[cfg(any(target_os = "macos", windows))]
    fn handle_settings(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(debug_assertions)]
        self.rehearse(event_loop);
        #[cfg(not(debug_assertions))]
        let _ = event_loop;
        let Some(view) = self.settings.as_mut() else { return };
        let changes = view.pump();
        if !view.is_open() {
            self.settings = None;
        }
        for change in changes {
            match change {
                settings_view::Change::Voice { enabled } => {
                    if enabled {
                        // effet, hauteur, débit ou voix : dès sa phrase suivante
                        self.with_banner(BannerView::refresh_voice);
                    } else {
                        self.with_banner(BannerView::silence);
                    }
                    self.refresh_voice_menu();
                }
                settings_view::Change::Hook => self.refresh_hook_menu(),
                settings_view::Change::Shyness(shyness) => {
                    if let Some(r) = self.running.as_mut() {
                        r.roam.set_shyness(shyness);
                    }
                }
                settings_view::Change::Answers(on) => self.set_answers(on),
            }
        }
    }

    /// Un pas de la répétition des réglages, s'il y en a une : chaque fournisseur, du dernier au
    /// premier, puis une clé factice collée dans le champ secret d'Anthropic, le dernier
    /// fournisseur venu, rangée (dans le trousseau que désigne `CAPRI_KEYCHAIN_SERVICE`) et
    /// retirée. Personne n'est contacté : Anthropic est sur Internet, et la fenêtre ne lui demande
    /// rien d'elle-même. Le journal dit ce que la
    /// fenêtre affiche, jamais la clé. Puis, seulement si `CLAUDE_CONFIG_DIR` et
    /// `CAPRI_CONFIG_DIR` désignent des dossiers d'essai, la rubrique « Claude Code » : le style
    /// installé et retiré, Claude Code branché et débranché, le miroir activé et désactivé, par
    /// les boutons de la vraie fenêtre. Enfin, seulement si `CAPRI_CONFIG_DIR` désigne un dossier
    /// d'essai, la rubrique « Voix » : un effet, son intensité, la hauteur et le débit choisis dans
    /// la vraie fenêtre, puis « Naturelle » de nouveau ; « Écouter » n'est jamais pressé.
    #[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
    fn rehearse(&mut self, event_loop: &ActiveEventLoop) {
        use capri_chat::settings::{brain, claude, voice};
        /// L'étape (après les fournisseurs) où commence la rubrique « Voix ».
        const VOICE_STEPS: usize = 11;
        use capri_core::form::FormEvent;
        let Some(rehearsal) = self.rehearsal.as_mut() else { return };
        if Instant::now() < rehearsal.next {
            return;
        }
        let Some(view) = self.settings.as_mut() else {
            log::error!("répétition : la fenêtre de réglages ne s'est pas ouverte");
            return event_loop.exit();
        };
        let providers = capri_chat::Provider::ALL.len();
        let keyed = capri_chat::Provider::Anthropic;
        let keyed_index =
            1 + capri_chat::Provider::ALL.iter().position(|&provider| provider == keyed).unwrap_or_default();
        let step = rehearsal.step;
        rehearsal.step += 1;
        rehearsal.next = Instant::now() + Duration::from_millis(700);
        if step == 0 {
            log::info!("répétition : la fenêtre a le clavier : {}", view.has_keyboard());
            // la fenêtre à l'écran, rendue en images, si on le demande (rien au journal)
            if let Some(folder) = std::env::var_os("CAPRI_SETTINGS_SHOTS").filter(|folder| !folder.is_empty())
            {
                view.rehearse_shots(std::path::Path::new(&folder));
            }
        }
        let note =
            |view: &settings_view::SettingsView, id| view.note(id).unwrap_or_else(|| "(aucune)".to_owned());
        match step.checked_sub(providers + 1) {
            None => {
                let provider = providers - step;
                view.rehearse(provider);
                log::info!("répétition : fournisseur n° {provider} choisi, {} lignes", view.rows());
            }
            Some(0) => {
                view.rehearse(keyed_index);
                log::info!("répétition : {} choisi", keyed.name());
            }
            Some(1) => {
                log::info!("répétition : clé avant : {}", note(view, brain::KEY_STATUS));
                view.rehearse_typing_then_press(brain::KEY, "sk-test-repetition-0123456789", brain::KEY_SAVE);
            }
            Some(2) => {
                log::info!("répétition : après « Enregistrer la clé » : {}", note(view, brain::KEY_NOTE));
                log::info!("répétition : état de la clé : {}", note(view, brain::KEY_STATUS));
                view.rehearse_press(brain::KEY_FORGET);
            }
            Some(3) => {
                log::info!("répétition : après « Retirer la clé » : {}", note(view, brain::KEY_NOTE));
                log::info!("répétition : état de la clé : {}", note(view, brain::KEY_STATUS));
                log::info!("répétition : la fenêtre a le clavier : {}", view.has_keyboard());
            }
            Some(4) => {
                let set = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());
                if !(set("CLAUDE_CONFIG_DIR") && set("CAPRI_CONFIG_DIR")) {
                    log::info!(
                        "répétition : rubrique Claude Code sautée, faute de CLAUDE_CONFIG_DIR et CAPRI_CONFIG_DIR d'essai"
                    );
                    rehearsal.step = providers + 1 + VOICE_STEPS;
                    return;
                }
                log::info!("répétition : branchement : {}", note(view, claude::HOOK));
                log::info!("répétition : style : {}", note(view, claude::STYLE));
                view.rehearse_press(claude::INSTALL_STYLE);
            }
            Some(5) => {
                log::info!(
                    "répétition : après « Installer le style Capri » : {}",
                    note(view, claude::STYLE_NOTE)
                );
                view.rehearse_press(claude::REMOVE_STYLE);
            }
            Some(6) => {
                log::info!("répétition : après « Retirer » : {}", note(view, claude::STYLE_NOTE));
                view.rehearse_press(claude::PLUG);
            }
            Some(7) => {
                log::info!("répétition : après « Brancher » : {}", note(view, claude::HOOK_NOTE));
                log::info!("répétition : branchement : {}", note(view, claude::HOOK));
                view.rehearse_press(claude::UNPLUG);
            }
            Some(8) => {
                log::info!("répétition : après « Débrancher » : {}", note(view, claude::HOOK_NOTE));
                view.rehearse_event(FormEvent::Toggled { id: claude::MIRROR.to_owned(), checked: true });
            }
            Some(9) => {
                log::info!("répétition : miroir coché : {}", note(view, claude::MIRROR_NOTE));
                view.rehearse_event(FormEvent::Toggled { id: claude::MIRROR.to_owned(), checked: false });
            }
            Some(10) => {
                log::info!("répétition : miroir décoché : {}", note(view, claude::MIRROR_NOTE));
            }
            Some(VOICE_STEPS) => {
                if !std::env::var_os("CAPRI_CONFIG_DIR").is_some_and(|value| !value.is_empty()) {
                    log::info!("répétition : rubrique Voix sautée, faute de CAPRI_CONFIG_DIR d'essai");
                    rehearsal.step = usize::MAX - 1;
                    return;
                }
                log::info!("répétition : voix, {} lignes avant", view.rows());
                view.rehearse_event(FormEvent::Chose { id: voice::EFFECT.to_owned(), index: 1 });
            }
            Some(12..=15) => {
                log::info!("répétition : voix : {}", note(view, voice::SAVED));
                let (id, index) = match step - (providers + 1) {
                    12 => (voice::INTENSITY, 2),
                    13 => (voice::PITCH, 1),
                    14 => (voice::RATE, 3),
                    _ => (voice::EFFECT, 0),
                };
                view.rehearse_event(FormEvent::Chose { id: id.to_owned(), index });
            }
            Some(16) => {
                log::info!("répétition : voix : {}", note(view, voice::SAVED));
                log::info!("répétition : voix, {} lignes après", view.rows());
            }
            Some(_) => {
                log::info!("répétition finie");
                event_loop.exit();
            }
        }
    }

    /// Agit sur ce qui s'affiche au-dessus d'elle, si elle est lancée.
    #[cfg(any(target_os = "macos", windows))]
    fn with_banner(&mut self, act: impl FnOnce(&mut BannerView)) {
        if let Some(r) = self.running.as_mut() {
            act(&mut r.banner);
        }
    }

    /// Lui donne la parole à voix haute, ou la lui retire.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_voice(&mut self) {
        let done = (|| -> Result<bool> {
            let directory = brain_setup::config_dir()?;
            let settings = voice_setup::load(&directory)?;
            let enabled = !settings.enabled;
            if enabled && capri_platform::Voice::new().is_none() {
                anyhow::bail!("pas encore de voix sur ce système");
            }
            voice_setup::save(&directory, &capri_chat::voice::VoiceSettings { enabled, ..settings })?;
            Ok(enabled)
        })();
        let (text, tone) = match &done {
            Ok(true) => ("Je te répondrai à voix haute", capri_claude::Tone::Done),
            Ok(false) => ("Je ne réponds plus que par écrit", capri_claude::Tone::Done),
            Err(err) => {
                log::error!("voix : {err:#}");
                ("Je n'ai pas pu changer ma voix, détails dans le journal", capri_claude::Tone::Failed)
            }
        };
        self.with_banner(|banner| {
            if matches!(done, Ok(false)) {
                banner.silence();
            }
            banner.notify(text, tone);
        });
        self.refresh_voice_menu();
        if let Some(view) = self.settings.as_mut() {
            view.reload_voice();
        }
    }

    /// Accorde le menu à ce que disent les réglages de la voix.
    #[cfg(any(target_os = "macos", windows))]
    fn refresh_voice_menu(&self) {
        let enabled = brain_setup::config_dir()
            .and_then(|directory| voice_setup::load(&directory))
            .inspect_err(|err| log::warn!("réglages de la voix illisibles : {err:#}"))
            .is_ok_and(|settings| settings.enabled);
        if let Some(menus) = &self.menus {
            menus.set_voice_enabled(enabled);
        }
    }

    /// Lui permet de s'asseoir sur les fenêtres, ou le lui interdit ; le choix est retenu dans
    /// son dossier. Si on ne peut pas le retenir, rien ne change.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_perch(&mut self) {
        let Some(r) = self.running.as_mut() else { return };
        let enabled = !r.perch.is_enabled();
        match brain_setup::config_dir().and_then(|directory| perch_setup::save(&directory, enabled)) {
            Ok(_) => {
                r.perch.set_enabled(enabled, &mut r.capri);
                // décochée, elle a quitté son bord : c'est un geste, pas un bord perdu
                let now = r.seconds();
                r.roam.touched(now, &r.capri);
                let text = if enabled {
                    "Lâche-moi sur le haut d'une fenêtre : je m'y assiérai"
                } else {
                    "Je ne m'assieds plus sur tes fenêtres"
                };
                r.banner.notify(text, capri_claude::Tone::Done);
            }
            Err(err) => {
                log::error!("réglage « S'asseoir sur les fenêtres » : {err:#}");
                r.banner.notify(
                    "Je n'ai pas pu retenir ce choix, détails dans le journal",
                    capri_claude::Tone::Failed,
                );
            }
        }
        if let Some(menus) = &self.menus {
            menus.set_perch_enabled(r.perch.is_enabled());
        }
    }

    /// Lui permet de se balancer sur la musique, assise, ou le lui interdit ; le choix est retenu
    /// dans son dossier. Si on ne peut pas le retenir, rien ne change.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_music(&mut self) {
        let Some(r) = self.running.as_mut() else { return };
        let enabled = !r.music.is_enabled();
        match brain_setup::config_dir().and_then(|directory| music_setup::save(&directory, enabled)) {
            Ok(_) => {
                r.music.set_enabled(enabled);
                let text = if enabled {
                    "Assise, je me balancerai quand tu mets de la musique"
                } else {
                    "Je ne me balance plus sur ta musique"
                };
                r.banner.notify(text, capri_claude::Tone::Done);
            }
            Err(err) => {
                log::error!("réglage « Se balancer sur la musique » : {err:#}");
                r.banner.notify(
                    "Je n'ai pas pu retenir ce choix, détails dans le journal",
                    capri_claude::Tone::Failed,
                );
            }
        }
        if let Some(menus) = &self.menus {
            menus.set_music_enabled(r.music.is_enabled());
        }
    }

    /// Lui permet de changer d'elle-même de place de temps en temps, ou le lui interdit ; le
    /// choix est retenu dans son dossier. Si on ne peut pas le retenir, rien ne change.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_roam(&mut self) {
        let Some(r) = self.running.as_mut() else { return };
        let enabled = !r.roam.is_enabled();
        match brain_setup::config_dir().and_then(|directory| roam_setup::save(&directory, enabled)) {
            Ok(_) => {
                let now = r.seconds();
                r.roam.set_enabled(enabled, now);
                let text = if enabled {
                    "Je vais vivre ma vie : je changerai de place de temps en temps"
                } else {
                    "Je reste là où tu me mets"
                };
                r.banner.notify(text, capri_claude::Tone::Done);
            }
            Err(err) => {
                log::error!("réglage « Vivre sa vie » : {err:#}");
                r.banner.notify(
                    "Je n'ai pas pu retenir ce choix, détails dans le journal",
                    capri_claude::Tone::Failed,
                );
            }
        }
        if let Some(menus) = &self.menus {
            menus.set_roam_enabled(r.roam.is_enabled());
        }
    }

    /// Joue l'intro au prochain lancement (et dit bonjour après), ou plus ; le choix est retenu dans
    /// son dossier. L'intro en cours, s'il y en a une, n'en est pas changée. Si on ne peut pas le
    /// retenir, rien ne change.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_intro(&mut self) {
        let enabled = !self.intro_enabled;
        let saved = brain_setup::config_dir().and_then(|directory| {
            // la dernière intro jouée reste retenue ; un fichier illisible est réécrit sans elle
            let settings = intro_setup::load(&directory).unwrap_or_default();
            intro_setup::save(&directory, &intro_setup::IntroSettings { enabled, ..settings })
        });
        let (text, tone) = match saved {
            Ok(_) => {
                self.intro_enabled = enabled;
                let text = if enabled {
                    "Au prochain lancement, je ferai mon entrée"
                } else {
                    "Au prochain lancement, j'apparaîtrai sans intro"
                };
                (text, capri_claude::Tone::Done)
            }
            Err(err) => {
                log::error!("réglage « Intro au démarrage » : {err:#}");
                ("Je n'ai pas pu retenir ce choix, détails dans le journal", capri_claude::Tone::Failed)
            }
        };
        self.with_banner(|banner| banner.notify(text, tone));
        if let Some(menus) = &self.menus {
            menus.set_intro_enabled(self.intro_enabled);
        }
    }

    /// « Changer de place » : elle part au prochain pas, si rien ne l'en empêche. Cachée, rien :
    /// on ne la voit pas partir.
    #[cfg(any(target_os = "macos", windows))]
    fn wander(&mut self) {
        if self.hidden {
            log::debug!("« Changer de place » : elle est cachée, rien ne change");
            return;
        }
        // pendant l'intro, elle n'est pas encore là : rien ne change
        if let Some(r) = self.running.as_mut().filter(|r| r.intro.is_none()) {
            r.roam.ask();
        }
    }

    /// « Voir une intro » : le film, puis l'entrée suivante de la liste (`capri_core::intro::next`),
    /// tout de suite : elle s'efface, la suite se joue, elle revient, sans bonjour. Refusée pendant
    /// qu'on se parle, qu'on la tient, qu'elle marche ou change de place, qu'elle apparaît ou
    /// s'efface, et pendant une intro ; cachée, rien. Rien ne change alors ; « on se parle » le dit, comme « Changer de
    /// place ».
    #[cfg(any(target_os = "macos", windows))]
    fn see_intro(&mut self) {
        if self.hidden {
            log::debug!("« Voir une intro » : elle est cachée, rien ne change");
            return;
        }
        let Some(r) = self.running.as_mut() else { return };
        if r.intro.is_some() || r.encore.is_some() {
            log::debug!("« Voir une intro » : une intro est déjà en cours");
            return;
        }
        let conversing = r.banner.is_engaged() || r.overlay.input_is_open();
        r.figure.look.set_conversing(conversing);
        let look = &r.figure.look;
        let entry = intro::next(r.intro_seen, |entry| intro_possible(entry, look, &r.capri));
        let answer = r.figure.look.bow_out(&mut r.capri, r.frame);
        let film = assets::intro::present(intro::FILM).then_some(intro::FILM);
        let encore = intro_view::encore(answer, entry, film);
        log::debug!("{}", encore.log);
        if encore.accepted {
            r.encore = Some(entry);
            r.overlay.request_redraw();
        }
        if encore.forget_greeting {
            r.banner.forget_greeting();
        }
        if let Some(text) = encore.say {
            r.banner.notify(text, capri_claude::Tone::Done);
        }
    }

    /// Sa taille, choisie dans son menu : appliquée tout de suite, et retenue dans son dossier.
    #[cfg(any(target_os = "macos", windows))]
    fn choose_size(&mut self, choose: impl FnOnce(Scale) -> Scale) {
        let Some(r) = self.running.as_mut() else { return };
        let scale = choose(r.scale);
        r.resize(scale);
        r.remember_scale();
        if let Some(menus) = &self.menus {
            menus.set_size(r.scale);
        }
    }

    /// L'inscrit à l'ouverture de session, ou l'en retire (dans le dossier d'essai si
    /// `CAPRI_CONFIG_DIR` est posée). Cochée, elle veille aussi à ce qu'Ollama tourne, tout de
    /// suite, si c'est son cerveau sur cette machine.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_login(&mut self) {
        use capri_chat::startup::{self, say};
        let done = login_setup::agents_dir()
            .map_err(login_setup::ToggleError::Login)
            .and_then(|directory| login_setup::toggle(&directory, login_setup::this_app().as_deref()));
        let (text, tone) = match &done {
            Ok(login_setup::Toggled::Registered) => {
                let brain = brain_setup::config_dir()
                    .and_then(|directory| brain_setup::load(&directory))
                    .ok()
                    .flatten()
                    .map(|setup| setup.brain);
                let local = matches!(startup::plan(true, brain.as_ref()), startup::Plan::Watch(_));
                (say::registered(local), capri_claude::Tone::Done)
            }
            Ok(login_setup::Toggled::Unregistered) => (say::UNREGISTERED, capri_claude::Tone::Done),
            Err(err) => {
                log::error!("ouverture de session : {err}");
                (login_setup::refusal(err), capri_claude::Tone::Failed)
            }
        };
        self.with_banner(|banner| banner.notify(text, tone));
        let registered = matches!(done, Ok(login_setup::Toggled::Registered));
        if registered && self.ollama.is_none() {
            self.ollama = ollama_view::OllamaWatch::start(true);
        }
        let shown = login_setup::agents_dir()
            .and_then(|directory| capri_platform::login::status(&directory))
            .is_ok_and(|state| state.is_registered());
        if let Some(menus) = &self.menus {
            menus.set_login_registered(shown);
        }
    }

    /// Ce qu'elle a à dire d'Ollama, une fois la veille finie.
    fn handle_ollama(&mut self) {
        let Some(heard) = self.ollama.as_ref().map(ollama_view::OllamaWatch::heard) else { return };
        match heard {
            ollama_view::Heard::Nothing => {}
            ollama_view::Heard::Over => self.ollama = None,
            ollama_view::Heard::Said((text, tone)) => {
                self.ollama = None;
                if let Some(r) = self.running.as_mut() {
                    r.banner.notify(text, tone);
                }
            }
        }
    }

    /// Ce que la veille des mises à jour a trouvé. Une version plus récente, elle la dit une fois
    /// au-dessus de sa tête (à son tour : `BannerView::announce`), et une ligne de ses menus la
    /// rappelle ; la même, trouvée de nouveau le lendemain, n'est pas redite.
    fn handle_updates(&mut self) {
        use capri_chat::update::say;
        let Some(found) = self.updates.as_ref().and_then(update_view::UpdateWatch::heard) else { return };
        let before = self.update_found.as_ref().and_then(|found| found.verdict.newer());
        let newer = found.verdict.newer();
        self.update_found = newer.map(|_| found);
        #[cfg(any(target_os = "macos", windows))]
        self.refresh_update_line();
        if let Some(version) = newer.filter(|&version| before != Some(version))
            && let Some(r) = self.running.as_mut()
        {
            r.banner.announce(say::available(version), capri_claude::Tone::Done);
        }
    }

    /// La ligne des mises à jour de ses menus : la version trouvée, ou où en est son installation.
    #[cfg(any(target_os = "macos", windows))]
    fn refresh_update_line(&self) {
        let text = self.install.menu_line(self.update_found.as_ref().map(|found| &found.verdict));
        if let Some(menus) = &self.menus {
            menus.set_update_line(text.as_deref());
        }
    }

    /// Ce que l'installation d'une version a rapporté : dit au-dessus de sa tête, à son tour ; et,
    /// le relais pris par le programme de fin, elle se quitte, par le même chemin que « Quitter ».
    #[cfg(any(target_os = "macos", windows))]
    fn handle_install(&mut self, event_loop: &ActiveEventLoop) {
        let heard = self.install.pump();
        if heard.said.is_empty() && !heard.quit {
            return;
        }
        for (text, tone) in heard.said {
            self.with_banner(|banner| banner.announce(text, tone));
        }
        self.refresh_update_line();
        if heard.quit {
            event_loop.exit();
        }
    }

    /// Lui permet de regarder chaque jour s'il existe une version plus récente, ou le lui
    /// interdit ; le choix est retenu dans son dossier. Décochée, la veille s'arrête, et elle
    /// oublie ce qu'elle avait trouvé. Si on ne peut pas le retenir, rien ne change.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_updates(&mut self) {
        use capri_chat::update::say;
        use capri_claude::Tone;
        let enabled = !self.updates_enabled;
        let saved = brain_setup::config_dir().and_then(|directory| update_setup::save(&directory, enabled));
        let (text, tone) = match saved {
            Err(err) => {
                log::error!("réglage « Chercher les mises à jour » : {err:#}");
                ("Je n'ai pas pu retenir ce choix, détails dans le journal", Tone::Failed)
            }
            Ok(_) if enabled => {
                self.updates_enabled = true;
                match update_view::UpdateWatch::start() {
                    Ok(watch) => {
                        self.updates = Some(watch);
                        (say::CHECKING, Tone::Done)
                    }
                    Err(why) => (why, Tone::Done),
                }
            }
            Ok(_) => {
                self.updates_enabled = false;
                self.updates = None;
                self.update_found = None;
                // une installation en cours est arrêtée, et rien ne reste à côté de son app
                self.install.abandon();
                self.refresh_update_line();
                self.with_banner(BannerView::forget_announcement);
                (say::NOT_CHECKING, Tone::Done)
            }
        };
        self.with_banner(|banner| banner.notify(text, tone));
        if let Some(menus) = &self.menus {
            menus.set_updates_enabled(self.updates_enabled);
        }
    }

    /// La ligne des mises à jour de son menu, choisie : le geste qui installe la version trouvée,
    /// puis celui qui la redémarre pour finir ; ou ce qui l'empêche (`install_view`).
    #[cfg(any(target_os = "macos", windows))]
    fn choose_update(&mut self) {
        let said = self.install.chosen(self.update_found.as_ref());
        self.refresh_update_line();
        if let Some((text, tone)) = said {
            self.with_banner(|banner| banner.announce(text, tone));
        }
    }

    /// Branche Claude Code sur Capri, ou le débranche s'il l'est déjà.
    #[cfg(any(target_os = "macos", windows))]
    fn toggle_claude_hook(&mut self) {
        let done = (|| -> Result<bool> {
            let file = hook_setup::settings_path()?;
            if hook_setup::status(&file)?.is_installed() {
                let outcome = hook_setup::uninstall(&file, false)?;
                log::info!("Claude Code débranché ({})", outcome.settings.display());
                Ok(false)
            } else {
                let outcome = hook_setup::install(
                    &file,
                    &hook_setup::hook_binary()?,
                    hook_setup::answers_enabled(),
                    false,
                )?;
                log::info!(
                    "Claude Code branché ({}), sauvegarde : {:?}",
                    outcome.settings.display(),
                    outcome.backup
                );
                Ok(true)
            }
        })();
        let (text, tone) = match &done {
            Ok(true) => ("Claude Code est branché", capri_claude::Tone::Done),
            Ok(false) => ("Claude Code est débranché", capri_claude::Tone::Done),
            Err(err) => {
                log::error!("branchement de Claude Code : {err:#}");
                ("Branchement impossible, détails dans le journal", capri_claude::Tone::Failed)
            }
        };
        if let Some(r) = self.running.as_mut() {
            r.banner.notify(text, tone);
        }
        self.refresh_hook_menu();
        if let Some(view) = self.settings.as_mut() {
            view.reload_claude();
        }
    }

    /// Accorde le menu à ce que dit le fichier de réglages de Claude Code.
    #[cfg(any(target_os = "macos", windows))]
    fn refresh_hook_menu(&self) {
        let installed = hook_setup::settings_path()
            .and_then(|file| hook_setup::status(&file))
            .inspect_err(|err| log::warn!("réglages de Claude Code illisibles : {err:#}"))
            .map(|status| status.is_installed())
            .ok();
        if let Some(menus) = &self.menus {
            menus.set_hook_installed(installed);
        }
    }

    fn handle_hotkey(&mut self) {
        let Some(&Hotkeys { toggle, talk, listen, answer, .. }) = self.hotkeys.as_ref() else { return };
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if Some(event.id) == listen {
                // le seul dont le relâchement compte : appui bref, l'écoute reste ouverte ;
                // appui maintenu, le relâchement la termine
                self.listen(event.state == HotKeyState::Pressed);
                continue;
            }
            if event.state != HotKeyState::Pressed {
                continue;
            }
            if Some(event.id) == toggle {
                self.toggle_hidden();
            } else if Some(event.id) == talk {
                self.talk();
            } else if Some(event.id) == answer
                && let Some(answers) = self.running.as_ref().and_then(|r| r.answers.as_ref())
            {
                answers.focus();
            }
        }
    }

    /// Permettre, ou non, de répondre à Claude Code depuis Capri : le canal des demandes, la bulle et
    /// son raccourci n'existent que si c'est allumé.
    fn set_answers(&mut self, on: bool) {
        let Some(r) = self.running.as_mut() else { return };
        if on != r.answers.is_some() {
            let started = on.then(answers_view::AnswersView::start).transpose();
            self.answers_running = started.as_ref().err().copied().unwrap_or(Answering::Fine);
            r.answers = started.unwrap_or_default();
            self.wire_answers();
        }
        self.tell_settings_about_answers();
    }

    /// Ce que répondre depuis Capri est devenu, dit à la fenêtre de réglages si elle est ouverte :
    /// « activé » ne veut pas dire que la bulle a démarré.
    fn tell_settings_about_answers(&mut self) {
        #[cfg(any(target_os = "macos", windows))]
        if let Some(view) = self.settings.as_mut() {
            view.answers_running(self.answers_running);
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = self.answers_running; // pas de fenêtre de réglages ici
    }

    /// Le bandeau et le raccourci suivent la bulle, qui vient de démarrer ou de s'arrêter.
    fn wire_answers(&mut self) {
        let Some(r) = self.running.as_mut() else { return };
        let on = r.answers.is_some();
        r.banner.keep_heard(on);
        r.banner.set_answering(false);
        let Some(hotkeys) = self.hotkeys.as_mut() else { return };
        let hotkey = answer_hotkey();
        if on {
            let label = answers_view::SHORTCUT;
            hotkeys.answer = hotkeys
                .manager
                .register(hotkey)
                .inspect_err(|err| log::warn!("raccourci {label} indisponible : {err}"))
                .ok()
                .map(|()| hotkey.id());
        } else if hotkeys.answer.take().is_some() {
            let _ = hotkeys.manager.unregister(hotkey);
        }
    }

    /// La touche pour lui parler au micro vient d'être enfoncée (`true`) ou relâchée.
    fn listen(&mut self, pressed: bool) {
        if pressed && self.hidden {
            self.toggle_hidden(); // on ne parle pas à quelqu'un qu'on ne voit pas
        }
        let Some(r) = self.running.as_mut() else { return };
        if pressed {
            // on lui parle : l'intro s'arrête, elle se matérialise tout de suite
            r.cut_intro(Cut::Talked);
            r.overlay.hide_input(); // on ne tape pas et on ne parle pas en même temps
            r.banner.listen_press();
        } else {
            r.banner.listen_release();
        }
    }

    /// La cache, ou la fait revenir : elle s'efface, ou apparaît (ses planches de vie ; sans
    /// elles, d'un coup, comme avant). Cachée ou montrée de nouveau pendant ce temps, elle revient
    /// sur ses pas. Quitter, lui, reste immédiat : la boucle s'arrête sans rien jouer.
    fn toggle_hidden(&mut self) {
        let Some(r) = self.running.as_mut() else { return };
        self.hidden = !self.hidden;
        r.overlay.set_click_through(true);
        r.click_through = true;
        if self.hidden {
            r.hand.cancel();
            r.overlay.hide_input();
            r.vanish();
        } else {
            r.come_back();
        }
        #[cfg(any(target_os = "macos", windows))]
        if let Some(menus) = &self.menus {
            menus.set_visible(!self.hidden);
        }
    }
}

impl Running {
    fn seconds(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    fn read_cursor(&mut self) {
        if let Some((x, y)) = self.overlay.cursor() {
            self.cursor = Some(Vec2::new(x as f32, y as f32));
        }
    }

    /// La distance (en pixels de l'overlay) au-delà de laquelle un appui devient une prise.
    fn click_slop(&self) -> f32 {
        CLICK_SLOP * self.overlay.scale_factor() as f32
    }

    /// Un clic sur elle : debout, elle sourit ; assise, un éclat ; si elle est libre.
    fn click(&mut self) {
        if self.figure.look.poke(&mut self.capri, self.frame).is_some() {
            self.overlay.request_redraw();
        }
    }

    /// Un pas de la caresse, à l'instant `now` (`capri_core::caress::Touch`) : le curseur lu au début
    /// de ce pas (aucune lecture de plus), un bouton enfoncé d'après ses propres événements (un appui sur
    /// elle, une prise), et l'état des boutons du système (`desk::mouse_down`, sans permission), que
    /// `Touch` ne demande que pendant un va-et-vient, le curseur autour de ses cheveux : un glissé
    /// commencé dans une autre app ne la caresse pas. Le journal ne dit que sa réaction, jamais où était
    /// le curseur.
    fn caress(&mut self, now: f64) {
        let own = self.hand.is_pressing() || self.capri.is_held();
        let (look, capri) = (&mut self.figure.look, &mut self.capri);
        let buttons = capri_platform::desk::mouse_down;
        let touched = self.touch.step(look, capri, self.cursor, own, buttons, now, self.frame);
        if let Some(line) = touched.journal {
            log::info!("{line}");
            self.overlay.request_redraw();
        }
    }

    /// Le curseur est-il sur elle (au pixel près, d'après la pose dessinée, avec une petite
    /// marge) ?
    fn is_over(&self, cursor: Vec2) -> bool {
        // pendant le film, elle n'est pas encore là : rien ne s'attrape
        self.film().is_none() && self.figure.look.is_over(&self.capri, cursor)
    }

    /// Le film de l'intro, tant qu'il se joue.
    fn film(&self) -> Option<&intro_view::IntroView> {
        self.intro.as_ref().and_then(|showing| showing.film.as_ref())
    }

    /// On la cache : elle s'efface, là où elle est dessinée ; la fenêtre se cache une fois
    /// qu'elle est partie (`tick`), ou tout de suite sans ses planches de vie, comme avant.
    fn vanish(&mut self) {
        self.banner.forget_greeting();
        // pendant une intro : elle s'arrête net, et Capri est cachée ; en train de s'effacer pour
        // une intro, elle finit de s'effacer et n'ira pas plus loin
        self.encore = None;
        if self.intro.is_some() {
            return self.cut_intro(Cut::Hidden);
        }
        self.figure.look.vanish(&mut self.capri, self.frame);
        if self.figure.look.is_gone() {
            self.overlay.set_shown(false);
        }
    }

    /// On la montre. Partie : la fenêtre se montre, sa fenêtre à elle est relue tout de suite
    /// (elle a pu bouger ou se fermer pendant ce temps), et elle apparaît, assise si elle y est
    /// encore posée, debout sinon. En train de s'effacer : elle revient sur ses pas.
    fn come_back(&mut self) {
        if self.figure.look.is_gone() {
            let now = Instant::now();
            self.overlay.set_shown(true);
            self.drawn = None; // redessiner en revenant
            self.awaiting_present = true;
            self.last_step = now;
            self.frame = frame_at(now - self.start);
            self.capri.step(0.0, self.frame);
            self.perch.wake();
            let (seconds, period) = (self.seconds(), pace::refresh_period(self.refresh).as_secs_f64());
            let statures = perch_view::Statures::of(&self.figure.look);
            self.perch.tick(&mut self.capri, &self.overlay, seconds, period, statures);
        }
        self.figure.look.appear(&mut self.capri, self.frame);
        let seconds = self.seconds();
        self.roam.came_back(seconds, &self.capri);
    }

    /// Où en est Capri, pour la bulle où l'on répond à Claude Code. `here` : elle est là, visible, et
    /// l'on peut y répondre.
    fn answers_step(&mut self, here: bool) {
        let events = self.banner.take_heard();
        let Some(mut answers) = self.answers.take() else { return };
        let stage = self.answers_stage(here);
        answers.step(&stage, &events);
        #[cfg(debug_assertions)]
        if let Some(script) = std::env::var_os("CAPRI_ANSWERS_REHEARSAL") {
            answers.rehearse(std::path::Path::new(&script));
        }
        for session in answers.take_stopped() {
            self.banner.claude_stopped(&session);
        }
        self.banner.set_answering(answers.is_open());
        self.answers = Some(answers);
    }

    fn answers_stage(&self, here: bool) -> answers_view::Stage<'_> {
        let (width, height) = self.overlay.size();
        let screen = Rect::new(Vec2::ZERO, Vec2::new(width as f32, height as f32));
        let look = &self.figure.look;
        answers_view::Stage {
            overlay: &self.overlay,
            her: look.shown(&self.capri),
            bounds: self.overlay.work_area().unwrap_or(screen),
            cursor: self.cursor,
            free: here && look.is_here() && !self.banner.is_engaged() && !self.overlay.input_is_open(),
            still: !self.capri.is_held() && !self.capri.follows_screen(),
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_step).as_secs_f32().min(0.1);
        self.last_step = now;

        self.read_cursor();
        // un appui qui dure, ou le curseur qui s'éloigne : c'est une prise, faite là et quand
        // l'appui a commencé (`Look::hold`, rien si elle s'est mise à s'effacer entre-temps)
        if let Some(grab) = self.hand.step(self.cursor, self.seconds(), self.click_slop()) {
            self.figure.look.hold(&mut self.capri, &grab);
        }
        // une prise faite au relâchement ne suit plus le curseur : elle sera lâchée à la fin du pas
        if self.capri.is_held()
            && !self.hand.is_letting_go()
            && let Some(c) = self.cursor
        {
            self.capri.drag_to(c, self.seconds());
        }
        self.frame = frame_at(now - self.start);
        self.capri.step(dt, self.frame);
        if self.film().is_some() {
            return self.intro_tick(now);
        }
        // en train de s'effacer, comme cachée, ou pendant une intro qu'elle joue : elle suit Claude
        // Code sans rien dire ; en train d'apparaître, ce qui attend son tour attend encore
        if self.figure.look.is_away() || self.intro.is_some() {
            self.banner.listen_only(&self.figure.look, self.intro.is_some());
        } else {
            let look = &self.figure.look;
            let (here, still) = (look.is_here(), look.gesture().is_none());
            self.banner.update(self.frame, self.overlay.scale_factor(), &mut self.renderer, here, still);
        }
        // sa fenêtre est lue le plus tard possible avant de dessiner : le dessin la montre plus fraîche
        let (seconds, period) = (self.seconds(), pace::refresh_period(self.refresh).as_secs_f64());
        let statures = perch_view::Statures::of(&self.figure.look);
        self.perch.tick(&mut self.capri, &self.overlay, seconds, period, statures);
        // la place pour elle allongée, d'après cette lecture-là (aucune de plus)
        self.figure.look.set_room_to_lie(self.perch.room_to_lie());
        let talking = self.banner.is_talking();
        let music = self.music.tick(now, self.figure.look.wants_music(&self.capri));
        // on se parle : son geste s'arrête, et aucun ne commence
        let conversing = self.banner.is_engaged() || self.overlay.input_is_open();
        self.figure.look.set_conversing(conversing);
        // son bonjour d'abord : tant qu'il attend, aucun geste d'elle-même
        self.figure.look.set_greeting_due(self.banner.greeting_due());
        self.figure.look.update(&mut self.capri, self.frame, talking, music);
        // l'entrée qu'elle joue : finie (jouée, ou coupée parce qu'on l'attrape) ; elle dit
        // toujours comment, mais si elle ne le disait pas, l'intro ne resterait pas ouverte
        if let Some(end) = self.figure.look.take_performed() {
            self.entry_over(end);
        } else if self.intro.as_ref().is_some_and(|showing| showing.suite.part() == Part::Entry)
            && !self.figure.look.is_performing()
        {
            self.entry_over(End::Played { shown: 0 });
        }
        // on la caresse : le curseur de ce pas en va-et-vient sur ses cheveux (avant Claude Code :
        // c'est un geste de l'utilisateur, comme un clic)
        self.caress(seconds);
        // Claude Code : une commande a échoué, elle encaisse ; il a fini son tour, elle sourit ; il
        // attend une réponse, endormie, elle se réveille (`claude::react`), et sa vie la fait venir
        let signals = self.banner.take_signals();
        let calls = claude::react(
            signals,
            &mut self.figure.look,
            &mut self.capri,
            self.frame,
            self.banner.refusals(),
        );
        // la bulle où l'on répond à Claude Code, près d'elle
        self.answers_step(self.intro.is_none());
        // sa vie : elle part d'elle-même ailleurs, ou y apparaît, effacée d'ici ; elle se repose ;
        // Claude Code attend, elle vient près du curseur
        self.roam_step(seconds, calls);
        // ses planches de repos : chargées si elle en veut, lâchées si elle n'en veut plus
        self.figure.sync_rests(&mut self.renderer, now);
        // « Voir une intro » : effacée, la suite se joue
        if let Some(entry) = self.encore.filter(|_| self.figure.look.is_offstage()) {
            self.encore = None;
            self.begin_intro(entry, false);
        }
        // une prise faite au relâchement même : lâchée maintenant, chacun l'ayant vue tenue à ce pas
        // (la veille de sa fenêtre, sa vie, son dessin) ; au pas suivant, elle se pose, se relève,
        // ou reste là où on l'a mise
        if let Some(at) = self.hand.let_go() {
            self.capri.release(at);
        }
        let look = &self.figure.look;
        let gesture = look.gesture().zip(look.gesture_since());
        let previous = std::mem::replace(&mut self.gesture, gesture);
        if let Some((started, _)) = gesture.filter(|_| gesture != previous) {
            log::debug!("geste : {}", started.describe());
        }
        // partie : la fenêtre se cache, et plus rien ne se dessine jusqu'à son retour (partie dans
        // un glitch, ses réglages rendus, en attendant la carte graphique puisque plus rien ne se
        // dessine : rien ne reste)
        if self.figure.look.is_gone() {
            self.overlay.set_shown(false);
            if figure::glitch_over(std::mem::take(&mut self.glitched), None) {
                self.renderer.settle();
            }
            return;
        }

        // La souris traverse la fenêtre partout, sauf sur elle ou tant qu'on la tient.
        let over = self.cursor.is_some_and(|c| self.is_over(c));
        let pressed = self.capri.is_held() || self.hand.is_pressing();
        let through = !capri_platform::INTERACTIVE || !(over || pressed);
        if through != self.click_through {
            self.overlay.set_click_through(through);
            self.click_through = through;
        }

        if self.drawn != Some(self.scene()) {
            self.overlay.request_redraw();
        }
    }

    /// Un pas pendant le film : lui seul à l'écran, et rien ne s'attrape. Capri n'est pas encore
    /// là : rien au-dessus de sa tête (son bandeau suit Claude Code sans rien dessiner), ni sa
    /// fenêtre suivie, ni sa vie, ni la musique.
    fn intro_tick(&mut self, now: Instant) {
        self.banner.listen_only(&self.figure.look, self.intro.is_some());
        self.answers_step(false);
        self.music.tick(now, false);
        let frame = self.frame;
        let Some(view) = self.intro.as_mut().and_then(|showing| showing.film.as_mut()) else { return };
        if let Some(end) = view.step(frame, &mut self.renderer) {
            return self.film_over(end);
        }
        if self.drawn != Some(self.scene()) {
            self.overlay.request_redraw();
        }
    }

    /// Une intro commence, à l'image courante : au lancement (`at_launch` : son bonjour l'attend),
    /// ou effacée pour « Voir une intro ». D'abord le film : son thread est lancé ; sans ses images,
    /// l'entrée tout de suite.
    fn begin_intro(&mut self, entry: &'static Entry, at_launch: bool) {
        self.intro_seen = Some(entry.key);
        self.intro =
            Some(Showing { suite: Suite::new(entry, true, at_launch), film: None, first_after: None });
        self.drawn = None;
        self.overlay.request_redraw();
        // ses images comptées (sans les lire) : toutes là, le film se joue
        let sequence = assets::intro::sequence(intro::FILM);
        let found = sequence.as_ref().map_or(0, |sequence| sequence.found());
        let started = match sequence {
            Some(sequence) if found == intro::FILM.files.len() as u32 => {
                intro_view::IntroView::start(sequence, self.frame, self.seed)
            }
            _ => Err(End::Missing(Missing::Absent { found })),
        };
        match started {
            Ok(view) => {
                if let Some(showing) = self.intro.as_mut() {
                    showing.film = Some(view);
                }
            }
            Err(end) => self.film_over(end),
        }
    }

    /// Le film est fini (`end`) : lâché (sa toile, son thread), puis ce qui suit, que décide et fait
    /// la suite (`Suite::film_over`) : l'entrée ; ou, coupé, elle est à sa place tout de suite, ou
    /// cachée. Finie, l'intro l'est aussi.
    fn film_over(&mut self, end: End) {
        let Some(showing) = self.intro.as_mut() else { return };
        let had_film = match showing.film.take() {
            Some(view) => {
                showing.first_after = view.close(&mut self.renderer);
                true
            }
            None => false,
        };
        showing.suite.film_over(end, &mut self.figure.look, &mut self.capri, self.frame);
        let over = showing.suite.is_over();
        self.drawn = None;
        self.overlay.request_redraw();
        if had_film {
            // la toile lâchée est rendue tout de suite, même si plus rien ne se dessine ensuite
            // (cachée, ou l'écran verrouillé) : wgpu ne le ferait qu'à la prochaine soumission ;
            // et les réglages de ses bandes avec elle
            self.renderer.settle();
        }
        if over {
            self.end_intro();
        }
    }

    /// L'entrée qu'elle jouait est finie (`end`) : la suite aussi (`Suite::entry_over`).
    fn entry_over(&mut self, end: End) {
        if let Some(showing) = self.intro.as_mut() {
            showing.suite.entry_over(end, &mut self.figure.look, &mut self.capri, self.frame);
        }
        self.end_intro();
    }

    /// L'intro est coupée (`why`), si elle se joue encore : pendant le film, le film ; pendant
    /// l'entrée, l'entrée. On lui parle pendant qu'elle s'efface pour une intro qui n'a pas
    /// commencé : elle revient sur ses pas, sans intro.
    fn cut_intro(&mut self, why: Cut) {
        if why == Cut::Talked && self.encore.take().is_some() {
            self.figure.look.turn_back(&mut self.capri, self.frame);
        }
        let Some(showing) = self.intro.as_mut() else { return };
        if let Some(view) = showing.film.as_mut() {
            let end = view.cut(why);
            return self.film_over(end);
        }
        match why {
            Cut::Talked => self.figure.look.cut_performance(&mut self.capri, self.frame),
            Cut::Hidden => self.figure.look.vanish(&mut self.capri, self.frame),
            // une prise, une nouvelle taille : son dessin les voit lui-même, à son pas suivant
            Cut::Grabbed | Cut::Resized => {}
        }
        if let Some(end) = self.figure.look.take_performed() {
            self.entry_over(end);
        }
    }

    /// L'intro est finie : tout ce qu'elle tenait est lâché, et sa ligne écrite au journal. Coupée
    /// en la cachant, Capri est cachée ; sinon elle est là, et, au lancement, dit bonjour si rien
    /// n'a coupé la suite.
    fn end_intro(&mut self) {
        let Some(showing) = self.intro.take() else { return };
        let Showing { suite, film, mut first_after } = showing;
        if let Some(view) = film {
            // un film qui se jouait encore (ce qui ne se fait pas) est lâché lui aussi
            first_after = first_after.or(view.close(&mut self.renderer));
            self.renderer.settle();
        }
        log::info!("{}", intro_view::journal_line(&suite, intro::FILM, first_after));
        self.drawn = None;
        // son bonjour, s'il est encore attendu, attend qu'elle soit là et libre ; ou il n'y en a pas
        if suite.at_launch() {
            self.banner.intro_over(suite.greets());
        }
        if suite.hides() {
            // une image vide avant de cacher la fenêtre : rien de l'intro n'y reste (le film, ou ses
            // bandes étirées sur tout l'écran), qu'elle montrerait un instant quand on la montre de
            // nouveau
            // (la suite l'a déjà cachée : `Suite::film_over`, `Suite::entry_over`)
            let overlay = &self.overlay;
            self.renderer.render(&[], None, || overlay.pre_present_notify());
            self.overlay.set_shown(false);
            return;
        }
        let seconds = self.seconds();
        self.roam.came_back(seconds, &self.capri);
        self.overlay.request_redraw();
    }

    /// Un pas de sa vie, à l'instant `now`, après son dessin : changer de place si c'est le moment
    /// (ou qu'on le lui a demandé) et que rien ne la retient, ou apparaître là où elle allait. Ce
    /// qu'elle a à en dire passe par son bandeau.
    fn roam_step(&mut self, now: f64, calls: capri_core::summon::Calls) {
        let hovered = self.cursor.is_some_and(|c| self.is_over(c));
        // on se parle, le curseur sur elle, quelque chose à dire ou à montrer (`BannerView::busy`)
        let mut busy = self.banner.busy(self.frame, self.overlay.input_is_open(), hovered);
        // la bulle où l'on répond est ouverte : elle a quelque chose à montrer ; on s'en sert : elle
        // reste là, comme quand on se parle
        if let Some(answers) = self.answers.as_ref().filter(|answers| answers.is_open()) {
            busy.showing = true;
            busy.talking |= answers.holds(&self.answers_stage(true));
        }
        let mut desk =
            roam_view::Desk { perch: &mut self.perch, overlay: &self.overlay, now, cursor: self.cursor };
        let said =
            self.roam.step(&mut self.figure.look, &mut self.capri, &mut desk, busy, calls, now, self.frame);
        if let Some((text, tone)) = said {
            self.banner.notify(text, tone);
        }
    }

    /// Lui donne la taille `scale`, tout de suite : ses pieds restent où ils sont, elle reste
    /// entière à l'écran (`Capri::set_size`), son bandeau et sa bulle se replacent au dessin
    /// suivant ; posée, elle reste sur son bord s'il lui laisse la place, sinon elle repart flotter.
    /// Rend `false` si c'était déjà sa taille.
    fn resize(&mut self, scale: Scale) -> bool {
        if scale == self.scale {
            return false;
        }
        log::debug!("taille : {} %", scale.percent());
        self.scale = scale;
        self.apply_size(self.overlay.scale_factor());
        let (seconds, statures) = (self.seconds(), perch_view::Statures::of(&self.figure.look));
        self.perch.resized(&mut self.capri, &self.overlay, seconds, statures);
        self.figure.look.set_room_to_lie(self.perch.room_to_lie());
        // trop grande pour son bord, elle l'a quitté : c'est un geste, pas un bord perdu
        self.roam.touched(seconds, &self.capri);
        true
    }

    /// Sa hauteur debout à l'écran a changé (sa taille, ou la densité `density` de l'écran) : tous
    /// ses dessins suivent, ses pieds restent où ils sont.
    fn apply_size(&mut self, density: f64) {
        let look = &mut self.figure.look;
        look.set_height(standing_height(density, self.scale));
        self.capri.set_size(look.standing_size());
    }

    /// Retient sa taille dans son dossier ; si on ne peut pas, elle le dit, et la garde quand même
    /// jusqu'à ce qu'on la quitte.
    fn remember_scale(&mut self) {
        self.unsaved_scale = None;
        let saved = brain_setup::config_dir().and_then(|directory| size_setup::save(&directory, self.scale));
        if let Err(err) = saved {
            log::error!("taille : {err:#}");
            self.banner.notify(
                "Je n'ai pas pu retenir ma taille, détails dans le journal",
                capri_claude::Tone::Failed,
            );
        }
    }

    /// Changée à la molette : retenue une demi-seconde après le dernier cran, pas à chaque cran.
    fn remember_scale_once_still(&mut self) {
        if self.unsaved_scale.is_some_and(|at| at.elapsed() >= Duration::from_millis(500)) {
            self.remember_scale();
        }
    }

    /// Quand se réveiller ensuite. Au repos (elle flotte, posée sur une fenêtre immobile, ou elle y
    /// guette), dans un pas de 60 Hz, comme avant, et exactement au début de la prochaine image où
    /// son dessin peut changer (`pace::rest_wake`, d'après `Look::changes`) : chaque dessin reste à
    /// l'écran le temps qu'il est tenu. Pressée (on la tient, elle vole, elle marche, elle glisse de
    /// derrière une fenêtre, ou sa fenêtre bouge), à chaque rafraîchissement de l'écran : sur macOS,
    /// c'est l'écran qui réveille la boucle ; ailleurs, un minuteur à sa fréquence. Cachée, jamais
    /// pressée, et rien à dessiner : un pas de 60 Hz.
    fn next_wake(&mut self, hidden: bool) -> Instant {
        let now = Instant::now();
        let moving = self.capri.follows_screen();
        let hurried = !hidden && (moving || self.perch.hurried(&self.capri, self.seconds()));
        self.by_screen = self.overlay.follow_refresh(hurried);
        if !hurried {
            self.clock.reset();
            if hidden {
                return now + pace::REST;
            }
            // le même temps que `frame_at` dans `tick` : depuis `start`
            return self.start + pace::rest_wake(now - self.start, self.figure.look.changes());
        }
        let period = pace::refresh_period(self.refresh);
        if self.by_screen {
            // l'écran la réveillera avant : ce réveil-ci ne sert que s'il cessait de le faire
            self.clock.reset();
            self.fallback = now + period * 3;
            self.fallback
        } else {
            self.clock.next(now, period)
        }
    }

    /// Faut-il faire un pas à ce réveil ? Toujours, sauf quand c'est l'écran qui cadence la
    /// boucle : alors seulement quand c'est lui qui l'a réveillée (ou que son réveil de secours
    /// est passé). Les autres réveils (sur macOS, il en vient un après chaque image présentée) ne
    /// refont pas le pas, qui n'aurait rien de neuf à montrer.
    fn step_due(&mut self) -> bool {
        let refreshed = self.overlay.refreshed();
        !self.by_screen || refreshed || Instant::now() >= self.fallback
    }

    /// Ce qu'il faut dessiner maintenant : pendant l'intro, son image à l'écran ; sinon son dessin,
    /// et son bandeau s'il y en a un, au-dessus de ce qu'elle occupe (sans son flottement, pour
    /// que le texte reste lisible).
    fn scene(&self) -> Scene {
        let (width, height) = self.overlay.size();
        if let Some(view) = self.film() {
            return Scene::Intro(view.picture(Vec2::new(width as f32, height as f32)));
        }
        let bounds = Rect::new(Vec2::ZERO, Vec2::new(width as f32, height as f32));
        let shown = self.figure.look.shown(&self.capri);
        // en train de s'effacer, son bandeau s'en va avec elle ; pendant une intro qu'elle joue, rien
        let banner = if self.figure.look.is_away() || self.intro.is_some() {
            None
        } else {
            self.banner.draw(self.frame, shown, bounds, self.overlay.scale_factor())
        };
        Scene::Her(self.figure.look.picture(&self.capri), banner)
    }

    fn draw(&mut self) {
        let scene = self.scene();
        let (width, height) = self.overlay.size();
        let screen = Rect::new(Vec2::ZERO, Vec2::new(width as f32, height as f32));
        let (layers, banner) = match scene {
            Scene::Her(picture, banner) => (self.figure.layers(&picture, screen), banner),
            // le film, avec le glitch du dessin qui y est
            Scene::Intro(_) => (self.film().map(|view| view.layers(screen.size)).unwrap_or_default(), None),
        };
        let overlay = &self.overlay;
        #[cfg(debug_assertions)]
        let drawing = perch_rehearsal::follow::wall_us();
        let presented = self.renderer.render(&layers, banner.as_ref(), || overlay.pre_present_notify());
        #[cfg(debug_assertions)]
        {
            self.perch.drawn += 1;
            if let Some(trace) = self.perch.trace.as_mut() {
                trace.drawn(drawing, &self.capri);
            }
        }
        // juste après l'avoir montrée, seul un dessin présenté compte (voir `awaiting_present`) ;
        // ensuite, comme avant : une fenêtre occultée longtemps (écran verrouillé) ne fait pas
        // redessiner à chaque pas
        if presented {
            self.awaiting_present = false;
        }
        self.drawn = (presented || !self.awaiting_present).then_some(scene);
        // le glitch de sa téléportation fini : les réglages de ses bandes lâchés tout de suite
        let now = match &scene {
            Scene::Her(picture, _) => Some(picture),
            Scene::Intro(_) => None,
        };
        let glitched = now.is_some_and(Picture::glitched);
        if figure::glitch_over(std::mem::replace(&mut self.glitched, glitched), now) {
            // elle est à l'écran : ils sont lâchés sans attendre la carte graphique (`trim`, mesuré
            // à quelques dizaines de microsecondes), jamais `settle`, qui l'attendrait
            self.renderer.trim();
        }
    }
}

/// Ce qui est à l'écran.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Scene {
    /// Elle, et son bandeau s'il y en a un.
    Her(Picture, Option<SpriteDraw>),
    /// Le film : sa toile, le numéro du dessin qui y est peint (son glitch en dépend), et où ;
    /// rien avant le premier.
    Intro(Option<(ImageId, u32, Rect)>),
}

/// Ses gestes et ses variantes, tels que chargés, pour le journal du lancement.
fn moves_of(look: &Look) -> String {
    use capri_core::sheets::life::Strip;
    let moves = look.moves();
    let named = [
        (look.has_move(Strip::Walk), "elle marche"),
        (look.has_move(Strip::Dangle), "elle pend"),
        (look.can(Gesture::Rise), "elle se relève"),
        (look.can(Gesture::Grin), "elle sourit"),
        (look.can(Gesture::PerchGlitch), "un éclat assise"),
        (look.has_stand() && moves.stand_blink_glitch, "clignement glitché debout"),
        (look.has_perch() && moves.perch_blink_glitch, "clignement glitché assise"),
    ];
    let present: Vec<&str> = named.iter().filter(|(here, _)| *here).map(|&(_, name)| name).collect();
    if present.is_empty() { "aucun".to_owned() } else { present.join(", ") }
}

/// Le bouton de winit, dans le vocabulaire de `capri-core`.
fn core_button(button: MouseButton) -> Button {
    match button {
        MouseButton::Left => Button::Primary,
        MouseButton::Right => Button::Secondary,
        _ => Button::Other,
    }
}

/// La graine de sa vie (`capri_core::roam::Rng`), prise à l'horloge du système au lancement : une
/// vie différente à chaque lancement. Rien de secret : de quoi ne pas refaire chaque jour les mêmes
/// trajets.
fn life_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64);
    nanos ^ (u64::from(std::process::id()) << 32)
}

/// Sa hauteur debout à l'écran, en pixels physiques, pour un écran de `density` pixels par point,
/// à l'échelle `scale` choisie par l'utilisateur : tous ses dessins s'y rapportent (voir
/// `capri_core::scale` et `capri_core::look`).
fn standing_height(density: f64, scale: Scale) -> f32 {
    scale.standing_points() * density as f32
}

/// ⌃⌥C (Ctrl+Alt+C) la cache ou la fait revenir, ⌃⌥P ouvre le champ pour lui parler, depuis
/// n'importe quelle app. Un raccourci déjà pris par une autre app n'empêche pas l'autre.
fn register_hotkeys() -> Option<Hotkeys> {
    let manager = GlobalHotKeyManager::new()
        .inspect_err(|err| log::warn!("raccourcis globaux indisponibles : {err}"))
        .ok()?;
    let register = |code: Code, label: &str| {
        let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), code);
        manager
            .register(hotkey)
            .inspect_err(|err| log::warn!("raccourci {label} indisponible : {err}"))
            .ok()
            .map(|()| hotkey.id())
    };
    let (toggle, talk) = (register(Code::KeyC, "⌃⌥C"), register(Code::KeyP, "⌃⌥P"));
    // des lettres qui ne changent pas de place entre AZERTY et QWERTY : voir `ear_setup::SHORTCUT`
    let listen = register(Code::KeyD, ear_setup::SHORTCUT);
    Some(Hotkeys { manager, toggle, talk, listen, answer: None })
}

/// ⌃⌥R (`answers_view::SHORTCUT`).
fn answer_hotkey() -> HotKey {
    HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyR)
}
