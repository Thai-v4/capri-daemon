//! La cadence de la boucle : quand l'app se réveille pour lire le curseur, avancer Capri et, si
//! quelque chose a changé, la redessiner.
//!
//! **Deux temps, à ne pas confondre.** Ses dessins (flottement, « boil », écrasement…) sont des
//! poses clés tenues un nombre entier d'images à 24 i/s ([`crate::anim`]) : ils ne changent pas.
//! Sa **position**, elle, suit quelque chose qui bouge à la cadence de l'écran : le curseur quand
//! on la tient, la fenêtre sur laquelle elle est posée quand on la déplace. Là, rien de « cel » :
//! elle doit coller à ce qu'elle suit, à chaque rafraîchissement de l'écran (60 Hz sur la plupart,
//! 120 Hz sur un écran ProMotion), sinon elle saccade.
//!
//! D'où deux allures :
//! - **au repos** (elle flotte, ou posée sur une fenêtre immobile) : un pas tous les [`REST`],
//!   60 fois par seconde, comme avant, et un pas **exactement au début de chaque image d'animation
//!   où son dessin peut changer** ([`rest_wake`], [`Changes`]) ; on ne redessine que quand sa pose
//!   change. Sans ce second réveil, un pas tous les [`REST`] voit le début d'une image avec 0 à 16,7
//!   ms de retard selon où il tombe : à 24 dessins par seconde (ses boucles, depuis le 29 novembre
//!   2026), chaque dessin restait 2 ou 3 pas à l'écran, 33 ou 50 ms au lieu de 41,7. Avec lui,
//!   chacun dure le même temps (cinq rafraîchissements d'un écran à 120 Hz) ; endormie, seuls les
//!   débuts de ses dessins réveillent la boucle (un sur trois ou quatre images), pas les autres ;
//! - **pressée** (on la tient, elle vole, ou sa fenêtre bouge) : un pas à chaque rafraîchissement
//!   de l'écran. Sur macOS, c'est l'écran qui réveille la boucle (un `CADisplayLink`) ; ailleurs,
//!   un minuteur réglé sur sa fréquence ([`Clock`]).

use std::time::{Duration, Instant};

use crate::anim::{frame_at, frame_start};

/// Un pas au repos : 60 par seconde (la lecture du curseur, comme avant ce réglage).
pub const REST: Duration = Duration::from_micros(16_667);

/// Les images d'animation où son dessin peut changer : toutes ([`Changes::EVERY_FRAME`] : ses
/// boucles montrent un dessin par image), ou une sur `every` à partir de l'image `since` (endormie :
/// chaque dessin de son sommeil tenu `every` images depuis qu'elle s'est endormie).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Changes {
    pub since: u64,
    pub every: u64,
}

impl Changes {
    pub const EVERY_FRAME: Changes = Changes { since: 0, every: 1 };

    /// La première image après l'image `frame` où son dessin peut changer.
    pub fn after(self, frame: u64) -> u64 {
        let every = self.every.max(1);
        match frame.checked_sub(self.since) {
            None => self.since,
            Some(gone) => self.since + (gone / every + 1) * every,
        }
    }
}

/// Au repos, `elapsed` après le début de son animation : quand se réveiller ensuite, en temps
/// depuis ce même début. Au plus tard un [`REST`] plus loin ; et exactement au début de la prochaine
/// image où son dessin peut changer (`changes`), si elle vient avant : le pas qui la voit tombe alors
/// à l'instant même où elle commence, et chaque dessin dure à l'écran le temps qu'il est tenu.
pub fn rest_wake(elapsed: Duration, changes: Changes) -> Duration {
    let next = frame_start(changes.after(frame_at(elapsed)));
    (elapsed + REST).min(next)
}
/// La fréquence supposée quand le système ne dit pas celle de l'écran.
pub const DEFAULT_HZ: f64 = 60.0;
/// Les fréquences d'écran crues : en dehors, le système se trompe, et on suppose [`DEFAULT_HZ`].
pub const MIN_HZ: f64 = 24.0;
pub const MAX_HZ: f64 = 240.0;

/// La durée d'un rafraîchissement de l'écran, d'après la fréquence que dit le système (en Hz).
pub fn refresh_period(hz: Option<f64>) -> Duration {
    let hz = hz.filter(|hz| (MIN_HZ..=MAX_HZ).contains(hz)).unwrap_or(DEFAULT_HZ);
    Duration::from_secs_f64(1.0 / hz)
}

/// Le réveil suivant quand c'est un minuteur qui fait les pas pressés : un rafraîchissement après
/// le précédent réveil prévu, sans dériver (le temps passé dans un pas ne s'ajoute pas à la
/// période), et sans jamais repousser un réveil qu'un autre événement a devancé.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    deadline: Option<Instant>,
}

impl Clock {
    pub fn new() -> Self {
        Self::default()
    }

    /// Quand se réveiller, à l'instant `now`, pour un pas tous les `period`.
    pub fn next(&mut self, now: Instant, period: Duration) -> Instant {
        let next = match self.deadline {
            // réveillée plus tôt par autre chose : le réveil prévu tient
            Some(deadline) if deadline > now => deadline,
            // à l'heure : la période suivante, comptée depuis le réveil prévu
            Some(deadline) if deadline + period > now => deadline + period,
            // en retard de plus d'une période (ou premier pas) : on repart d'ici
            _ => now + period,
        };
        self.deadline = Some(next);
        next
    }

    /// De nouveau au repos : le prochain pas pressé repartira de son propre instant.
    pub fn reset(&mut self) {
        self.deadline = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_rest_she_wakes_within_a_rest_and_exactly_when_her_drawing_may_change() {
        let ms = |ms: f64| Duration::from_secs_f64(ms / 1000.0);
        // chaque image : réveillée 3 ms après le début de l'image 10 (416,7 ms), le pas suivant à
        // 16,7 ms, puis encore un, puis exactement au début de l'image 11 (458,3 ms)
        let t = frame_start(10) + ms(3.0);
        assert_eq!(rest_wake(t, Changes::EVERY_FRAME), t + REST);
        let t = t + REST * 2;
        assert_eq!(rest_wake(t, Changes::EVERY_FRAME), frame_start(11));
        // réveillée pile au début d'une image : la suivante, ou un pas de repos avant
        assert_eq!(rest_wake(frame_start(11), Changes::EVERY_FRAME), frame_start(11) + REST);
        // endormie depuis l'image 100, un dessin toutes les 3 : ni l'image 101 ni la 102 ne la
        // réveillent, la 103 si
        let asleep = Changes { since: 100, every: 3 };
        assert_eq!((asleep.after(100), asleep.after(101), asleep.after(102)), (103, 103, 103));
        assert_eq!((asleep.after(103), asleep.after(99), asleep.after(0)), (106, 100, 100));
        let t = frame_start(102) + ms(30.0);
        assert_eq!(rest_wake(t, asleep), frame_start(103));
        let t = frame_start(101) + ms(5.0);
        assert_eq!(rest_wake(t, asleep), t + REST, "l'image 102 ne réveille pas");
        // une cadence nulle compte pour une image sur une
        assert_eq!(Changes { since: 5, every: 0 }.after(7), 8);
    }

    #[test]
    fn the_refresh_rate_comes_from_the_system_within_sane_bounds() {
        assert_eq!(refresh_period(Some(120.0)), Duration::from_secs_f64(1.0 / 120.0));
        assert_eq!(refresh_period(Some(60.0)), Duration::from_secs_f64(1.0 / 60.0));
        assert_eq!(refresh_period(Some(144.0)), Duration::from_secs_f64(1.0 / 144.0));
        // le système ne sait pas, ou se trompe : 60 Hz
        let sixty = Duration::from_secs_f64(1.0 / 60.0);
        for odd in [None, Some(0.0), Some(1.0), Some(f64::NAN), Some(f64::INFINITY), Some(1000.0)] {
            assert_eq!(refresh_period(odd), sixty, "{odd:?}");
        }
    }

    #[test]
    fn the_clock_does_not_drift_and_never_pushes_back_an_earlier_wake() {
        let start = Instant::now();
        let period = Duration::from_micros(8_333);
        let mut clock = Clock::new();
        let first = clock.next(start, period);
        assert_eq!(first, start + period);
        // réveillée à l'heure mais 1 ms de travail plus tard : la période ne s'allonge pas
        let second = clock.next(first + Duration::from_millis(1), period);
        assert_eq!(second, start + period * 2);
        // réveillée avant l'heure par un autre événement : le réveil prévu tient
        assert_eq!(clock.next(second - Duration::from_millis(3), period), second);
        // très en retard (la machine sortait de veille) : on repart de maintenant
        let late = second + Duration::from_millis(100);
        assert_eq!(clock.next(late, period), late + period);
        // de retour au repos puis pressée de nouveau : depuis maintenant
        clock.reset();
        let again = late + Duration::from_secs(1);
        assert_eq!(clock.next(again, period), again + period);
    }
}
