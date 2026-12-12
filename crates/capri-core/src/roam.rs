//! Elle vit sa vie : quand elle change de place, et où elle va. Tout est décidé ici, sans rien
//! savoir du système (à ne pas confondre avec `sheets::life`, ses planches pour apparaître et
//! s'effacer).
//!
//! **Ce qu'elle reçoit** : une horloge passée en paramètre (des secondes), les bords où elle
//! tiendrait ([`perch::benches`], d'après les seuls numéros et rectangles des fenêtres, que l'app
//! lit au moment où elle choisit : [`World::seen`]), la place du curseur, et ce qui la retient
//! ([`Busy`], et ce qu'elle sait déjà d'elle-même). Le hasard vient d'un générateur à graine écrit
//! ici ([`Rng`]) : la même graine donne la même vie, ce qui rend les essais déterministes.
//!
//! **Le voyage** : elle s'en va de là où elle est, puis apparaît là où elle va ([`Look::travel`],
//! [`Look::arrive`]), sans que la fenêtre de l'overlay se cache : elle n'est pas « cachée ».
//! **Elle se téléporte dans un glitch** (décidé le 29 novembre 2026 ; ce que ça dessine : `look`) :
//! dès qu'un bout de son trajet est debout (elle part debout, ou va debout en bas de l'écran), tout
//! le trajet ([`Way::Glitch`]) ; d'un bord où elle est assise à un autre (ou vers un côté où elle
//! guettera, ou depuis lui), **une fois sur deux** au sort ([`GLITCH_SEATED`]), sinon les dessins
//! de départ et d'arrivée de son artiste ([`Way::Drawn`]), comme avant ; guettant, ses glissades ne
//! changent pas. Ce sort vient d'un hasard à part ([`WAY_SEED`], de la même graine) : il ne
//! change rien au hasard de ses départs, ni à aucune de ses durées. Juste avant qu'elle apparaisse
//! sur un bord, sa fenêtre est relue ([`World::recheck`]) : bougée, elle la suit ; partie, elle
//! apparaît debout là où elle allait, et se choisit vite une autre place ([`LOST`]). Jamais
//! invisible : effacée pour changer de place, elle est déplacée et apparaît dans le même pas. Si
//! on lui parle pendant qu'elle s'efface pour partir (le champ de saisie ou le micro, ouverts là où
//! elle est), elle revient sur ses pas et n'ira pas plus loin ([`Look::turn_back`]).
//!
//! **Où** ([`choose`]) : elle préfère être assise (ses dessins assis sont de son nouveau dessin ;
//! ses planches de vie, d'un dessin plus ancien, ne se montrent plus pendant un trajet depuis sa
//! téléportation, mais assise reste son premier choix). Un bord est donc tiré au sort,
//! avec des poids, parmi ceux où elle tient : jamais celui où elle est quand un autre existe,
//! moins souvent un autre morceau de sa propre fenêtre ([`SAME_WINDOW`]), un peu plus souvent un
//! long morceau, et jamais là où le curseur serait sur elle ([`AVOID`]). Sans aucun bord, elle va
//! guetter derrière le côté d'une fenêtre ([`perch::flanks`]) ou, sans côté non plus, depuis un bord
//! de l'écran ([`perch::edges`]) ; ou se tenir debout en bas de l'écran ([`FLOOR`]) : debout est
//! toujours dans le tirage dès qu'elle n'a aucun bord où s'asseoir, chaque place où guetter pesant
//! [`LURK_OVER_FLOOR`] fois debout, jamais deux fois de suite la même place quand une autre existe
//! (debout, elle va ailleurs en bas de l'écran). Guetter, d'un côté de fenêtre ou d'un bord de
//! l'écran, seulement si elle vit sa vie (la case cochée, jamais pendant une répétition) : sinon,
//! debout en bas de l'écran. Les bords de l'écran ne demandent ni la case « S'asseoir sur les
//! fenêtres » ni aucune lecture de la liste des fenêtres. Assise, sans autre bord, elle reste, sauf
//! si on lui demande de changer de place : alors elle va guetter, ou debout en bas de l'écran.
//!
//! **Elle guette** : elle y glisse hors du bord ([`Look::arrive`]) et s'y retire pour repartir, elle
//! suit sa fenêtre comme posée (ou l'écran, s'il change), et si son côté s'en va, elle ne guette
//! plus (debout, là où elle est) et se choisit vite une autre place ([`LOST`]). Elle y regarde à la
//! cadence de [`LURKING`] si un bord s'est libéré, et y va dès qu'il y en a un ; ailleurs, elle n'y
//! va d'elle-même qu'après [`LURK_STAY`]. Elle ne s'y repose pas. Sa case « Vivre sa vie » décochée,
//! elle ne guette plus, comme sur un geste de l'utilisateur ([`BY_HAND`]).
//!
//! **Elle est timide** : guettant, là (sortie tout entière), le curseur qui reste [`STARTLE`] à
//! moins de [`SHY`] de ce qui se voit d'elle, sans être dessus, la fait se retirer en glissant
//! ([`Event::Shies`], le chemin d'un départ : son bandeau s'en va avec elle), puis ressortir
//! ailleurs, là où elle guetterait, loin du curseur ; nulle part ailleurs, elle attend derrière son
//! bord que le curseur s'éloigne, [`LIE_LOW`] au plus, et ressort là. On doit toujours pouvoir
//! l'attraper : le curseur déjà sur elle (ou qui l'a été et ne s'est pas éloigné), elle ne se dérobe
//! pas ; pendant qu'elle se retire, on la prend encore, sans saut ([`Look::is_retreating`]) ; et
//! après [`DODGES`] dérobades de suite, elle se laisse approcher pendant [`TAME`]. Son niveau se
//! règle ([`Shyness`], [`Roamer::set_shyness`]) : aucune (elle ne se retire jamais), normale (ce
//! qui précède, par défaut), farouche ([`WARY_DODGES`] dérobades de suite, puis [`WARY_TAME`]).
//! Jamais timide
//! quand elle a quelque chose à dire ou à montrer ([`Busy::talking`], [`Busy::showing`]), ni quand
//! elle attend avec lui que Claude Code ait sa réponse ([`crate::summon`]) : le curseur près d'elle
//! alors, elle le laisse faire tant qu'il ne s'éloigne pas. Le curseur est suivi à chaque pas, même
//! pendant un geste (le glitch d'une erreur passe aussi sur elle quand elle guette).
//!
//! **Quand** ([`Roam`]) : après un moment tiré dans une plage, qui dépend de ce qui vient de se
//! passer ([`Stay`]). Pendant qu'on la tient ou qu'elle vole, qu'on lui parle au micro, qu'elle
//! parle ou répond, que le champ de saisie est ouvert, qu'elle se balance sur la musique, qu'elle
//! apparaît ou s'efface, qu'elle est cachée, ou que le curseur est sur elle, elle ne part pas
//! d'elle-même, et son départ recule ([`PATIENCE`]). « Changer de place » ([`Roamer::ask`]) la
//! fait partir tout de suite, sauf si l'une de ces raisons l'en empêche (le curseur sur elle
//! excepté : c'est là qu'on ouvre son menu). Debout sans aucun bord, elle revient chercher un bord
//! à la cadence de [`STANDING`], mais ne change d'elle-même de place debout qu'une fois le temps de
//! [`SEATED`] passé depuis sa dernière arrivée debout : sinon, toutes fenêtres agrandies (ou sous
//! Linux), elle sauterait le long du bas de l'écran toute la journée. Ce que fait l'utilisateur ne
//! compte jamais comme un bord perdu ([`Roamer::touched`]), et la montrer après l'avoir cachée ne
//! raccourcit jamais une attente en cours ([`Roamer::came_back`]).
//!
//! **Elle marche** : debout en bas de l'écran, quand elle va debout ailleurs en bas de l'écran
//! ([`Choice::Floor`]), dans le sens où regarde le dessin de sa marche
//! ([`crate::sheets::life::FACING`]), et pas plus de [`WALK_LONGEST`], elle y va en marchant
//! ([`Look::walk`]) au lieu de s'effacer ; sinon (sans sa planche de marche, ou dans l'autre sens),
//! elle s'efface et réapparaît, comme avant. Attrapée en chemin, elle pend et reste où on la
//! lâche ; cachée, elle s'arrête et s'efface ; quand on lui parle, elle s'arrête là
//! ([`Event::Halted`]) et reprend sa boucle. « Changer de place » pendant qu'elle marche est refusé
//! ([`Hold::Walking`]) : elle arrive bientôt.
//!
//! **Elle varie** : assise et libre, de temps en temps ([`FIDGET`], tiré d'un hasard à part mais
//! de la même graine, pour que ses départs restent ceux d'avant), un éclat ([`Look::fidget`]) ;
//! jamais pendant qu'on se parle, qu'elle se balance ou que la musique joue, ni pendant un autre
//! geste ; retenue, il recule de [`PATIENCE`]. Seulement quand elle vit sa vie (la case cochée, et
//! jamais pendant une répétition). Un geste en cours retient ses départs le temps qu'il finisse
//! (4 s au plus, [`crate::look::LONGEST_GESTURE`]), sans les reculer : elle part juste après.
//!
//! **Elle se repose** ([`Look::lie_down`], [`Look::doze`], [`Look::sit_up`], [`Look::rouse`]) :
//! tranquille depuis un moment ([`LIE_AFTER`] : personne ne lui parle, ne clique sur elle, ne la
//! tient ; posée, pas de musique ; ses propres trajets ne comptent pas), assise depuis au moins
//! [`PATIENCE`] et s'il y a la place, elle s'allonge sur son bord ; toujours tranquille, allongée
//! depuis [`DOZE_AFTER`], elle s'endort. Debout et immobile, tranquille depuis [`STAND_DOZE_AFTER`],
//! elle s'endort debout : là, la musique ne change rien (elle ne la guette que pour se balancer
//! assise, et l'app ne la lui dit que posée). Elle se rassoit d'elle-même après [`UP_AWAKE`]
//! allongée éveillée, ou [`UP_ASLEEP`] de sommeil (elle se réveille alors, puis se rassoit, dans le
//! même pas), et jamais plus de [`LIE_LONGEST`] après s'être allongée ; debout, elle se réveille
//! après [`UP_ASLEEP`]. Réveillée par quelqu'un, elle reste allongée, et se relève [`UP_AWAKE`]
//! plus tard au plus. Rassise d'elle-même (ou parce que la place n'y est plus), ou réveillée
//! debout, elle reste là une attente ordinaire ([`SEATED`], [`STANDING`]) avant de reprendre sa
//! vie. Son repos allongée arrêté sans qu'on s'occupe d'elle (plus la place, plus posée) se dit
//! comme tel ([`Event::Unsettled`]), jamais comme un réveil.
//! Tant qu'elle se repose, elle ne change pas de place d'elle-même ; « Changer de place » la
//! réveille et la fait partir. Elle ne commence à se reposer que si elle vit sa vie (la case
//! cochée, jamais pendant une répétition) ; elle finit toujours. Un hasard à part ([`NAP_SEED`]),
//! de la même graine. Ses planches de repos sont chargées à la demande : tant qu'elles ne sont pas
//! prêtes, elle attend comme elle est, et redit son envie à chaque pas.
//!
//! **Elle vient te chercher** ([`crate::summon`], le lot 14) : quand Claude Code attend une réponse
//! de l'utilisateur (ce que l'app lui dit à chaque pas, [`Roamer::hear`]), elle va se tenir debout à
//! côté du curseur par son trajet ordinaire, dans un glitch, et y reste tant qu'il attend ; le
//! curseur resté loin d'elle quelques secondes, elle le rejoint de même (le lot 16,
//! [`Event::Follows`] : `summon::FOLLOW_AFTER`, et jamais deux arrivées près de lui à moins de
//! `summon::FOLLOW_EVERY`) ; ensuite, une attente ordinaire, et elle reprend sa vie
//! ([`Event::Resumes`]). Ce que l'utilisateur fait passe avant : « Changer de place » la fait
//! partir, et cachée ou envoyée ailleurs pendant l'attente, elle ne revient pas et ne le suit pas
//! tant qu'elle dure (cinq minutes au plus). Prise ou lancée pendant qu'elle attend avec lui, elle
//! n'est pas écartée : posée (ou retombée), c'est une arrivée près du curseur (elle reste là au moins
//! `summon::FOLLOW_EVERY`, puis le rejoint comme d'habitude). Ce qu'elle fait de chaque appel, pour le
//! journal : [`Event::Summoned`]. Rien de ce hasard-là : sa place se calcule ; ses départs et leurs
//! durées restent ceux d'avant tant que Claude Code ne l'appelle pas.
//!
//! Les distances sont en fractions de sa hauteur debout, comme dans `body.rs` et `perch.rs`.

use crate::body::{Capri, GLIDE, Stance};
use crate::geom::{Rect, Vec2};
use crate::look::{Look, Rest, Unsettled, Way};
use crate::perch::{self, Bench, Flank, Lurk, LurkStature, Perch, Reach, Seen, Side, Stature, Support};
use crate::sheets::life;
use crate::summon::{self, Answer, Calls, Venue, WAIT_LONGEST};

/// Une plage de durées, en secondes : un moment y est tiré au sort, uniformément.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub min: f64,
    pub max: f64,
}

impl Span {
    pub const fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }

    /// Un moment de la plage.
    pub fn pick(self, rng: &mut Rng) -> f64 {
        self.min + (self.max - self.min) * rng.unit()
    }
}

/// Guettant, arrivée d'elle-même (ou revenue d'être cachée) : elle regarde à cette cadence si un bord
/// s'est libéré, comme debout ([`STANDING`]), puisqu'elle préfère être assise.
pub const LURKING: Span = Span::new(30.0, 120.0);
/// Guettant, elle ne va d'elle-même vers un autre côté, ou debout, qu'après une attente ordinaire,
/// comme assise ([`SEATED`]) : de 3 à 8 minutes après son arrivée.
pub const LURK_STAY: Span = Span::new(180.0, 480.0);
/// Le premier départ après son lancement (ou la case « Vivre sa vie » recochée) : assez tôt pour
/// qu'on la voie vivre peu après l'avoir lancée.
pub const FIRST: Span = Span::new(20.0, 40.0);
/// Assise, arrivée d'elle-même (ou revenue, assise, d'être cachée) : de 3 à 8 minutes.
pub const SEATED: Span = Span::new(180.0, 480.0);
/// Debout, arrivée d'elle-même : de 30 secondes à 2 minutes avant de chercher un bord, puisqu'elle
/// préfère être assise. Sans bord, elle ne change de place debout qu'après [`SEATED`].
pub const STANDING: Span = Span::new(30.0, 120.0);
/// Posée ou lâchée par l'utilisateur, qui l'a voulue là, ou descendue de son bord par un geste de
/// sa part (sa taille, « S'asseoir sur les fenêtres » décochée) : 5 minutes.
pub const BY_HAND: Span = Span::new(300.0, 300.0);
/// Son bord est parti sous elle (sa fenêtre fermée, recouverte, déplacée hors de portée), sans geste
/// de l'utilisateur : elle se choisit vite un nouvel endroit.
pub const LOST: Span = Span::new(5.0, 20.0);
/// Rien de possible (aucune autre place, ou la liste illisible) : un nouvel essai plus tard.
/// (Debout, sans bord, et pas encore le temps de changer de place debout : [`STANDING`].)
pub const NOWHERE: Span = Span::new(30.0, 30.0);
/// Ce qui la retenait vient de cesser (on lui parlait, la musique, le curseur sur elle) : elle
/// attend encore au moins ça avant de partir d'elle-même. Pas de départ juste après une réponse.
pub const PATIENCE: f64 = 10.0;
/// Assise, un éclat de temps en temps : de 1 à 4 minutes après le précédent, ou après qu'elle s'est
/// assise.
pub const FIDGET: Span = Span::new(60.0, 240.0);
/// Elle ne marche pas plus longtemps que ça (en secondes) : plus loin, elle s'efface et réapparaît
/// (à sa taille d'origine sur un écran Retina, 143,5 px par seconde : 1 435 px au plus).
pub const WALK_LONGEST: f64 = 10.0;
/// Le hasard de ses éclats : sa graine, mêlée à ce nombre (« fidget »), pour ne rien changer au
/// hasard de ses départs.
const FIDGET_SEED: u64 = 0x6669_6467_6574;
/// Tranquille depuis tant, assise, elle s'allonge : de 6 à 12 minutes.
pub const LIE_AFTER: Span = Span::new(360.0, 720.0);
/// Allongée et tranquille depuis tant, elle s'endort : de 3 à 6 minutes.
pub const DOZE_AFTER: Span = Span::new(180.0, 360.0);
/// Allongée éveillée depuis tant (depuis qu'elle s'est allongée, ou qu'on l'a réveillée), elle se
/// rassoit : de 10 à 20 minutes.
pub const UP_AWAKE: Span = Span::new(600.0, 1200.0);
/// Endormie depuis tant, elle se réveille (allongée, et se rassoit) : de 20 à 40 minutes.
pub const UP_ASLEEP: Span = Span::new(1200.0, 2400.0);
/// Debout, immobile et tranquille depuis tant, elle s'endort : de 10 à 20 minutes.
pub const STAND_DOZE_AFTER: Span = Span::new(600.0, 1200.0);
/// Jamais allongée (endormie comprise) plus longtemps d'affilée : une heure, réveillée par
/// quelqu'un ou non.
pub const LIE_LONGEST: f64 = 3600.0;
/// Le hasard de son repos : sa graine, mêlée à ce nombre (« repos »), pour ne rien changer au
/// hasard de ses départs ni de ses éclats.
pub const NAP_SEED: u64 = 0x0072_6570_6f73;
/// D'un bord où elle est assise à un autre (sans bout debout), la chance qu'elle y aille dans un
/// glitch plutôt que par les dessins de son artiste : une fois sur deux (décidé par l'utilisateur le
/// 29 novembre 2026).
pub const GLITCH_SEATED: f64 = 0.5;
/// Le hasard de ce sort : sa graine, mêlée à ce nombre (« facon »), pour ne rien changer au hasard
/// de ses départs, de ses éclats ni de son repos.
pub const WAY_SEED: u64 = 0x0066_6163_6f6e;

/// Elle n'apparaît pas sous la main de l'utilisateur : le curseur reste à plus de cette marge
/// (0,5 de sa hauteur debout) de la place qu'elle occupera.
pub const AVOID: f32 = 0.5;
/// Sur le même bord ou de nouveau debout, elle va au moins aussi loin (0,75 de sa hauteur).
pub const HOP: f32 = 0.75;
/// Un autre morceau de sa propre fenêtre pèse ça face à un morceau d'une autre fenêtre.
pub const SAME_WINDOW: f32 = 0.3;
/// Debout en bas de l'écran : le bas de son image à cette hauteur au-dessus du bas de l'écran (0,3
/// de sa hauteur, 90 points à sa taille d'origine), comme au lancement, au-dessus du Dock ou de la
/// barre des tâches.
pub const FLOOR: f32 = 0.3;
/// Sans bord où s'asseoir, chaque place où elle guetterait (un côté de fenêtre ; sans eux, un bord
/// de l'écran) pèse tant face à se tenir debout en bas de l'écran. Avec deux places (les deux bords
/// de l'écran, ou les deux côtés d'une fenêtre) : depuis le bas de l'écran, elle y retourne une fois
/// sur sept ; depuis l'une d'elles, une fois sur quatre ; à la longue, environ une fois sur quatre et
/// demie. Debout reste toujours dans le tirage exprès (décidé par l'utilisateur le 30 novembre
/// 2026) : c'est debout qu'elle s'endort.
pub const LURK_OVER_FLOOR: f32 = 3.0;

/// Guettant, le curseur à moins de tant de ce qui se voit d'elle (0,3 de sa hauteur debout : 90
/// points à sa taille d'origine, 36 à la plus petite, 126 à la plus grande) la rend timide. Moins
/// qu'[`AVOID`] : elle ne sort jamais assez près d'un curseur immobile pour s'en effrayer.
pub const SHY: f32 = 0.3;
/// … s'il y reste tant de secondes sans aller sur elle : un curseur qui ne fait que passer ne la
/// fait pas fuir.
pub const STARTLE: f64 = 0.25;
/// Elle ne se dérobe pas plus de tant de fois de suite…
pub const DODGES: u32 = 2;
/// … deux dérobades à moins de tant l'une de l'autre se suivant : après la deuxième, elle se laisse
/// approcher pendant tout ce temps (3 minutes).
pub const TAME: f64 = 180.0;
/// Retirée sans autre place où ressortir, elle attend derrière son bord que le curseur s'éloigne de
/// là où elle ressortira, tant de secondes au plus (après sa glissade), puis ressort là.
pub const LIE_LOW: f64 = 3.0;
/// Farouche ([`Shyness::Wary`]) : elle se dérobe jusqu'à tant de fois de suite, une de plus
/// qu'à son niveau ordinaire ([`DODGES`]). Pas quatre : il faudrait alors cinq approches pour la
/// prendre de cette façon, et la trêve plus courte ([`WARY_TAME`]) la rend déjà farouche trois
/// fois plus souvent.
pub const WARY_DODGES: u32 = 3;
/// … puis, farouche, elle se laisse approcher pendant tant de secondes (1 minute, au lieu des 3 de
/// [`TAME`]).
pub const WARY_TAME: f64 = 60.0;

/// Combien elle est timide quand elle guette (le réglage « Timidité » ; décidé par l'utilisateur
/// le 12 décembre 2026). À tous les niveaux, elle guette pareil, n'est jamais timide quand elle a
/// quelque chose à dire ou à montrer, et on peut toujours la prendre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shyness {
    /// Aucune : la souris qui s'approche ne la fait jamais se retirer.
    Off,
    /// Normale, par défaut : le comportement du lot 13, [`DODGES`] dérobades de suite au plus, puis
    /// [`TAME`] où elle se laisse approcher.
    #[default]
    Normal,
    /// Farouche : [`WARY_DODGES`] dérobades de suite au plus, puis [`WARY_TAME`].
    Wary,
}

impl Shyness {
    /// Ses trois niveaux, du moins au plus timide.
    pub const ALL: [Self; 3] = [Self::Off, Self::Normal, Self::Wary];

    /// Combien de dérobades de suite au plus (aucune : `0`).
    pub fn dodges(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Normal => DODGES,
            Self::Wary => WARY_DODGES,
        }
    }

    /// Après ses dérobades de suite, combien de secondes elle se laisse approcher ; c'est aussi
    /// l'écart au-delà duquel une dérobade en recommence une suite (aucune : `0`).
    pub fn tame(self) -> f64 {
        match self {
            Self::Off => 0.0,
            Self::Normal => TAME,
            Self::Wary => WARY_TAME,
        }
    }

    /// Son nom dans le fichier de réglages et au journal : il ne change jamais (un niveau retenu
    /// doit survivre aux mises à jour).
    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "aucune",
            Self::Normal => "normale",
            Self::Wary => "farouche",
        }
    }

    /// Le niveau de ce nom, s'il en est un.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.key() == key)
    }
}

/// Son journal dit ce qui retient sa vie quand la même raison l'a retenue, sans interruption, au
/// moins tant de secondes alors qu'elle serait partie ([`Note::HeldLong`]) : une minute. Ce qui
/// retient sa vie en temps normal ne dure que quelques secondes (un geste, `look::LONGEST_GESTURE`,
/// 4 s ; un trajet dans un glitch, une demi-seconde à chaque bout ; une glissade, `body::GLIDE`,
/// 0,6 s ; retirée sans autre place, [`LIE_LOW`], 3 s) : une minute est dix fois plus, assez pour
/// qu'une Capri qui ne bouge plus le dise dans les deux premières minutes après son lancement
/// ([`FIRST`] : 40 s au plus), et assez peu pour qu'une raison longue n'écrive qu'une ligne.
pub const HELD_LONG: f64 = 60.0;
/// Deux pas plus espacés que tant de secondes ne se suivent pas, pour ce qui la retient : sa
/// retenue recommence (cachée, la boucle ne fait aucun pas ; la machine en veille non plus). Au
/// plus lent, elle fait un pas par dessin de son sommeil, 6 par seconde.
const STEP_GAP: f64 = 2.0;

/// Un générateur pseudo-aléatoire à graine : SplitMix64 (Steele, Lea et Flood, « Fast Splittable
/// Pseudorandom Number Generators », 2014), dans la forme qu'en donne `splitmix64.c` de Sebastiano
/// Vigna. Rien de cryptographique : de quoi varier sa vie, et la rejouer à l'identique dans les
/// essais. Toute graine convient, 0 compris.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Le nombre suivant, sur 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Un nombre de [0, 1), à 53 bits.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Un indice tiré au sort d'après les poids (un poids négatif, ou qui n'est pas un nombre,
    /// compte pour 0) ; `None` s'ils sont tous nuls.
    pub fn pick(&mut self, weights: &[f32]) -> Option<usize> {
        let weight = |w: f32| f64::from(w.max(0.0));
        let total: f64 = weights.iter().map(|&w| weight(w)).sum();
        if total <= 0.0 || !total.is_finite() {
            return None;
        }
        let mut target = self.unit() * total;
        for (index, &w) in weights.iter().enumerate() {
            if target < weight(w) {
                return Some(index);
            }
            target -= weight(w);
        }
        // l'arrondi : le dernier poids qui compte
        weights.iter().rposition(|&w| weight(w) > 0.0)
    }
}

/// Pourquoi elle reste là un moment : la plage où est tiré son prochain départ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stay {
    /// Lancée, ou la case « Vivre sa vie » recochée : [`FIRST`].
    Start,
    /// Arrivée assise d'elle-même, ou revenue assise d'être cachée : [`SEATED`].
    Seated,
    /// De même, debout : [`STANDING`].
    Standing,
    /// De même, guettant : [`LURKING`].
    Lurking,
    /// Posée ou lâchée par l'utilisateur, ou descendue de son bord par un de ses gestes : [`BY_HAND`].
    ByHand,
    /// Son bord est parti sous elle : [`LOST`].
    Lost,
    /// Nulle part où aller : [`NOWHERE`].
    Nowhere,
}

impl Stay {
    pub fn span(self) -> Span {
        match self {
            Stay::Start => FIRST,
            Stay::Seated => SEATED,
            Stay::Standing => STANDING,
            Stay::Lurking => LURKING,
            Stay::ByHand => BY_HAND,
            Stay::Lost => LOST,
            Stay::Nowhere => NOWHERE,
        }
    }
}

/// Quand elle repart : l'heure de son prochain départ, d'après une horloge passée en paramètre
/// (des secondes), et le générateur qui tire ses durées et ses places.
#[derive(Clone, Debug)]
pub struct Roam {
    rng: Rng,
    next: f64,
}

impl Roam {
    /// Lancée à l'instant `now` : son premier départ dans [`FIRST`].
    pub fn new(seed: u64, now: f64) -> Self {
        let mut roam = Self { rng: Rng::new(seed), next: now };
        roam.stay(now, Stay::Start);
        roam
    }

    /// Elle reste là un moment, à partir de l'instant `now`, pour la raison `why`.
    pub fn stay(&mut self, now: f64, why: Stay) {
        self.next = now + why.span().pick(&mut self.rng);
    }

    /// L'heure de son prochain départ.
    pub fn next(&self) -> f64 {
        self.next
    }

    /// Est-il temps de partir, à l'instant `now` ? Tant que quelque chose la retient (`free`
    /// faux), son départ recule : jamais moins de [`PATIENCE`] après. Un instant qui n'est pas un
    /// nombre ne la fait jamais partir.
    pub fn due(&mut self, now: f64, free: bool) -> bool {
        if !free {
            self.next = self.next.max(now + PATIENCE);
            return false;
        }
        now >= self.next
    }
}

/// D'où elle part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin {
    /// Posée sur la fenêtre n° `window`, le point posé en `at`.
    Seated { window: u64, at: Vec2 },
    /// Debout, ses pieds en `feet`.
    Standing { feet: Vec2 },
    /// Guettant (sur ce qui la porte, `support`, dans la pose `side`), son point d'accroche en `at`.
    Lurking { support: Support, side: Side, at: Vec2 },
}

/// Ce qu'il faut pour choisir où aller.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Les bords où elle tiendrait (`perch::benches`) ; aucun si elle ne s'assoit pas sur les
    /// fenêtres, ou si leur liste est illisible.
    pub benches: &'a [Bench],
    /// Les côtés de fenêtres où elle guetterait (`perch::flanks`) ; aucun si elle ne s'assoit pas
    /// sur les fenêtres, ne vit pas sa vie, n'a pas ses planches debout, ou si leur liste est
    /// illisible.
    pub flanks: &'a [Flank],
    /// Les bords de l'écran où elle guetterait (`perch::edges`) ; aucun si elle ne vit pas sa vie ou
    /// n'a pas ses planches debout (la case « S'asseoir sur les fenêtres » n'y fait rien).
    pub edges: &'a [Flank],
    /// Ce qui se voit d'elle quand elle guette (`Look::lurk_stature`), si elle peut guetter.
    pub lurking: Option<LurkStature>,
    /// L'overlay, en ses pixels.
    pub screen: Rect,
    /// Ce qu'il lui faut sur un bord (`Look::stature`) ; sa hauteur debout mesure les distances.
    pub seated: Stature,
    /// Debout : la place de son image autour de ses pieds (`Stature::standing`).
    pub standing: Stature,
    /// Le curseur, en pixels de l'overlay, s'il est connu.
    pub cursor: Option<Vec2>,
    pub from: Origin,
    /// On le lui demande (« Changer de place ») : assise sans autre bord, elle va debout en bas de
    /// l'écran plutôt que rester.
    pub asked: bool,
}

/// Où elle va.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    /// S'asseoir sur un bord, à cette place.
    Ledge(Perch),
    /// Guetter derrière le côté d'une fenêtre, ou depuis un bord de l'écran, à cette place.
    Flank(Lurk),
    /// Se tenir debout, ses pieds là, en bas de l'écran.
    Floor(Vec2),
    /// Nulle part ailleurs : elle reste où elle est.
    Stay,
}

/// Un intervalle où peut aller le point posé, et son poids au tirage.
#[derive(Clone, Copy, Debug)]
struct Room {
    bench: Option<Bench>,
    flank: Option<Flank>,
    y: f32,
    lo: f32,
    hi: f32,
    weight: f32,
}

/// Les morceaux de bord où elle tient (`perch::benches`), chacun mesuré de ce qu'il lui faut du côté
/// qu'elle y prendra : `regions`, les parts de l'écran de chacun de ses côtés (`Look::seated_regions`),
/// chaque morceau coupé à la part où il est mesuré. Une seule part (sans son côté tourné assis) : les
/// morceaux de `perch::benches`, tels quels.
pub fn benches_by_side(seen: &[Seen], screen: Rect, regions: &[(Stature, f32, f32)]) -> Vec<Bench> {
    let mut benches = Vec::new();
    for &(stature, from, to) in regions {
        for bench in perch::benches(seen, screen, stature) {
            let (lo, hi) = (bench.lo.max(from), bench.hi.min(to));
            if lo <= hi {
                benches.push(Bench { lo, hi, ..bench });
            }
        }
    }
    benches
}

/// Ce qu'il lui faut sur un bord, le plus de ses parts de l'écran (`Look::seated_regions`) : pour
/// s'écarter du curseur (`choose` : jamais sous lui), quel que soit son côté là-bas.
fn widest(regions: &[(Stature, f32, f32)]) -> Stature {
    regions.iter().map(|&(stature, _, _)| stature).reduce(crate::look::wider).unwrap_or(regions[0].0)
}

/// Où aller ensuite (voir le module) : un bord, sinon le côté d'une fenêtre, sinon un bord de
/// l'écran ou debout en bas de l'écran (tirés au sort), sinon rester.
pub fn choose(rng: &mut Rng, options: &Options) -> Choice {
    let Options { benches, seated, cursor, from, .. } = *options;
    let height = seated.height;
    let own = match from {
        Origin::Seated { window, at } => Some((window, at)),
        Origin::Standing { .. } | Origin::Lurking { .. } => None,
    };
    // le morceau de bord où elle est assise
    let is_own = |bench: &Bench| {
        own.is_some_and(|(window, at)| {
            bench.window.id == window && bench.lo - 1.0 <= at.x && at.x <= bench.hi + 1.0
        })
    };
    let rooms = |own_piece: bool| -> Vec<Room> {
        let mut rooms = Vec::new();
        for bench in benches.iter().filter(|bench| is_own(bench) == own_piece) {
            let mut pieces = vec![(bench.lo, bench.hi)];
            if let Some((_, at)) = own.filter(|_| own_piece) {
                pieces = without(pieces, at.x - HOP * height, at.x + HOP * height);
            }
            let same_window = own.is_some_and(|(window, _)| window == bench.window.id);
            let factor = if same_window { SAME_WINDOW } else { 1.0 };
            let y = bench.y();
            for (lo, hi) in away_from(pieces, y, seated.reach, cursor, AVOID * height) {
                rooms.push(Room {
                    bench: Some(*bench),
                    flank: None,
                    y,
                    lo,
                    hi,
                    weight: factor * (hi - lo + height),
                });
            }
        }
        rooms
    };
    // jamais deux fois de suite le même bord quand un autre existe ; sinon plus loin sur le sien
    let mut found = rooms(false);
    if found.is_empty() && own.is_some() {
        found = rooms(true);
    }
    if let Some((room, x)) = draw(rng, &found)
        && let Some(bench) = room.bench
    {
        return Choice::Ledge(bench.at(x));
    }
    // assise, elle préfère y rester que guetter ou se tenir debout, sauf si on lui demande de
    // changer de place
    if own.is_some() && !options.asked {
        return Choice::Stay;
    }
    // sans bord où s'asseoir : guetter (derrière le côté d'une fenêtre ; sans lui, depuis un bord de
    // l'écran) ou se tenir debout en bas de l'écran, tirés au sort ; sans pouvoir guetter, debout
    match options.lurking {
        Some(lurking) if !options.flanks.is_empty() => lurk_or_stand(rng, options, options.flanks, lurking),
        Some(lurking) if !options.edges.is_empty() => lurk_or_stand(rng, options, options.edges, lurking),
        Some(_) | None => floor(rng, options),
    }
}

/// Le long de bords où elle guetterait (`flanks` : des côtés de fenêtres, ou les bords de l'écran),
/// s'il y en a un où elle tient : jamais celui où elle est (`own` : ce qui la porte, sa pose, son
/// point d'accroche) quand un autre existe, sinon plus loin le long du sien ; moins souvent un autre
/// côté de sa propre fenêtre ([`SAME_WINDOW`]) ; loin du curseur ; tiré au sort comme un bord. Pour
/// sa timidité, qui ne la fait jamais ressortir debout.
fn along(
    rng: &mut Rng,
    flanks: &[Flank],
    lurking: LurkStature,
    cursor: Option<Vec2>,
    own: Option<(Support, Side, Vec2)>,
) -> Option<Lurk> {
    let height = lurking.height;
    let rooms = |own_piece: bool| -> Vec<Room> {
        let mut rooms = Vec::new();
        for flank in flanks.iter().filter(|flank| is_own(flank, own) == own_piece) {
            let mut pieces = vec![(flank.lo, flank.hi)];
            if let Some((_, _, at)) = own.filter(|_| own_piece) {
                pieces = without(pieces, at.y - HOP * height, at.y + HOP * height);
            }
            let factor = if same_window(flank, own) { SAME_WINDOW } else { 1.0 };
            let reach = lurking.on(flank.side);
            for (lo, hi) in away_along(pieces, flank.x(), reach, cursor, AVOID * height) {
                let weight = factor * (hi - lo + height);
                rooms.push(Room { bench: None, flank: Some(*flank), y: flank.x(), lo, hi, weight });
            }
        }
        rooms
    };
    let mut found = rooms(false);
    if found.is_empty() && own.is_some() {
        found = rooms(true);
    }
    let (room, y) = draw(rng, &found)?;
    room.flank.map(|flank| flank.at(y))
}

/// Le morceau de bord `flank` est-il celui où elle guette (`own`) ?
fn is_own(flank: &Flank, own: Option<(Support, Side, Vec2)>) -> bool {
    own.is_some_and(|(support, side, at)| {
        flank.support == support && flank.side == side && flank.lo - 1.0 <= at.y && at.y <= flank.hi + 1.0
    })
}

/// Le morceau de bord `flank` est-il un autre côté de la fenêtre derrière laquelle elle guette ?
fn same_window(flank: &Flank, own: Option<(Support, Side, Vec2)>) -> bool {
    own.is_some_and(|(support, ..)| support.window().is_some() && support == flank.support)
}

/// Sans bord où s'asseoir : une place où guetter parmi `places` (les côtés de fenêtres ; sans eux,
/// les bords de l'écran), ou se tenir debout en bas de l'écran, tirés au sort. Chaque place pèse
/// [`LURK_OVER_FLOOR`] fois debout (entre elles, un autre côté de sa propre fenêtre [`SAME_WINDOW`]
/// fois moins qu'une autre), d'autant plus sur un morceau qu'il est long ; jamais la place où elle est
/// quand une autre existe
/// (debout : ailleurs en bas de l'écran) ; loin du curseur. Ni autre place ni debout : plus loin le
/// long de la sienne, sinon elle reste.
fn lurk_or_stand(rng: &mut Rng, options: &Options, places: &[Flank], lurking: LurkStature) -> Choice {
    let Options { cursor, from, .. } = *options;
    let own = match from {
        Origin::Lurking { support, side, at } => Some((support, side, at)),
        Origin::Seated { .. } | Origin::Standing { .. } => None,
    };
    let mut rooms = Vec::new();
    let others: Vec<&Flank> = places.iter().filter(|place| !is_own(place, own)).collect();
    // un autre côté de sa propre fenêtre pèse moins que les autres places, mais leur ensemble pèse
    // toujours `LURK_OVER_FLOOR` fois debout par place
    let factor = |place: &Flank| if same_window(place, own) { SAME_WINDOW } else { 1.0 };
    let factors: f32 = others.iter().map(|place| factor(place)).sum();
    let scale = if factors > 0.0 { LURK_OVER_FLOOR * others.len() as f32 / factors } else { 0.0 };
    for place in others {
        let reach = lurking.on(place.side);
        let pieces = away_along(vec![(place.lo, place.hi)], place.x(), reach, cursor, AVOID * lurking.height);
        share(&mut rooms, pieces, factor(place) * scale, |lo, hi, weight| Room {
            bench: None,
            flank: Some(*place),
            y: place.x(),
            lo,
            hi,
            weight,
        });
    }
    if let Some((y, pieces)) = floor_pieces(options) {
        share(&mut rooms, pieces, 1.0, |lo, hi, weight| Room { bench: None, flank: None, y, lo, hi, weight });
    }
    if let Some((room, v)) = draw(rng, &rooms) {
        return match room.flank {
            Some(place) => Choice::Flank(place.at(v)),
            None => Choice::Floor(Vec2::new(v, room.y)),
        };
    }
    // ni autre place ni debout : plus loin le long de la sienne
    match own.and_then(|own| along(rng, places, lurking, cursor, Some(own))) {
        Some(lurk) => Choice::Flank(lurk),
        None => Choice::Stay,
    }
}

/// Ajoute à `rooms` les morceaux `pieces` d'une même place, qui pèsent `weight` en tout, chacun
/// d'autant plus qu'il est long (autant chacun s'ils sont tous réduits à un point).
fn share(rooms: &mut Vec<Room>, pieces: Vec<(f32, f32)>, weight: f32, room: impl Fn(f32, f32, f32) -> Room) {
    let total: f32 = pieces.iter().map(|(lo, hi)| (hi - lo).max(0.0)).sum();
    let count = pieces.len() as f32;
    for (lo, hi) in pieces {
        let part = if total > 0.0 { (hi - lo).max(0.0) / total } else { 1.0 / count };
        rooms.push(room(lo, hi, weight * part));
    }
}

/// Debout en bas de l'écran ([`FLOOR`]) : la hauteur de ses pieds, et les morceaux du bas de
/// l'écran où ils peuvent aller, ailleurs que là où elle est et loin du curseur ; `None` si l'écran
/// est trop petit pour elle.
fn floor_pieces(options: &Options) -> Option<(f32, Vec<(f32, f32)>)> {
    let Options { screen, standing, cursor, from, .. } = *options;
    let (height, reach) = (standing.height, standing.reach);
    let y = screen.max().y - FLOOR * height - reach.down;
    let (lo, hi) = (screen.min.x + reach.left, screen.max().x - reach.right);
    if !(y - reach.up >= screen.min.y && lo <= hi) {
        return None;
    }
    let mut pieces = vec![(lo, hi)];
    if let Origin::Standing { feet } = from {
        pieces = without(pieces, feet.x - HOP * height, feet.x + HOP * height);
    }
    Some((y, away_from(pieces, y, reach, cursor, AVOID * height)))
}

/// Debout en bas de l'écran ([`FLOOR`]), ailleurs que là où elle est et loin du curseur.
fn floor(rng: &mut Rng, options: &Options) -> Choice {
    let Some((y, pieces)) = floor_pieces(options) else { return Choice::Stay };
    let height = options.standing.height;
    let rooms: Vec<Room> = pieces
        .into_iter()
        .map(|(lo, hi)| Room { bench: None, flank: None, y, lo, hi, weight: hi - lo + height })
        .collect();
    match draw(rng, &rooms) {
        Some((room, x)) => Choice::Floor(Vec2::new(x, room.y)),
        None => Choice::Stay,
    }
}

/// Un intervalle tiré au sort d'après les poids, et un point de cet intervalle, uniformément.
fn draw(rng: &mut Rng, rooms: &[Room]) -> Option<(Room, f32)> {
    let weights: Vec<f32> = rooms.iter().map(|room| room.weight).collect();
    let room = rooms[rng.pick(&weights)?];
    let x = room.lo + (room.hi - room.lo) * rng.unit() as f32;
    Some((room, x.max(room.lo).min(room.hi)))
}

/// Les morceaux de `pieces` où son corps (la place `reach` autour du point posé, à la hauteur
/// `y`) reste à plus de `margin` du curseur.
fn away_from(
    pieces: Vec<(f32, f32)>,
    y: f32,
    reach: Reach,
    cursor: Option<Vec2>,
    margin: f32,
) -> Vec<(f32, f32)> {
    let Some(cursor) = cursor else { return pieces };
    let level = y - reach.up - margin <= cursor.y && cursor.y <= y + reach.down + margin;
    if !level {
        return pieces;
    }
    without(pieces, cursor.x - reach.right - margin, cursor.x + reach.left + margin)
}

/// Les morceaux de `pieces` (en y, le long d'un côté en x = `x`) où ce qui se voit d'elle (la place
/// `reach` autour de son point d'accroche) reste à plus de `margin` du curseur.
fn away_along(
    pieces: Vec<(f32, f32)>,
    x: f32,
    reach: Reach,
    cursor: Option<Vec2>,
    margin: f32,
) -> Vec<(f32, f32)> {
    let Some(cursor) = cursor else { return pieces };
    let level = x - reach.left - margin <= cursor.x && cursor.x <= x + reach.right + margin;
    if !level {
        return pieces;
    }
    without(pieces, cursor.y - reach.down - margin, cursor.y + reach.up + margin)
}

/// Le curseur est-il à moins de `margin` de ce qui se voit d'elle, la place `reach` autour de `at`
/// (un point posé, ou son point d'accroche) ?
fn close_to(cursor: Vec2, at: Vec2, reach: Reach, margin: f32) -> bool {
    at.x - reach.left - margin < cursor.x
        && cursor.x < at.x + reach.right + margin
        && at.y - reach.up - margin < cursor.y
        && cursor.y < at.y + reach.down + margin
}

/// La distance du point `p` au rectangle `rect` (0 dedans).
fn gap_to(rect: Rect, p: Vec2) -> f32 {
    let dx = (rect.min.x - p.x).max(p.x - rect.max().x).max(0.0);
    let dy = (rect.min.y - p.y).max(p.y - rect.max().y).max(0.0);
    (dx * dx + dy * dy).sqrt()
}

/// `pieces` privés de l'intervalle ouvert `(a, b)` (`a` < `b`) : chacun donne zéro, un ou deux
/// morceaux, jamais vides (`lo` ≤ `hi`). Des bornes qui ne sont pas des nombres ne laissent rien.
fn without(pieces: Vec<(f32, f32)>, a: f32, b: f32) -> Vec<(f32, f32)> {
    pieces
        .into_iter()
        .flat_map(|(lo, hi)| {
            let left = (lo <= a).then(|| (lo, hi.min(a)));
            let right = (b <= hi).then(|| (lo.max(b), hi));
            left.into_iter().chain(right)
        })
        .collect()
}

/// Ce qui la retient de partir et que seule l'app sait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Busy {
    /// On lui parle au micro, elle parle ou répond, ou le champ de saisie est ouvert.
    pub talking: bool,
    /// Le curseur est sur elle : on va peut-être l'attraper. Ne retient que ses départs
    /// d'elle-même (et, guettant, elle ne se dérobe pas).
    pub hovered: bool,
    /// Elle a quelque chose à dire ou à montrer : au-dessus de sa tête (ce qu'on lui dit, sa
    /// parole, un message de l'app, la ligne de Claude Code ou son activité), ou qui attend d'y être
    /// (la ligne de Claude Code, un message de l'app, son bonjour). Ne retient que sa timidité.
    pub showing: bool,
}

/// Pourquoi elle ne change pas de place maintenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// On la tient, ou elle vole.
    Carried,
    /// Elle apparaît, s'efface, est en chemin, ou cachée.
    Away,
    /// On lui parle, elle parle ou répond, ou le champ de saisie est ouvert.
    Talking,
    /// Elle se balance sur la musique.
    Music,
    /// Elle marche vers sa nouvelle place.
    Walking,
}

impl Hold {
    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Hold::Carried => "on la tient, ou elle vole",
            Hold::Away => "elle apparaît, s'efface ou est cachée",
            Hold::Talking => "on se parle",
            Hold::Music => "elle se balance sur la musique",
            Hold::Walking => "elle marche",
        }
    }
}

/// Ce qui retient sa vie à un pas où elle serait partie ([`Note::HeldLong`]) : ce qui retient ses
/// départs dans [`Roamer::step`], des états en mots, rien d'autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holdup {
    /// Tenue, en vol, pas là, on se parle, la musique, en marche ([`Hold`]).
    Held(Hold),
    /// Un geste en cours.
    Gesture,
    /// Le curseur est sur elle.
    Hovered,
    /// Elle se repose (allongée, endormie, ou en train de se réveiller).
    Resting,
    /// Elle attend près du curseur avec Claude Code, ou y va.
    Beside,
}

impl Holdup {
    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Holdup::Held(hold) => hold.describe(),
            Holdup::Gesture => "un geste en cours",
            Holdup::Hovered => "le curseur est sur elle",
            Holdup::Resting => "elle se repose",
            Holdup::Beside => "elle attend près du curseur avec Claude Code",
        }
    }

    /// Son journal le dit-il, retenue longtemps ? Pas ce qui la retient longtemps en temps normal :
    /// la musique (un morceau, une liste de lecture), son repos (jusqu'à une heure allongée,
    /// `LIE_LONGEST`, et déjà dit : « repos : … »), près du curseur avec Claude Code (cinq minutes
    /// au plus, `WAIT_LONGEST`, et déjà dit : « Claude Code attend : … »).
    pub fn is_said(self) -> bool {
        !matches!(self, Holdup::Held(Hold::Music) | Holdup::Resting | Holdup::Beside)
    }
}

/// Ce que son journal doit dire pour qu'on sache ce qui la retient ([`Roamer::take_notes`]) : rien
/// de sa vie n'en dépend, chaque note n'est rendue qu'une fois, et jamais dans le cas ordinaire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    /// Un appel de Claude Code gardé parce qu'elle n'était pas là (`Hold::Away` : elle apparaissait,
    /// s'effaçait, était en chemin) est oublié sans avoir été servi (l'attente a pris fin, elle a été
    /// cachée, envoyée ailleurs, sa vie décochée) ; `kept` : combien de secondes il a été gardé.
    Unanswered { kept: f64 },
    /// La même raison retient sa vie depuis [`HELD_LONG`], alors qu'elle serait partie : une fois
    /// par épisode, et seulement si [`Holdup::is_said`].
    HeldLong(Holdup),
}

/// Ce que l'app lui donne, au moment où elle en a besoin : la liste des fenêtres n'est lue que là.
pub trait World {
    /// L'overlay, en ses pixels.
    fn screen(&self) -> Rect;
    /// Le curseur, en pixels de l'overlay, s'il est connu.
    fn cursor(&self) -> Option<Vec2>;
    /// La part de l'overlay que n'occupent ni la barre des menus, ni l'encoche, ni le Dock, si le
    /// système la dit (`perch::edge_area`) : là où elle guette depuis les bords de l'écran.
    fn work_area(&self) -> Option<Rect>;
    /// Lui est-il permis de s'asseoir sur les fenêtres (la case de son menu) ?
    fn perch_allowed(&self) -> bool;
    /// Les fenêtres qui comptent (`perch::sift`, `stature` : ce qu'il lui faut sur un bord), lues
    /// maintenant ; `None` si le système ne les donne pas.
    fn seen(&mut self, stature: Stature) -> Option<Vec<Seen>>;
    /// Elle vient d'être posée sur un bord, ou mise derrière le côté d'une fenêtre, pour y
    /// apparaître : sa fenêtre relue tout de suite, comme une lecture de sa veille posée ; elle la
    /// suit (`Capri::ride`, `Capri::ride_flank`), ou la quitte (`Capri::take_off`) si elle est
    /// partie, si son bord ou son côté ne lui laisse plus la place, ou si elle ne s'assoit plus sur
    /// les fenêtres. `lurking` : ce qui se voit d'elle quand elle guette (`Look::lurk_stature`).
    /// Mise à un bord de l'écran, de même, sans lire la liste (`perch::follow_edge`).
    fn recheck(&mut self, capri: &mut Capri, stature: Stature, lurking: Option<LurkStature>);
}

/// Ce qui vient de se passer, pour le journal (des décisions et des nombres) et pour ce qu'elle en
/// dit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Elle part vers `to` (un bord, le côté d'une fenêtre, un bord de l'écran, ou debout en bas de
    /// l'écran ; jamais `Choice::Stay`) ; `benches` : les morceaux de bord où elle tiendrait ;
    /// `flanks` : les côtés de fenêtres où elle guetterait ; `edges` : les bords de l'écran d'où elle
    /// guetterait ; `asked` : « Changer de place » ; `walking` : elle y va en marchant (sinon elle
    /// s'en va, ou se retire derrière son bord) ; `way` : la façon de son trajet ([`Way`] ; aucune
    /// en marchant, ni d'un côté où elle guette à un autre, qu'elle fait en glissant).
    Leaves {
        to: Choice,
        benches: usize,
        flanks: usize,
        edges: usize,
        asked: bool,
        walking: bool,
        way: Option<Way>,
    },
    /// Aucune autre place : elle reste.
    Stays { benches: usize, flanks: usize, edges: usize, asked: bool },
    /// Guettant, le curseur s'approche : elle se retire derrière son bord, pour ressortir en `to`
    /// (une autre place où guetter) ; ou, `again`, nulle part ailleurs : `to` est là où elle était,
    /// où elle ressortira une fois le curseur éloigné.
    Shies { to: Lurk, again: bool },
    /// Arrivée, assise, guettant ou debout ; `lost` : debout parce que le bord ou le côté où elle
    /// allait n'y était plus.
    Arrived { seated: bool, lurking: bool, lost: bool },
    /// On lui parle pendant qu'elle s'efface pour partir : elle revient sur ses pas, là où elle
    /// était, et n'ira pas plus loin.
    TurnedBack,
    /// On lui parle pendant qu'elle marche : elle s'arrête là, et n'ira pas plus loin.
    Halted,
    /// Assise, un éclat.
    Fidgeted,
    /// « Changer de place » demandé, et quelque chose l'en empêche.
    Refused(Hold),
    /// Assise et tranquille depuis un moment, elle s'allonge sur son bord.
    LiesDown,
    /// Tranquille, elle s'endort, allongée ou debout.
    FallsAsleep { lying: bool },
    /// Elle se réveille : d'elle-même (`woken` faux), ou parce qu'on s'est occupé d'elle.
    WakesUp { lying: bool, woken: bool },
    /// Allongée depuis un moment, elle se rassoit d'elle-même (`asleep` : elle dormait).
    SitsUp { asleep: bool },
    /// Son repos allongée s'arrête sans qu'on s'occupe d'elle (`why` ; `asleep` : elle dormait).
    Unsettled { why: Unsettled, asleep: bool },
    /// Claude Code attend l'utilisateur : ce qu'elle fait de cet appel (voir [`crate::summon`]).
    Summoned(Answer),
    /// Claude Code attend encore, et le curseur est resté loin d'elle (`summon::FOLLOW_AFTER`) : elle
    /// le rejoint, dans un glitch (voir [`crate::summon`]).
    Follows,
    /// Venue près du curseur (ou déjà là), elle reprend sa vie, après une attente ordinaire : Claude
    /// Code n'attend plus, ou (`long`) attend depuis [`WAIT_LONGEST`].
    Resumes { long: bool },
}

/// Elle vit sa vie : à chaque pas de la boucle, partir, ou apparaître là où elle allait. Le seul
/// endroit qui fait changer de place `Capri` et son dessin ensemble, dans l'ordre de la boucle.
#[derive(Clone, Debug)]
pub struct Roamer {
    roam: Roam,
    /// Elle change de place d'elle-même (la case « Vivre sa vie »).
    enabled: bool,
    /// « Changer de place » demandé, pas encore servi.
    asked: bool,
    /// Où elle va, pendant qu'elle s'efface pour y aller.
    trip: Option<Choice>,
    /// D'elle-même, elle ne va ni debout ni guetter avant cette heure ([`SEATED`] après sa dernière
    /// arrivée debout en bas de l'écran, [`LURK_STAY`] après sa dernière arrivée sur un côté) : sans
    /// bord, elle chercherait sinon une autre place toutes les 30 s à 2 min, toute la journée.
    floor_next: f64,
    /// Au pas précédent : on la tenait ou elle volait ; elle était posée ; elle guettait.
    was_carried: bool,
    was_perched: bool,
    was_lurking: bool,
    /// Où elle va en marchant, pendant qu'elle marche.
    walk: Option<Vec2>,
    /// Ses éclats, assise.
    fidget: Fidget,
    /// Son repos.
    nap: Nap,
    /// Sa timidité, guettant.
    shy: Shy,
    /// Combien elle est timide (le réglage « Timidité »).
    shyness: Shyness,
    /// Retirée sans autre place où ressortir : elle attend derrière son bord que le curseur
    /// s'éloigne, jusqu'à cette heure au plus.
    lying_low: Option<f64>,
    /// Le sort de la façon de ses trajets d'un bord à un autre ([`GLITCH_SEATED`]) : un hasard à
    /// part ([`WAY_SEED`]).
    ways: Rng,
    /// Ce que l'app lui a dit de Claude Code ([`Roamer::hear`]) : un appel entendu depuis le pas
    /// précédent, et si une session attend encore.
    calls: Calls,
    /// Depuis quand un appel attend d'être servi (`summon::WAITS_AT_LEAST`).
    call: Option<f64>,
    /// Où en est sa venue près du curseur.
    venue: Venue,
    /// L'heure de sa dernière arrivée près du curseur (`summon::FOLLOW_EVERY`).
    arrived: Option<f64>,
    /// Depuis quand le curseur est loin d'elle, sans interruption, pendant qu'elle attend avec lui
    /// (`summon::FOLLOW_AFTER`).
    strayed: Option<f64>,
    /// Posée à la main pendant qu'elle attend avec lui, et pas repartie depuis : l'attente finie
    /// là, elle garde ses [`BY_HAND`], comptées de son lâcher (jamais moins qu'une attente
    /// ordinaire).
    put: bool,
    /// Pour le journal seulement ([`Note`]) : rien de sa vie n'en dépend.
    watch: Watch,
}

/// Ce que son journal doit savoir de ses pas ([`Note`]) : l'appel gardé faute d'être là, et ce qui
/// la retient depuis quand. Rien de sa vie n'en dépend.
#[derive(Clone, Debug, Default)]
struct Watch {
    /// L'appel (l'heure où il a été entendu, celle de `Roamer::call`) gardé parce qu'elle n'était
    /// pas là, et depuis quand.
    kept: Option<(f64, f64)>,
    /// Ce qui la retient, depuis quand (en secondes, l'heure où elle serait partie), l'heure du
    /// dernier pas, et si c'est déjà dit.
    holding: Option<Holding>,
    /// Ce qui reste à dire.
    unanswered: Option<f64>,
    held_long: Option<Holdup>,
}

#[derive(Clone, Copy, Debug)]
struct Holding {
    why: Holdup,
    since: f64,
    last: f64,
    said: bool,
}

impl Watch {
    /// À l'instant `now`, `why` retient sa vie alors qu'elle serait partie à l'heure `next` (`None` :
    /// rien ne la retient, ou elle ne serait pas partie).
    fn hold(&mut self, why: Option<Holdup>, next: f64, now: f64) {
        if now.is_nan() {
            return;
        }
        let Some(why) = why else {
            self.holding = None;
            return;
        };
        match &mut self.holding {
            Some(holding) if holding.why == why && now - holding.last <= STEP_GAP => {
                holding.last = now;
                if !holding.said && now - holding.since >= HELD_LONG {
                    holding.said = true;
                    if why.is_said() {
                        self.held_long = Some(why);
                    }
                }
            }
            // une autre raison, ou un trou entre deux pas : elle recommence, à l'heure où elle
            // serait partie (pas avant)
            _ => self.holding = Some(Holding { why, since: next.max(now), last: now, said: false }),
        }
    }
}

/// Sa timidité (voir le module) : depuis quand le curseur est près d'elle, si elle le laisse
/// approcher, et ses dernières dérobades.
#[derive(Clone, Debug, Default)]
struct Shy {
    /// Depuis quand le curseur est près de ce qui se voit d'elle, sans être dessus.
    near_since: Option<f64>,
    /// Le curseur a été sur elle, ou s'est approché quand elle ne pouvait pas être timide (elle
    /// avait à dire ou à montrer, ou s'était déjà assez dérobée pour son niveau) : elle le laisse faire tant
    /// qu'il ne s'éloigne pas.
    allowed: bool,
    /// Combien de dérobades de suite, et l'heure de la dernière.
    streak: u32,
    last: Option<f64>,
}

impl Shy {
    /// S'est-elle dérobée autant de fois de suite que son niveau le permet, la dernière il y a moins
    /// de la trêve de ce niveau ([`Shyness::dodges`], [`Shyness::tame`]) ?
    fn tame(&self, now: f64, shyness: Shyness) -> bool {
        self.streak >= shyness.dodges() && self.last.is_some_and(|at| now - at < shyness.tame())
    }
}

/// Quand elle se repose (voir le module) : un hasard à part ([`NAP_SEED`]), depuis quand elle est
/// tranquille, assise, allongée ou endormie debout, et son repos au pas précédent.
#[derive(Clone, Debug)]
struct Nap {
    rng: Rng,
    /// Tranquille depuis un moment : quand elle s'allongera (assise), quand elle s'endormira
    /// (debout). `None` : on vient de s'occuper d'elle.
    quiet: Option<Quiet>,
    /// Assise (là, posée, dessinée sur son bord, éveillée) depuis cette heure.
    seated_since: Option<f64>,
    /// Allongée : quand elle s'endort (une fois tranquille), quand elle se rassoit, et jamais
    /// après `cap`.
    lain: Option<Lain>,
    /// Endormie debout : quand elle se réveille.
    dozing_until: Option<f64>,
    /// Son repos au pas précédent.
    last: Rest,
}

#[derive(Clone, Copy, Debug)]
struct Quiet {
    lie: f64,
    doze: f64,
}

#[derive(Clone, Copy, Debug)]
struct Lain {
    sleep_at: Option<f64>,
    up_at: f64,
    cap: f64,
}

impl Nap {
    /// Tranquille à partir de l'instant `now` : ses seuils tirés.
    fn quiet_from(&mut self, now: f64) {
        let lie = now + LIE_AFTER.pick(&mut self.rng);
        let doze = now + STAND_DOZE_AFTER.pick(&mut self.rng);
        self.quiet = Some(Quiet { lie, doze });
    }
}

/// Quand elle a un éclat, assise : un hasard à part ([`FIDGET_SEED`]), l'heure du prochain, et si
/// elle était assise au pas précédent (s'asseoir remet l'attente à zéro).
#[derive(Clone, Debug)]
struct Fidget {
    rng: Rng,
    next: f64,
    seated: bool,
}

impl Roamer {
    /// Lancée à l'instant `now` (secondes de l'horloge de l'appelant). `enabled` : elle change de
    /// place d'elle-même ; sinon seulement sur un geste.
    pub fn new(seed: u64, now: f64, enabled: bool) -> Self {
        Self {
            roam: Roam::new(seed, now),
            enabled,
            asked: false,
            trip: None,
            floor_next: now,
            was_carried: false,
            was_perched: false,
            was_lurking: false,
            walk: None,
            fidget: Fidget { rng: Rng::new(seed ^ FIDGET_SEED), next: now, seated: false },
            nap: Nap {
                rng: Rng::new(seed ^ NAP_SEED),
                quiet: None,
                seated_since: None,
                lain: None,
                dozing_until: None,
                last: Rest::Awake,
            },
            shy: Shy::default(),
            shyness: Shyness::default(),
            lying_low: None,
            ways: Rng::new(seed ^ WAY_SEED),
            calls: Calls::default(),
            call: None,
            venue: Venue::Idle,
            arrived: None,
            strayed: None,
            put: false,
            watch: Watch::default(),
        }
    }

    /// Ce que son journal doit dire depuis le dernier relevé ([`Note`]), rendu une seule fois. Rien
    /// de sa vie n'en dépend.
    pub fn take_notes(&mut self) -> Vec<Note> {
        let unanswered = self.watch.unanswered.take().map(|kept| Note::Unanswered { kept });
        let held = self.watch.held_long.take().map(Note::HeldLong);
        unanswered.into_iter().chain(held).collect()
    }

    /// Retirée sans autre place où ressortir, attend-elle derrière son bord que le curseur
    /// s'éloigne ([`LIE_LOW`] au plus) ? Elle est alors entre deux places sans être déplacée.
    pub fn is_lying_low(&self) -> bool {
        self.lying_low.is_some()
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Combien elle est timide.
    pub fn shyness(&self) -> Shyness {
        self.shyness
    }

    /// Change sa timidité ; vaut dès le pas suivant. Ses dérobades déjà faites comptent encore pour
    /// le nouveau niveau (une suite de deux, passée farouche, en permet une troisième) ; un curseur
    /// déjà près d'elle recommence son attente de [`STARTLE`].
    pub fn set_shyness(&mut self, shyness: Shyness) {
        if shyness != self.shyness {
            self.shy.near_since = None;
        }
        self.shyness = shyness;
    }

    /// Le lui permettre, ou le lui interdire (une place déjà en chemin est atteinte). Permise de
    /// nouveau, elle repart bientôt ([`FIRST`]).
    pub fn set_enabled(&mut self, enabled: bool, now: f64) {
        if enabled && !self.enabled {
            self.roam.stay(now, Stay::Start);
        }
        // décochée : elle ne vient plus, et n'attend plus avec lui (elle ne part de toute façon plus
        // d'elle-même)
        if !enabled {
            self.calls.called = false;
            self.call = None;
            self.venue = Venue::Idle;
            self.strayed = None;
        }
        self.enabled = enabled;
    }

    /// Ce que l'app lui dit de Claude Code, à chaque pas, avant [`Roamer::step`] (voir
    /// [`crate::summon`]) : un appel (celui qui attendait d'être servi garde son heure : le délai
    /// court depuis le premier) ; si une session attend encore remplace ce qui était dit.
    pub fn hear(&mut self, calls: Calls) {
        self.calls.called |= calls.called;
        self.calls.waiting = calls.waiting;
    }

    /// Où en est sa venue près du curseur.
    pub fn venue(&self) -> Venue {
        self.venue
    }

    /// « Changer de place » : au prochain pas, elle part si rien ne l'en empêche (endormie ou
    /// allongée, elle se réveille et part). On s'occupe d'elle : elle n'est plus tranquille.
    pub fn ask(&mut self) {
        self.asked = true;
        self.nap.quiet = None;
    }

    /// On vient de la montrer, à l'instant `now` : elle reste un moment là où elle réapparaît,
    /// comme arrivée d'elle-même, et jamais moins que ce qu'elle attendait déjà (posée à la main
    /// juste avant d'être cachée, elle garde ses 5 minutes). Un « Changer de place » demandé
    /// pendant qu'elle était cachée est oublié.
    pub fn came_back(&mut self, now: f64, capri: &Capri) {
        self.asked = false;
        // cachée pendant qu'elle attendait avec lui : elle ne revient pas tant qu'il attend ; en
        // chemin vers lui, son trajet est oublié ; un appel arrivé pendant ce temps aussi
        self.calls.called = false;
        self.call = None;
        // cachée, aucun pas : ce qui la retenait avant ne compte plus (un appel gardé et oublié
        // ici se dit au pas suivant)
        self.watch.holding = None;
        self.venue = match self.venue {
            Venue::Staying { .. } => Venue::Dismissed { until: now + WAIT_LONGEST },
            Venue::Dismissed { until } => Venue::Dismissed { until },
            Venue::Idle | Venue::Coming { .. } => Venue::Idle,
        };
        self.strayed = None;
        // on vient de la montrer : elle n'est plus tranquille
        self.nap.quiet = None;
        // cachée en marchant : sa marche s'est arrêtée là, ce n'est pas une arrivée
        self.walk = None;
        let why = staying(capri);
        // revenir ne raccourcit jamais une attente en cours (posée à la main, par exemple)
        let waiting = self.roam.next;
        self.roam.stay(now, why);
        self.roam.next = self.roam.next.max(waiting);
    }

    /// L'heure de son prochain départ d'elle-même.
    pub fn next(&self) -> f64 {
        self.roam.next()
    }

    /// Où elle va, pendant qu'elle s'efface pour y aller.
    pub fn heading(&self) -> Option<Choice> {
        self.trip
    }

    /// Où elle va, pendant qu'elle y marche.
    pub fn walking_to(&self) -> Option<Vec2> {
        self.walk
    }

    /// Un pas, à l'instant `now` et à l'image d'animation `frame` : après `Look::update`, dans
    /// l'ordre de la boucle. Effacée pour changer de place, elle est déplacée et apparaît là-bas ;
    /// en marche, elle arrive, ou s'arrête si on lui parle ; sinon, s'il est temps (ou qu'on le lui
    /// demande) et que rien ne la retient, elle choisit où aller (la seule lecture des fenêtres
    /// qu'elle demande, [`World::seen`]) et commence à s'effacer, ou à marcher. Si rien de cela,
    /// assise, peut-être un éclat.
    pub fn step(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        busy: Busy,
        now: f64,
        frame: u64,
    ) -> Vec<Event> {
        // un appel entendu : il attend d'être servi depuis maintenant (ou depuis le premier) ; plus
        // personne n'attend, il est oublié, quoi qu'elle fasse à ce pas (en marche comprise : sinon un
        // appel d'une attente finie serait servi au début de la suivante)
        if !now.is_nan() && std::mem::take(&mut self.calls.called) {
            self.call.get_or_insert(now);
        }
        if !self.calls.waiting {
            self.call = None;
        }
        // pour le journal : l'heure où elle serait partie, avant que ce pas ne la recule
        let next = self.roam.next;
        let mut events = self.decide(look, capri, world, busy, now, frame);
        if events.is_empty() && self.fidgets(look, capri, busy, now, frame) {
            events.push(Event::Fidgeted);
        }
        // son repos est suivi à chaque pas ; il ne commence ni ne finit que si rien d'autre ne
        // s'est passé à ce pas. Son repos arrêté sans qu'on s'occupe d'elle (`Event::Unsettled`) l'a
        // été par son dessin, avant ce pas : il se dit en premier
        let quiet = events.is_empty();
        match self.rests(look, capri, busy, now, frame, quiet) {
            Some(event @ Event::Unsettled { .. }) => events.insert(0, event),
            Some(event) => events.push(event),
            None => {}
        }
        self.notes(look, capri, busy, &events, next, now);
        events
    }

    /// Ce que son journal doit savoir de ce pas ([`Note`]), d'après ce que ce pas a laissé : rien n'y
    /// est changé que pour le journal. Un appel gardé faute d'être là, qui n'attend plus sans avoir
    /// eu de réponse à ce pas ; et ce qui la retient, si elle serait partie (`next` : l'heure de son
    /// départ au début du pas ; tant que quelque chose la retient, il recule jusqu'à [`PATIENCE`]
    /// devant elle, d'où la marge).
    fn notes(&mut self, look: &Look, capri: &Capri, busy: Busy, events: &[Event], next: f64, now: f64) {
        if let Some((call, kept)) = self.watch.kept
            && self.call != Some(call)
        {
            self.watch.kept = None;
            if !events.iter().any(|event| matches!(event, Event::Summoned(_))) {
                self.watch.unanswered = Some(now - kept);
            }
        }
        let why = if !self.enabled || now + PATIENCE < next {
            None
        } else if matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. }) {
            Some(Holdup::Held(Hold::Carried))
        } else if !look.is_here() {
            Some(Holdup::Held(Hold::Away))
        } else if self.walk.is_some() {
            Some(Holdup::Held(Hold::Walking))
        } else if busy.talking {
            Some(Holdup::Held(Hold::Talking))
        } else if look.is_grooving() {
            Some(Holdup::Held(Hold::Music))
        // son repos et son attente près du curseur la retiennent longtemps de toute façon : avant le
        // curseur sur elle, qui n'y ajoute rien (posé sur elle allongée, il ne la retient pas)
        } else if look.is_resting() {
            Some(Holdup::Resting)
        } else if self.venue.holds() {
            Some(Holdup::Beside)
        } else if look.gesture().is_some() {
            Some(Holdup::Gesture)
        } else if busy.hovered {
            Some(Holdup::Hovered)
        } else {
            None
        };
        self.watch.hold(why, next, now);
    }

    /// Son repos, à ce pas (voir le module) : depuis quand elle est tranquille, et, si `act` (rien
    /// d'autre ne s'est passé à ce pas), s'allonger, s'endormir, se rasseoir, se réveiller.
    fn rests(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        busy: Busy,
        now: f64,
        frame: u64,
        act: bool,
    ) -> Option<Event> {
        // un instant qui n'est pas un nombre ne fait rien
        if now.is_nan() {
            return None;
        }
        let carried = matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. });
        // ce qui compte comme s'occuper d'elle : ses propres trajets et ses éclats, non ; la musique
        // n'est dite que posée (debout, elle ne change rien)
        let attended =
            look.take_attention() || busy.talking || carried || look.hears_music() || look.is_grooving();
        let unsettled = look.take_unsettled();
        if attended {
            self.nap.quiet = None;
        } else if self.nap.quiet.is_none() {
            self.nap.quiet_from(now);
        }
        let rest = look.rest();
        let was = std::mem::replace(&mut self.nap.last, rest);
        let seated =
            rest == Rest::Awake && look.is_here() && capri.perched().is_some() && look.is_seated(capri);
        if !seated {
            self.nap.seated_since = None;
        } else if self.nap.seated_since.is_none() {
            self.nap.seated_since = Some(now);
        }
        // réveillée par quelqu'un (quand c'est sa vie qui la réveille, elle le retient tout de suite ;
        // la place partie, ou plus posée, ce n'est pas un réveil : `Look::take_unsettled`)
        let woken =
            unsettled.is_none() && matches!(was, Rest::Asleep { .. }) && !matches!(rest, Rest::Asleep { .. });
        match rest {
            Rest::Lying | Rest::Asleep { lying: true } => {
                self.nap.dozing_until = None;
                let asleep = rest != Rest::Lying;
                let mut lain = match self.nap.lain {
                    Some(lain) => lain,
                    None => {
                        let up_at = now + UP_AWAKE.pick(&mut self.nap.rng);
                        Lain { sleep_at: None, up_at, cap: now + LIE_LONGEST }
                    }
                };
                let mut event = None;
                if woken {
                    lain.up_at = (now + UP_AWAKE.pick(&mut self.nap.rng)).min(lain.cap);
                    lain.sleep_at = None;
                    event = Some(Event::WakesUp { lying: true, woken: true });
                }
                // le moment de se rasseoir (endormie, elle se réveille d'abord)
                if act && event.is_none() && now >= lain.up_at.min(lain.cap) {
                    if asleep {
                        look.rouse(capri, frame);
                    }
                    if look.sit_up(capri, frame) {
                        self.nap.lain = None;
                        self.nap.last = look.rest();
                        self.nap.quiet_from(now);
                        // rassise, elle reste là une attente ordinaire avant de reprendre sa vie
                        self.roam.stay(now, Stay::Seated);
                        return Some(Event::SitsUp { asleep });
                    }
                }
                if !asleep && look.rest() == Rest::Lying {
                    if attended {
                        lain.sleep_at = None;
                    } else if lain.sleep_at.is_none() {
                        lain.sleep_at = Some(now + DOZE_AFTER.pick(&mut self.nap.rng));
                    }
                    let due = lain.sleep_at.is_some_and(|at| now >= at);
                    if act && event.is_none() && self.enabled && due && look.doze(capri, frame) {
                        lain.up_at = (now + UP_ASLEEP.pick(&mut self.nap.rng)).min(lain.cap);
                        self.nap.last = look.rest();
                        event = Some(Event::FallsAsleep { lying: true });
                    }
                }
                self.nap.lain = Some(lain);
                event
            }
            Rest::Asleep { lying: false } => {
                self.nap.lain = None;
                let until = match self.nap.dozing_until {
                    Some(until) => until,
                    None => now + UP_ASLEEP.pick(&mut self.nap.rng),
                };
                self.nap.dozing_until = Some(until);
                if act && now >= until && look.rouse(capri, frame) {
                    self.nap.dozing_until = None;
                    self.nap.last = look.rest();
                    self.nap.quiet_from(now);
                    return Some(Event::WakesUp { lying: false, woken: false });
                }
                None
            }
            Rest::Waking => {
                self.nap.lain = None;
                self.nap.dozing_until = None;
                woken.then_some(Event::WakesUp { lying: false, woken: true })
            }
            Rest::Awake => {
                self.nap.lain = None;
                self.nap.dozing_until = None;
                // son repos allongée s'est arrêté de lui-même : sans la place, elle s'est rassise, et
                // reste là une attente ordinaire ; plus posée, `decide` a compté un bord perdu
                if let Some((why, asleep)) = unsettled {
                    if why != Unsettled::LedgeGone {
                        self.roam.stay(now, Stay::Seated);
                    }
                    return Some(Event::Unsettled { why, asleep });
                }
                // réveillée debout (d'elle-même ou non), là : une attente ordinaire, debout ; tenue,
                // en chemin, ce qui suit en décide
                let here = look.is_here() && !look.is_traveling() && self.trip.is_none();
                if matches!(was, Rest::Asleep { lying: false } | Rest::Waking) && !carried && here {
                    self.roam.stay(now, Stay::Standing);
                }
                if woken {
                    return Some(Event::WakesUp { lying: was == Rest::Asleep { lying: true }, woken: true });
                }
                if !act || !self.enabled || self.trip.is_some() || self.walk.is_some() {
                    return None;
                }
                let quiet = self.nap.quiet?;
                if !look.is_here() || look.gesture().is_some() {
                    return None;
                }
                // assise depuis un moment, tranquille : elle s'allonge (ses planches pas encore
                // là, elle en a envie, et attend assise)
                if self.nap.seated_since.is_some_and(|since| now >= since + PATIENCE) && now >= quiet.lie {
                    if look.lie_down(capri, frame) {
                        self.nap.last = look.rest();
                        return Some(Event::LiesDown);
                    }
                    return None;
                }
                // debout, immobile et tranquille : elle s'endort debout
                if !seated
                    && capri.stance() == Stance::Floating
                    && now >= quiet.doze
                    && look.doze(capri, frame)
                {
                    self.nap.dozing_until = Some(now + UP_ASLEEP.pick(&mut self.nap.rng));
                    self.nap.last = look.rest();
                    return Some(Event::FallsAsleep { lying: false });
                }
                None
            }
        }
    }

    /// Assise et libre, un éclat s'il est temps ; voir le module.
    fn fidgets(&mut self, look: &mut Look, capri: &mut Capri, busy: Busy, now: f64, frame: u64) -> bool {
        let seated = self.enabled && look.is_seated(capri) && capri.perched().is_some() && !look.is_away();
        if !seated {
            self.fidget.seated = false;
            return false;
        }
        if !std::mem::replace(&mut self.fidget.seated, true) {
            // elle vient de s'asseoir (ou de se remettre à vivre sa vie) : l'attente commence
            self.fidget.next = now + FIDGET.pick(&mut self.fidget.rng);
            return false;
        }
        let held = !look.is_here() || busy.talking || look.is_grooving() || look.gesture().is_some();
        if held || self.trip.is_some() {
            self.fidget.next = self.fidget.next.max(now + PATIENCE);
            return false;
        }
        // un instant qui n'est pas un nombre ne fait rien
        if now.is_nan() || now < self.fidget.next {
            return false;
        }
        if look.fidget(capri, frame) {
            self.fidget.next = now + FIDGET.pick(&mut self.fidget.rng);
            true
        } else {
            // la musique, ou sans la planche : plus tard
            self.fidget.next = now + PATIENCE;
            false
        }
    }

    /// Ce qui peut la faire changer de place à ce pas (voir [`Roamer::step`]) : d'abord, si elle
    /// attendait avec Claude Code, la fin de cette attente ; puis sa vie.
    fn decide(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        busy: Busy,
        now: f64,
        frame: u64,
    ) -> Vec<Event> {
        let mut events: Vec<Event> = self.released(look, capri, now).into_iter().collect();
        events.extend(self.life(look, capri, world, busy, now, frame));
        events
    }

    /// Sa venue près du curseur, à ce pas, avant tout le reste : cachée pendant qu'elle attendait
    /// avec lui, elle ne revient pas tant qu'il attend (prise ou lancée, elle attend toujours avec
    /// lui : son lâcher est une arrivée, voir [`Roamer::life`]) ; Claude Code n'attend plus, ou
    /// depuis [`WAIT_LONGEST`], elle reprend sa vie après une attente ordinaire ; un trajet vers lui
    /// abandonné (cachée en chemin, on lui a parlé) est oublié.
    fn released(&mut self, look: &Look, capri: &Capri, now: f64) -> Option<Event> {
        let waiting = self.calls.waiting;
        // posée à la main : seulement tant qu'elle attend avec lui, là où on l'a posée
        self.put &= matches!(self.venue, Venue::Staying { .. });
        match self.venue {
            Venue::Coming { .. } | Venue::Staying { .. } if !self.enabled => self.venue = Venue::Idle,
            Venue::Coming { .. } if self.trip.is_none() => self.venue = Venue::Idle,
            // tenue ou en vol, elle attend toujours avec lui (elle ne le suit pas tant qu'on la porte :
            // `Roamer::follow`) ; seule cachée, elle est écartée
            Venue::Staying { .. } if look.is_hidden() => {
                self.venue = Venue::Dismissed { until: now + WAIT_LONGEST };
            }
            // un instant qui n'est pas un nombre ne fait rien
            Venue::Staying { until } if !now.is_nan() && (!waiting || now >= until) => {
                self.venue = Venue::Idle;
                // elle reste une attente ordinaire, là où elle est (en train d'y apparaître compris) ;
                // tenue, cachée, en chemin, ce qui suit en décide ; posée là à la main pendant cette
                // attente et pas repartie depuis, la fin de l'attente ne raccourcit pas ses cinq
                // minutes, comptées de son lâcher (`BY_HAND`), et ne lui laisse jamais moins qu'une
                // attente ordinaire
                let put = std::mem::take(&mut self.put);
                if !look.is_traveling() && self.trip.is_none() {
                    let by_hand = self.roam.next;
                    self.roam.stay(now, staying(capri));
                    if put {
                        self.roam.next = self.roam.next.max(by_hand);
                    }
                }
                return Some(Event::Resumes { long: waiting });
            }
            // l'attente finie, ou bien plus tard (une session qui attend sans fin) : elle peut revenir
            Venue::Dismissed { until } if !waiting || now >= until => self.venue = Venue::Idle,
            Venue::Idle | Venue::Coming { .. } | Venue::Staying { .. } | Venue::Dismissed { .. } => {}
        }
        None
    }

    /// Sa vie, à ce pas (voir [`Roamer::decide`]).
    fn life(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        busy: Busy,
        now: f64,
        frame: u64,
    ) -> Vec<Event> {
        // en marche : elle arrive, ou s'arrête si on lui parle ; « Changer de place » attend
        if self.walk.is_some() {
            if look.is_walking(capri) {
                if busy.talking {
                    look.halt(capri);
                    self.walk = None;
                    self.roam.stay(now, Stay::Standing);
                    return vec![Event::Halted];
                }
                if std::mem::take(&mut self.asked) {
                    return vec![Event::Refused(Hold::Walking)];
                }
                return Vec::new();
            }
            self.walk = None;
            // arrivée, ou arrêtée par le bord de l'écran ou une nouvelle taille : c'est une arrivée
            // debout, et elle s'y repose ; attrapée, ou cachée, en chemin : la suite, comme d'habitude
            let carried = matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. });
            if !carried && look.is_here() {
                return vec![self.walked(now)];
            }
        }
        // on lui parle pendant qu'elle s'efface pour partir (le champ de saisie, ou le micro, s'est
        // ouvert là où elle est) : elle revient sur ses pas, et n'ira pas plus loin
        if look.is_traveling() && busy.talking {
            look.turn_back(capri, frame);
            self.trip = None;
            self.lying_low = None;
            self.roam.stay(now, staying(capri));
            return vec![Event::TurnedBack];
        }
        if look.is_between() {
            // retirée sans autre place, elle attend que le curseur s'éloigne
            if self.lies_low(look, &*world, busy, now) {
                return Vec::new();
            }
            return self.arrive(look, capri, world, now, frame);
        }
        // cachée en chemin, ou attrapée en se retirant : elle n'ira pas plus loin
        if !look.is_traveling() {
            self.trip = None;
            self.lying_low = None;
        }
        // guetter est de sa vie : sa case décochée, elle ne guette plus (debout, là où elle est), et
        // c'est un geste de l'utilisateur, pas un côté perdu
        if !self.enabled && capri.lurking().is_some() && look.is_here() {
            capri.take_off();
            self.was_lurking = false;
            self.roam.stay(now, Stay::ByHand);
        }
        let carried = matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. });
        let perched = capri.perched().is_some();
        let lurking = capri.lurking().is_some();
        let was_carried = std::mem::replace(&mut self.was_carried, carried);
        let was_perched = std::mem::replace(&mut self.was_perched, perched);
        let was_lurking = std::mem::replace(&mut self.was_lurking, lurking);
        let left = (was_perched && !perched) || (was_lurking && !lurking);
        // une intro qu'elle joue l'a ôtée de son bord ou de son côté (« Voir une intro ») : ce n'est pas
        // un bord perdu ; revenue à sa place, l'intro finie, elle attend comme d'habitude
        // (`Roamer::came_back`)
        if was_carried && !carried {
            self.roam.stay(now, Stay::ByHand);
            // posée (ou retombée) pendant qu'elle attend avec lui : c'est une arrivée près du curseur.
            // Elle reste là au moins `summon::FOLLOW_EVERY`, et le compte du curseur loin d'elle part
            // d'ici ; puis elle le rejoint comme d'habitude (`Roamer::follow`). Notre interprétation de
            // « qu'elle recommence à me suivre » (l'utilisateur, le 9 décembre 2026, sans délai donné) :
            // ce délai est le nôtre.
            if matches!(self.venue, Venue::Staying { .. }) {
                self.arrived = Some(now);
                self.strayed = None;
                self.put = true;
            }
        } else if left && !carried && !look.is_traveling() && !look.is_performing() {
            self.roam.stay(now, Stay::Lost);
            // son côté parti sous elle : elle se choisit vite une autre place, debout ou sur un
            // autre côté compris, sans l'attente d'après une arrivée
            if was_lurking {
                self.floor_next = now;
            }
        }
        let hold = if carried {
            Some(Hold::Carried)
        } else if !look.is_here() {
            Some(Hold::Away)
        } else if busy.talking {
            Some(Hold::Talking)
        } else if look.is_grooving() {
            Some(Hold::Music)
        } else {
            None
        };
        // guettant, le curseur près d'elle : suivi à chaque pas, même si autre chose passe avant (le
        // glitch d'une erreur qui passe sur elle compris : depuis quand le curseur est là ne doit pas
        // dater d'avant lui)
        let startled = self.startled(look, capri, world.cursor(), busy, now);
        // à côté de lui pendant que Claude Code attend : depuis quand le curseur est loin d'elle,
        // suivi à chaque pas de même (un geste ne remet pas le compte à zéro)
        self.stray(look, capri, &*world, now);
        // un geste en cours retient ses départs le temps qu'il finisse (quelques secondes au plus),
        // sans reculer le prochain ni oublier une demande : elle part juste après
        if hold.is_none() && look.gesture().is_some() {
            return Vec::new();
        }
        if std::mem::take(&mut self.asked) {
            return match hold {
                Some(hold) => vec![Event::Refused(hold)],
                None => {
                    // c'est l'utilisateur qui l'envoie ailleurs : elle ne revient pas près du curseur
                    // tant que Claude Code attend, et un appel en attente (arrivé au même pas compris)
                    // est oublié
                    self.call = None;
                    if matches!(self.venue, Venue::Staying { .. }) {
                        self.venue = Venue::Dismissed { until: now + WAIT_LONGEST };
                    }
                    self.leave(look, capri, world, now, frame, true)
                }
            };
        }
        // Claude Code attend l'utilisateur : elle vient près du curseur (sa vie décochée, non)
        if let Some(events) = self.answer(look, capri, world, hold, now, frame) {
            return events;
        }
        if !self.enabled {
            return Vec::new();
        }
        // il attend encore, et le curseur s'est éloigné d'elle : elle le rejoint
        if let Some(events) = self.follow(look, capri, world, hold, now, frame) {
            return events;
        }
        // à côté de lui tant qu'il attend (appelée compris), elle ne se dérobe pas
        if startled && !self.venue.holds() && self.call.is_none() {
            return self.dodge(look, capri, world, now, frame);
        }
        // allongée, endormie, ou en train de se réveiller, ou à côté du curseur tant que Claude Code
        // attend : elle ne part pas d'elle-même
        let free = hold.is_none() && !busy.hovered && !look.is_resting() && !self.venue.holds();
        if self.roam.due(now, free) { self.leave(look, capri, world, now, frame, false) } else { Vec::new() }
    }

    /// Un appel de Claude Code pas encore servi, à ce pas (voir [`crate::summon`]) : `None` s'il n'y en
    /// a pas, s'il n'a pas encore `summon::WAITS_AT_LEAST`, ou s'il attend qu'elle soit là (en chemin,
    /// en train d'apparaître : un instant ; un geste ou sa marche ne laissent pas arriver jusqu'ici) ;
    /// sinon ce qu'elle en fait. Sa vie décochée, ou retenue (`hold` : tenue, on se parle, cachée, une
    /// intro, ou effacée pour en voir une), elle ne vient pas ; la musique, elle, ne la retient pas.
    /// L'attente finie avant qu'il soit servi, l'appel est oublié.
    fn answer(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        hold: Option<Hold>,
        now: f64,
        frame: u64,
    ) -> Option<Vec<Event>> {
        let since = self.call?;
        if now.is_nan() {
            return None;
        }
        // l'attente finie avant d'être servi : oublié, elle ne bouge pas
        if !self.calls.waiting {
            self.call = None;
            return None;
        }
        // pas encore sûr qu'il attende : l'appel attend, le délai court
        if now < since + summon::WAITS_AT_LEAST {
            return None;
        }
        if !self.enabled {
            self.call = None;
            return Some(vec![Event::Summoned(Answer::Off)]);
        }
        match hold {
            // en chemin, en train d'apparaître : un instant (cachée, ou pour une intro, non)
            Some(Hold::Away) if !look.is_hidden() && !look.is_performing() && !look.is_bowing_out() => {
                // pour le journal : gardé faute d'être là, depuis maintenant (`Note::Unanswered`)
                if self.watch.kept.is_none_or(|(call, _)| call != since) {
                    self.watch.kept = Some((since, now));
                }
                return None;
            }
            Some(Hold::Music) | None => {}
            Some(hold) => {
                self.call = None;
                return Some(vec![Event::Summoned(Answer::Held(hold))]);
            }
        }
        self.call = None;
        let answer = self.come(look, capri, world, now, frame);
        let mut events = vec![Event::Summoned(answer)];
        // partie d'un coup (à force nulle) : elle apparaît près de lui tout de suite
        if answer == Answer::Comes && look.is_between() {
            events.extend(self.arrive(look, capri, world, now, frame));
        }
        Some(events)
    }

    /// Elle est libre, et Claude Code l'appelle : déjà près du curseur, elle reste ; arrivée près de
    /// lui il y a moins de `summon::FOLLOW_EVERY`, elle attend avec lui là où elle est (elle le
    /// rejoindra comme quand elle le suit) ; sinon elle s'en va vers lui (`summon::beside`), dans un
    /// glitch. Cachée ou envoyée ailleurs pendant cette attente, ou sans place à côté de lui, elle
    /// reste (posée à la main, elle attend toujours avec lui : un appel juste après rend
    /// [`Answer::Again`] ou [`Answer::Near`]). Elle
    /// attend avec lui au plus `WAIT_LONGEST` après sa première réponse de cette attente : un autre
    /// appel ne le prolonge pas.
    fn come(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        now: f64,
        frame: u64,
    ) -> Answer {
        let until = match self.venue {
            Venue::Dismissed { .. } => return Answer::Dismissed,
            Venue::Staying { until } | Venue::Coming { until } => until,
            Venue::Idle => now + WAIT_LONGEST,
        };
        // le curseur inconnu, ou sur un autre écran : elle ne vient pas (ni n'y reste)
        let Some(cursor) = world.cursor().filter(|&cursor| summon::on_screen(cursor, world.screen())) else {
            return Answer::NoRoom;
        };
        let height = look.stature().height;
        if summon::near(look.visible(capri), cursor, height) {
            self.venue = Venue::Staying { until };
            return Answer::Near;
        }
        if !summon::may_arrive(self.arrived, now) {
            self.venue = Venue::Staying { until };
            return Answer::Again;
        }
        self.head_beside(look, capri, world, cursor, until, frame)
    }

    /// Elle s'en va se tenir à côté du curseur `cursor` (`summon::beside`), dans un glitch, pour
    /// attendre avec lui jusqu'à `until` au plus : [`Answer::Comes`] ; sinon elle reste, faute de place
    /// à côté de lui ([`Answer::NoRoom`]) ou parce qu'elle ne peut pas partir (`Hold::Away`).
    fn head_beside(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &dyn World,
        cursor: Vec2,
        until: f64,
        frame: u64,
    ) -> Answer {
        let Some(feet) = self.beside(look, world, cursor) else { return Answer::NoRoom };
        if !look.travel(capri, frame, Way::Glitch) {
            return Answer::Held(Hold::Away);
        }
        self.walk = None;
        self.lying_low = None;
        self.strayed = None;
        // elle quitte la place où on l'avait posée
        self.put = false;
        self.trip = Some(Choice::Floor(feet));
        self.venue = Venue::Coming { until };
        Answer::Comes
    }

    /// Depuis quand le curseur est loin d'elle (au-delà de `summon::NEAR` de ce qui se voit d'elle,
    /// sur son écran) pendant qu'elle attend avec lui, là ; oublié dès qu'il revient près d'elle,
    /// quitte son écran ou n'est plus connu, qu'elle n'est plus là, ou qu'elle n'attend plus avec lui.
    /// Seulement la place du curseur que chaque pas lit déjà.
    fn stray(&mut self, look: &Look, capri: &Capri, world: &dyn World, now: f64) {
        let far = matches!(self.venue, Venue::Staying { .. })
            && look.is_here()
            && !now.is_nan()
            && world.cursor().is_some_and(|cursor| {
                summon::on_screen(cursor, world.screen())
                    && !summon::near(look.visible(capri), cursor, look.stature().height)
            });
        if far {
            self.strayed.get_or_insert(now);
        } else {
            self.strayed = None;
        }
    }

    /// Elle attend avec lui, et le curseur est resté loin d'elle (`summon::may_follow`) : elle le
    /// rejoint, dans un glitch, sans prolonger son attente avec lui. Pas retenue (`hold` : tenue,
    /// on se parle, cachée ; la musique, non, comme pour un appel), ni allongée ou endormie ; sans
    /// place à côté de lui, elle reste où elle est, et le rejoindra quand il y en aura. `None` : rien
    /// à faire à ce pas.
    fn follow(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        hold: Option<Hold>,
        now: f64,
        frame: u64,
    ) -> Option<Vec<Event>> {
        let Venue::Staying { until } = self.venue else { return None };
        if !summon::may_follow(self.strayed, self.arrived, now)
            || !matches!(hold, None | Some(Hold::Music))
            || look.is_resting()
        {
            return None;
        }
        let cursor = world.cursor()?;
        if self.head_beside(look, capri, world, cursor, until, frame) != Answer::Comes {
            return None;
        }
        let mut events = vec![Event::Follows];
        // partie d'un coup (à force nulle) : elle apparaît près de lui tout de suite
        if look.is_between() {
            events.extend(self.arrive(look, capri, world, now, frame));
        }
        Some(events)
    }

    /// Où se tenir à côté du curseur `cursor` (`summon::beside`), debout, entière, dans la part libre
    /// de l'écran.
    fn beside(&self, look: &Look, world: &dyn World, cursor: Vec2) -> Option<Vec2> {
        let height = look.stature().height;
        let standing = Stature::standing(look.standing_size(), look.standing_feet(), height);
        let area = perch::edge_area(world.screen(), world.work_area(), height);
        summon::beside(cursor, standing, area, world.screen())
    }

    /// L'utilisateur vient d'agir sur elle à l'instant `now` (sa taille, la case « S'asseoir sur
    /// les fenêtres ») ; `capri` : où elle en est après.
    /// Si cela lui a fait quitter son bord, c'est un geste, pas un bord perdu : elle reste là
    /// comme posée à la main ([`BY_HAND`]). Seul un bord parti sous elle (sa fenêtre fermée,
    /// déplacée hors de portée, recouverte) vaut [`LOST`].
    pub fn touched(&mut self, now: f64, capri: &Capri) {
        self.nap.quiet = None;
        let (perched, lurking) = (capri.perched().is_some(), capri.lurking().is_some());
        let off_ledge = std::mem::replace(&mut self.was_perched, perched) && !perched;
        let off_flank = std::mem::replace(&mut self.was_lurking, lurking) && !lurking;
        if off_ledge || off_flank {
            self.roam.stay(now, Stay::ByHand);
        }
    }

    /// Sa timidité, à ce pas (voir le module) : où est le curseur par rapport à ce qui se voit
    /// d'elle (`Look::visible`), et s'il est temps de se dérober. Seulement guettant, là, sa vie
    /// cochée.
    fn startled(&mut self, look: &Look, capri: &Capri, cursor: Option<Vec2>, busy: Busy, now: f64) -> bool {
        let shy = &mut self.shy;
        let shyness = self.shyness;
        // sans timidité, rien ne la fait se retirer
        if shyness == Shyness::Off
            || !self.enabled
            || capri.lurking().is_none()
            || !look.is_here()
            || now.is_nan()
        {
            shy.near_since = None;
            shy.allowed = false;
            return false;
        }
        // un curseur qu'on ne connaît pas est loin
        let Some(cursor) = cursor else {
            shy.near_since = None;
            shy.allowed = false;
            return false;
        };
        let gap = gap_to(look.visible(capri), cursor);
        // sur ce qui se voit d'elle : elle se laisse faire, tant qu'il ne s'éloigne pas
        if busy.hovered || gap <= 0.0 {
            shy.allowed = true;
            shy.near_since = None;
            return false;
        }
        // loin d'elle (un écart qui n'est pas un nombre compris) : ce qu'elle laissait faire est oublié
        let near = gap < SHY * look.stature().height;
        if !near {
            shy.allowed = false;
            shy.near_since = None;
            return false;
        }
        // près d'elle, quand elle a à dire ou à montrer, s'est déjà assez dérobée, ou attend avec lui
        // que Claude Code ait sa réponse (`crate::summon` : appelée, l'appel pas encore servi compris) :
        // elle le laisse approcher, et continue tant qu'il ne s'éloigne pas
        if busy.talking || busy.showing || shy.tame(now, shyness) || self.venue.holds() || self.call.is_some()
        {
            shy.allowed = true;
        }
        if shy.allowed {
            shy.near_since = None;
            return false;
        }
        let since = *shy.near_since.get_or_insert(now);
        now - since >= STARTLE
    }

    /// Le curseur s'approche : elle se retire derrière son bord (le chemin d'un départ), pour
    /// ressortir ailleurs, là où elle guetterait (le côté d'une fenêtre d'abord, une lecture de la
    /// liste comme pour toute décision ; sinon un bord de l'écran), loin du curseur ; nulle part
    /// ailleurs, là où elle était, une fois le curseur éloigné ([`Roamer::lies_low`]).
    fn dodge(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        now: f64,
        frame: u64,
    ) -> Vec<Event> {
        let (Some(here), Some(lurking)) = (capri.lurking(), look.lurk_stature()) else { return Vec::new() };
        // (la liste des fenêtres et les bords de l'écran ne dépendent que de sa hauteur)
        let stature = look.stature();
        let screen = world.screen();
        let cursor = world.cursor();
        let flanks = match world.perch_allowed().then(|| world.seen(stature)).flatten() {
            Some(seen) => perch::flanks(&seen, screen, lurking),
            None => Vec::new(),
        };
        let edges = perch::edges(perch::edge_area(screen, world.work_area(), stature.height), lurking);
        let own = Some((here.spot.support, here.spot.side, here.at));
        let rng = &mut self.roam.rng;
        let elsewhere =
            along(rng, &flanks, lurking, cursor, own).or_else(|| along(rng, &edges, lurking, cursor, own));
        // d'un côté où elle guette à un autre : elle glisse aux deux bouts, la façon n'y fait rien
        if !look.travel(capri, frame, Way::Glitch) {
            return Vec::new();
        }
        let again = elsewhere.is_none();
        let to = elsewhere.unwrap_or(here);
        let tame = self.shyness.tame();
        let shy = &mut self.shy;
        shy.streak = if shy.last.is_some_and(|at| now - at < tame) { shy.streak + 1 } else { 1 };
        shy.last = Some(now);
        shy.near_since = None;
        self.trip = Some(Choice::Flank(to));
        self.lying_low = again.then_some(now + f64::from(GLIDE) + LIE_LOW);
        vec![Event::Shies { to, again }]
    }

    /// Retirée sans autre place où ressortir, attend-elle encore derrière son bord ? Tant que le
    /// curseur est près de là où elle ressortira (à moins d'[`AVOID`] de ce qui se verra d'elle), et
    /// pas au-delà de [`LIE_LOW`] ; jamais quand elle a quelque chose à dire ou à montrer, ni sa vie
    /// décochée.
    fn lies_low(&mut self, look: &Look, world: &dyn World, busy: Busy, now: f64) -> bool {
        let (Some(until), Some(Choice::Flank(lurk)), Some(lurking)) =
            (self.lying_low, self.trip, look.lurk_stature())
        else {
            self.lying_low = None;
            return false;
        };
        let reach = lurking.on(lurk.spot.side);
        let near =
            world.cursor().is_some_and(|cursor| close_to(cursor, lurk.at, reach, AVOID * lurking.height));
        // un instant qui n'est pas un nombre ne la fait pas attendre
        let waits = self.enabled && !busy.talking && !busy.showing && near && now < until;
        if !waits {
            self.lying_low = None;
        }
        waits
    }

    /// Elle choisit où aller et commence à s'effacer ; ou elle reste, faute d'autre place. Elle
    /// est là, et libre.
    fn leave(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        now: f64,
        frame: u64,
        asked: bool,
    ) -> Vec<Event> {
        let stature = look.stature();
        let screen = world.screen();
        // chaque morceau de bord mesuré de ce qu'il lui faut du côté qu'elle y prendra
        // (`Look::seated_regions` ; sans son côté tourné assis, une seule part : comme avant)
        let regions = look.seated_regions(screen);
        // guetter : seulement en vivant sa vie, et avec ses planches debout
        let lurking = look.lurk_stature().filter(|_| self.enabled);
        let (benches, flanks) = match world.perch_allowed().then(|| world.seen(stature)).flatten() {
            Some(seen) => (
                benches_by_side(&seen, screen, &regions),
                lurking.map(|lurking| perch::flanks(&seen, screen, lurking)).unwrap_or_default(),
            ),
            None => (Vec::new(), Vec::new()),
        };
        // les bords de l'écran : sans la liste, et même sans s'asseoir sur les fenêtres
        let area = perch::edge_area(screen, world.work_area(), stature.height);
        let edges = lurking.map(|lurking| perch::edges(area, lurking)).unwrap_or_default();
        let from = match capri.stance() {
            Stance::Perched { spot, seat } => Origin::Seated { window: spot.window, at: seat },
            Stance::Lurking { lurk, .. } => {
                Origin::Lurking { support: lurk.spot.support, side: lurk.spot.side, at: lurk.at }
            }
            _ => Origin::Standing { feet: capri.feet() },
        };
        let standing = Stature::standing(look.standing_size(), look.standing_feet(), stature.height);
        let options = Options {
            benches: &benches,
            flanks: &flanks,
            edges: &edges,
            lurking,
            screen,
            seated: stature,
            standing,
            cursor: world.cursor(),
            from,
            asked,
        };
        let options = Options { seated: widest(&regions), ..options };
        let choice = choose(&mut self.roam.rng, &options);
        let (count, sides, rims) = (benches.len(), flanks.len(), edges.len());
        // sans bord : d'elle-même, elle ne va debout ou guetter ailleurs que de loin en loin ; elle
        // revient chercher un bord à la cadence courte, sans lire la liste si elle ne s'assoit pas
        if matches!(choice, Choice::Floor(_) | Choice::Flank(_)) && !asked && now < self.floor_next {
            self.roam.stay(now, staying(capri));
            if !world.perch_allowed() {
                self.roam.next = self.roam.next.max(self.floor_next);
            }
            return vec![Event::Stays { benches: count, flanks: sides, edges: rims, asked }];
        }
        // debout en bas de l'écran, vers un autre endroit du bas, dans le sens où elle regarde, et
        // pas trop loin : elle y va en marchant
        if let Choice::Floor(to) = choice
            && self.walkable(look, capri, to)
            && look.walk(capri, frame, to.x)
        {
            self.walk = Some(to);
            return vec![Event::Leaves {
                to: choice,
                benches: count,
                flanks: sides,
                edges: rims,
                asked,
                walking: true,
                way: None,
            }];
        }
        if choice == Choice::Stay {
            self.roam.stay(now, Stay::Nowhere);
            return vec![Event::Stays { benches: count, flanks: sides, edges: rims, asked }];
        }
        let way = self.way(look, capri, choice);
        if !look.travel(capri, frame, way.unwrap_or(Way::Glitch)) {
            self.roam.stay(now, Stay::Nowhere);
            return vec![Event::Stays { benches: count, flanks: sides, edges: rims, asked }];
        }
        self.trip = Some(choice);
        // ses planches assises du côté qu'elle prendra là-bas, voulues d'avance (rien n'est tiré ici)
        match choice {
            Choice::Ledge(perch) => look.head_for(perch.feet.x, screen),
            Choice::Floor(feet) => look.head_for(feet.x, screen),
            Choice::Flank(_) | Choice::Stay => {}
        }
        let leaves = Event::Leaves {
            to: choice,
            benches: count,
            flanks: sides,
            edges: rims,
            asked,
            walking: false,
            way,
        };
        // partie d'un coup (à force nulle, ou assise sans ses planches de vie) : elle apparaît là-bas
        // tout de suite
        if look.is_between() {
            let mut events = vec![leaves];
            events.extend(self.arrive(look, capri, world, now, frame));
            return events;
        }
        vec![leaves]
    }

    /// La façon de son trajet vers `to` (voir le module) : dans un glitch dès qu'un de ses bouts est
    /// debout (elle est dessinée debout là où elle est ; ou elle va debout en bas de l'écran, ou sur un
    /// bord sans ses planches assises) ; d'un bord où elle est assise (ou allongée) vers un bord ou un
    /// côté où elle guettera, ou d'un côté vers un bord, le sort ([`GLITCH_SEATED`]) ; d'un côté à un
    /// autre, aucune : elle y glisse. Le sort n'est tiré que là, d'un hasard à part ([`WAY_SEED`]).
    fn way(&mut self, look: &Look, capri: &Capri, to: Choice) -> Option<Way> {
        /// Un bout de son trajet.
        #[derive(PartialEq)]
        enum End {
            Slide,
            Seated,
            Standing,
        }
        let here = if capri.lurking().is_some() {
            End::Slide
        } else if look.is_seated(capri) {
            End::Seated
        } else {
            End::Standing
        };
        let there = match to {
            Choice::Ledge(_) if look.has_perch() => End::Seated,
            Choice::Flank(_) => End::Slide,
            Choice::Ledge(_) | Choice::Floor(_) | Choice::Stay => End::Standing,
        };
        if here == End::Standing || there == End::Standing {
            return Some(Way::Glitch);
        }
        if here == End::Slide && there == End::Slide {
            return None;
        }
        Some(if self.ways.unit() < GLITCH_SEATED { Way::Glitch } else { Way::Drawn })
    }

    /// Peut-elle aller en marchant jusqu'à `to` ? Debout en flottant, déjà en bas de l'écran (ses
    /// pieds à la hauteur de `to`, au pixel près), dans le sens où elle regarde, en
    /// [`WALK_LONGEST`] au plus, et sa planche de marche là.
    fn walkable(&self, look: &Look, capri: &Capri, to: Vec2) -> bool {
        let Some(speed) = look.walk_speed() else { return false };
        let feet = capri.feet();
        let dx = to.x - feet.x;
        capri.stance() == Stance::Floating
            && (to.y - feet.y).abs() <= 1.0
            && life::FACING.allows(dx)
            && f64::from(dx.abs() / speed) <= WALK_LONGEST
    }

    /// Arrivée en marchant : elle y reste un moment, debout, et ne change pas de place debout
    /// d'elle-même avant longtemps, comme arrivée en s'effaçant.
    fn walked(&mut self, now: f64) -> Event {
        self.floor_next = now + SEATED.pick(&mut self.roam.rng);
        self.roam.stay(now, Stay::Standing);
        self.was_carried = false;
        self.was_perched = false;
        self.was_lurking = false;
        Event::Arrived { seated: false, lurking: false, lost: false }
    }

    /// Effacée : déplacée là où elle allait (sa fenêtre relue, s'il s'agit d'un bord), elle y
    /// apparaît ; sans destination, là où elle est. Puis elle y reste un moment : venue près du
    /// curseur, tant que Claude Code attend ; l'attente déjà finie en chemin, une attente ordinaire
    /// tirée à son arrivée ([`Event::Resumes`]).
    fn arrive(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        world: &mut dyn World,
        now: f64,
        frame: u64,
    ) -> Vec<Event> {
        let to = self.trip.take();
        self.lying_low = None;
        match to {
            Some(Choice::Ledge(perch)) => {
                capri.set_on(perch);
                // ce qu'il lui faut là, du côté qu'elle y prendra
                let stature = look.stature_at(perch.feet.x, world.screen());
                world.recheck(capri, stature, look.lurk_stature());
            }
            Some(Choice::Flank(lurk)) => {
                match look.lurk_fit().filter(|_| self.enabled) {
                    Some(fit) => {
                        capri.lurk_on(lurk, fit);
                        world.recheck(capri, look.stature(), look.lurk_stature());
                    }
                    // sa case « Vivre sa vie » décochée en chemin : debout, là où elle allait guetter
                    None => capri.set_at(lurk.at),
                }
                // y guettant, une attente ordinaire avant d'aller ailleurs qu'assise ; son côté parti
                // entre-temps, aucune : elle se choisit vite une autre place
                self.floor_next =
                    if capri.lurking().is_some() { now + LURK_STAY.pick(&mut self.roam.rng) } else { now };
            }
            Some(Choice::Floor(feet)) => {
                // près du curseur : à côté de là où il est maintenant (il a pu bouger pendant son
                // trajet), sinon là où elle allait
                let feet = match (self.venue, world.cursor()) {
                    (Venue::Coming { .. }, Some(cursor)) => {
                        // près de lui, elle se tourne vers lui (le lot 7)
                        look.look_toward(cursor.x);
                        self.beside(look, &*world, cursor).unwrap_or(feet)
                    }
                    _ => feet,
                };
                capri.set_at(feet);
                self.floor_next = now + SEATED.pick(&mut self.roam.rng);
            }
            Some(Choice::Stay) | None => {}
        }
        look.arrive(capri, frame);
        let (seated, lurking) = (capri.perched().is_some(), capri.lurking().is_some());
        let lost = (matches!(to, Some(Choice::Ledge(_))) && !seated)
            || (matches!(to, Some(Choice::Flank(_))) && !lurking && self.enabled);
        let mut resumed = None;
        let coming = match self.venue {
            Venue::Coming { until } => {
                // arrivée près du curseur : la suivante pas avant `summon::FOLLOW_EVERY`
                self.arrived = Some(now);
                Some(until)
            }
            _ => None,
        };
        if let Some(until) = coming.filter(|&until| self.calls.waiting && now < until) {
            // venue : elle reste tant que Claude Code attend ; son attente ordinaire viendra ensuite
            // (`Roamer::released`)
            self.venue = Venue::Staying { until };
        } else {
            // venue alors que l'attente est finie : elle reprend sa vie, depuis son arrivée
            if coming.is_some() {
                self.venue = Venue::Idle;
                resumed = Some(Event::Resumes { long: self.calls.waiting });
            }
            self.roam.stay(now, if lost { Stay::Lost } else { staying(capri) });
        }
        self.was_carried = false;
        self.was_perched = seated;
        self.was_lurking = lurking;
        std::iter::once(Event::Arrived { seated, lurking, lost }).chain(resumed).collect()
    }
}

/// Pourquoi elle reste là un moment, arrivée ou revenue : assise, guettant, ou debout.
fn staying(capri: &Capri) -> Stay {
    if capri.perched().is_some() {
        Stay::Seated
    } else if capri.lurking().is_some() {
        Stay::Lurking
    } else {
        Stay::Standing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{Moves, PerchMasks, Wardrobe};
    use crate::mask::AlphaMask;
    use crate::sheets::{self, life, stand};

    const SCREEN: Rect = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
    /// Debout, 300 points de haut sur un écran Retina.
    const HEIGHT: f32 = 600.0;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(Vec2::new(x, y), Vec2::new(w, h))
    }

    fn seen(id: u64, r: Rect) -> Seen {
        Seen { id, rect: r }
    }

    fn sitting() -> Stature {
        crate::look::seated_stature(HEIGHT)
    }

    fn upright() -> Stature {
        Stature::standing(stand::cell_size(HEIGHT), stand::feet_uv(), HEIGHT)
    }

    fn options<'a>(benches: &'a [Bench], cursor: Option<Vec2>, from: Origin) -> Options<'a> {
        Options {
            benches,
            flanks: &[],
            edges: &[],
            lurking: None,
            screen: SCREEN,
            seated: sitting(),
            standing: upright(),
            cursor,
            from,
            asked: false,
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_life() {
        let draws = |seed| {
            let mut rng = Rng::new(seed);
            (0..64).map(|_| rng.next_u64()).collect::<Vec<_>>()
        };
        assert_eq!(draws(7), draws(7));
        assert_ne!(draws(7), draws(8));
        assert_ne!(draws(0)[0], draws(0)[1], "la graine 0 aussi");
        // [0, 1), et à peu près uniforme
        let mut rng = Rng::new(42);
        let units: Vec<f64> = (0..20_000).map(|_| rng.unit()).collect();
        assert!(units.iter().all(|u| (0.0..1.0).contains(u)));
        let mean = units.iter().sum::<f64>() / units.len() as f64;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
        let low = units.iter().filter(|&&u| u < 0.1).count();
        assert!((1800..2200).contains(&low), "{low}");
    }

    #[test]
    fn weights_decide_how_often() {
        let mut rng = Rng::new(3);
        let mut counts = [0usize; 4];
        for _ in 0..30_000 {
            counts[rng.pick(&[1.0, 3.0, 0.0, -2.0]).expect("un poids")] += 1;
        }
        assert_eq!((counts[2], counts[3]), (0, 0), "un poids nul ou négatif n'est jamais tiré");
        let ratio = counts[1] as f64 / counts[0] as f64;
        assert!((2.8..3.2).contains(&ratio), "{counts:?}");
        assert_eq!(rng.pick(&[]), None);
        assert_eq!(rng.pick(&[0.0, f32::NAN, -1.0]), None);
    }

    #[test]
    fn she_waits_a_drawn_while_and_never_leaves_while_held_back() {
        let mut roam = Roam::new(11, 100.0);
        assert!((100.0 + FIRST.min..=100.0 + FIRST.max).contains(&roam.next()));
        let next = roam.next();
        assert!(!roam.due(next - 0.1, true));
        // retenue au moment de partir : pas avant PATIENCE après qu'elle est libre
        assert!(!roam.due(next + 1.0, false));
        assert!(!roam.due(next + 1.0 + PATIENCE - 0.1, true));
        assert!(roam.due(next + 1.0 + PATIENCE, true));
        // retenue loin de son départ : rien ne change
        roam.stay(0.0, Stay::Seated);
        let later = roam.next();
        assert!((SEATED.min..=SEATED.max).contains(&later));
        assert!(!roam.due(1.0, false));
        assert_eq!(roam.next(), later);
        // chaque raison tire dans sa plage
        for why in [
            Stay::Start,
            Stay::Seated,
            Stay::Standing,
            Stay::Lurking,
            Stay::ByHand,
            Stay::Lost,
            Stay::Nowhere,
        ] {
            for _ in 0..200 {
                roam.stay(50.0, why);
                let span = why.span();
                assert!((50.0 + span.min..=50.0 + span.max).contains(&roam.next()), "{why:?}");
            }
        }
        // un instant qui n'est pas un nombre ne la fait pas partir, ni ne la fige
        assert!(!roam.due(f64::NAN, true));
        assert!(!roam.due(f64::NAN, false));
        assert!(roam.due(1000.0, true));
    }

    /// Deux fenêtres : celle de devant (n° 2) à cheval sur le bord de celle de derrière (n° 1).
    fn desk() -> Vec<Seen> {
        vec![seen(2, rect(800.0, 900.0, 400.0, 400.0)), seen(1, rect(200.0, 1000.0, 1600.0, 800.0))]
    }

    #[test]
    fn standing_she_goes_to_sit_on_an_edge_and_varies() {
        let benches = perch::benches(&desk(), SCREEN, sitting());
        assert_eq!(benches.len(), 3);
        let mut rng = Rng::new(5);
        let mut windows = std::collections::HashMap::new();
        for _ in 0..3000 {
            let from = Origin::Standing { feet: Vec2::new(2500.0, 1700.0) };
            let Choice::Ledge(perch) = choose(&mut rng, &options(&benches, None, from)) else {
                panic!("debout, elle va s'asseoir")
            };
            let bench = benches
                .iter()
                .find(|bench| {
                    bench.window.id == perch.spot.window
                        && bench.lo <= perch.feet.x
                        && perch.feet.x <= bench.hi
                })
                .expect("sur un morceau où elle tient");
            assert_eq!(perch, bench.at(perch.feet.x));
            *windows.entry(perch.spot.window).or_insert(0usize) += 1;
        }
        // les trois morceaux comptent ; les deux de la fenêtre de derrière, plus longs, un peu plus
        assert!(windows[&2] > 500 && windows[&1] > windows[&2], "{windows:?}");
    }

    #[test]
    fn seated_she_never_takes_the_same_edge_twice_and_rather_another_window() {
        let benches = perch::benches(&desk(), SCREEN, sitting());
        let mut rng = Rng::new(9);
        // assise sur le premier morceau de la fenêtre de derrière
        let at = Vec2::new(500.0, 1000.0);
        let from = Origin::Seated { window: 1, at };
        let (mut front, mut other_piece) = (0usize, 0usize);
        for _ in 0..4000 {
            let Choice::Ledge(perch) = choose(&mut rng, &options(&benches, None, from)) else { panic!() };
            assert!(!(perch.spot.window == 1 && perch.feet.x <= 705.0), "jamais le même bord : {perch:?}");
            if perch.spot.window == 2 { front += 1 } else { other_piece += 1 }
        }
        // l'autre morceau de sa fenêtre pèse 0,3 fois ce qu'il pèserait sur une autre fenêtre
        let expected = (SAME_WINDOW * (410.0 + HEIGHT)) / (210.0 + HEIGHT);
        let ratio = other_piece as f32 / front as f32;
        assert!((ratio - expected).abs() < 0.08, "{ratio} contre {expected}");
    }

    #[test]
    fn on_her_only_edge_she_moves_along_it_or_stays_seated() {
        let alone = [seen(1, rect(200.0, 1000.0, 2400.0, 800.0))];
        let benches = perch::benches(&alone, SCREEN, sitting());
        assert_eq!(benches.len(), 1);
        let mut rng = Rng::new(1);
        let at = Vec2::new(1000.0, 1000.0);
        for _ in 0..500 {
            let choice = choose(&mut rng, &options(&benches, None, Origin::Seated { window: 1, at }));
            let Choice::Ledge(perch) = choice else { panic!("{choice:?}") };
            assert!((perch.feet.x - at.x).abs() >= HOP * HEIGHT, "assez loin : {perch:?}");
        }
        // un bord trop court pour aller plus loin : elle reste assise plutôt que debout
        let short = [seen(1, rect(800.0, 1000.0, 500.0, 800.0))];
        let benches = perch::benches(&short, SCREEN, sitting());
        let from = Origin::Seated { window: 1, at: Vec2::new(1050.0, 1000.0) };
        assert_eq!(choose(&mut rng, &options(&benches, None, from)), Choice::Stay);
        // aucun bord du tout (liste illisible) : elle reste aussi
        assert_eq!(choose(&mut rng, &options(&[], None, from)), Choice::Stay);
    }

    #[test]
    fn she_never_appears_under_the_cursor() {
        let benches = perch::benches(&desk(), SCREEN, sitting());
        let reach = sitting().reach;
        let margin = AVOID * HEIGHT;
        // le curseur au-dessus du bord de la fenêtre de derrière, à gauche
        let cursor = Vec2::new(450.0, 900.0);
        let mut rng = Rng::new(21);
        for _ in 0..2000 {
            let from = Origin::Standing { feet: Vec2::new(2800.0, 1700.0) };
            let Choice::Ledge(perch) = choose(&mut rng, &options(&benches, Some(cursor), from)) else {
                panic!()
            };
            let (x, y) = (perch.feet.x, perch.feet.y);
            let inside = x - reach.left - margin < cursor.x
                && cursor.x < x + reach.right + margin
                && y - reach.up - margin < cursor.y
                && cursor.y < y + reach.down + margin;
            assert!(!inside, "sous le curseur : {perch:?}");
        }
        // sur le seul bord, le curseur au milieu : de part et d'autre, jamais dessous
        let alone = [seen(1, rect(0.0, 1000.0, 3024.0, 800.0))];
        let benches = perch::benches(&alone, SCREEN, sitting());
        let cursor = Vec2::new(1500.0, 1100.0);
        let (mut left, mut right) = (0, 0);
        for _ in 0..1000 {
            let from = Origin::Standing { feet: Vec2::new(100.0, 1700.0) };
            let Choice::Ledge(perch) = choose(&mut rng, &options(&benches, Some(cursor), from)) else {
                panic!()
            };
            assert!(
                perch.feet.x <= cursor.x - reach.right - margin
                    || perch.feet.x >= cursor.x + reach.left + margin
            );
            if perch.feet.x < cursor.x { left += 1 } else { right += 1 }
        }
        assert!(left > 300 && right > 300, "{left} {right}");
    }

    #[test]
    fn without_any_edge_she_stands_at_the_bottom_of_the_screen_elsewhere() {
        let standing = upright();
        let floor_y = SCREEN.max().y - FLOOR * HEIGHT - standing.reach.down;
        let mut rng = Rng::new(2);
        let feet = Vec2::new(1500.0, floor_y);
        let cursor = Vec2::new(2500.0, 1800.0);
        for _ in 0..1000 {
            let choice = choose(&mut rng, &options(&[], Some(cursor), Origin::Standing { feet }));
            let Choice::Floor(to) = choice else { panic!("{choice:?}") };
            assert_eq!(to.y, floor_y);
            // entière dans l'écran, ailleurs, loin du curseur
            assert!(to.x - standing.reach.left >= 0.0 && to.x + standing.reach.right <= SCREEN.max().x);
            assert!((to.x - feet.x).abs() >= HOP * HEIGHT);
            let margin = AVOID * HEIGHT;
            assert!(
                to.x + standing.reach.right + margin <= cursor.x
                    || to.x - standing.reach.left - margin >= cursor.x
            );
        }
        // un écran trop bas pour elle : elle reste
        let tiny = Options {
            screen: rect(0.0, 0.0, 3024.0, 400.0),
            ..options(&[], None, Origin::Standing { feet })
        };
        assert_eq!(choose(&mut rng, &tiny), Choice::Stay);
    }

    #[test]
    fn the_cut_keeps_what_is_outside_and_nothing_twice() {
        assert_eq!(without(vec![(0.0, 10.0)], 3.0, 5.0), [(0.0, 3.0), (5.0, 10.0)]);
        assert_eq!(without(vec![(0.0, 10.0)], 12.0, 15.0), [(0.0, 10.0)]);
        assert_eq!(without(vec![(0.0, 10.0)], -5.0, -1.0), [(0.0, 10.0)]);
        assert_eq!(without(vec![(0.0, 10.0)], -5.0, 15.0), []);
        assert_eq!(without(vec![(4.0, 4.0)], 0.0, 3.0), [(4.0, 4.0)], "un seul point compte");
        assert_eq!(without(vec![(0.0, 10.0)], f32::NAN, 5.0), [(5.0, 10.0)]);
        assert_eq!(without(vec![(0.0, 10.0)], f32::NAN, f32::NAN), []);
    }

    // --- ce que fait `Roamer`, dans l'ordre de la boucle ---

    fn full(width: u32, height: u32) -> AlphaMask {
        AlphaMask::from_rgba(width, height, &vec![255; (width * height * 4) as usize], 96, 0)
    }

    fn dressed() -> Look {
        dressed_with(true)
    }

    /// Avec ou sans ses planches de vie (sans elles, elle change de place d'un coup).
    fn dressed_with(life_sheets: bool) -> Look {
        Look::new(
            Wardrobe {
                cutout: full(220, 420),
                stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
                perch: Some(PerchMasks {
                    narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
                    wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
                }),
                life: life_sheets.then(|| full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
                moves: Moves::default(),
            },
            HEIGHT,
        )
    }

    fn body(look: &Look) -> Capri {
        let mut capri = Capri::new(look.standing_size(), SCREEN, Vec2::new(2400.0, 1200.0));
        capri.set_feet(look.standing_feet());
        capri.set_leave_frames(look.leave_frames());
        capri
    }

    /// Un faux bureau : des fenêtres, le curseur, et combien de fois la liste a été lue.
    struct Desk {
        windows: Vec<Seen>,
        cursor: Option<Vec2>,
        perch: bool,
        reads: usize,
        /// Ce que dit le système de la barre des menus et du Dock (`World::work_area`).
        work: Option<Rect>,
    }

    impl World for Desk {
        fn screen(&self) -> Rect {
            SCREEN
        }
        fn cursor(&self) -> Option<Vec2> {
            self.cursor
        }
        fn work_area(&self) -> Option<Rect> {
            self.work
        }
        fn perch_allowed(&self) -> bool {
            self.perch
        }
        fn seen(&mut self, _stature: Stature) -> Option<Vec<Seen>> {
            self.reads += 1;
            Some(self.windows.clone())
        }
        fn recheck(&mut self, capri: &mut Capri, stature: Stature, lurking: Option<LurkStature>) {
            if let (Some(lurk), Some(lurking)) = (capri.lurking(), lurking) {
                // la veille de l'app (`perch::Watch::flank`), une nouvelle : relue tout de suite
                let area = || perch::edge_area(SCREEN, self.work, stature.height);
                let windows = || Some(self.windows.clone());
                match perch::Watch::new()
                    .flank(lurk.spot, 0.0, false, 1.0, SCREEN, area, lurking, self.perch, windows)
                {
                    perch::Kept::Follows(lurk) => capri.ride_flank(lurk),
                    perch::Kept::Waiting => unreachable!("une veille neuve relit tout de suite"),
                    perch::Kept::Lost(_) | perch::Kept::Off => capri.take_off(),
                }
                return;
            }
            let Some(spot) = capri.perched() else { return };
            match perch::follow(&self.windows, SCREEN, stature, spot) {
                Ok(perch) if self.perch => capri.ride(perch),
                _ => capri.take_off(),
            }
        }
    }

    fn world() -> Desk {
        Desk { windows: desk(), cursor: None, perch: true, reads: 0, work: None }
    }

    /// La boucle, de l'image `from` à l'image `to` (exclue) : son pas, son dessin, sa vie.
    fn run(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        busy: Busy,
        frames: std::ops::Range<u64>,
    ) -> Vec<Event> {
        timed(roamer, look, capri, desk, busy, false, frames).into_iter().map(|(_, event)| event).collect()
    }

    /// De même, de la musique jouant ou non, et l'heure (en secondes) de chaque événement.
    fn timed(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        busy: Busy,
        music: bool,
        frames: std::ops::Range<u64>,
    ) -> Vec<(f64, Event)> {
        let mut events = Vec::new();
        for frame in frames {
            capri.step(1.0 / 24.0, frame);
            let music = music && look.wants_music(capri);
            look.update(capri, frame, false, music);
            let now = frame as f64 / 24.0;
            events.extend(
                roamer.step(look, capri, desk, busy, now, frame).into_iter().map(|event| (now, event)),
            );
        }
        events
    }

    /// Un départ, réduit à : vers un bord ?, combien de bords, demandé ?
    fn ledge(event: &Event) -> Option<(bool, usize, bool)> {
        match *event {
            Event::Leaves { to, benches, asked, .. } => {
                Some((matches!(to, Choice::Ledge(_)), benches, asked))
            }
            _ => None,
        }
    }

    /// Lancée à l'image 0, là.
    fn launched(seed: u64, enabled: bool) -> (Roamer, Look, Capri) {
        let mut look = dressed();
        let mut capri = body(&look);
        capri.step(0.0, 0);
        look.enter(&mut capri, 0);
        (Roamer::new(seed, 0.0, enabled), look, capri)
    }

    #[test]
    fn soon_after_launch_she_fades_out_and_appears_seated_on_an_edge_window_shown() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        let first = (roamer.next() * 24.0).ceil() as u64;
        assert!(run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..first).is_empty());
        assert_eq!(desk.reads, 0, "la liste n'est pas lue avant qu'elle choisisse");
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), first..first + 1);
        assert_eq!(events.len(), 1);
        assert_eq!(ledge(&events[0]), Some((true, 3, false)));
        assert_eq!(desk.reads, 1, "une lecture pour choisir");
        let Some(Choice::Ledge(to)) = roamer.heading() else { panic!() };
        // elle s'efface debout, là où elle était, la fenêtre montrée : pas cachée
        assert!(look.is_traveling() && !look.is_hidden() && !look.is_gone());
        let mut arrived = Vec::new();
        for frame in first + 1..first + 60 {
            arrived.extend(run(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                frame..frame + 1,
            ));
            assert!(!look.is_gone() && !look.is_between(), "jamais cachée ni entre deux, image {frame}");
            if arrived.is_empty() {
                assert!(capri.perched().is_none(), "pas encore déplacée");
            }
        }
        assert_eq!(arrived, [Event::Arrived { seated: true, lurking: false, lost: false }]);
        assert_eq!(capri.seat(), Some(to.feet));
        assert!(look.is_here() && look.is_seated(&capri));
        // elle y reste de 3 à 8 minutes
        let now = (first + 59) as f64 / 24.0;
        assert!(roamer.next() - now >= SEATED.min - 3.0 && roamer.next() - now <= SEATED.max);
        assert_eq!(desk.reads, 1);
    }

    #[test]
    fn nothing_moves_her_while_she_is_held_back_and_by_hand_she_stays_five_minutes() {
        for busy in [
            Busy { talking: true, hovered: false, showing: false },
            Busy { talking: false, hovered: true, showing: false },
        ] {
            let (mut roamer, mut look, mut capri) = launched(4, true);
            let mut desk = world();
            let events = run(&mut roamer, &mut look, &mut capri, &mut desk, busy, 1..24 * 120);
            assert!(events.is_empty(), "{busy:?} : {events:?}");
            assert_eq!(desk.reads, 0);
            // libre : pas avant PATIENCE
            let at = 24 * 120;
            let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), at..at + 24 * 9);
            assert!(events.is_empty());
            let events = run(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                at + 24 * 9..at + 24 * 11,
            );
            assert!(matches!(events[..], [Event::Leaves { .. }, ..]), "{events:?}");
        }
        // tenue, puis lâchée : elle reste 5 minutes là où on l'a mise
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
        capri.grab(capri.position() + Vec2::new(30.0, 30.0), 1.0);
        assert!(run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 40..24 * 60).is_empty());
        capri.release(70.0);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 24 * 60..24 * 60 + 1);
        assert!((roamer.next() - 60.0 - BY_HAND.min).abs() < 0.1, "{}", roamer.next());
    }

    #[test]
    fn asked_she_leaves_at_once_unless_something_holds_her() {
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 120);
        assert_eq!(desk.reads, 0, "décochée : elle ne part jamais d'elle-même");
        roamer.ask();
        let talking = Busy { talking: true, hovered: false, showing: false };
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, talking, 24 * 120..24 * 120 + 1);
        assert_eq!(events, [Event::Refused(Hold::Talking)]);
        // le curseur sur elle (on vient d'ouvrir son menu) ne la retient pas
        roamer.ask();
        let hovered = Busy { talking: false, hovered: true, showing: false };
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, hovered, 24 * 121..24 * 121 + 1);
        assert_eq!((events.len(), ledge(&events[0])), (1, Some((true, 3, true))));
        // en chemin, une autre demande attend qu'elle soit arrivée… et se refuse
        roamer.ask();
        let events =
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 24 * 121 + 1..24 * 121 + 2);
        assert_eq!(events, [Event::Refused(Hold::Away)]);
    }

    #[test]
    fn hidden_on_the_way_she_goes_no_further_and_shown_she_is_where_she_was() {
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
        let feet = capri.feet();
        roamer.ask();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 100..110);
        assert!(look.is_traveling());
        look.vanish(&mut capri, 110);
        assert!(look.is_hidden() && !look.is_traveling());
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 110..140);
        assert!(look.is_gone() && roamer.heading().is_none());
        assert_eq!(capri.feet(), feet, "pas déplacée");
        capri.step(0.0, 500);
        look.appear(&mut capri, 500);
        roamer.came_back(500.0 / 24.0, &capri);
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 500..600);
        assert!(events.is_empty(), "{events:?}");
        assert!(look.is_here() && capri.feet() == feet);
    }

    #[test]
    fn her_destination_gone_when_she_appears_she_appears_standing_and_soon_moves_again() {
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = Desk { windows: vec![seen(1, rect(200.0, 1000.0, 1600.0, 800.0))], ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
        roamer.ask();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 100..101);
        let Some(Choice::Ledge(to)) = roamer.heading() else { panic!() };
        // sa fenêtre se ferme pendant qu'elle s'efface
        desk.windows.clear();
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 101..140);
        assert_eq!(events, [Event::Arrived { seated: false, lurking: false, lost: true }]);
        assert!(capri.perched().is_none());
        assert!((capri.feet() - to.feet).length() < 1.0, "debout là où elle allait");
        let now = 139.0 / 24.0;
        assert!(roamer.next() - now <= LOST.max);
        // puis, sans bord, debout en bas de l'écran
        roamer.ask();
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 200..201);
        assert_eq!((events.len(), ledge(&events[0])), (1, Some((false, 0, true))));
    }

    #[test]
    fn without_perching_she_only_moves_standing_and_never_reads_the_list() {
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = Desk { perch: false, ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
        for round in 0..5u64 {
            roamer.ask();
            let start = 100 + round * 100;
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start..start + 100);
            assert_eq!(events.len(), 2, "{events:?}");
            assert_eq!(ledge(&events[0]), Some((false, 0, true)));
            assert_eq!(events[1], Event::Arrived { seated: false, lurking: false, lost: false });
        }
        assert_eq!(desk.reads, 0);
    }

    #[test]
    fn leaving_her_edge_for_an_intro_is_not_a_lost_edge() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
        let bench = perch::benches(&desk.windows, SCREEN, sitting())[0];
        capri.set_on(bench.at(bench.lo));
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 40..41);
        assert!(capri.perched().is_some());
        // « Voir une intro » : elle s'efface de son bord, puis la joue (le film ne fait pas de pas de sa vie)
        assert!(look.bow_out(&mut capri, 41).is_ok());
        let mut frame = 41;
        while !look.is_offstage() {
            frame += 1;
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            assert!(frame < 200, "effacée");
        }
        let before = roamer.next();
        let now = frame as f64 / 24.0;
        assert!(before > now + LOST.max, "{before}");
        assert!(look.perform(&mut capri, crate::intro::Act::Gather, frame + 1));
        assert!(capri.perched().is_none(), "l'intro l'a ôtée de son bord");
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame + 1..frame + 3);
        assert_eq!(roamer.next(), before, "pas un bord perdu");
    }

    #[test]
    fn a_gesture_that_takes_her_off_her_edge_is_not_a_lost_edge() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
        let bench = perch::benches(&desk.windows, SCREEN, sitting())[0];
        capri.set_on(bench.at(bench.lo));
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 40..41);
        // « S'asseoir sur les fenêtres » décochée, ou une taille qui ne tient plus sur ce bord :
        // elle reste là, comme posée à la main
        capri.take_off();
        let now = 41.0 / 24.0;
        roamer.touched(now, &capri);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 41..42);
        assert!(
            (roamer.next() - (now + BY_HAND.min)).abs() < 1e-9,
            "{} contre {}",
            roamer.next(),
            now + 300.0
        );
        // un geste qui la laisse sur son bord, ou debout, ne change rien
        let next = roamer.next();
        roamer.touched(42.0 / 24.0, &capri);
        assert_eq!(roamer.next(), next);
        // sa fenêtre fermée sous elle, sans geste : un bord perdu
        capri.set_on(bench.at(bench.lo));
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 42..43);
        capri.take_off();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 43..44);
        let now = 43.0 / 24.0;
        assert!((now + LOST.min..=now + LOST.max).contains(&roamer.next()), "{}", roamer.next());
    }

    #[test]
    fn standing_without_any_edge_she_moves_only_now_and_then() {
        for perch in [false, true] {
            let (mut roamer, mut look, mut capri) = launched(6, true);
            // aucune fenêtre où tenir, ou elle ne s'assoit pas sur les fenêtres
            let mut desk = Desk { windows: Vec::new(), perch, ..world() };
            let events =
                timed(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), false, 1..24 * 60 * 40);
            let departures: Vec<f64> =
                events.iter().filter(|(_, event)| ledge(event).is_some()).map(|&(at, _)| at).collect();
            assert!(departures.len() >= 4, "en 40 minutes : {departures:?}");
            for pair in departures.windows(2) {
                assert!(pair[1] - pair[0] >= SEATED.min, "debout, elle saute trop souvent : {departures:?}");
            }
            if perch {
                // elle continue de chercher un bord, à la cadence courte
                assert!(desk.reads >= 2 * departures.len(), "{} lectures", desk.reads);
            } else {
                assert_eq!(desk.reads, 0, "sans s'asseoir, la liste n'est jamais lue");
            }
        }
    }

    #[test]
    fn talked_to_while_she_fades_to_leave_she_comes_back_on_her_steps() {
        // debout, elle se défait dans un glitch, en une demi-seconde : au milieu, et au pas exact où
        // elle devient « partie », où elle doit revenir sur ses pas avant d'être déplacée (`decide`)
        for frames in [5, crate::intro::glitch::AWAY.frames()] {
            let (mut roamer, mut look, mut capri) = launched(4, false);
            let mut desk = world();
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
            let position = capri.position();
            roamer.ask();
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 100..100 + frames);
            assert!(look.is_traveling(), "en chemin");
            // le champ de saisie s'ouvre (ou le micro), sous elle, là où elle s'efface
            let talking = Busy { talking: true, hovered: false, showing: false };
            let at = 100 + frames;
            let events = run(&mut roamer, &mut look, &mut capri, &mut desk, talking, at..at + 1);
            assert_eq!(events, [Event::TurnedBack], "après {frames} images");
            assert!(!look.is_traveling() && roamer.heading().is_none());
            let events = run(&mut roamer, &mut look, &mut capri, &mut desk, talking, at + 1..at + 100);
            assert!(events.is_empty(), "elle n'apparaît pas ailleurs : {events:?}");
            assert!(look.is_here() && capri.position() == position && capri.perched().is_none());
        }
    }

    #[test]
    fn coming_back_never_shortens_her_wait() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
        // tenue, puis lâchée à l'image 40 : elle reste 5 minutes
        capri.grab(capri.position() + Vec2::new(30.0, 30.0), 1.0);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 40..41);
        capri.release(2.0);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 41..42);
        let by_hand = roamer.next();
        assert!((by_hand - (41.0 / 24.0 + BY_HAND.min)).abs() < 1e-9);
        // cachée, puis montrée bien avant : son attente ne raccourcit pas
        look.vanish(&mut capri, 42);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 42..80);
        assert!(look.is_gone());
        capri.step(0.0, 24 * 100);
        look.appear(&mut capri, 24 * 100);
        roamer.came_back(100.0, &capri);
        assert_eq!(roamer.next(), by_hand);
        // montrée après son départ prévu : une attente normale, depuis maintenant
        roamer.came_back(1000.0, &capri);
        assert!((1000.0 + STANDING.min..=1000.0 + STANDING.max).contains(&roamer.next()));
    }

    #[test]
    fn without_her_life_sheets_she_teleports_all_the_same_and_says_so() {
        let mut look = dressed_with(false);
        let mut capri = body(&look);
        capri.step(0.0, 0);
        look.enter(&mut capri, 0);
        let mut roamer = Roamer::new(4, 0.0, false);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..10);
        roamer.ask();
        // debout : dans un glitch, même sans ses planches de vie
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 10..11);
        let [Event::Leaves { to: Choice::Ledge(perch), way: Some(Way::Glitch), .. }] = events[..] else {
            panic!("{events:?}")
        };
        assert!(look.is_traveling() && look.picture(&capri).glitch.is_some());
        let frames = crate::intro::glitch::AWAY.frames();
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 11..10 + frames + 1);
        assert_eq!(events, [Event::Arrived { seated: true, lurking: false, lost: false }]);
        assert_eq!(capri.seat(), Some(perch.feet));
        assert!(look.picture(&capri).glitch.is_some(), "elle s'y refait");
        // d'un bord à un autre par les dessins de son artiste, sans ses planches de vie : d'un coup,
        // comme avant (le sort tiré pour chaque graine, jusqu'à ces dessins)
        let drawn = (0..40).find_map(|seed| {
            let mut look = dressed_with(false);
            let mut capri = body(&look);
            capri.step(0.0, 0);
            capri.set_on(perch);
            look.update(&mut capri, 0, false, false);
            let mut roamer = Roamer::new(seed, 0.0, false);
            roamer.ask();
            let mut desk = world();
            let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..2);
            let drawn = matches!(events.first(), Some(Event::Leaves { way: Some(Way::Drawn), .. }));
            drawn.then_some((events, look.is_here()))
        });
        let (events, here) = drawn.expect("une fois sur deux, les dessins de son artiste");
        assert!(
            matches!(events[..], [Event::Leaves { .. }, Event::Arrived { seated: true, .. }]),
            "{events:?}"
        );
        assert!(here, "partie et arrivée d'un coup");
    }

    #[test]
    fn the_way_of_her_trip_is_a_glitch_as_soon_as_an_end_stands_and_else_once_in_two() {
        let look = dressed();
        let perch = perch::benches(&desk(), SCREEN, look.stature())[0].at(700.0);
        let floor = Choice::Floor(Vec2::new(1500.0, 1800.0));
        let edge = perch::edges(SCREEN, look.lurk_stature().expect("debout"))[0];
        let lurk = edge.at((edge.lo + edge.hi) / 2.0);
        let ends = [Choice::Ledge(perch), floor, Choice::Flank(lurk)];
        // debout, assise, guettant
        let mut standing = body(&look);
        standing.step(0.0, 0);
        let mut seated_look = dressed();
        let mut seated = body(&seated_look);
        seated.step(0.0, 0);
        seated.set_on(perch);
        seated_look.update(&mut seated, 0, false, false);
        assert!(seated_look.is_seated(&seated));
        let mut lurking = body(&look);
        lurking.lurk_on(lurk, look.lurk_fit().expect("debout"));
        let mut roamer = Roamer::new(9, 0.0, true);
        let (departures, ways) = (roamer.roam.rng.clone(), roamer.ways.clone());
        // un bout debout : toujours un glitch, sans tirer le sort
        for to in ends {
            assert_eq!(roamer.way(&look, &standing, to), Some(Way::Glitch), "debout vers {to:?}");
        }
        assert_eq!(roamer.way(&seated_look, &seated, floor), Some(Way::Glitch), "assise vers debout");
        assert_eq!(roamer.way(&look, &lurking, floor), Some(Way::Glitch), "guettant vers debout");
        // sur un bord sans ses planches assises, elle y serait debout
        let bare = Look::new(Wardrobe { perch: None, ..wardrobe_of(&look) }, HEIGHT);
        assert_eq!(roamer.way(&bare, &lurking, Choice::Ledge(perch)), Some(Way::Glitch));
        // d'un côté à un autre : elle glisse, aucune façon
        assert_eq!(roamer.way(&look, &lurking, Choice::Flank(lurk)), None);
        assert_eq!(roamer.ways, ways, "aucun sort tiré jusqu'ici");
        // d'un bord à un autre, vers un côté ou depuis lui : une fois sur deux, au sort
        let mut glitch = 0;
        for _ in 0..1000 {
            for (look, capri, to) in [
                (&seated_look, &seated, Choice::Ledge(perch)),
                (&seated_look, &seated, Choice::Flank(lurk)),
                (&look, &lurking, Choice::Ledge(perch)),
            ] {
                match roamer.way(look, capri, to) {
                    Some(Way::Glitch) => glitch += 1,
                    Some(Way::Drawn) => {}
                    None => panic!("{to:?}"),
                }
            }
        }
        assert!((1400..=1600).contains(&glitch), "{glitch} glitchs sur 3000");
        assert_ne!(roamer.ways, ways);
        // jamais du hasard de ses départs : ses durées et ses places restent celles d'avant
        assert_eq!(roamer.roam.rng, departures);
        // un hasard à part, de sa graine : ni celui de ses départs, ni ceux de ses éclats et de son
        // repos, ni sa graine telle quelle (deux suites identiques)
        for seed in [0u64, 9, 1_763_900_000_000_000_123] {
            let fresh = Roamer::new(seed, 0.0, true);
            for other in [Rng::new(seed), Rng::new(seed ^ FIDGET_SEED), Rng::new(seed ^ NAP_SEED)] {
                assert_ne!(fresh.ways, other, "graine {seed}");
            }
            let firsts = |mut rng: Rng| (0..16).map(|_| rng.next_u64()).collect::<Vec<_>>();
            assert_ne!(firsts(fresh.ways.clone()), firsts(Rng::new(seed)));
        }
        // le même sort pour la même graine
        let mut again = Roamer::new(9, 0.0, true);
        let draws = |roamer: &mut Roamer| -> Vec<Option<Way>> {
            (0..50).map(|_| roamer.way(&seated_look, &seated, Choice::Ledge(perch))).collect()
        };
        let mut first = Roamer::new(9, 0.0, true);
        assert_eq!(draws(&mut first), draws(&mut again));
        assert_ne!(draws(&mut Roamer::new(10, 0.0, true)), draws(&mut Roamer::new(9, 0.0, true)));
    }

    /// Les planches de `look`, pour en faire une autre garde-robe (ses masques, des pleins).
    fn wardrobe_of(look: &Look) -> Wardrobe {
        Wardrobe {
            cutout: full(220, 420),
            stand: look.has_stand().then(|| full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: look.has_perch().then(|| PerchMasks {
                narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
                wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
            }),
            life: look.has_life().then(|| full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
            moves: Moves::default(),
        }
    }

    #[test]
    fn music_holds_her_seated_and_she_says_so_when_asked() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
        let bench = perch::benches(&desk.windows, SCREEN, sitting())[0];
        capri.set_on(bench.at(bench.lo));
        // de la musique : elle se balance, assise, bien au-delà de son départ prévu
        let events =
            timed(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), true, 40..24 * 600);
        assert!(look.is_grooving());
        assert!(events.is_empty(), "{events:?}");
        roamer.ask();
        let events = timed(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            true,
            24 * 600..24 * 600 + 1,
        );
        assert_eq!(events, [(600.0, Event::Refused(Hold::Music))]);
        // la musique s'arrête : elle finit son tour, puis attend encore PATIENCE
        let after = 24 * 600 + 1;
        let events = timed(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            after..after + 24 * 20,
        );
        let (at, event) = events.first().copied().expect("elle repart");
        assert!(ledge(&event).is_some() && at >= 600.0 + PATIENCE, "{events:?}");
    }

    #[test]
    fn asked_on_her_only_short_edge_she_goes_to_stand_at_the_bottom() {
        let short = [seen(1, rect(800.0, 1000.0, 500.0, 800.0))];
        let benches = perch::benches(&short, SCREEN, sitting());
        let from = Origin::Seated { window: 1, at: Vec2::new(1050.0, 1000.0) };
        let mut rng = Rng::new(3);
        assert_eq!(choose(&mut rng, &options(&benches, None, from)), Choice::Stay, "d'elle-même, elle reste");
        let asked = Options { asked: true, ..options(&benches, None, from) };
        assert!(matches!(choose(&mut rng, &asked), Choice::Floor(_)), "demandé, elle va debout");
        // dans la boucle : « Changer de place » la fait descendre, sans dire qu'il n'y a nulle part
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = Desk { windows: short.to_vec(), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
        capri.set_on(benches[0].at(1050.0));
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 40..100);
        roamer.ask();
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 100..101);
        assert_eq!(events.len(), 1);
        assert_eq!(ledge(&events[0]), Some((false, 1, true)), "{events:?}");
    }

    #[test]
    fn a_lost_edge_makes_her_choose_soon() {
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
        capri.set_on(perch::benches(&desk.windows, SCREEN, sitting())[0].at(1000.0));
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 40..41);
        roamer.set_enabled(true, 41.0 / 24.0);
        capri.take_off();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 41..42);
        let now = 41.0 / 24.0;
        assert!((now + LOST.min..=now + LOST.max).contains(&roamer.next()), "{}", roamer.next());
        // d'un lancement à l'autre, la même graine donne la même vie
        let ledge = |seed| {
            let (mut roamer, mut look, mut capri) = launched(seed, true);
            let mut desk = world();
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 45);
            (roamer.next(), capri.seat())
        };
        assert_eq!(ledge(77), ledge(77));
    }

    // --- elle guette ---

    /// Une grande fenêtre dont le haut touche presque le haut de l'écran : aucun bord ne la porte,
    /// mais ses deux côtés, oui.
    fn tall() -> Seen {
        seen(1, rect(600.0, 40.0, 1600.0, 1800.0))
    }

    fn lurking() -> LurkStature {
        crate::look::lurking_stature(HEIGHT)
    }

    /// Ce qu'il faut pour choisir, avec les côtés de `windows`.
    fn with_flanks<'a>(flanks: &'a [Flank], from: Origin, cursor: Option<Vec2>) -> Options<'a> {
        Options { flanks, lurking: Some(lurking()), ..options(&[], cursor, from) }
    }

    #[test]
    fn without_any_edge_she_lurks_behind_a_side_or_stands_now_and_then_never_under_the_cursor() {
        let flanks = perch::flanks(&[tall()], SCREEN, lurking());
        assert_eq!(flanks.len(), 2);
        assert!(perch::benches(&[tall()], SCREEN, sitting()).is_empty());
        let mut rng = Rng::new(6);
        let cursor = Vec2::new(600.0, 900.0);
        let margin = AVOID * HEIGHT;
        let mut sides = [0usize; 2];
        let mut stood = 0;
        for _ in 0..2000 {
            let from = Origin::Standing { feet: Vec2::new(2500.0, 1700.0) };
            let choice = choose(&mut rng, &with_flanks(&flanks, from, Some(cursor)));
            // debout toujours dans le tirage, une fois sur sept : chaque côté pèse trois fois debout
            if let Choice::Floor(_) = choice {
                stood += 1;
                continue;
            }
            let Choice::Flank(lurk) = choice else { panic!("{choice:?}") };
            let flank = flanks.iter().find(|f| f.side == lurk.spot.side).unwrap();
            assert_eq!(lurk, flank.at(lurk.at.y), "sur un côté où elle tient");
            sides[lurk.spot.side.index()] += 1;
            // jamais sous le curseur (ici, sur le côté gauche)
            let reach = lurking().on(lurk.spot.side);
            let (x, y) = (lurk.at.x, lurk.at.y);
            let under = x - reach.left - margin < cursor.x
                && cursor.x < x + reach.right + margin
                && y - reach.up - margin < cursor.y
                && cursor.y < y + reach.down + margin;
            assert!(!under, "sous le curseur : {lurk:?}");
        }
        assert!(sides[0] > 600 && sides[1] > 600, "{sides:?}");
        assert!((stood as f32 / 2000.0 - 1.0 / 7.0).abs() < 0.03, "{stood}");
        // assise sans autre bord, elle reste ; demandé, elle va guetter, ou debout
        let from = Origin::Seated { window: 9, at: Vec2::new(100.0, 100.0) };
        assert_eq!(choose(&mut rng, &with_flanks(&flanks, from, None)), Choice::Stay);
        let asked = Options { asked: true, ..with_flanks(&flanks, from, None) };
        assert!(matches!(choose(&mut rng, &asked), Choice::Flank(_) | Choice::Floor(_)));
        // un bord, et elle préfère s'asseoir
        let benches = perch::benches(&desk(), SCREEN, sitting());
        let both = Options { benches: &benches, ..with_flanks(&flanks, from, None) };
        assert!(matches!(choose(&mut rng, &Options { asked: true, ..both }), Choice::Ledge(_)));
        // sans pouvoir guetter (sa vie, ses planches) : debout, comme avant
        let without =
            Options { lurking: None, ..with_flanks(&flanks, Origin::Standing { feet: cursor }, None) };
        assert!(matches!(choose(&mut rng, &without), Choice::Floor(_)));
    }

    #[test]
    fn lurking_she_never_takes_the_same_side_twice_and_stands_now_and_then() {
        let flanks = perch::flanks(&[tall()], SCREEN, lurking());
        let left = flanks.iter().find(|f| f.side == Side::Left).unwrap();
        let at = left.at((left.lo + left.hi) / 2.0);
        let from = Origin::Lurking { support: Support::Window(1), side: Side::Left, at: at.at };
        let mut rng = Rng::new(8);
        // l'autre côté de sa fenêtre, seule autre place, pèse trois fois debout : debout, une fois sur
        // quatre
        let mut stood = 0;
        for _ in 0..2000 {
            match choose(&mut rng, &with_flanks(&flanks, from, None)) {
                Choice::Flank(lurk) => {
                    assert_eq!(lurk.spot.side, Side::Right, "jamais le même côté quand un autre existe")
                }
                Choice::Floor(_) => stood += 1,
                other => panic!("{other:?}"),
            }
        }
        let expected = 1.0 / (1.0 + LURK_OVER_FLOOR);
        assert!((stood as f32 / 2000.0 - expected).abs() < 0.04, "{stood} contre {expected}");
        // seule, sur son côté : debout (une autre place), jamais derrière son côté de nouveau
        let only = [*left];
        for _ in 0..200 {
            assert!(matches!(choose(&mut rng, &with_flanks(&only, from, None)), Choice::Floor(_)));
        }
        // et sans pouvoir se tenir debout (un écran trop bas) : plus loin le long de lui
        let low = |flanks| Options {
            screen: rect(0.0, 0.0, 3024.0, HEIGHT * 0.5),
            ..with_flanks(flanks, from, None)
        };
        for _ in 0..200 {
            let Choice::Flank(lurk) = choose(&mut rng, &low(&only)) else { panic!() };
            assert!((lurk.at.y - at.at.y).abs() >= HOP * HEIGHT, "{lurk:?}");
        }
        // un côté trop court pour aller plus loin : elle reste
        let short = [perch::Flank { lo: at.at.y - 10.0, hi: at.at.y + 10.0, ..*left }];
        assert_eq!(choose(&mut rng, &low(&short)), Choice::Stay);
    }

    /// La première graine à partir de `seed` dont la vie, lancée près de `tall`, part d'abord guetter
    /// derrière un de ses côtés (debout reste dans le tirage).
    fn lurker(seed: u64) -> u64 {
        (seed..)
            .find(|&seed| {
                let (mut roamer, mut look, mut capri) = launched(seed, true);
                let mut desk = Desk { windows: vec![tall()], ..world() };
                let first = (roamer.next() * 24.0).ceil() as u64;
                let events =
                    run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..first + 1);
                matches!(events[..], [Event::Leaves { to: Choice::Flank(_), .. }])
            })
            .expect("une graine")
    }

    /// Une vie lancée à l'image 0, qui part vers un côté de `tall` et y est sortie : l'image où elle
    /// l'est, et l'heure de son arrivée.
    fn lurking_life(seed: u64) -> (Roamer, Look, Capri, Desk, u64, f64) {
        let (mut roamer, mut look, mut capri) = launched(lurker(seed), true);
        let mut desk = Desk { windows: vec![tall()], ..world() };
        let first = (roamer.next() * 24.0).ceil() as u64;
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..first + 1);
        let [
            Event::Leaves {
                to: Choice::Flank(lurk),
                benches: 0,
                flanks: 2,
                edges: 2,
                asked: false,
                walking: false,
                way: Some(Way::Glitch),
            },
        ] = events[..]
        else {
            panic!("{events:?}")
        };
        assert_eq!(desk.reads, 1);
        let mut frame = first + 1;
        let arrived_at = loop {
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            frame += 1;
            if !events.is_empty() {
                assert_eq!(events, [Event::Arrived { seated: false, lurking: true, lost: false }]);
                break frame as f64 / 24.0;
            }
            assert!(!look.is_gone() && frame < first + 100);
        };
        assert_eq!(capri.lurking().map(|l| (l.spot.window(), l.spot.side)), Some((Some(1), lurk.spot.side)));
        assert_eq!(desk.reads, 1, "sa fenêtre relue à l'arrivée sans lire la liste de plus");
        while !look.is_here() {
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            frame += 1;
            assert!(frame < first + 200, "elle sort de derrière la fenêtre");
        }
        (roamer, look, capri, desk, frame, arrived_at)
    }

    #[test]
    fn lurking_she_looks_for_an_edge_at_her_standing_pace_and_sits_as_soon_as_one_frees_up() {
        let (mut roamer, mut look, mut capri, mut desk, frame, arrived) = lurking_life(4);
        let next = roamer.next();
        assert!((arrived + LURKING.min - 0.1..=arrived + LURKING.max + 0.1).contains(&next), "{next}");
        // à son heure, pas de bord : elle reste là, et n'ira guetter ailleurs qu'après une attente
        let due = (next * 24.0).ceil() as u64;
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..due + 1);
        assert!(
            matches!(events[..], [Event::Stays { benches: 0, flanks: 2, edges: 2, asked: false }]),
            "{events:?}"
        );
        assert!(capri.lurking().is_some() && look.is_here());
        // ni sommeil, ni éclat, même longtemps tranquille
        let calm =
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), due + 1..due + 24 * 60);
        assert!(calm.iter().all(|e| matches!(e, Event::Stays { .. })), "{calm:?}");
        assert_eq!(look.rest(), Rest::Awake);
        // un bord se libère : à son heure suivante, elle va s'asseoir
        desk.windows.insert(0, seen(2, rect(2400.0, 1000.0, 600.0, 800.0)));
        let from = due + 24 * 60;
        let events =
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), from..from + 24 * 130);
        let leaves = events.iter().find(|e| matches!(e, Event::Leaves { .. })).expect("elle part");
        assert!(matches!(leaves, Event::Leaves { to: Choice::Ledge(_), .. }), "{leaves:?}");
        assert!(events.contains(&Event::Arrived { seated: true, lurking: false, lost: false }), "{events:?}");
        assert!(capri.perched().is_some() && capri.lurking().is_none());
    }

    #[test]
    fn lurking_she_goes_to_another_side_only_after_an_ordinary_wait() {
        let (mut roamer, mut look, mut capri, mut desk, frame, arrived) = lurking_life(9);
        let side = capri.lurking().unwrap().spot.side;
        let until = ((arrived + LURK_STAY.max + LURKING.max + 5.0) * 24.0) as u64;
        let events =
            timed(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), false, frame..until);
        let (at, leaves) =
            events.iter().find(|(_, e)| matches!(e, Event::Leaves { .. })).expect("elle repart");
        assert!(*at >= arrived + LURK_STAY.min, "partie trop tôt : {at}");
        // de l'autre côté, ou debout
        match leaves {
            Event::Leaves { to: Choice::Flank(lurk), .. } => {
                assert_ne!(lurk.spot.side, side, "de l'autre côté")
            }
            Event::Leaves { to: Choice::Floor(_), .. } => {}
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn her_side_gone_she_stands_and_soon_moves_and_unchecked_she_stops_lurking() {
        let (mut roamer, mut look, mut capri, mut desk, frame, _) = lurking_life(4);
        // son côté parti sans geste (sa veille posée l'a vu) : un côté perdu, et elle repart vite,
        // depuis un bord de l'écran ou debout en bas de l'écran s'il n'y a rien d'autre (pas
        // d'attente de guetteuse)
        desk.windows.clear();
        capri.take_off();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
        let now = frame as f64 / 24.0;
        assert!((now + LOST.min..=now + LOST.max).contains(&roamer.next()), "{}", roamer.next());
        assert!(look.is_here() && capri.stance() == Stance::Floating);
        let until = frame + ((LOST.max + 1.0) * 24.0) as u64;
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame + 1..until);
        let outskirts = |to: &Choice| match to {
            Choice::Floor(_) => true,
            Choice::Flank(lurk) => lurk.spot.support == Support::Screen,
            Choice::Ledge(_) | Choice::Stay => false,
        };
        assert!(
            events.iter().any(|e| matches!(e, Event::Leaves { to, asked: false, .. } if outskirts(to))),
            "elle repart : {events:?}"
        );
        // de même si son côté est parti pendant qu'elle y allait : arrivée debout, elle repart vite
        let (mut roamer, mut look, mut capri) = launched(lurker(4), true);
        let mut desk = Desk { windows: vec![tall()], ..world() };
        let first = (roamer.next() * 24.0).ceil() as u64;
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..first + 1);
        assert!(matches!(roamer.heading(), Some(Choice::Flank(_))));
        desk.windows.clear();
        let mut frame = first + 1;
        let arrived = loop {
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            frame += 1;
            if let Some(event) = events.into_iter().find(|e| matches!(e, Event::Arrived { .. })) {
                break event;
            }
            assert!(frame < first + 100);
        };
        assert_eq!(arrived, Event::Arrived { seated: false, lurking: false, lost: true });
        let until = frame + ((LOST.max + 1.0) * 24.0) as u64;
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..until);
        assert!(events.iter().any(|e| matches!(e, Event::Leaves { .. })), "elle repart : {events:?}");
        // « Vivre sa vie » décochée pendant qu'elle guette : debout, là, comme posée à la main
        let (mut roamer, mut look, mut capri, mut desk, frame, _) = lurking_life(4);
        let position = capri.position();
        roamer.set_enabled(false, frame as f64 / 24.0);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
        let now = frame as f64 / 24.0;
        assert!(capri.lurking().is_none() && capri.stance() == Stance::Floating);
        assert!((capri.position() - position).length() < 1.0, "là où elle est");
        assert!((roamer.next() - (now + BY_HAND.min)).abs() < 1e-6);
        // décochée, « Changer de place » ne la fait jamais guetter : debout en bas de l'écran
        roamer.ask();
        let events =
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame + 1..frame + 2);
        assert!(
            matches!(events[..], [Event::Leaves { to: Choice::Floor(_), asked: true, .. }]),
            "{events:?}"
        );
        // « S'asseoir sur les fenêtres » décochée (la règle de l'app : `Capri::leave_windows`) : un
        // geste aussi
        let (mut roamer, _, mut capri, _, frame, _) = lurking_life(4);
        assert_eq!(capri.leave_windows(), Some(crate::body::WindowsLeft::Side));
        let now = frame as f64 / 24.0;
        roamer.touched(now, &capri);
        assert!((roamer.next() - (now + BY_HAND.min)).abs() < 1e-6);
    }

    // --- depuis les bords de l'écran ---

    /// Ses tailles sur un écran Retina : 40 %, 80 %, 100 % et 140 % de sa hauteur d'origine.
    const SIZES: [f32; 4] = [240.0, 480.0, 600.0, 840.0];

    /// Ce que laissent la barre des menus (33 points) et un Dock (70 points) sur cet écran.
    const WORK: Rect = Rect::new(Vec2::new(0.0, 66.0), Vec2::new(3024.0, 1964.0 - 66.0 - 140.0));

    /// Debout, à la hauteur `height`.
    fn upright_at(height: f32) -> Stature {
        Stature::standing(stand::cell_size(height), stand::feet_uv(), height)
    }

    /// Ce qu'il faut pour choisir sans bord ni côté de fenêtre, à la hauteur `height`, avec ces bords
    /// de l'écran.
    fn at_the_edges<'a>(edges: &'a [Flank], height: f32, from: Origin, cursor: Option<Vec2>) -> Options<'a> {
        Options {
            benches: &[],
            flanks: &[],
            edges,
            lurking: Some(crate::look::lurking_stature(height)),
            screen: SCREEN,
            seated: crate::look::seated_stature(height),
            standing: upright_at(height),
            cursor,
            from,
            asked: false,
        }
    }

    #[test]
    fn with_neither_edge_nor_side_she_lurks_from_either_screen_edge_or_stands_now_and_then() {
        for height in SIZES {
            let need = crate::look::lurking_stature(height);
            let edges = perch::edges(WORK, need);
            assert_eq!(edges.len(), 2, "{height}");
            let floor = SCREEN.max().y - FLOOR * height - upright_at(height).reach.down;
            let mut rng = Rng::new(height as u64);
            // debout en bas de l'écran : un bord de l'écran six fois sur sept, l'un comme l'autre ;
            // debout, ailleurs en bas
            let feet = Vec2::new(1500.0, floor);
            let mut counts = [0usize; 3];
            let draws = 7000;
            for _ in 0..draws {
                match choose(&mut rng, &at_the_edges(&edges, height, Origin::Standing { feet }, None)) {
                    Choice::Flank(lurk) => {
                        assert_eq!(lurk.spot.support, Support::Screen);
                        let edge = edges.iter().find(|edge| edge.side == lurk.spot.side).unwrap();
                        assert_eq!(lurk, edge.at(lurk.at.y), "sur un bord où elle tient");
                        counts[lurk.spot.side.index()] += 1;
                    }
                    Choice::Floor(to) => {
                        assert!((to.x - feet.x).abs() >= HOP * height && to.y == floor, "{height} : {to:?}");
                        counts[2] += 1;
                    }
                    other => panic!("{height} : {other:?}"),
                }
            }
            let stood = counts[2] as f32 / draws as f32;
            assert!((stood - 1.0 / 7.0).abs() < 0.02, "{height} : {counts:?}");
            assert!((counts[0] as f32 / counts[1] as f32 - 1.0).abs() < 0.1, "{height} : {counts:?}");
            // depuis un bord de l'écran : jamais le même, et debout une fois sur quatre
            for side in Side::ALL {
                let edge = edges.iter().find(|edge| edge.side == side).unwrap();
                let at = edge.at((edge.lo + edge.hi) / 2.0).at;
                let from = Origin::Lurking { support: Support::Screen, side, at };
                let mut stood = 0;
                for _ in 0..4000 {
                    match choose(&mut rng, &at_the_edges(&edges, height, from, None)) {
                        Choice::Flank(lurk) => {
                            assert_ne!(lurk.spot.side, side, "{height} : jamais deux fois le même bord");
                        }
                        Choice::Floor(_) => stood += 1,
                        other => panic!("{height} : {other:?}"),
                    }
                }
                assert!((stood as f32 / 4000.0 - 0.25).abs() < 0.03, "{height}, {side:?} : {stood}");
            }
            // ni l'autre bord ni debout (un écran trop bas pour se tenir debout, son seul bord) :
            // plus loin le long du sien ; un bord trop court pour ça, elle reste
            let only = [edges[0]];
            let mid = only[0].at((only[0].lo + only[0].hi) / 2.0).at;
            let from = Origin::Lurking { support: Support::Screen, side: only[0].side, at: mid };
            let low = Options {
                screen: rect(0.0, 0.0, 3024.0, height * 0.5),
                ..at_the_edges(&only, height, from, None)
            };
            if only[0].hi - only[0].lo >= 2.0 * HOP * height {
                let Choice::Flank(lurk) = choose(&mut rng, &low) else { panic!("{height}") };
                assert!((lurk.at.y - mid.y).abs() >= HOP * height && lurk.spot.side == only[0].side);
            }
            let short = [Flank { lo: mid.y - 1.0, hi: mid.y + 1.0, ..only[0] }];
            let low = Options { edges: &short, ..low };
            assert_eq!(choose(&mut rng, &low), Choice::Stay, "{height}");
        }
    }

    #[test]
    fn at_the_screen_edges_she_never_appears_under_the_cursor_and_rather_takes_a_window_side() {
        for height in SIZES {
            let need = crate::look::lurking_stature(height);
            let edges = perch::edges(WORK, need);
            let margin = AVOID * height;
            // le curseur près du bord gauche de l'écran, au milieu
            let cursor = Vec2::new(40.0, 1000.0);
            let mut rng = Rng::new(31);
            let from = Origin::Standing { feet: Vec2::new(1500.0, 1900.0) };
            let mut lefts = 0;
            for _ in 0..2000 {
                if let Choice::Flank(lurk) =
                    choose(&mut rng, &at_the_edges(&edges, height, from, Some(cursor)))
                {
                    let reach = need.on(lurk.spot.side);
                    assert!(
                        !close_to(cursor, lurk.at, reach, margin - 0.5),
                        "{height} : sous le curseur : {lurk:?}"
                    );
                    lefts += usize::from(lurk.spot.side == Side::Right);
                }
            }
            // au bord gauche quand même, plus haut ou plus bas que le curseur, si la place y est
            let left = edges.iter().find(|edge| edge.side == Side::Right).unwrap();
            if left.hi - left.lo > 2.0 * (need.right.up + need.right.down + 2.0 * margin) {
                assert!(lefts > 100, "{height} : {lefts}");
            }
            // un côté de fenêtre libre : elle le préfère toujours aux bords de l'écran (debout reste
            // dans le tirage)
            let window = seen(1, rect(600.0, 40.0, 1600.0, 1900.0));
            let flanks = perch::flanks(&[window], SCREEN, need);
            assert!(!flanks.is_empty(), "{height}");
            let both = Options { flanks: &flanks, ..at_the_edges(&edges, height, from, None) };
            for _ in 0..200 {
                match choose(&mut rng, &both) {
                    Choice::Flank(lurk) => assert_eq!(lurk.spot.window(), Some(1), "{height}"),
                    Choice::Floor(_) => {}
                    other => panic!("{height} : {other:?}"),
                }
            }
            // assise sans autre bord : elle reste ; demandé, un bord de l'écran ou debout
            let seated = Origin::Seated { window: 9, at: Vec2::new(100.0, 100.0) };
            assert_eq!(choose(&mut rng, &at_the_edges(&edges, height, seated, None)), Choice::Stay);
            let asked = Options { asked: true, ..at_the_edges(&edges, height, seated, None) };
            assert!(matches!(choose(&mut rng, &asked), Choice::Flank(_) | Choice::Floor(_)));
            // derrière une fenêtre dont il ne reste aucun côté où tenir : un bord de l'écran ou debout,
            // d'elle-même comme demandé
            let behind = Origin::Lurking {
                support: Support::Window(9),
                side: Side::Left,
                at: Vec2::new(500.0, 900.0),
            };
            for asked in [false, true] {
                let options = Options { asked, ..at_the_edges(&edges, height, behind, None) };
                match choose(&mut rng, &options) {
                    Choice::Flank(lurk) => assert_eq!(lurk.spot.support, Support::Screen),
                    Choice::Floor(_) => {}
                    other => panic!("{height} : {other:?}"),
                }
            }
            // sans pouvoir guetter (sa vie, ses planches debout) : debout seulement, comme avant
            let without = Options { lurking: None, ..at_the_edges(&edges, height, from, None) };
            for _ in 0..100 {
                assert!(matches!(choose(&mut rng, &without), Choice::Floor(_)), "{height}");
            }
        }
    }

    /// Lancée à l'image 0, là, à la hauteur `height`, avec ses planches de vie.
    fn launched_at(seed: u64, height: f32) -> (Roamer, Look, Capri) {
        let mut look = dressed();
        look.set_height(height);
        let mut capri = body(&look);
        capri.step(0.0, 0);
        look.enter(&mut capri, 0);
        (Roamer::new(seed, 0.0, true), look, capri)
    }

    /// « Changer de place » jusqu'à ce qu'elle guette depuis un bord de l'écran, sortie tout entière
    /// (sur `desk`, sans fenêtre où guetter) ; rend l'image où elle l'est.
    fn to_an_edge(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        from: u64,
    ) -> u64 {
        let mut frame = from;
        for _ in 0..60 {
            roamer.ask();
            run(roamer, look, capri, desk, Busy::default(), frame..frame + 1);
            frame += 1;
            for _ in 0..100 {
                if look.is_here() {
                    break;
                }
                run(roamer, look, capri, desk, Busy::default(), frame..frame + 1);
                frame += 1;
            }
            if look.is_here() && capri.lurking().is_some_and(|lurk| lurk.spot.support == Support::Screen) {
                return frame;
            }
        }
        panic!("elle ne guette jamais depuis un bord de l'écran");
    }

    /// Sur l'écran : pas de fenêtre, la case « S'asseoir » décochée, la barre des menus et un Dock.
    fn open_screen() -> Desk {
        Desk { windows: Vec::new(), perch: false, work: Some(WORK), ..world() }
    }

    #[test]
    fn without_windows_nor_perching_she_lurks_from_both_screen_edges_and_stands_now_and_then() {
        for height in SIZES {
            let (mut roamer, mut look, mut capri) = launched_at(3, height);
            let mut desk = open_screen();
            let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            assert_eq!(desk.reads, 0, "{height} : aucune lecture de la liste");
            // la pose : penchée vers l'intérieur de l'écran, coupée à son bord ; ce qui se voit d'elle
            // dans la part de l'écran où elle guette, jamais vide ; son corps, lui, dépasse
            let lurk = capri.lurking().unwrap();
            let picture = look.picture(&capri);
            let lean = picture.lean.expect("penchée");
            assert_eq!((lean.wall, lean.side), (lurk.at.x, lurk.spot.side));
            assert!(lurk.at.x == WORK.min.x || lurk.at.x == WORK.max().x, "{height} : {lurk:?}");
            let seen = look.visible(&capri);
            assert!(seen.size.x > 0.0 && seen.size.y > 0.0, "{height} : {seen:?}");
            assert!(
                seen.min.x >= WORK.min.x - 0.01
                    && seen.max().x <= WORK.max().x + 0.01
                    && seen.min.y >= WORK.min.y
                    && seen.max().y <= WORK.max().y,
                "{height} : {seen:?}"
            );
            assert!(capri.position().x < 0.0 || capri.position().x + capri.size().x > SCREEN.max().x);
            // sa vie, deux heures : les deux bords, debout de temps en temps, et jamais une lecture
            let events = timed(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                frame..frame + 24 * 3600 * 2,
            );
            frame += 24 * 3600 * 2;
            let mut counts = [0usize; 3];
            let mut arrived: Option<f64> = None;
            for &(at, event) in &events {
                match event {
                    Event::Leaves { to: Choice::Flank(lurk), asked: false, .. } => {
                        counts[lurk.spot.side.index()] += 1;
                        assert!(arrived.is_none_or(|was| at - was >= LURK_STAY.min), "{height} : trop tôt");
                    }
                    Event::Leaves { to: Choice::Floor(_), asked: false, .. } => counts[2] += 1,
                    Event::Leaves { .. } => panic!("{height} : {event:?}"),
                    Event::Arrived { lurking, .. } => arrived = lurking.then_some(at),
                    _ => {}
                }
            }
            assert!(counts[0] >= 2 && counts[1] >= 2 && counts[2] >= 1, "{height} : {counts:?}");
            assert_eq!(desk.reads, 0, "{height}");
            assert!(frame > 0);
        }
    }

    /// Le curseur à côté de ce qui se voit d'elle, vers l'intérieur de l'écran (ou dehors de sa
    /// fenêtre), à `gap` de sa hauteur debout, à mi-hauteur.
    fn beside(look: &Look, capri: &Capri, gap: f32) -> Vec2 {
        let seen = look.visible(capri);
        let lurk = capri.lurking().expect("guettant");
        let gap = gap * look.stature().height;
        let x = match lurk.spot.side {
            Side::Right => seen.max().x + gap,
            Side::Left => seen.min.x - gap,
        };
        Vec2::new(x, seen.min.y + seen.size.y / 2.0)
    }

    /// Ce que disent ses pas, ses dérobades seulement.
    fn shies(events: &[Event]) -> Vec<(Lurk, bool)> {
        events
            .iter()
            .filter_map(|event| match *event {
                Event::Shies { to, again } => Some((to, again)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_cursor_lingering_near_her_makes_her_withdraw_and_come_out_elsewhere_far_from_it() {
        for height in SIZES {
            let (mut roamer, mut look, mut capri) = launched_at(4, height);
            let mut desk = open_screen();
            let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            let here = capri.lurking().unwrap();
            // un curseur qui ne fait que passer : rien
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 3);
            frame += 3;
            assert!(shies(&events).is_empty(), "{height} : {events:?}");
            desk.cursor = None;
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            frame += 1;
            // il s'attarde : elle se retire en glissant, son bandeau avec elle, pour ressortir ailleurs
            let cursor = beside(&look, &capri, SHY * 0.5);
            desk.cursor = Some(cursor);
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
            frame += 12;
            let [(to, false)] = shies(&events)[..] else { panic!("{height} : {events:?}") };
            assert_eq!(to.spot.support, Support::Screen);
            assert_ne!(to.spot.side, here.spot.side, "{height} : ailleurs");
            assert!(look.is_retreating() && look.is_away() && !look.is_here() && capri.is_gliding());
            let reach = crate::look::lurking_stature(height).on(to.spot.side);
            assert!(!close_to(cursor, to.at, reach, AVOID * height - 0.5), "{height} : sous le curseur");
            let mut arrived = Vec::new();
            for _ in 0..120 {
                arrived.extend(run(
                    &mut roamer,
                    &mut look,
                    &mut capri,
                    &mut desk,
                    Busy::default(),
                    frame..frame + 1,
                ));
                frame += 1;
                if look.is_here() {
                    break;
                }
            }
            assert!(
                arrived.contains(&Event::Arrived { seated: false, lurking: true, lost: false }),
                "{arrived:?}"
            );
            assert_eq!(capri.lurking().map(|lurk| lurk.at), Some(to.at), "{height}");
        }
    }

    #[test]
    fn the_cursor_on_her_never_makes_her_shy_until_it_has_gone_away_and_come_back() {
        for height in SIZES {
            let (mut roamer, mut look, mut capri) = launched_at(5, height);
            let mut desk = open_screen();
            let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            let seen = look.visible(&capri);
            // sur ce qui se voit d'elle, deux secondes, puis juste à côté, deux secondes : elle reste
            desk.cursor = Some(seen.min + seen.size * 0.5);
            let mut events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 48);
            frame += 48;
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            events.extend(run(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                frame..frame + 48,
            ));
            frame += 48;
            // de même, le curseur près d'elle quand elle se sait survolée (son masque, pour l'app)
            let hovered = Busy { hovered: true, ..Busy::default() };
            events.extend(run(&mut roamer, &mut look, &mut capri, &mut desk, hovered, frame..frame + 48));
            frame += 48;
            assert!(shies(&events).is_empty() && look.is_here(), "{height} : {events:?}");
            // il s'éloigne, puis revient s'attarder : elle se dérobe
            desk.cursor = Some(beside(&look, &capri, SHY * 3.0));
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            frame += 1;
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
            assert_eq!(shies(&events).len(), 1, "{height} : {events:?}");
        }
    }

    #[test]
    fn she_is_never_shy_when_she_has_something_to_say_or_show() {
        for busy in [Busy { talking: true, ..Busy::default() }, Busy { showing: true, ..Busy::default() }] {
            let (mut roamer, mut look, mut capri) = launched_at(6, HEIGHT);
            let mut desk = open_screen();
            let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let events = run(&mut roamer, &mut look, &mut capri, &mut desk, busy, frame..frame + 24 * 10);
            frame += 24 * 10;
            assert!(shies(&events).is_empty() && look.is_here(), "{busy:?} : {events:?}");
            // fini, le curseur toujours là : elle le laisse faire ; parti et revenu : elle se dérobe
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 24);
            frame += 24;
            assert!(shies(&events).is_empty(), "{busy:?} : {events:?}");
            desk.cursor = None;
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            frame += 1;
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
            assert_eq!(shies(&events).len(), 1, "{busy:?} : {events:?}");
        }
        // sa vie décochée : elle ne guette plus, et n'est jamais timide
        let (mut roamer, mut look, mut capri) = launched_at(6, HEIGHT);
        let mut desk = open_screen();
        let frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
        desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
        roamer.set_enabled(false, frame as f64 / 24.0);
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 48);
        assert!(shies(&events).is_empty() && capri.lurking().is_none(), "{events:?}");
    }

    #[test]
    fn she_dodges_at_most_twice_in_a_row_then_lets_herself_be_approached_a_good_while() {
        for height in SIZES {
            let (mut roamer, mut look, mut capri) = launched_at(7, height);
            let mut desk = open_screen();
            let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            // le curseur la poursuit : à côté d'elle dès qu'elle est sortie
            let mut dodges = Vec::new();
            let start = frame;
            while frame < start + 24 * 60 {
                if look.is_here() && capri.lurking().is_some() {
                    desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
                }
                let events =
                    run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
                dodges.extend(shies(&events).into_iter().map(|_| frame));
                frame += 1;
            }
            assert_eq!(dodges.len(), DODGES as usize, "{height} : {dodges:?}");
            assert!(look.is_here() && capri.lurking().is_some(), "{height} : elle se laisse approcher");
            // le temps qu'il faut, le curseur reparti puis revenu : de nouveau timide
            let last = *dodges.last().unwrap();
            let after = last + (TAME * 24.0) as u64 + 24;
            desk.cursor = None;
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..after);
            frame = after;
            // (elle a pu changer de place d'elle-même entre-temps : sortie là où elle est)
            to_an_edge_if_needed(&mut roamer, &mut look, &mut capri, &mut desk, &mut frame);
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
            assert_eq!(shies(&events).len(), 1, "{height} : {events:?}");
        }
    }

    /// Le curseur s'éloigne un pas (ce qu'elle laissait faire est oublié), puis la poursuit pendant
    /// `seconds` : à côté d'elle dès qu'elle est sortie. Rend les images de ses dérobades.
    fn chase(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        busy: Busy,
        frame: &mut u64,
        seconds: u64,
    ) -> Vec<u64> {
        desk.cursor = None;
        run(roamer, look, capri, desk, busy, *frame..*frame + 1);
        *frame += 1;
        let mut dodges = Vec::new();
        let start = *frame;
        while *frame < start + 24 * seconds {
            if look.is_here() && capri.lurking().is_some() {
                desk.cursor = Some(beside(look, capri, SHY * 0.5));
            }
            let events = run(roamer, look, capri, desk, busy, *frame..*frame + 1);
            dodges.extend(shies(&events).into_iter().map(|_| *frame));
            *frame += 1;
        }
        dodges
    }

    #[test]
    fn each_shyness_dodges_its_own_number_of_times_then_lets_herself_be_approached_its_own_while() {
        assert_eq!(Shyness::default(), Shyness::Normal, "normale par défaut");
        assert_eq!((Shyness::Normal.dodges(), Shyness::Normal.tame()), (DODGES, TAME), "le lot 13");
        assert_eq!((Shyness::Wary.dodges(), Shyness::Wary.tame()), (3, 60.0));
        assert!(Shyness::Wary.dodges() > DODGES && Shyness::Wary.tame() < TAME);
        for height in SIZES {
            for shyness in Shyness::ALL {
                let (mut roamer, mut look, mut capri) = launched_at(7, height);
                roamer.set_shyness(shyness);
                assert_eq!(roamer.shyness(), shyness);
                let mut desk = open_screen();
                let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
                let busy = Busy::default();
                let dodges = chase(&mut roamer, &mut look, &mut capri, &mut desk, busy, &mut frame, 50);
                assert_eq!(dodges.len(), shyness.dodges() as usize, "{height}, {shyness:?} : {dodges:?}");
                // à tous les niveaux, elle finit là, à portée de main
                assert!(look.is_here() && capri.lurking().is_some(), "{height}, {shyness:?}");
                if shyness == Shyness::Off {
                    continue;
                }
                // juste avant la fin de sa trêve, le curseur reparti puis revenu : encore apprivoisée
                let last = *dodges.last().unwrap();
                let tame = (shyness.tame() * 24.0) as u64;
                if shyness == Shyness::Wary {
                    let before = last + tame - 48;
                    desk.cursor = None;
                    run(&mut roamer, &mut look, &mut capri, &mut desk, busy, frame..before);
                    frame = before;
                    to_an_edge_if_needed(&mut roamer, &mut look, &mut capri, &mut desk, &mut frame);
                    desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
                    let events = run(&mut roamer, &mut look, &mut capri, &mut desk, busy, frame..frame + 12);
                    frame += 12;
                    assert!(shies(&events).is_empty(), "{height} : {events:?}");
                }
                // sa trêve passée : de nouveau timide
                let after = (last + tame + 24).max(frame + 1);
                desk.cursor = None;
                run(&mut roamer, &mut look, &mut capri, &mut desk, busy, frame..after);
                frame = after;
                to_an_edge_if_needed(&mut roamer, &mut look, &mut capri, &mut desk, &mut frame);
                desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
                let events = run(&mut roamer, &mut look, &mut capri, &mut desk, busy, frame..frame + 12);
                assert_eq!(shies(&events).len(), 1, "{height}, {shyness:?} : {events:?}");
            }
        }
    }

    #[test]
    fn at_every_shyness_she_is_never_shy_with_something_to_say_or_show_nor_under_the_cursor() {
        for shyness in Shyness::ALL {
            for busy in [Busy { talking: true, ..Busy::default() }, Busy { showing: true, ..Busy::default() }]
            {
                let (mut roamer, mut look, mut capri) = launched_at(6, HEIGHT);
                roamer.set_shyness(shyness);
                let mut desk = open_screen();
                let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
                let dodges = chase(&mut roamer, &mut look, &mut capri, &mut desk, busy, &mut frame, 10);
                assert!(dodges.is_empty() && look.is_here(), "{shyness:?}, {busy:?} : {dodges:?}");
            }
            // le curseur sur ce qui se voit d'elle, ou qu'elle sait sur elle : elle reste
            let (mut roamer, mut look, mut capri) = launched_at(5, HEIGHT);
            roamer.set_shyness(shyness);
            let mut desk = open_screen();
            let frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            let seen = look.visible(&capri);
            desk.cursor = Some(seen.min + seen.size * 0.5);
            let mut events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 48);
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let hovered = Busy { hovered: true, ..Busy::default() };
            events.extend(run(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                hovered,
                frame + 48..frame + 96,
            ));
            assert!(shies(&events).is_empty() && look.is_here(), "{shyness:?} : {events:?}");
        }
    }

    #[test]
    fn changing_her_shyness_counts_from_the_next_step() {
        let (mut roamer, mut look, mut capri) = launched_at(7, HEIGHT);
        let mut desk = open_screen();
        let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
        let busy = Busy::default();
        // normale : deux dérobades, puis apprivoisée ; passée farouche, une de plus
        let dodges = chase(&mut roamer, &mut look, &mut capri, &mut desk, busy, &mut frame, 30);
        assert_eq!(dodges.len(), 2, "{dodges:?}");
        roamer.set_shyness(Shyness::Wary);
        let dodges = chase(&mut roamer, &mut look, &mut capri, &mut desk, busy, &mut frame, 30);
        assert_eq!(dodges.len(), 1, "{dodges:?}");
        // passée sans timidité : plus rien, la trêve finie ou non
        roamer.set_shyness(Shyness::Off);
        let dodges = chase(&mut roamer, &mut look, &mut capri, &mut desk, busy, &mut frame, 120);
        assert!(dodges.is_empty() && look.is_here(), "{dodges:?}");
        // et de nouveau timide (sa trêve farouche est passée depuis longtemps)
        roamer.set_shyness(Shyness::Wary);
        to_an_edge_if_needed(&mut roamer, &mut look, &mut capri, &mut desk, &mut frame);
        let dodges = chase(&mut roamer, &mut look, &mut capri, &mut desk, busy, &mut frame, 30);
        assert_eq!(dodges.len(), 3, "{dodges:?}");
    }

    #[test]
    fn a_shyness_is_kept_under_a_name_that_never_changes() {
        assert_eq!(Shyness::ALL.map(Shyness::key), ["aucune", "normale", "farouche"]);
        for level in Shyness::ALL {
            assert_eq!(Shyness::from_key(level.key()), Some(level));
        }
        for strange in ["", "Normale", "normal", " farouche"] {
            assert_eq!(Shyness::from_key(strange), None, "{strange}");
        }
    }

    /// Si elle ne guette plus depuis un bord de l'écran (sa vie l'a fait changer de place), l'y
    /// remettre, sortie tout entière.
    fn to_an_edge_if_needed(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        frame: &mut u64,
    ) {
        while !look.is_here() {
            run(roamer, look, capri, desk, Busy::default(), *frame..*frame + 1);
            *frame += 1;
        }
        if capri.lurking().is_none_or(|lurk| lurk.spot.support != Support::Screen) {
            *frame = to_an_edge(roamer, look, capri, desk, *frame);
        }
    }

    /// Une vie à la hauteur `height`, sur un écran dont la part où elle guette ne laisse qu'un de ses
    /// bords (celui de sa pose la plus étroite), trop bas pour aller plus loin le long de lui : elle y
    /// guette, sortie ; l'image où elle l'est, et sa place.
    fn alone_on_an_edge(height: f32) -> (Roamer, Look, Capri, Desk, u64, Lurk) {
        let need = crate::look::lurking_stature(height);
        let (thin, wide) = (need.right.right, need.left.left);
        assert_ne!(thin, wide);
        let reach = if thin < wide { need.right } else { need.left };
        let width = (thin + wide) / 2.0;
        let tall = reach.up + reach.down + 2.0 * CORNER_GAP * height + HOP * height * 0.5;
        let work = rect(0.0, 300.0, width, tall);
        let edges = perch::edges(work, need);
        assert_eq!(edges.len(), 1, "{height} : {edges:?}");
        let (mut roamer, mut look, mut capri) = launched_at(8, height);
        let mut desk = Desk { work: Some(work), ..open_screen() };
        let frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
        let here = capri.lurking().unwrap();
        (roamer, look, capri, desk, frame, here)
    }

    #[test]
    fn nowhere_else_she_waits_behind_her_edge_until_the_cursor_goes_then_comes_out_there() {
        // le curseur s'en va ; il reste ; elle a quelque chose à montrer ; sa vie décochée
        for height in SIZES {
            for case in ["parti", "resté", "à montrer", "décochée"] {
                let (mut roamer, mut look, mut capri, mut desk, mut frame, here) = alone_on_an_edge(height);
                desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
                // la dérobade, image par image : son heure
                let dodged = loop {
                    let events =
                        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
                    frame += 1;
                    if let [(to, again)] = shies(&events)[..] {
                        assert_eq!((to, again), (here, true), "{height}, {case}");
                        break (frame - 1) as f64 / 24.0;
                    }
                    assert!(frame < 1000, "{height}, {case} : jamais timide");
                };
                // retirée tout entière, elle attend derrière son bord tant que le curseur est là
                let retreat = frame + (f64::from(GLIDE) * 24.0) as u64 + 2;
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..retreat);
                frame = retreat;
                assert!(look.is_between() && roamer.is_lying_low(), "{height}, {case}");
                assert_eq!(capri.lurk_out(), Some(0.0));
                let mut busy = Busy::default();
                match case {
                    // il s'en va : elle ressort là, tout de suite
                    "parti" => desk.cursor = Some(Vec2::new(2900.0, 1800.0)),
                    // quelque chose à montrer (au-dessus de sa tête, ou qui l'attend) : tout de suite
                    "à montrer" => busy.showing = true,
                    // sa vie décochée : elle n'attend plus (et ne guette plus : debout, là)
                    "décochée" => roamer.set_enabled(false, frame as f64 / 24.0),
                    _ => {}
                }
                let mut events = Vec::new();
                let mut waited = 0;
                while look.is_between() {
                    events.extend(run(&mut roamer, &mut look, &mut capri, &mut desk, busy, frame..frame + 1));
                    frame += 1;
                    waited += usize::from(look.is_between());
                    assert!(frame < 2000, "{height}, {case} : elle attend depuis {waited} images");
                }
                let arrived = (frame - 1) as f64 / 24.0;
                assert!(!roamer.is_lying_low(), "{height}, {case}");
                if case == "resté" {
                    // le curseur resté : `LIE_LOW` après sa glissade, ni avant ni bien après
                    let lasted = arrived - dodged;
                    let expected = f64::from(GLIDE) + LIE_LOW;
                    assert!(
                        lasted >= expected - 1e-9 && lasted <= expected + 2.0 / 24.0,
                        "{height} : ressortie {lasted} s après sa dérobade, au lieu de {expected}"
                    );
                } else {
                    assert_eq!(waited, 0, "{height}, {case} : elle a attendu {waited} images");
                }
                let lurking = case != "décochée";
                assert!(
                    events.contains(&Event::Arrived { seated: false, lurking, lost: false }),
                    "{height}, {case} : {events:?}"
                );
                if lurking {
                    assert_eq!(
                        capri.lurking().map(|lurk| lurk.at),
                        Some(here.at),
                        "{height} : là où elle était"
                    );
                }
            }
        }
    }

    #[test]
    fn shy_she_rather_comes_out_behind_a_window_side_than_at_the_other_edge_of_the_screen() {
        for height in SIZES {
            // aux bords de l'écran, sans fenêtre ; puis une grande fenêtre s'ouvre, dont les côtés la
            // porteraient
            let (mut roamer, mut look, mut capri) = launched_at(10, height);
            let mut desk = Desk { perch: true, ..open_screen() };
            let frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            let window = seen(1, rect(700.0, 66.0, 1600.0, 1758.0));
            let need = crate::look::lurking_stature(height);
            assert!(!perch::flanks(&[window], SCREEN, need).is_empty(), "{height}");
            desk.windows = vec![window];
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let reads = desk.reads;
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
            let [(to, false)] = shies(&events)[..] else { panic!("{height} : {events:?}") };
            assert_eq!(to.spot.window(), Some(1), "{height} : derrière la fenêtre, pas à l'autre bord");
            assert_eq!(desk.reads, reads + 1, "une lecture, pour décider");
            // la case « S'asseoir » décochée : à l'autre bord de l'écran, sans lire la liste
            let (mut roamer, mut look, mut capri) = launched_at(10, height);
            let mut desk = Desk { perch: false, ..open_screen() };
            let frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            let side = capri.lurking().unwrap().spot.side;
            desk.windows = vec![window];
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
            let [(to, false)] = shies(&events)[..] else { panic!("{height} : {events:?}") };
            assert_eq!((to.spot.support, desk.reads), (Support::Screen, 0), "{height}");
            assert_ne!(to.spot.side, side);
        }
    }

    /// La marge de `perch::CORNER`, de sa hauteur.
    const CORNER_GAP: f32 = perch::CORNER;

    #[test]
    fn withdrawing_she_can_still_be_caught_without_a_jump_and_stays_where_she_is_taken() {
        for height in SIZES {
            let (mut roamer, mut look, mut capri) = launched_at(9, height);
            let mut desk = open_screen();
            let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
            desk.cursor = Some(beside(&look, &capri, SHY * 0.5));
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
            frame += 12;
            assert_eq!(shies(&events).len(), 1, "{height}");
            // à mi-chemin de sa retraite
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 3);
            frame += 3;
            assert!(look.is_retreating() && capri.is_gliding(), "{height}");
            let seen = look.visible(&capri);
            let at = seen.min + seen.size * 0.5;
            assert!(look.is_over(&capri, at), "{height} : ce qui se voit d'elle l'attrape encore");
            let picture = look.picture(&capri);
            let held = picture.lean.expect("penchée").upright(at) - picture.rect.min;
            let grab = crate::input::Grab { at, since: frame as f64 / 24.0, trail: Vec::new() };
            assert!(look.hold(&mut capri, &grab), "{height}");
            assert!((capri.position() + held - at).length() < 0.01, "{height} : un saut à la prise");
            desk.cursor = Some(at);
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 48);
            frame += 48;
            assert!(events.is_empty(), "{height} : {events:?}");
            assert!(look.is_here() && capri.is_held() && roamer.heading().is_none() && !look.is_traveling());
            // lâchée : elle reste là où on l'a mise
            capri.release(frame as f64 / 24.0);
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
            let now = frame as f64 / 24.0;
            assert!((roamer.next() - (now + BY_HAND.min)).abs() < 1e-6, "{height}");
        }
    }

    #[test]
    fn with_only_the_screen_edges_she_still_stands_and_dozes_standing_now_and_then() {
        let mut slept = 0;
        for seed in 0..6 {
            let (mut roamer, mut look, mut capri) = resting(seed, true, false);
            let mut desk = open_screen();
            let never = |_: f64| false;
            let events = lived(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                1..24 * 3600 * 3,
                4,
                &never,
            );
            let edges = events
                .iter()
                .filter(|(_, e)| matches!(e, Event::Leaves { to: Choice::Flank(_), .. }))
                .count();
            assert!(edges > 3, "graine {seed} : {edges}");
            slept += usize::from(events.iter().any(|(_, e)| *e == Event::FallsAsleep { lying: false }));
        }
        assert!(slept >= 5, "elle s'endort debout dans {slept} vies sur 6");
    }

    /// Un cas réel, sur un écran de 1512 × 982 points (Retina), la barre des menus de 33 points, le
    /// Dock masqué, elle à 80 %, ses planches de repos là : 50 graines de quatre heures. Rend, en
    /// tout, ses départs vers chaque place (`slot` : d'après où elle va) et, par graine, combien de
    /// fois elle s'est endormie debout.
    fn real_case(windows: &[Seen], slot: impl Fn(&Choice) -> usize) -> ([usize; 4], Vec<usize>) {
        let work = rect(0.0, 66.0, 3024.0, 1898.0);
        let height = 480.0;
        let never = |_: f64| false;
        let mut totals = [0usize; 4];
        let mut dozes = Vec::new();
        for seed in 0..50 {
            let (mut roamer, mut look, mut capri) = resting(seed, true, false);
            look.set_height(height);
            capri.set_size(look.standing_size());
            let mut desk = Desk { windows: windows.to_vec(), work: Some(work), ..world() };
            let hours = 24 * 3600 * 4;
            let events = lived(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                1..hours,
                12,
                &never,
            );
            let mut counts = [0usize; 4];
            for (_, event) in &events {
                if let Event::Leaves { to, .. } = event {
                    counts[slot(to)] += 1;
                }
            }
            assert!(
                counts[0] > 0 && counts[1] > 0 && counts[2] > 0 && counts[3] == 0,
                "graine {seed} : {counts:?}"
            );
            for (total, count) in totals.iter_mut().zip(counts) {
                *total += count;
            }
            dozes.push(
                events.iter().filter(|(_, event)| *event == Event::FallsAsleep { lying: false }).count(),
            );
        }
        (totals, dozes)
    }

    #[test]
    fn the_real_cases_she_lurks_from_both_places_stands_now_and_then_and_still_dozes_standing() {
        let height = 480.0;
        let need = crate::look::lurking_stature(height);
        let sitting = crate::look::seated_stature(height);
        let work = rect(0.0, 66.0, 3024.0, 1898.0);
        // une seule fenêtre ordinaire, de (0, 33) à (1512, 982) : ni bord ni côté, les deux bords de
        // l'écran
        let alone = [seen(1, rect(0.0, 66.0, 3024.0, 1898.0))];
        assert!(perch::benches(&alone, SCREEN, sitting).is_empty());
        assert!(perch::flanks(&alone, SCREEN, need).is_empty());
        assert_eq!(perch::edges(work, need).len(), 2);
        let edge = |to: &Choice| match to {
            Choice::Flank(lurk) if lurk.spot.support == Support::Screen => lurk.spot.side.index(),
            Choice::Floor(_) => 2,
            _ => 3,
        };
        // et une autre devant, de (185, 104) à (1302, 815) : ses deux côtés, aucun bord
        let front = [seen(2, rect(370.0, 208.0, 2234.0, 1422.0)), alone[0]];
        assert!(perch::benches(&front, SCREEN, sitting).is_empty());
        assert_eq!(perch::flanks(&front, SCREEN, need).len(), 2);
        let side = |to: &Choice| match to {
            Choice::Flank(lurk) if lurk.spot.window() == Some(2) => lurk.spot.side.index(),
            Choice::Floor(_) => 2,
            _ => 3,
        };
        for (name, windows, slot) in [
            ("une fenêtre plein écran", &alone[..], &edge as &dyn Fn(&Choice) -> usize),
            ("une fenêtre devant", &front[..], &side as &dyn Fn(&Choice) -> usize),
        ] {
            let (totals, dozes) = real_case(windows, slot);
            let all: usize = totals.iter().sum();
            let (slept, seeds) =
                (dozes.iter().sum::<usize>(), dozes.iter().filter(|&&count| count > 0).count());
            println!(
                "{name}, 50 graines de 4 heures : {all} départs ; pose de gauche {}, pose de droite {}, debout \
                 {} ; endormie debout {slept} fois, dans {seeds} graines (par graine : {dozes:?})",
                totals[0], totals[1], totals[2]
            );
            // debout environ une fois sur quatre et demie (trois fois moins qu'une place où guetter)
            let stood = totals[2] as f32 / all as f32;
            assert!((0.15..0.30).contains(&stood), "{name} : {totals:?}");
            assert!(seeds >= 40, "{name} : endormie debout dans {seeds} graines sur 50");
        }
    }

    /// Avec toutes ses planches de gestes.
    fn moving() -> Look {
        moving_with(true)
    }

    /// Avec toutes ses planches de gestes, avec ou sans ses planches pour apparaître et s'effacer.
    fn moving_with(life_sheets: bool) -> Look {
        Look::new(
            Wardrobe {
                cutout: full(220, 420),
                stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
                perch: Some(PerchMasks {
                    narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
                    wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
                }),
                life: life_sheets.then(|| full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
                moves: Moves {
                    walk: Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
                    dangle: Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
                    glitch: Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
                    grin: Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
                    perch_glitch: true,
                    perch_blink_glitch: true,
                    stand_blink_glitch: true,
                },
            },
            HEIGHT,
        )
    }

    /// Lancée à l'image 0, là, avec toutes ses planches de gestes.
    fn launched_moving(seed: u64, enabled: bool) -> (Roamer, Look, Capri) {
        let mut look = moving();
        let mut capri = body(&look);
        capri.step(0.0, 0);
        look.enter(&mut capri, 0);
        (Roamer::new(seed, 0.0, enabled), look, capri)
    }

    /// « Changer de place » jusqu'à ce qu'elle parte en marchant (sans bord, debout en bas de
    /// l'écran) ; rend l'image où elle part, et où elle va.
    fn until_she_walks(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        from: u64,
    ) -> (u64, Vec2) {
        for round in 0..60 {
            let start = from + round * 400;
            roamer.ask();
            let events = run(roamer, look, capri, desk, Busy::default(), start..start + 1);
            if let [Event::Leaves { to: Choice::Floor(to), walking: true, .. }] = events[..] {
                return (start, to);
            }
            run(roamer, look, capri, desk, Busy::default(), start + 1..start + 400);
        }
        panic!("elle ne part jamais en marchant");
    }

    #[test]
    fn at_the_bottom_she_walks_left_to_her_new_place_and_fades_otherwise() {
        let (mut roamer, mut look, mut capri) = launched_moving(4, false);
        let mut desk = Desk { perch: false, ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
        let speed = look.walk_speed().expect("sa planche de marche");
        let (mut walked, mut faded, mut faded_at_floor) = (0, 0, 0);
        for round in 0..60 {
            let start = 100 + round * 400;
            let feet = capri.feet();
            roamer.ask();
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start..start + 1);
            let [Event::Leaves { to: Choice::Floor(to), walking, .. }] = events[..] else {
                panic!("{events:?}")
            };
            let at_floor = (feet.y - to.y).abs() <= 1.0;
            if walking {
                walked += 1;
                assert!(at_floor && to.x < feet.x, "de là où elle est, vers la gauche : {feet:?} → {to:?}");
                assert!(f64::from((feet.x - to.x) / speed) <= WALK_LONGEST);
                assert_eq!((roamer.walking_to(), roamer.heading()), (Some(to), None));
                assert!(look.is_walking(&capri) && look.is_here() && !look.is_traveling());
                let mut last = capri.feet().x;
                let mut arrived = Vec::new();
                for frame in start + 1..start + 400 {
                    arrived =
                        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
                    assert!(capri.feet().x <= last + 1e-3, "jamais à reculons, image {frame}");
                    assert!(look.is_here() && !look.is_gone(), "toujours là, image {frame}");
                    last = capri.feet().x;
                    if !arrived.is_empty() {
                        break;
                    }
                }
                assert_eq!(arrived, [Event::Arrived { seated: false, lurking: false, lost: false }]);
                assert!((capri.feet().x - to.x).abs() <= 1.0 && !look.is_walking(&capri));
                assert_eq!(roamer.walking_to(), None);
            } else {
                faded += 1;
                if at_floor {
                    faded_at_floor += 1;
                    // vers la droite (elle regarde à gauche), ou trop loin pour y marcher
                    assert!(
                        to.x > feet.x || f64::from((feet.x - to.x) / speed) > WALK_LONGEST,
                        "{feet:?} → {to:?}"
                    );
                }
                assert!(look.is_traveling());
            }
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 1..start + 400);
            assert!(look.is_here() && !look.is_walking(&capri));
        }
        assert!(walked >= 5 && faded >= 5 && faded_at_floor >= 3, "{walked} {faded} {faded_at_floor}");

        // sans sa planche de marche : elle s'efface toujours, comme avant
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = Desk { perch: false, ..world() };
        for round in 0..20 {
            let start = 100 + round * 400;
            roamer.ask();
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start..start + 1);
            assert!(matches!(events[..], [Event::Leaves { walking: false, .. }]), "{events:?}");
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 1..start + 400);
        }
    }

    #[test]
    fn talked_to_while_walking_she_stops_there_and_asked_she_refuses() {
        let (mut roamer, mut look, mut capri) = launched_moving(4, false);
        let mut desk = Desk { perch: false, ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
        let (start, to) = until_she_walks(&mut roamer, &mut look, &mut capri, &mut desk, 100);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 1..start + 12);
        roamer.ask();
        let events =
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 12..start + 13);
        assert_eq!(events, [Event::Refused(Hold::Walking)]);
        assert!(look.is_walking(&capri));
        // on lui parle : elle s'arrête là, sa boucle reprend, et n'arrive jamais
        let talking = Busy { talking: true, hovered: false, showing: false };
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, talking, start + 13..start + 14);
        assert_eq!(events, [Event::Halted]);
        let x = capri.feet().x;
        assert!(x > to.x + 1.0 && !look.is_walking(&capri) && roamer.walking_to().is_none());
        let events =
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 14..start + 400);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(capri.feet().x, x);
        assert!(look.is_here() && capri.stance() == Stance::Floating);

        // attrapée en marche : elle pend ; lâchée, elle reste là où on la met (5 minutes)
        let (start, _) = until_she_walks(&mut roamer, &mut look, &mut capri, &mut desk, start + 400);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 1..start + 6);
        let cursor = capri.position() + Vec2::new(50.0, 50.0);
        let grab = crate::input::Grab { at: cursor, since: (start + 6) as f64 / 24.0, trail: Vec::new() };
        assert!(look.hold(&mut capri, &grab));
        let events =
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 6..start + 30);
        assert!(events.is_empty() && look.is_dangling(&capri) && roamer.walking_to().is_none(), "{events:?}");
        capri.release((start + 300) as f64 / 24.0);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 30..start + 31);
        let now = (start + 30) as f64 / 24.0;
        assert!((roamer.next() - (now + BY_HAND.min)).abs() < 1e-6, "{}", roamer.next());
        assert_eq!(look.gesture(), Some(crate::look::Gesture::Rise), "lâchée, elle se relève");
    }

    #[test]
    fn seated_she_fidgets_now_and_then_never_while_held_back() {
        let seated = |busy: Busy, music: bool, enabled: bool| {
            let (mut roamer, mut look, mut capri) = launched_moving(8, enabled);
            // une seule fenêtre, assez courte pour qu'elle n'en reparte que debout, ou pas
            let mut desk = Desk { windows: vec![seen(1, rect(800.0, 1000.0, 500.0, 800.0))], ..world() };
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..40);
            let bench = perch::benches(&desk.windows, SCREEN, sitting())[0];
            capri.set_on(bench.at(1050.0));
            timed(&mut roamer, &mut look, &mut capri, &mut desk, busy, music, 40..24 * 60 * 30)
                .into_iter()
                .filter(|(_, event)| *event == Event::Fidgeted)
                .map(|(at, _)| at)
                .collect::<Vec<f64>>()
        };
        let free = seated(Busy::default(), false, true);
        assert!(free.len() >= 5, "en 30 minutes : {free:?}");
        assert!(free[0] >= 40.0 / 24.0 + FIDGET.min - 1.0, "{free:?}");
        for pair in free.windows(2) {
            assert!(pair[1] - pair[0] >= FIDGET.min, "{free:?}");
            assert!(pair[1] - pair[0] <= FIDGET.max + PATIENCE + 5.0, "{free:?}");
        }
        assert!(
            seated(Busy { talking: true, hovered: false, showing: false }, false, true).is_empty(),
            "on se parle"
        );
        assert!(seated(Busy::default(), true, true).is_empty(), "la musique");
        assert!(seated(Busy::default(), false, false).is_empty(), "elle ne vit pas sa vie");
        // la même graine, les mêmes éclats
        assert_eq!(free, seated(Busy::default(), false, true));
    }

    #[test]
    fn a_walk_stopped_by_the_edge_or_a_new_size_is_an_arrival_and_she_rests() {
        for stop in ["bord", "taille"] {
            let (mut roamer, mut look, mut capri) = launched_moving(4, false);
            let mut desk = Desk { perch: false, ..world() };
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
            let (start, to) = until_she_walks(&mut roamer, &mut look, &mut capri, &mut desk, 100);
            roamer.set_enabled(true, start as f64 / 24.0);
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 1..start + 12);
            assert!(look.is_walking(&capri));
            let x = capri.feet().x;
            if stop == "bord" {
                // l'écran rétrécit : son bord passe entre elle et là où elle va
                let left = (x + to.x) / 2.0 - capri.size().x * look.standing_feet().x;
                capri.set_bounds(Rect::new(
                    Vec2::new(left, 0.0),
                    Vec2::new(SCREEN.size.x - left, SCREEN.size.y),
                ));
            } else {
                // elle grandit en marchant : elle s'arrête là, sans glisser
                look.set_height(HEIGHT * 1.2);
                capri.set_size(look.standing_size());
            }
            let events = timed(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                start + 12..start + 12 + 24 * 20,
            );
            assert_eq!(
                events.first().map(|(_, event)| *event),
                Some(Event::Arrived { seated: false, lurking: false, lost: false }),
                "{stop} : {events:?}"
            );
            assert!(events.len() == 1, "{stop} : elle se repose là, sans repartir : {events:?}");
            assert!(!look.is_walking(&capri) && look.is_here() && roamer.walking_to().is_none());
            let feet = capri.feet().x;
            if stop == "bord" {
                assert!(feet < x && feet > to.x + 1.0, "arrêtée en chemin, par le bord : {feet}");
            } else {
                assert!((feet - x).abs() < 1e-3, "arrêtée là, sans glisser : {feet} contre {x}");
            }
        }
    }

    #[test]
    fn hidden_while_walking_she_stops_and_shown_again_it_is_no_arrival() {
        for life_sheets in [true, false] {
            let mut look = moving_with(life_sheets);
            let mut capri = body(&look);
            capri.step(0.0, 0);
            look.enter(&mut capri, 0);
            let mut roamer = Roamer::new(4, 0.0, false);
            let mut desk = Desk { perch: false, ..world() };
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..100);
            let (start, _) = until_she_walks(&mut roamer, &mut look, &mut capri, &mut desk, 100);
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), start + 1..start + 10);
            let x = capri.feet().x;
            look.vanish(&mut capri, start + 10);
            // la boucle ne fait plus de pas une fois qu'elle est partie
            let mut frame = start + 10;
            while !look.is_gone() {
                run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
                frame += 1;
            }
            assert!(!capri.is_walking(), "vie {life_sheets}");
            // montrée bien plus tard, pendant qu'on lui parle : ni arrivée, ni départ
            capri.step(0.0, start + 500);
            look.appear(&mut capri, start + 500);
            roamer.came_back((start + 500) as f64 / 24.0, &capri);
            let talking = Busy { talking: true, hovered: false, showing: false };
            let events =
                run(&mut roamer, &mut look, &mut capri, &mut desk, talking, start + 500..start + 600);
            assert!(events.is_empty(), "vie {life_sheets} : {events:?}");
            assert_eq!(capri.feet().x, x, "vie {life_sheets} : là où elle s'est arrêtée");
            assert_eq!(roamer.walking_to(), None);
        }
    }

    #[test]
    fn a_gesture_holds_her_departure_only_while_it_plays() {
        let (mut roamer, mut look, mut capri) = launched_moving(4, true);
        let mut desk = world();
        let first = (roamer.next() * 24.0).ceil() as u64;
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..first - 1);
        // elle sourit juste avant de partir
        assert!(look.poke(&mut capri, first - 1).is_some());
        let next = roamer.next();
        let events = timed(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            first - 1..first + 200,
        );
        let (at, event) = events.first().copied().expect("elle part");
        assert!(matches!(event, Event::Leaves { .. }), "{event:?}");
        let ends = (first - 1 + crate::look::LONGEST_GESTURE) as f64 / 24.0;
        assert!(
            at >= next && at <= ends + 1.0 / 24.0,
            "partie à {at}, prévu à {next}, le geste fini à {ends}"
        );
        assert!((at - ends).abs() <= 1.0 / 24.0, "juste après son sourire : {at} contre {ends}");
    }

    // --- son repos ---

    use crate::look::{LieMasks, NapMasks, Rest, Wants};
    use crate::sheets::lie;

    /// Lancée à l'image 0, là, ses planches de repos offertes et chargées (sauf `undressed`).
    fn resting(seed: u64, enabled: bool, undressed: bool) -> (Roamer, Look, Capri) {
        let mut look = dressed();
        look.offer(Wants { lying: true, sleeping: true });
        if !undressed {
            look.dress_lying(Some(LieMasks {
                narrow: full(lie::NARROW, lie::CELL_HEIGHT),
                wide: full(lie::WIDE, lie::CELL_HEIGHT),
            }));
            look.dress_sleeping(Some(NapMasks {
                sleep: full(life::CELL_WIDTH, sheets::CELL_HEIGHT),
                wake: full(life::CELL_WIDTH, sheets::CELL_HEIGHT),
            }));
        }
        let mut capri = body(&look);
        capri.step(0.0, 0);
        look.enter(&mut capri, 0);
        (Roamer::new(seed, 0.0, enabled), look, capri)
    }

    /// La boucle, comme `timed`, une image sur `every` : posée, elle suit sa fenêtre (`World::recheck`,
    /// comme la veille posée de l'app) et sait s'il y a la place pour s'allonger ; `poke` : à ces
    /// heures-là (en secondes), on s'occupe d'elle (`Look::stir`).
    #[allow(clippy::too_many_arguments)]
    fn lived(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        busy: Busy,
        music: bool,
        frames: std::ops::Range<u64>,
        every: u64,
        poke: &dyn Fn(f64) -> bool,
    ) -> Vec<(f64, Event)> {
        let mut events = Vec::new();
        for frame in frames.step_by(every as usize) {
            let now = frame as f64 / 24.0;
            capri.step(every as f32 / 24.0, frame);
            desk.recheck(capri, look.stature(), look.lurk_stature());
            let room = look
                .lying_stature()
                .zip(capri.perched())
                .is_some_and(|(stature, spot)| perch::fits(&desk.windows, SCREEN, stature, spot));
            look.set_room_to_lie(room);
            look.set_conversing(busy.talking);
            let music = music && look.wants_music(capri);
            look.update(capri, frame, busy.talking, music);
            if poke(now) {
                look.stir(capri, frame);
            }
            events.extend(
                roamer.step(look, capri, desk, busy, now, frame).into_iter().map(|event| (now, event)),
            );
            // allongée, toujours posée, sur son bord, avec la place
            if matches!(look.rest(), Rest::Lying | Rest::Asleep { lying: true }) {
                assert!(capri.perched().is_some() && room, "image {frame} : allongée hors d'un bord");
                assert!(look.wants().lying);
            }
            assert!(
                !(busy.talking && matches!(look.rest(), Rest::Asleep { .. })),
                "image {frame} : endormie pendant qu'on lui parle"
            );
        }
        events
    }

    /// L'heure du premier événement qui convient, après `after`.
    fn first(events: &[(f64, Event)], after: f64, which: impl Fn(&Event) -> bool) -> Option<f64> {
        events.iter().find(|(at, event)| *at >= after && which(event)).map(|&(at, _)| at)
    }

    /// Ni fenêtre, ni la case « S'asseoir », et des bords de l'écran où elle ne tient pas (une barre
    /// des menus et un Dock qui ne laissent qu'une bande trop basse pour ce qui se voit d'elle) :
    /// debout seulement, en bas de l'écran.
    fn bare() -> Desk {
        Desk { windows: Vec::new(), perch: false, work: Some(rect(0.0, 800.0, 3024.0, 100.0)), ..world() }
    }

    /// Une longue fenêtre seule : un bord où elle tient allongée presque partout.
    fn long_desk() -> Desk {
        Desk { windows: vec![seen(1, rect(100.0, 1000.0, 2800.0, 800.0))], ..world() }
    }

    #[test]
    fn quiet_she_lies_down_on_her_edge_falls_asleep_then_sits_up_by_herself() {
        let (mut roamer, mut look, mut capri) = resting(4, true, false);
        let mut desk = long_desk();
        let never = |_: f64| false;
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            1..24 * 7200,
            4,
            &never,
        );
        let lay = first(&events, 0.0, |event| *event == Event::LiesDown).expect("elle s'allonge");
        assert!((LIE_AFTER.min..LIE_AFTER.max + SEATED.max).contains(&lay), "{lay}");
        let slept =
            first(&events, lay, |event| *event == Event::FallsAsleep { lying: true }).expect("elle s'endort");
        assert!(slept - lay >= DOZE_AFTER.min && slept - lay <= DOZE_AFTER.max + 1.0, "{lay} → {slept}");
        let up =
            first(&events, slept, |event| matches!(event, Event::SitsUp { .. })).expect("elle se rassoit");
        assert_eq!(first(&events, slept, |event| *event == Event::SitsUp { asleep: true }), Some(up));
        assert!(up - slept >= UP_ASLEEP.min && up - slept <= UP_ASLEEP.max + 1.0, "{slept} → {up}");
        // allongée ou endormie, elle ne change pas de place d'elle-même ; ensuite, sa vie reprend
        let left = |event: &Event| matches!(event, Event::Leaves { .. });
        assert!(first(&events, lay, left).is_none_or(|at| at > up), "{events:?}");
        // puis elle repart, après une attente ordinaire, assise
        let next = first(&events, up, left).expect("puis elle repart");
        assert!(next - up >= SEATED.min, "rassise à {up}, repartie à {next}");
    }

    #[test]
    fn woken_by_herself_standing_she_stays_an_ordinary_while_before_going_on() {
        let (mut roamer, mut look, mut capri) = resting(6, true, false);
        let mut desk = bare();
        let never = |_: f64| false;
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            1..24 * 7200,
            4,
            &never,
        );
        let woke = first(&events, 0.0, |event| *event == Event::WakesUp { lying: false, woken: false })
            .expect("elle se réveille d'elle-même");
        let next =
            first(&events, woke, |event| matches!(event, Event::Leaves { .. })).expect("puis elle repart");
        assert!(next - woke >= STANDING.min, "réveillée à {woke}, repartie à {next}");
    }

    #[test]
    fn her_room_or_her_edge_gone_while_she_rests_is_said_as_such_not_as_being_woken() {
        for (gone, asleep) in [("place", true), ("bord", true), ("place", false), ("bord", false)] {
            let (mut roamer, mut look, mut capri) = resting(4, true, false);
            let mut desk = long_desk();
            let never = |_: f64| false;
            let want = if asleep { Rest::Asleep { lying: true } } else { Rest::Lying };
            let mut frame = 1;
            while look.rest() != want {
                lived(
                    &mut roamer,
                    &mut look,
                    &mut capri,
                    &mut desk,
                    Busy::default(),
                    false,
                    frame..frame + 4,
                    4,
                    &never,
                );
                frame += 4;
                assert!(frame < 24 * 3600, "jamais {want:?}");
            }
            // allongée éveillée : après son éclat
            if !asleep {
                let to = frame + 4 * 12;
                lived(
                    &mut roamer,
                    &mut look,
                    &mut capri,
                    &mut desk,
                    Busy::default(),
                    false,
                    frame..to,
                    4,
                    &never,
                );
                frame = to;
            }
            let seat = capri.seat().expect("posée");
            if gone == "place" {
                // une fenêtre devant, sur ce qui repose à sa gauche allongée, pas assise
                desk.windows.insert(0, seen(9, rect(seat.x - 245.0, 900.0, 125.0, 200.0)));
            } else {
                desk.windows.clear();
            }
            let events = lived(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                frame..frame + 24,
                4,
                &never,
            );
            let woken = events.iter().any(|(_, event)| matches!(event, Event::WakesUp { woken: true, .. }));
            assert!(!woken, "{gone} : {events:?}");
            // la vraie raison, une fois, endormie ou non
            let why = if gone == "place" { Unsettled::NoRoom } else { Unsettled::LedgeGone };
            let said: Vec<Event> = events
                .iter()
                .map(|&(_, event)| event)
                .filter(|event| matches!(event, Event::Unsettled { .. }))
                .collect();
            assert_eq!(said, [Event::Unsettled { why, asleep }], "{gone} : {events:?}");
            assert_eq!(look.rest(), Rest::Awake, "{gone}");
            assert_eq!(capri.perched().is_some(), gone == "place", "{gone}");
        }
    }

    #[test]
    fn her_edge_gone_while_she_lies_and_asked_to_move_in_the_same_step_is_said_in_order() {
        // allongée ; sa fenêtre fermée sous elle, et « Changer de place » au même pas : ce qui est arrivé
        // d'abord (plus allongée, son bord parti) se dit d'abord, puis son départ
        let (mut roamer, mut look, mut capri) = resting(4, true, false);
        let mut desk = long_desk();
        let never = |_: f64| false;
        let mut frame = 1;
        while look.rest() != Rest::Lying || look.gesture().is_some() {
            lived(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                frame..frame + 4,
                4,
                &never,
            );
            frame += 4;
            assert!(frame < 24 * 3600, "jamais allongée");
        }
        let window = capri.perched().expect("posée").window;
        desk.windows.retain(|seen| seen.id != window);
        desk.windows.push(seen(42, rect(200.0, 1500.0, 1600.0, 400.0)));
        roamer.ask();
        let events: Vec<Event> = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            frame..frame + 1,
            1,
            &never,
        )
        .into_iter()
        .map(|(_, event)| event)
        .collect();
        let unsettled = events.iter().position(|event| matches!(event, Event::Unsettled { .. }));
        let leaves = events.iter().position(|event| matches!(event, Event::Leaves { .. }));
        assert!(unsettled.is_some() && leaves.is_some(), "{events:?}");
        assert!(unsettled < leaves, "{events:?}");
    }

    #[test]
    fn talking_music_a_turned_off_life_or_no_sheets_keep_her_from_resting() {
        let never = |_: f64| false;
        let rests = |events: &[(f64, Event)]| {
            events.iter().any(|(_, event)| matches!(event, Event::LiesDown | Event::FallsAsleep { .. }))
        };
        // on se parle tout du long
        let (mut roamer, mut look, mut capri) = resting(4, true, false);
        let talking = Busy { talking: true, hovered: false, showing: false };
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut long_desk(),
            talking,
            false,
            1..24 * 2400,
            4,
            &never,
        );
        assert!(!rests(&events), "{events:?}");
        // de la musique tout du long
        let (mut roamer, mut look, mut capri) = resting(4, true, false);
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut long_desk(),
            Busy::default(),
            true,
            1..24 * 2400,
            4,
            &never,
        );
        assert!(!rests(&events), "{events:?}");
        // « Vivre sa vie » décochée : elle ne commence pas à se reposer
        let (mut roamer, mut look, mut capri) = resting(4, false, false);
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut long_desk(),
            Busy::default(),
            false,
            1..24 * 2400,
            4,
            &never,
        );
        assert!(!rests(&events), "{events:?}");
        // ses planches pas offertes : jamais, et elle n'en veut pas
        let (mut roamer, mut look, mut capri) = resting(4, true, false);
        look.offer(Wants::default());
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut long_desk(),
            Busy::default(),
            false,
            1..24 * 2400,
            4,
            &never,
        );
        assert!(!rests(&events) && look.wants() == Wants::default(), "{events:?}");
    }

    #[test]
    fn her_sheets_not_ready_yet_she_waits_seated_and_lies_down_once_they_come() {
        let (mut roamer, mut look, mut capri) = resting(4, true, true);
        let mut desk = long_desk();
        let never = |_: f64| false;
        let mut wished = None;
        let mut frame = 1;
        while wished.is_none() {
            let events = lived(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                frame..frame + 4,
                4,
                &never,
            );
            assert!(!events.iter().any(|(_, event)| *event == Event::LiesDown), "pas encore");
            if look.wants().lying {
                wished = Some(frame);
            }
            frame += 4;
            assert!(frame < 24 * 1800, "elle n'en a jamais envie");
        }
        // assise en attendant, elle en a envie à chaque pas
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            frame..frame + 240,
            4,
            &never,
        );
        assert!(events.is_empty() && look.wants().lying && look.rest() == Rest::Awake, "{events:?}");
        assert!(look.is_seated(&capri));
        // elles arrivent : elle s'allonge au pas suivant
        look.dress_lying(Some(LieMasks {
            narrow: full(lie::NARROW, lie::CELL_HEIGHT),
            wide: full(lie::WIDE, lie::CELL_HEIGHT),
        }));
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            frame + 240..frame + 248,
            4,
            &never,
        );
        assert_eq!(events.first().map(|(_, event)| *event), Some(Event::LiesDown), "{events:?}");
    }

    #[test]
    fn woken_again_and_again_she_still_sits_up_before_the_longest() {
        let (mut roamer, mut look, mut capri) = resting(4, true, false);
        let mut desk = long_desk();
        let never = |_: f64| false;
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            1..24 * 900,
            4,
            &never,
        );
        let lay = first(&events, 0.0, |event| *event == Event::LiesDown).expect("elle s'allonge");
        // on la réveille toutes les 7 minutes : elle se rendort, mais se rassoit avant l'heure
        let poke = |now: f64| now > lay && ((now - lay) % 420.0) < 4.0 / 24.0;
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            24 * 900..24 * 7200,
            4,
            &poke,
        );
        let woken =
            events.iter().filter(|(_, event)| *event == Event::WakesUp { lying: true, woken: true }).count();
        assert!(woken >= 2, "{events:?}");
        let up = first(&events, 0.0, |event| matches!(event, Event::SitsUp { .. })).expect("elle se rassoit");
        assert!(up <= lay + LIE_LONGEST + 1.0, "{lay} → {up}");
    }

    #[test]
    fn standing_with_no_edge_she_dozes_then_wakes_by_herself_or_when_asked_to_move() {
        let (mut roamer, mut look, mut capri) = resting(6, true, false);
        let mut desk = bare();
        let never = |_: f64| false;
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            1..24 * 4800,
            4,
            &never,
        );
        let slept = first(&events, 0.0, |event| *event == Event::FallsAsleep { lying: false })
            .expect("elle s'endort");
        assert!((STAND_DOZE_AFTER.min..STAND_DOZE_AFTER.max + 60.0).contains(&slept), "{slept}");
        let woke =
            first(&events, slept, |event| matches!(event, Event::WakesUp { .. })).expect("elle se réveille");
        assert_eq!(
            first(&events, slept, |event| *event == Event::WakesUp { lying: false, woken: false }),
            Some(woke)
        );
        assert!(woke - slept >= UP_ASLEEP.min && woke - slept <= UP_ASLEEP.max + 1.0, "{slept} → {woke}");
        let left = |event: &Event| matches!(event, Event::Leaves { .. });
        assert!(first(&events, slept, left).is_none_or(|at| at > woke), "endormie, elle ne part pas");
        // endormie, on lui demande de changer de place : elle se réveille et part
        let (mut roamer, mut look, mut capri) = resting(6, true, false);
        let mut desk = bare();
        let mut frame = 1;
        while look.rest() != (Rest::Asleep { lying: false }) {
            lived(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                frame..frame + 4,
                4,
                &never,
            );
            frame += 4;
            assert!(frame < 24 * 2400, "elle ne s'endort jamais");
        }
        roamer.ask();
        let events = lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            false,
            frame..frame + 4,
            4,
            &never,
        );
        assert!(
            matches!(
                events[..],
                [(_, Event::Leaves { asked: true, .. }), (_, Event::WakesUp { woken: true, .. })]
            ),
            "{events:?}"
        );
        assert!(look.is_traveling() && look.rest() == Rest::Awake);
    }

    // --- elle vient te chercher (`crate::summon`) ---

    /// La boucle, comme `run`, Claude Code disant `calls(frame)` avant chaque pas (`Roamer::hear`,
    /// comme l'app) ; et l'image de chaque événement.
    fn heard(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        busy: Busy,
        calls: &dyn Fn(u64) -> Calls,
        frames: std::ops::Range<u64>,
    ) -> Vec<(u64, Event)> {
        let mut events = Vec::new();
        for frame in frames {
            capri.step(1.0 / 24.0, frame);
            desk.recheck(capri, look.stature(), look.lurk_stature());
            look.set_conversing(busy.talking);
            look.update(capri, frame, false, false);
            roamer.hear(calls(frame));
            let now = frame as f64 / 24.0;
            events.extend(
                roamer.step(look, capri, desk, busy, now, frame).into_iter().map(|event| (frame, event)),
            );
        }
        events
    }

    /// Claude Code attend depuis l'image `from` (et l'appelle à cette image-là) jusqu'à l'image `to`
    /// (exclue).
    fn waits(from: u64, to: u64) -> impl Fn(u64) -> Calls {
        move |frame| Calls { called: frame == from, waiting: (from..to).contains(&frame) }
    }

    /// Ce qu'elle a fait des appels.
    fn answers(events: &[(u64, Event)]) -> Vec<Answer> {
        events
            .iter()
            .filter_map(|(_, event)| match *event {
                Event::Summoned(answer) => Some(answer),
                _ => None,
            })
            .collect()
    }

    /// Son image debout, là où elle est.
    fn her_image(look: &Look, capri: &Capri) -> Rect {
        let stature = Stature::standing(look.standing_size(), look.standing_feet(), look.stature().height);
        let feet = capri.feet();
        let r = stature.reach;
        Rect::new(feet - Vec2::new(r.left, r.up), Vec2::new(r.left + r.right, r.up + r.down))
    }

    /// Le curseur loin d'elle (elle est lancée vers (2400, 1200), en bas à droite).
    const FAR: Vec2 = Vec2::new(700.0, 500.0);

    /// Un appel n'est servi que `summon::WAITS_AT_LEAST` après, en images.
    const DELAY: u64 = (summon::WAITS_AT_LEAST * 24.0) as u64;

    #[test]
    fn when_claude_code_waits_she_comes_beside_the_cursor_in_a_glitch_and_stays_until_it_is_answered() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        // le lot 7 : sa pose debout tournée là, et elle se tourne debout (`STANDS_TURNED` à `true`) ;
        // rien de sa vie n'en change : ni ses places, ni ses haltes
        look.set_stands_turned(true);
        look.offer_turned(crate::look::Turns { stand: true, perch: false, lie: false });
        let (w, h) = (crate::sheets::stand::CELL_WIDTH, crate::sheets::CELL_HEIGHT);
        look.dress_stand_turned(Some(crate::AlphaMask::from_rgba(
            w,
            h,
            &vec![255; (w * h * 4) as usize],
            96,
            0,
        )));
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        let first = (roamer.next() * 24.0).ceil() as u64;
        assert!(first > 24 * 15, "son premier départ, plus tard");
        // il attend un peu plus de trois minutes (moins que `WAIT_LONGEST`)
        let (called, answered) = (24 * 10, 24 * 200);
        let calls = waits(called, answered);
        let quiet = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..called);
        assert!(quiet.is_empty());
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &calls,
            called..called + DELAY + 1,
        );
        assert_eq!(events, [(called + DELAY, Event::Summoned(Answer::Comes))], "à l'heure dite");
        // son trajet ordinaire : dans un glitch, debout, la fenêtre montrée
        assert!(look.is_traveling() && !look.is_hidden() && look.picture(&capri).glitch.is_some());
        assert!(matches!(roamer.venue(), Venue::Coming { .. }));
        assert_eq!(desk.reads, 0, "la liste des fenêtres n'est pas lue pour venir");
        let mut frame = called + DELAY + 1;
        let mut arrived = Vec::new();
        while arrived.is_empty() {
            arrived = heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &calls,
                frame..frame + 1,
            );
            frame += 1;
            assert!(frame < called + DELAY + 60, "elle arrive");
        }
        assert_eq!(arrived, [(frame - 1, Event::Arrived { seated: false, lurking: false, lost: false })]);
        // debout, entière dans l'écran, à côté de lui, jamais dessous
        let her = her_image(&look, &capri);
        assert_eq!(capri.stance(), Stance::Floating);
        assert!(her.min.x >= 0.0 && her.max().x <= SCREEN.max().x && her.max().y <= SCREEN.max().y);
        assert!(her.min.x > FAR.x, "à sa droite : elle le regarde");
        // et tournée vers lui (le lot 7), bien que dans la moitié gauche de l'écran
        assert!(capri.feet().x < SCREEN.size.x * 0.45);
        assert_eq!(look.aspect(), crate::sheets::Aspect::Turned, "tournée vers le curseur");
        assert!((her.min.x - FAR.x - summon::BESIDE * HEIGHT).abs() < 0.5, "{her:?}");
        assert!(matches!(roamer.venue(), Venue::Staying { .. }));
        // elle y reste tant qu'il attend : ni départ, ni dérobade, même bien après l'heure du sien
        let stay =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, frame..answered);
        assert!(stay.is_empty(), "{stay:?}");
        assert!((capri.feet() - Vec2::new(her.min.x + her.size.x / 2.0, her.max().y)).length() < 400.0);
        // il n'attend plus : elle reprend sa vie, après une attente ordinaire debout
        let resumed = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &calls,
            answered..answered + 1,
        );
        assert_eq!(resumed, [(answered, Event::Resumes { long: false })]);
        assert_eq!(roamer.venue(), Venue::Idle);
        let now = answered as f64 / 24.0;
        assert!((STANDING.min..=STANDING.max).contains(&(roamer.next() - now)), "{}", roamer.next() - now);
        let later = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &calls,
            answered + 1..answered + 24 * 130,
        );
        assert!(later.iter().any(|(_, event)| matches!(event, Event::Leaves { .. })), "{later:?}");
    }

    /// Le lot 7, `STANDS_TURNED` à `false` (sa valeur) : venue près du curseur, debout, elle garde son
    /// côté ordinaire, ses planches debout tournées là ou non.
    #[test]
    fn coming_near_the_cursor_standing_she_keeps_her_ordinary_side() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        assert!(!look.stands_turned());
        look.offer_turned(crate::look::Turns { stand: true, perch: false, lie: false });
        let (w, h) = (crate::sheets::stand::CELL_WIDTH, crate::sheets::CELL_HEIGHT);
        look.dress_stand_turned(Some(crate::AlphaMask::from_rgba(
            w,
            h,
            &vec![255; (w * h * 4) as usize],
            96,
            0,
        )));
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        let (called, answered) = (24 * 10, 24 * 200);
        let calls = waits(called, answered);
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..called);
        let mut events = Vec::new();
        let mut frame = called;
        while !events.iter().any(|(_, event)| matches!(event, Event::Arrived { .. })) {
            events.extend(heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &calls,
                frame..frame + 1,
            ));
            frame += 1;
            assert!(frame < called + DELAY + 80, "elle arrive : {events:?}");
        }
        assert!(capri.feet().x > FAR.x, "à sa droite");
        assert_eq!(look.aspect(), crate::sheets::Aspect::Ordinary, "debout, de son côté ordinaire");
    }

    #[test]
    fn already_near_the_cursor_she_does_not_move_and_never_arrives_twice_within_ten_seconds() {
        // déjà près de lui : elle ne bouge pas, et reste tant qu'il attend
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        let seen = look.visible(&capri);
        desk.cursor = Some(Vec2::new(seen.min.x - 0.4 * HEIGHT, seen.min.y + 100.0));
        let position = capri.position();
        let calls = waits(24 * 5, 24 * 200);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 5..24 * 200);
        assert_eq!(answers(&events), [Answer::Near]);
        assert!(events.len() == 1 && capri.position() == position, "{events:?}");
        // et sur elle aussi
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        let seen = look.visible(&capri);
        desk.cursor = Some(seen.min + seen.size * 0.5);
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &waits(24 * 5, 24 * 9),
            24 * 5..24 * 5 + DELAY + 1,
        );
        assert_eq!(answers(&events), [Answer::Near]);

        // venue, puis le curseur part loin, et Claude Code appelle encore dans la même attente : elle
        // ne revient pas pour l'appel tant qu'elle est arrivée il y a moins de `FOLLOW_EVERY` ; elle
        // le rejoint, une fois le curseur loin depuis `FOLLOW_AFTER` (des appels plus espacés que le
        // délai : un appel arrivé pendant qu'un autre attend s'y joint)
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        let start = 24 * 5;
        let calls = |frame: u64| Calls {
            called: [start, start + 24 * 6, start + 24 * 40].contains(&frame),
            waiting: frame >= start,
        };
        let (mut said, mut arrivals) = (Vec::new(), Vec::new());
        for frame in start..start + 24 * 50 {
            if frame == start + 24 * 5 {
                desk.cursor = Some(Vec2::new(2800.0, 300.0));
            }
            for (at, event) in heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &calls,
                frame..frame + 1,
            ) {
                match event {
                    Event::Summoned(answer) => said.push((at, Some(answer))),
                    Event::Follows => said.push((at, None)),
                    Event::Arrived { .. } => arrivals.push(at),
                    _ => {}
                }
                assert!(!matches!(event, Event::Leaves { .. }), "image {at} : {event:?}");
            }
        }
        // l'appel de `start + 6 s`, servi deux secondes plus tard, vient trop tôt après son arrivée ;
        // elle le rejoint dix secondes après elle ; le dernier appel la trouve près de lui
        assert_eq!(arrivals.len(), 2, "{arrivals:?}");
        let arrival = arrivals[0];
        assert!(arrival > start + DELAY && arrival + 24 * 10 > start + 24 * 6 + DELAY);
        assert!(arrivals[1] - arrival >= 24 * 10, "{arrivals:?}");
        assert_eq!(
            said,
            [
                (start + DELAY, Some(Answer::Comes)),
                (start + 24 * 6 + DELAY, Some(Answer::Again)),
                (arrival + 24 * 10, None),
                (start + 24 * 40 + DELAY, Some(Answer::Near)),
            ],
            "arrivée vers l'image {arrival}"
        );
        // à côté de là où il est
        let her = her_image(&look, &capri);
        assert!(
            her.max().x < 2800.0 && (2800.0 - her.max().x - summon::BESIDE * HEIGHT).abs() < 0.5,
            "{her:?}"
        );
    }

    /// Venue près du curseur (l'appel servi), elle attend avec lui : à l'image où elle y est, là.
    fn beside_the_cursor(seed: u64) -> (Roamer, Look, Capri, Desk, u64) {
        let (mut roamer, mut look, mut capri) = launched(seed, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        let calls = waits(24 * 5, u64::MAX);
        let (mut frame, mut arrived) = (24 * 5, false);
        loop {
            let events = heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &calls,
                frame..frame + 1,
            );
            frame += 1;
            arrived |= events.iter().any(|(_, event)| matches!(event, Event::Arrived { .. }));
            if arrived && look.is_here() {
                break;
            }
            assert!(frame < 24 * 12, "elle arrive");
        }
        assert!(matches!(roamer.venue(), Venue::Staying { .. }) && look.is_here());
        (roamer, look, capri, desk, frame)
    }

    /// Ce qu'elle fait de `from` à `to`, Claude Code attendant toujours (sans nouvel appel), le curseur
    /// en `cursor` dès `from`.
    #[allow(clippy::too_many_arguments)]
    fn lived_waiting(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        busy: Busy,
        waiting: &dyn Fn(u64) -> bool,
        frames: std::ops::Range<u64>,
    ) -> Vec<(u64, Event)> {
        let calls = |frame: u64| Calls { called: false, waiting: waiting(frame) };
        heard(roamer, look, capri, desk, busy, &calls, frames)
    }

    /// Les images où elle le rejoint.
    fn follows(events: &[(u64, Event)]) -> Vec<u64> {
        events.iter().filter(|(_, event)| *event == Event::Follows).map(|&(frame, _)| frame).collect()
    }

    #[test]
    fn while_claude_still_waits_she_follows_the_cursor_after_three_seconds_far_not_before() {
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        let always = |_: u64| true;
        // dix secondes passées depuis son arrivée, près de lui : rien
        let from = here + 24 * 11;
        let quiet = lived_waiting(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here..from,
        );
        assert!(quiet.is_empty(), "{quiet:?}");
        // le curseur s'éloigne deux secondes, puis revient : le compte recommence
        let far = Vec2::new(2600.0, 400.0);
        desk.cursor = Some(far);
        let events = lived_waiting(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            from..from + 48,
        );
        assert!(events.is_empty(), "{events:?}");
        desk.cursor = Some(FAR);
        let events = lived_waiting(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            from + 48..from + 49,
        );
        assert!(events.is_empty(), "{events:?}");
        // loin de nouveau : elle le rejoint `FOLLOW_AFTER` après, pas avant, dans un glitch
        let again = from + 49;
        desk.cursor = Some(far);
        let events = lived_waiting(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            again..again + 24 * 5,
        );
        let after = (summon::FOLLOW_AFTER * 24.0) as u64;
        assert_eq!(follows(&events), [again + after], "{events:?}");
        let arrived =
            events.iter().find(|(_, event)| matches!(event, Event::Arrived { .. })).map(|&(f, _)| f);
        assert!(arrived.is_some_and(|f| f > again + after), "{events:?}");
        assert_eq!(desk.reads, 0, "la liste des fenêtres n'est pas lue pour le suivre");
        // debout, à côté de lui, jamais dessous, et elle attend toujours avec lui
        let her = her_image(&look, &capri);
        assert_eq!(capri.stance(), Stance::Floating);
        assert!(
            (far.x - her.max().x - summon::BESIDE * HEIGHT).abs() < 0.5
                || (her.min.x - far.x - summon::BESIDE * HEIGHT).abs() < 0.5,
            "{her:?}"
        );
        assert!(summon::near(look.visible(&capri), far, HEIGHT));
        assert!(matches!(roamer.venue(), Venue::Staying { .. }));
        // jamais deux arrivées à moins de `FOLLOW_EVERY` : le curseur repart tout de suite, elle le
        // rejoint dix secondes après son arrivée, pas avant
        let arrived = arrived.unwrap_or_default();
        let start = arrived + 1;
        desk.cursor = Some(FAR);
        let events = lived_waiting(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            start..start + 24 * 15,
        );
        assert_eq!(follows(&events), [arrived + 24 * 10], "{events:?}");
    }

    /// Elle le suit sans que son attente avec lui en soit prolongée : cinq minutes après sa première
    /// réponse, elle reprend sa vie, Claude Code attendant toujours.
    #[test]
    fn following_never_prolongs_her_wait_beyond_five_minutes() {
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        let always = |_: u64| true;
        // le curseur va et vient d'un bout à l'autre de l'écran toutes les vingt secondes
        let mut events = Vec::new();
        for frame in here..24 * 330 {
            if (frame - here).is_multiple_of(24 * 20) {
                let left = ((frame - here) / (24 * 20)).is_multiple_of(2);
                desk.cursor = Some(if left { Vec2::new(2600.0, 400.0) } else { FAR });
            }
            events.extend(lived_waiting(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &always,
                frame..frame + 1,
            ));
        }
        let followed = follows(&events);
        assert!(followed.len() >= 10, "{events:?}");
        let resumed: Vec<u64> = events
            .iter()
            .filter(|(_, event)| *event == Event::Resumes { long: true })
            .map(|&(frame, _)| frame)
            .collect();
        // cinq minutes après l'appel servi (`DELAY` après l'appel, à 5 s)
        let end = 24 * 5 + DELAY + (WAIT_LONGEST * 24.0) as u64;
        assert_eq!(resumed, [end], "{events:?}");
        assert!(followed.iter().all(|&frame| frame < end), "{followed:?}");
        assert_eq!(roamer.venue(), Venue::Idle);
    }

    /// Ce que fait l'utilisateur l'emporte : cachée ou envoyée ailleurs pendant l'attente, elle ne le
    /// suit pas tant qu'elle dure ; tenue, elle ne le suit pas tant qu'on la tient (posée, elle le
    /// suivra : `taken_and_put_elsewhere_while_she_waits_she_follows_again_not_before_follow_every`) ;
    /// l'attente finie, elle ne le suit plus ; et jamais pendant qu'on se parle, le curseur sur un
    /// autre écran, ni sa vie décochée.
    #[test]
    fn she_does_not_follow_after_a_gesture_of_the_user_or_once_the_wait_is_over() {
        let far = Vec2::new(2600.0, 400.0);
        let always = |_: u64| true;
        let never_follows = |roamer: &mut Roamer,
                             look: &mut Look,
                             capri: &mut Capri,
                             desk: &mut Desk,
                             busy: Busy,
                             waiting: &dyn Fn(u64) -> bool,
                             frames: std::ops::Range<u64>| {
            let events = lived_waiting(roamer, look, capri, desk, busy, waiting, frames);
            assert!(follows(&events).is_empty(), "{events:?}");
            events
        };
        // tenue, le curseur loin d'elle bien plus longtemps que `FOLLOW_EVERY` : elle ne le suit pas,
        // et attend toujours avec lui, jusqu'au même instant
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        let venue = roamer.venue();
        capri.grab(capri.position() + Vec2::new(30.0, 30.0), here as f64 / 24.0);
        desk.cursor = Some(far);
        never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here..here + 24 * 30,
        );
        assert!(capri.is_held());
        assert_eq!(roamer.venue(), venue, "tenue, elle n'est pas écartée");
        // cachée puis montrée : de même
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        look.vanish(&mut capri, here);
        never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here..here + 24,
        );
        look.appear(&mut capri, here + 48);
        roamer.came_back((here + 48) as f64 / 24.0, &capri);
        desk.cursor = Some(far);
        never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here + 48..here + 24 * 60,
        );
        // « Changer de place » : elle part, et ne le suit pas
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        roamer.ask();
        let events = never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here..here + 24 * 60,
        );
        assert!(matches!(events[0], (_, Event::Leaves { asked: true, .. })), "{events:?}");
        // l'attente finie : elle reprend sa vie, et ne suit plus le curseur
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        let over = move |frame: u64| frame < here + 24;
        desk.cursor = Some(far);
        let events = never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &over,
            here..here + 24 * 20,
        );
        assert!(events.iter().any(|(_, event)| *event == Event::Resumes { long: false }), "{events:?}");
        // on se parle : elle reste là
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        desk.cursor = Some(far);
        let talking = Busy { talking: true, hovered: false, showing: false };
        never_follows(&mut roamer, &mut look, &mut capri, &mut desk, talking, &always, here..here + 24 * 20);
        // et, l'échange fini, le curseur toujours loin, elle le rejoint
        let events = lived_waiting(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here + 24 * 20..here + 24 * 22,
        );
        assert_eq!(follows(&events).len(), 1, "{events:?}");
        // le curseur sur un autre écran : non
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        desk.cursor = Some(Vec2::new(1000.0, -300.0));
        never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here..here + 24 * 20,
        );
        // sa vie décochée : elle n'attend plus avec lui
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        roamer.set_enabled(false, here as f64 / 24.0);
        desk.cursor = Some(far);
        never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here..here + 24 * 20,
        );
        // sans place à côté de lui (le curseur inconnu), elle reste où elle est
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(4);
        desk.cursor = None;
        never_follows(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            here..here + 24 * 20,
        );
        assert!(matches!(roamer.venue(), Venue::Staying { .. }));
    }

    /// Venue près du curseur, prise pendant qu'elle attend avec lui (Claude Code disant `calls`),
    /// tenue une seconde, puis posée vers `to` (lâchée sans élan, ou lancée vers la droite si
    /// `throw`) : à l'image où sa vie la voit posée (ou retombée), là ; et la fin de son attente avec
    /// lui, inchangée. Elle ne le suit jamais pendant qu'on la tient ni pendant son vol.
    fn taken_and_put(
        seed: u64,
        to: Vec2,
        throw: bool,
        calls: &dyn Fn(u64) -> Calls,
    ) -> (Roamer, Look, Capri, Desk, u64, f64) {
        let (mut roamer, mut look, mut capri, mut desk, here) = beside_the_cursor(seed);
        let Venue::Staying { until } = roamer.venue() else { unreachable!() };
        capri.grab(capri.position() + Vec2::new(30.0, 30.0), here as f64 / 24.0);
        let held =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), calls, here..here + 24);
        assert!(follows(&held).is_empty(), "tenue : {held:?}");
        assert_eq!(roamer.venue(), Venue::Staying { until }, "tenue, elle n'est pas écartée");
        let mut frame = here + 24;
        let t = frame as f64 / 24.0;
        if throw {
            capri.drag_to(to - Vec2::new(300.0, 0.0), t - 0.05);
            capri.drag_to(to, t);
            capri.release(t);
            assert!(matches!(capri.stance(), Stance::Thrown { .. }), "lancée");
        } else {
            capri.drag_to(to, t - 0.5);
            capri.release(t);
            assert_eq!(capri.stance(), Stance::Floating, "posée sans élan");
        }
        loop {
            let events = heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                calls,
                frame..frame + 1,
            );
            assert!(follows(&events).is_empty(), "en vol : {events:?}");
            if !matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. }) {
                break;
            }
            frame += 1;
            assert!(frame < here + 24 * 20, "elle retombe");
        }
        assert_eq!(roamer.venue(), Venue::Staying { until }, "posée, elle attend toujours avec lui");
        (roamer, look, capri, desk, frame, until)
    }

    /// Décidé par l'utilisateur le 9 décembre 2026 : prise et posée ailleurs pendant qu'elle attend
    /// avec lui, elle recommence à le suivre. Posée (ou retombée après un lancer), c'est une arrivée :
    /// elle le rejoint pas avant `FOLLOW_EVERY` après, ni avant `FOLLOW_AFTER` de curseur loin d'elle
    /// (ces délais sont notre interprétation).
    #[test]
    fn taken_and_put_elsewhere_while_she_waits_she_follows_again_not_before_follow_every() {
        let always = |_: u64| Calls { called: false, waiting: true };
        let every = (summon::FOLLOW_EVERY * 24.0) as u64;
        let after = (summon::FOLLOW_AFTER * 24.0) as u64;
        for throw in [false, true] {
            let (mut roamer, mut look, mut capri, mut desk, landed, until) =
                taken_and_put(4, Vec2::new(1800.0, 700.0), throw, &always);
            assert!(!summon::near(look.visible(&capri), FAR, HEIGHT), "posée loin du curseur");
            let events = heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &always,
                landed + 1..landed + 24 * 15,
            );
            assert_eq!(follows(&events), [landed + every], "lancée : {throw}, {events:?}");
            assert!(events.iter().any(|(_, event)| matches!(event, Event::Arrived { .. })), "{events:?}");
            assert!(look.is_here() && summon::near(look.visible(&capri), FAR, HEIGHT), "près de lui");
            assert_eq!(roamer.venue(), Venue::Staying { until });
        }
        // le curseur sur elle quand on la pose, puis loin d'elle dès 9 s après : elle le rejoint
        // `FOLLOW_AFTER` plus tard, pas à `FOLLOW_EVERY`
        let (mut roamer, mut look, mut capri, mut desk, landed) = {
            let (roamer, look, capri, desk, landed, _) =
                taken_and_put(4, Vec2::new(1800.0, 700.0), false, &always);
            (roamer, look, capri, desk, landed)
        };
        let seen = look.visible(&capri);
        desk.cursor = Some(seen.min + seen.size * 0.5);
        let gone = landed + 24 * 9;
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &always, landed + 1..gone);
        assert!(follows(&events).is_empty(), "{events:?}");
        desk.cursor = Some(FAR);
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &always,
            gone..gone + 24 * 6,
        );
        assert_eq!(follows(&events), [gone + after], "{events:?}");
    }

    /// Prise et posée ailleurs pendant une attente qui ne finit pas : la poser ne prolonge pas son
    /// attente avec lui, qui finit `WAIT_LONGEST` après sa première réponse ; elle ne le suit plus
    /// ensuite.
    #[test]
    fn put_elsewhere_never_prolongs_her_wait_beyond_five_minutes() {
        let always = |_: u64| Calls { called: false, waiting: true };
        let (mut roamer, mut look, mut capri, mut desk, landed, until) =
            taken_and_put(4, Vec2::new(1800.0, 700.0), false, &always);
        // l'appel servi `DELAY` après qu'il est arrivé, à 5 s
        let end = 24 * 5 + DELAY + (WAIT_LONGEST * 24.0) as u64;
        assert!((until * 24.0 - end as f64).abs() < 1e-6, "{until}");
        let mut events = Vec::new();
        for frame in landed + 1..24 * 360 {
            if (frame - landed).is_multiple_of(24 * 20) {
                let left = ((frame - landed) / (24 * 20)).is_multiple_of(2);
                desk.cursor = Some(if left { Vec2::new(2600.0, 400.0) } else { FAR });
            }
            events.extend(heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &always,
                frame..frame + 1,
            ));
        }
        let followed = follows(&events);
        assert!(followed.len() >= 5, "elle le suit : {events:?}");
        let resumed: Vec<u64> = events
            .iter()
            .filter(|(_, event)| *event == Event::Resumes { long: true })
            .map(|&(frame, _)| frame)
            .collect();
        assert_eq!(resumed, [end], "{events:?}");
        assert!(followed.iter().all(|&frame| frame < end), "{followed:?}");
    }

    /// Posée à la main pendant qu'elle attend avec lui, et l'attente finie avant qu'elle soit
    /// repartie : elle garde là ses cinq minutes (`BY_HAND`), comptées de son lâcher, comme posée
    /// hors d'une attente, et jamais moins qu'une attente ordinaire (l'attente finie quand ses cinq
    /// minutes s'achèvent). Repartie le rejoindre entre-temps, elle n'est plus là où on l'a posée :
    /// une attente ordinaire, tirée à la fin de l'attente.
    #[test]
    fn put_by_hand_while_she_waits_she_keeps_her_five_minutes_there_once_the_wait_is_over() {
        // l'attente finit 5 s après le lâcher, le curseur sur elle : elle n'est pas repartie
        let (roamer, look, capri, desk, landed, _) =
            taken_and_put(4, Vec2::new(1800.0, 700.0), false, &|_| Calls { called: false, waiting: true });
        let (mut roamer, mut look, mut capri, mut desk) = (roamer, look, capri, desk);
        let seen = look.visible(&capri);
        desk.cursor = Some(seen.min + seen.size * 0.5);
        let by_hand = roamer.next();
        let dropped = landed as f64 / 24.0;
        assert!((by_hand - (dropped + BY_HAND.min)).abs() < 0.1, "{by_hand} après {dropped}");
        let over = landed + 24 * 5;
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &|frame| Calls { called: false, waiting: frame < over },
            landed + 1..over + 24,
        );
        assert!(events.contains(&(over, Event::Resumes { long: false })), "{events:?}");
        assert!(follows(&events).is_empty(), "{events:?}");
        assert_eq!(roamer.venue(), Venue::Idle);
        // le curseur sur elle a pu reculer son départ (`PATIENCE`), jamais l'avancer
        assert!(roamer.next() >= by_hand - 1e-9, "{} avant {by_hand}", roamer.next());
        assert!(roamer.next() < by_hand + PATIENCE + 1.0, "{} bien après {by_hand}", roamer.next());

        // repartie le rejoindre avant la fin de l'attente : une attente ordinaire, pas cinq minutes
        let (roamer, look, capri, desk, landed, _) =
            taken_and_put(4, Vec2::new(1800.0, 700.0), false, &|_| Calls { called: false, waiting: true });
        let (mut roamer, mut look, mut capri, mut desk) = (roamer, look, capri, desk);
        let over = landed + 24 * 20;
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &|frame| Calls { called: false, waiting: frame < over },
            landed + 1..over + 24,
        );
        assert_eq!(follows(&events).len(), 1, "{events:?}");
        assert!(events.contains(&(over, Event::Resumes { long: false })), "{events:?}");
        let ended = over as f64 / 24.0;
        let ordinary = Stay::Standing.span();
        assert!(
            roamer.next() >= ended + ordinary.min - 1e-9
                && roamer.next() <= ended + ordinary.max + PATIENCE + 1.0,
            "{} après {ended}",
            roamer.next()
        );
        assert!(ordinary.max < BY_HAND.min, "sinon cet essai ne distingue rien");

        // l'attente dure ses cinq minutes, le curseur sur elle : ses cinq minutes de posée à la main
        // s'achèvent quand l'attente finit, et il lui reste une attente ordinaire, pas un instant
        let (roamer, look, capri, desk, landed, until) =
            taken_and_put(4, Vec2::new(1800.0, 700.0), false, &|_| Calls { called: false, waiting: true });
        let (mut roamer, mut look, mut capri, mut desk) = (roamer, look, capri, desk);
        let seen = look.visible(&capri);
        desk.cursor = Some(seen.min + seen.size * 0.5);
        let by_hand = roamer.next();
        assert!(
            by_hand - until < ordinary.min,
            "ses cinq minutes finissent avec l'attente : {by_hand}, {until}"
        );
        let end = (until * 24.0).round() as u64;
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &|_| Calls { called: false, waiting: true },
            landed + 1..end + 1,
        );
        assert!(events.contains(&(end, Event::Resumes { long: true })), "{events:?}");
        assert!(follows(&events).is_empty(), "{events:?}");
        assert!(
            roamer.next() >= until + ordinary.min - 1e-6 && roamer.next() <= until + ordinary.max + 1e-6,
            "{} après {until}",
            roamer.next()
        );
    }

    /// Un appel juste après qu'on l'a posée, pendant la même attente : elle vient d'arriver
    /// (`Answer::Again`), ou elle est près du curseur (`Answer::Near`) ; jamais écartée.
    #[test]
    fn a_call_just_after_she_was_put_elsewhere_finds_her_arrived_not_dismissed() {
        let always = |_: u64| Calls { called: false, waiting: true };
        let every = (summon::FOLLOW_EVERY * 24.0) as u64;
        // le curseur loin d'elle : elle vient d'arriver, elle le rejoindra
        let (mut roamer, mut look, mut capri, mut desk, landed, _) =
            taken_and_put(4, Vec2::new(1800.0, 700.0), false, &always);
        let call = landed + 24;
        let calls = move |frame: u64| Calls { called: frame == call, waiting: true };
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &calls,
            landed + 1..landed + 24 * 15,
        );
        assert_eq!(answers(&events), [Answer::Again], "{events:?}");
        assert_eq!(follows(&events), [landed + every], "{events:?}");
        // le curseur sur elle : elle y est déjà
        let (mut roamer, mut look, mut capri, mut desk, landed, _) =
            taken_and_put(4, Vec2::new(1800.0, 700.0), false, &always);
        let seen = look.visible(&capri);
        desk.cursor = Some(seen.min + seen.size * 0.5);
        let call = landed + 24;
        let calls = move |frame: u64| Calls { called: frame == call, waiting: true };
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &calls,
            landed + 1..landed + 24 * 15,
        );
        assert_eq!(answers(&events), [Answer::Near], "{events:?}");
        assert!(follows(&events).is_empty(), "{events:?}");
    }

    #[test]
    fn she_does_not_come_held_talking_hidden_or_unchecked_and_an_answered_call_is_forgotten() {
        let call = waits(24 * 5, 24 * 60);
        let ready = |enabled: bool| {
            let (mut roamer, mut look, mut capri) = launched(4, enabled);
            let mut desk = Desk { cursor: Some(FAR), ..world() };
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
            (roamer, look, capri, desk)
        };
        // l'appel est servi à l'heure dite : retenue ou non à ce moment-là
        let window = 24 * 5..24 * 5 + DELAY + 1;
        // on se parle
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        let talking = Busy { talking: true, hovered: false, showing: false };
        let events = heard(&mut roamer, &mut look, &mut capri, &mut desk, talking, &call, window.clone());
        assert_eq!(answers(&events), [Answer::Held(Hold::Talking)]);
        assert!(!look.is_traveling() && roamer.venue() == Venue::Idle);
        // l'appel ne revient pas une fois qu'on ne se parle plus
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window.end..24 * 10);
        assert!(answers(&events).is_empty() && !look.is_traveling());
        // tenue
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        capri.grab(capri.position() + Vec2::new(30.0, 30.0), 5.0);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window.clone());
        assert_eq!(answers(&events), [Answer::Held(Hold::Carried)]);
        // cachée : elle reste cachée
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        look.vanish(&mut capri, 24 * 5);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window.clone());
        assert_eq!(answers(&events), [Answer::Held(Hold::Away)]);
        assert!(look.is_hidden() && !look.is_traveling());
        // sa vie décochée (ou une répétition)
        let (mut roamer, mut look, mut capri, mut desk) = ready(false);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window.clone());
        assert_eq!(answers(&events), [Answer::Off]);
        assert!(!look.is_traveling());
        // un appel quand plus personne n'attend : rien
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        let stale = |frame: u64| Calls { called: frame == 24 * 5, waiting: false };
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &stale, window.clone());
        assert!(events.is_empty() && !look.is_traveling());
        // le curseur inconnu (ailleurs que sur macOS et Windows) : pas de place
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        desk.cursor = None;
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window.clone());
        assert_eq!(answers(&events), [Answer::NoRoom]);
        // sur un autre écran, au-dessus du sien : elle ne vient pas
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        desk.cursor = Some(Vec2::new(capri.feet().x, -20.0));
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window.clone());
        assert_eq!(answers(&events), [Answer::NoRoom]);
        assert!(!look.is_traveling() && roamer.venue() == Venue::Idle);
        // sur l'écran à gauche du sien, tout près d'elle, au bord gauche : elle ne reste pas non plus
        // avec lui, comme s'il était à côté d'elle
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        capri.set_at(Vec2::new(1.0, capri.feet().y));
        capri.step(1.0 / 24.0, 24 * 5 - 1);
        let seen = look.visible(&capri);
        let cursor = Vec2::new(-5.0, seen.min.y + seen.size.y * 0.5);
        assert!(summon::near(seen, cursor, HEIGHT), "{seen:?}");
        desk.cursor = Some(cursor);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window.clone());
        assert_eq!(answers(&events), [Answer::NoRoom]);
        assert!(!look.is_traveling() && roamer.venue() == Venue::Idle);
        // sur sa barre des menus : elle vient
        let (mut roamer, mut look, mut capri, mut desk) = ready(true);
        desk.cursor = Some(Vec2::new(700.0, 10.0));
        let events = heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &call, window);
        assert_eq!(answers(&events), [Answer::Comes]);
    }

    #[test]
    fn on_her_way_elsewhere_the_call_waits_for_her_to_be_there_and_music_does_not_hold_her() {
        // « Changer de place » au même moment : elle y va ; l'appel attend qu'elle y soit
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        roamer.ask();
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &waits(24 * 5 + 1, 24 * 90),
            24 * 5..24 * 5 + 1,
        );
        assert!(matches!(events[..], [(_, Event::Leaves { asked: true, .. })]), "{events:?}");
        let calls = waits(24 * 5 + 1, 24 * 90);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 5 + 1..24 * 9);
        let (at_arrival, came) = (
            events.iter().position(|(_, event)| matches!(event, Event::Arrived { .. })).expect("arrivée"),
            events.iter().position(|(_, event)| *event == Event::Summoned(Answer::Comes)).expect("venue"),
        );
        assert!(came > at_arrival, "{events:?}");
        // assise sur la musique : elle vient quand même
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        roamer.ask();
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 24 * 5..24 * 8);
        assert!(capri.perched().is_some() && look.is_here());
        let mut frame = 24 * 8;
        while !look.is_grooving() {
            capri.step(1.0 / 24.0, frame);
            look.update(&mut capri, frame, false, true);
            frame += 1;
            assert!(frame < 24 * 30, "elle se balance");
        }
        let mut events = Vec::new();
        for f in frame..frame + DELAY + 1 {
            capri.step(1.0 / 24.0, f);
            look.update(&mut capri, f, false, true);
            roamer.hear(Calls { called: f == frame, waiting: true });
            events.extend(roamer.step(&mut look, &mut capri, &mut desk, Busy::default(), f as f64 / 24.0, f));
        }
        assert_eq!(events, [Event::Summoned(Answer::Comes)]);
        assert!(look.is_traveling());
    }

    #[test]
    fn hidden_or_sent_elsewhere_while_claude_waits_she_does_not_come_back_until_it_is_over() {
        let came = |enabled: bool| {
            let (mut roamer, mut look, mut capri) = launched(4, enabled);
            let mut desk = Desk { cursor: Some(FAR), ..world() };
            let calls = waits(24 * 5, u64::MAX);
            let events = heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &calls,
                24 * 5..24 * 5 + DELAY + 24,
            );
            assert_eq!(answers(&events), [Answer::Comes]);
            assert!(matches!(roamer.venue(), Venue::Staying { .. }));
            (roamer, look, capri, desk)
        };
        let still_waiting = |frame: u64| Calls { called: frame.is_multiple_of(24 * 70), waiting: true };
        // (prise et posée ailleurs, elle n'est plus écartée :
        // `taken_and_put_elsewhere_while_she_waits_she_follows_again_not_before_follow_every`)

        // « Changer de place » : elle part, et ne revient pas tant qu'il attend
        let (mut roamer, mut look, mut capri, mut desk) = came(true);
        roamer.ask();
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &still_waiting,
            24 * 8..24 * 9,
        );
        assert!(matches!(events[..], [(_, Event::Leaves { asked: true, .. }), ..]), "{events:?}");
        assert!(matches!(roamer.venue(), Venue::Dismissed { .. }));
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &still_waiting,
            24 * 9..24 * 141,
        );
        assert!(
            answers(&events).iter().all(|&answer| answer == Answer::Dismissed)
                && !answers(&events).is_empty()
        );
        assert!(follows(&events).is_empty(), "{events:?}");
        // l'attente finie, puis une nouvelle : elle revient
        let over = |frame: u64| Calls { called: frame == 24 * 320, waiting: frame >= 24 * 320 };
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &over, 24 * 141..24 * 330);
        assert!(matches!(answers(&events)[..], [Answer::Comes | Answer::Near]), "plus écartée : {events:?}");

        // cachée, puis montrée : de même
        let (mut roamer, mut look, mut capri, mut desk) = came(true);
        look.vanish(&mut capri, 24 * 8);
        heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &still_waiting, 24 * 8..24 * 9);
        assert!(matches!(roamer.venue(), Venue::Dismissed { .. }));
        look.appear(&mut capri, 24 * 20);
        roamer.came_back(20.0, &capri);
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &still_waiting,
            24 * 20..24 * 140 + DELAY + 1,
        );
        assert_eq!(answers(&events), [Answer::Dismissed, Answer::Dismissed]);

        // sa vie décochée pendant qu'elle attend : elle n'attend plus
        let (mut roamer, _, _, _) = came(true);
        roamer.set_enabled(false, 8.0);
        assert_eq!(roamer.venue(), Venue::Idle);
    }

    /// Venue près d'un curseur tout en haut de la part libre de l'écran (sur la barre des menus), ou
    /// tout en bas (sur le Dock), tout à gauche ou tout à droite, à chacune de ses tailles, la part
    /// libre aux bornes entières ou non : son vrai rectangle, celui qu'on dessine, reste entier dans la
    /// part libre pendant tout un tour de son flottement, arrondi au pixel compris.
    #[test]
    fn come_to_the_top_her_drawn_rectangle_stays_in_the_free_area_through_her_float() {
        let whole = rect(0.0, 66.0, 3024.0, 1758.0);
        let split = rect(0.4, 66.4, 3023.2, 1757.3);
        let cursors = [(900.0, 30.0), (900.0, 1900.0), (2.0, 900.0), (3020.0, 900.0)];
        for height in [240.0, 360.0, 600.0, 780.0, 840.0] {
            for (work, (x, y)) in
                [whole, split].into_iter().flat_map(|work| cursors.map(|cursor| (work, cursor)))
            {
                let mut look = dressed();
                look.set_height(height);
                let mut capri = body(&look);
                capri.step(0.0, 0);
                look.enter(&mut capri, 0);
                // loin du curseur, à l'autre bout de l'écran
                capri.set_at(Vec2::new(if x < 1512.0 { 2700.0 } else { 300.0 }, capri.feet().y));
                let mut roamer = Roamer::new(4, 0.0, true);
                let mut desk = Desk { cursor: Some(Vec2::new(x, y)), work: Some(work), ..world() };
                let area = perch::edge_area(SCREEN, Some(work), height);
                let calls = waits(24 * 5, 24 * 400);
                let events = heard(
                    &mut roamer,
                    &mut look,
                    &mut capri,
                    &mut desk,
                    Busy::default(),
                    &calls,
                    24 * 5..24 * 9,
                );
                assert_eq!(answers(&events), [Answer::Comes], "hauteur {height}, curseur en {x}, {y}");
                assert!(look.is_here());
                let (mut highest, mut lowest) = (f32::INFINITY, f32::NEG_INFINITY);
                for frame in 24 * 9..24 * 9 + crate::look::TOUR + 1 {
                    capri.step(1.0 / 24.0, frame);
                    look.update(&mut capri, frame, false, false);
                    let drawn = look.picture(&capri).rect;
                    highest = highest.min(drawn.min.y);
                    lowest = lowest.max(drawn.max().y);
                    assert!(
                        drawn.min.y >= area.min.y
                            && drawn.max().y <= area.max().y
                            && drawn.min.x >= area.min.x
                            && drawn.max().x <= area.max().x,
                        "hauteur {height}, curseur en {x}, {y}, image {frame} : {drawn:?} hors de {area:?}"
                    );
                }
                println!(
                    "hauteur {height}, curseur en {x}, {y} : son dessin de {highest} à {lowest} (la part libre de {} à {})",
                    area.min.y,
                    area.max().y
                );
            }
        }
    }

    /// « Changer de place » au pas même où Claude Code l'appelle : c'est l'utilisateur qui l'envoie
    /// ailleurs, l'appel est oublié (elle ne revient pas près du curseur une fois arrivée).
    #[test]
    fn asked_elsewhere_at_the_step_of_a_call_she_forgets_the_call() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        roamer.ask();
        let calls = waits(24 * 5, 24 * 60);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 5..24 * 20);
        assert!(matches!(events[0], (_, Event::Leaves { asked: true, .. })), "{events:?}");
        assert!(answers(&events).is_empty(), "{events:?}");
        assert!(!summon::near(look.visible(&capri), FAR, HEIGHT), "pas près du curseur");
    }

    /// Cachée puis montrée dans le même pas (sans un pas de sa vie entre les deux), pendant qu'elle
    /// attendait avec Claude Code : elle ne revient pas tant qu'il attend (`Roamer::came_back`), comme
    /// cachée plus longtemps ; de même au retour d'une intro.
    #[test]
    fn hidden_and_shown_at_once_while_she_waits_she_does_not_come_back() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        let calls =
            |frame: u64| Calls { called: frame == 24 * 5 || frame == 24 * 80, waiting: frame >= 24 * 5 };
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 5..24 * 10);
        assert_eq!(answers(&events), [Answer::Comes]);
        assert!(matches!(roamer.venue(), Venue::Staying { .. }));
        look.vanish(&mut capri, 24 * 10);
        look.appear(&mut capri, 24 * 10);
        roamer.came_back(10.0, &capri);
        assert!(matches!(roamer.venue(), Venue::Dismissed { .. }), "{:?}", roamer.venue());
        // le curseur loin, plus d'une minute après sa venue : cachée pendant l'attente, elle ne revient pas
        desk.cursor = Some(Vec2::new(2800.0, 300.0));
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 10..24 * 90);
        assert_eq!(answers(&events), [Answer::Dismissed], "{events:?}");
    }

    /// Guettant, à côté du curseur pendant que Claude Code attend : elle n'est pas timide, même le
    /// curseur longtemps près d'elle ; elle le laisse faire tant qu'il ne s'éloigne pas, puis, revenu
    /// près d'elle, elle se dérobe comme d'habitude.
    #[test]
    fn while_she_waits_with_claude_code_she_is_not_shy() {
        let (mut roamer, mut look, mut capri) = launched_at(4, HEIGHT);
        let mut desk = open_screen();
        let mut frame = to_an_edge(&mut roamer, &mut look, &mut capri, &mut desk, 1);
        let cursor = beside(&look, &capri, SHY * 0.5);
        desk.cursor = Some(cursor);
        let ends = frame + DELAY + 24 * 30;
        let calls = waits(frame, ends);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, frame..ends);
        assert_eq!(answers(&events), [Answer::Near], "{events:?}");
        assert!(shies(&events.iter().map(|&(_, event)| event).collect::<Vec<_>>()).is_empty(), "{events:?}");
        frame = ends;
        // l'attente finie, le curseur toujours là : elle le laisse faire
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, frame..frame + 24);
        frame += 24;
        assert!(shies(&events.iter().map(|&(_, event)| event).collect::<Vec<_>>()).is_empty(), "{events:?}");
        // il s'éloigne, puis revient : elle se dérobe
        desk.cursor = None;
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 1);
        frame += 1;
        desk.cursor = Some(cursor);
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), frame..frame + 12);
        assert_eq!(shies(&events).len(), 1, "{events:?}");
    }

    /// Cachée pendant une attente qui ne finit pas (une autre session restée sur `idle_prompt`, par
    /// exemple), elle ne revient pas, mais au plus `WAIT_LONGEST` : un appel ensuite la fait venir de
    /// nouveau.
    #[test]
    fn hidden_she_does_not_come_back_but_at_most_for_five_minutes() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        let calls = |frame: u64| Calls {
            called: frame == 24 * 5 || frame == 24 * 200 || frame == 24 * 320,
            waiting: frame >= 24 * 5,
        };
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 5..24 * 8);
        assert_eq!(answers(&events), [Answer::Comes]);
        // cachée à 9 s, montrée à 10 s ; le curseur loin d'elle ensuite
        heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 8..24 * 9);
        look.vanish(&mut capri, 24 * 9);
        look.appear(&mut capri, 24 * 10);
        roamer.came_back(10.0, &capri);
        assert!(matches!(roamer.venue(), Venue::Dismissed { .. }), "{:?}", roamer.venue());
        desk.cursor = Some(Vec2::new(2800.0, 300.0));
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 9..24 * 330);
        // à 200 s, elle ne revient pas ; à 320 s, plus de cinq minutes après, si
        assert_eq!(answers(&events), [Answer::Dismissed, Answer::Comes], "{events:?}");
    }

    #[test]
    fn after_five_minutes_she_resumes_her_life_even_if_claude_still_waits() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        let calls = waits(24 * 5, u64::MAX);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, 24 * 5..24 * 450);
        let resumed: Vec<u64> = events
            .iter()
            .filter(|(_, event)| *event == Event::Resumes { long: true })
            .map(|&(frame, _)| frame)
            .collect();
        // cinq minutes après sa venue (l'appel servi `DELAY` après qu'il est arrivé)
        assert_eq!(resumed, [24 * 5 + DELAY + (WAIT_LONGEST * 24.0) as u64], "{events:?}");
        let left =
            events.iter().find(|(_, event)| matches!(event, Event::Leaves { .. })).expect("elle repart");
        assert!(left.0 > resumed[0] && left.0 <= resumed[0] + (STANDING.max * 24.0) as u64 + 1, "{left:?}");
    }

    #[test]
    fn if_the_wait_ends_on_her_way_she_arrives_beside_where_the_cursor_is_then_resumes_at_once() {
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        // il attend encore à l'heure dite, puis plus, deux images après son départ
        let (call, gone) = (24 * 5, 24 * 5 + DELAY + 2);
        let calls = waits(call, gone);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, call..gone + 1);
        assert_eq!(answers(&events), [Answer::Comes]);
        // le curseur bouge pendant son trajet
        let moved = Vec2::new(1300.0, 1100.0);
        desk.cursor = Some(moved);
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &calls,
            gone + 1..gone + 48,
        );
        let kinds: Vec<&Event> = events.iter().map(|(_, event)| event).collect();
        assert_eq!(
            kinds,
            [&Event::Arrived { seated: false, lurking: false, lost: false }, &Event::Resumes { long: false }],
            "{events:?}"
        );
        assert_eq!(events[1].0, events[0].0, "au même pas : son attente ordinaire tirée à son arrivée");
        let her = her_image(&look, &capri);
        assert!(
            (her.min.x - moved.x - summon::BESIDE * HEIGHT).abs() < 0.5,
            "à côté de là où il est : {her:?}"
        );
    }

    /// Elle ne vient que si Claude Code attend encore `summon::WAITS_AT_LEAST` après l'appel : une
    /// permission répondue dans la seconde ne la fait pas bouger ; sinon elle part à l'heure dite, pas
    /// avant ; et le délai court aussi pendant son trajet ailleurs, sans un second délai une fois là.
    #[test]
    fn she_only_comes_if_the_wait_lasts_counted_from_the_call() {
        let delay = (summon::WAITS_AT_LEAST * 24.0) as u64;
        // répondue avant le délai : rien, ni événement ni trajet
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        let quick = waits(24 * 5, 24 * 5 + delay - 2);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &quick, 24 * 5..24 * 10);
        assert!(events.is_empty() && !look.is_traveling() && roamer.venue() == Venue::Idle, "{events:?}");
        // il attend encore : elle part à l'heure dite, pas avant
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        let lasting = waits(24 * 5, 24 * 60);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &lasting, 24 * 5..24 * 10);
        let came: Vec<u64> = events
            .iter()
            .filter(|(_, event)| *event == Event::Summoned(Answer::Comes))
            .map(|&(frame, _)| frame)
            .collect();
        assert_eq!(came, [24 * 5 + delay], "{events:?}");
        // appelée pendant son trajet ailleurs : le délai court pendant ce temps, pas de second délai
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        roamer.ask();
        let events = run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 24 * 5..24 * 5 + 1);
        assert!(matches!(events[..], [Event::Leaves { asked: true, .. }]) && look.is_traveling());
        // l'appel entendu au pas suivant, pendant qu'elle s'efface
        let call = 24 * 5 + 1;
        let on_her_way = waits(call, 24 * 60);
        let events =
            heard(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &on_her_way, call..24 * 12);
        let here = events.iter().find(|(_, event)| matches!(event, Event::Arrived { .. })).map(|&(f, _)| f);
        let came = events.iter().find(|(_, event)| *event == Event::Summoned(Answer::Comes)).map(|&(f, _)| f);
        let (Some(here), Some(came)) = (here, came) else { panic!("{events:?}") };
        // arrivée avant l'heure dite : elle vient à l'heure dite, comptée depuis l'appel
        assert!(here < call + delay, "{here}");
        assert_eq!(came, call + delay, "{events:?}");
    }

    /// Un appel, puis l'attente finie pendant un geste (sa vie ne regarde pas l'appel tant qu'il
    /// dure), puis une nouvelle attente : le délai se compte depuis le nouvel appel, pas depuis
    /// l'ancien, oublié avec la fin de son attente.
    #[test]
    fn a_call_of_a_wait_ended_during_a_gesture_is_forgotten_and_the_next_one_waits_its_own_delay() {
        let poked = 24 * 5;
        // elle sourit à l'image `poked` : la vie, et la fin de son sourire
        let life = |calls: &dyn Fn(u64) -> Calls| {
            let (mut roamer, mut look, mut capri) = launched_moving(4, true);
            let mut desk = Desk { cursor: Some(FAR), ..world() };
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..poked);
            assert!(look.poke(&mut capri, poked).is_some());
            let mut events = Vec::new();
            let mut smiled = None;
            for frame in poked..24 * 15 {
                events.extend(heard(
                    &mut roamer,
                    &mut look,
                    &mut capri,
                    &mut desk,
                    Busy::default(),
                    calls,
                    frame..frame + 1,
                ));
                if smiled.is_none() && look.gesture().is_none() {
                    smiled = Some(frame);
                }
            }
            let came: Vec<u64> = events
                .iter()
                .filter(|(_, event)| *event == Event::Summoned(Answer::Comes))
                .map(|&(frame, _)| frame)
                .collect();
            (came, smiled.expect("son sourire finit"), events)
        };
        let (came, smiled, _) = life(&|_| Calls::default());
        assert!(came.is_empty() && smiled > poked + DELAY, "{smiled}");
        // le premier appel servi à la fin du sourire, le second après : l'attente finie entre les deux
        let (first, ended, again) = (smiled - DELAY - 12, smiled - DELAY - 6, smiled - DELAY + 8);
        assert!(first > poked);
        let calls = move |frame: u64| Calls {
            called: frame == first || frame == again,
            waiting: (first..ended).contains(&frame) || frame >= again,
        };
        let (came, _, events) = life(&calls);
        assert_eq!(came, [again + DELAY], "{events:?}");
    }

    /// L'attente finie pendant son trajet vers le curseur : arrivée, elle prend une attente ordinaire
    /// tirée à son arrivée (debout : `STANDING`), ni son départ d'avant l'appel (un aller-retour), ni
    /// une attente oubliée. Venue une seconde avant l'heure de son départ (l'appel servi `DELAY` après
    /// qu'il est arrivé), l'attente finie trois images plus tard, pour plusieurs graines.
    #[test]
    fn arrived_after_the_wait_is_over_she_takes_an_ordinary_wait_from_her_arrival() {
        for seed in 1..9u64 {
            let (mut roamer, mut look, mut capri) = launched(seed, true);
            let mut desk = Desk { cursor: Some(FAR), ..world() };
            let call = (roamer.next() * 24.0) as u64 - 24 - DELAY;
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..call);
            let calls = waits(call, call + DELAY + 3);
            let mut arrived = None;
            let mut frame = call;
            while arrived.is_none() {
                for (at, event) in heard(
                    &mut roamer,
                    &mut look,
                    &mut capri,
                    &mut desk,
                    Busy::default(),
                    &calls,
                    frame..frame + 1,
                ) {
                    if matches!(event, Event::Arrived { .. }) {
                        arrived = Some(at);
                    }
                }
                frame += 1;
                assert!(frame < call + DELAY + 24 * 5, "graine {seed} : elle arrive");
            }
            let arrival = arrived.unwrap_or_default() as f64 / 24.0;
            // son attente se compte depuis son arrivée, ou presque (le pas suivant)
            let waits = roamer.next() - arrival;
            assert!(
                (STANDING.min - 0.1..=STANDING.max + 0.1).contains(&waits),
                "graine {seed} : elle repartira {waits} s après son arrivée"
            );
            let next = heard(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &calls,
                frame..frame + (STANDING.max * 24.0) as u64 + 48,
            );
            let left =
                next.iter().find(|(_, event)| matches!(event, Event::Leaves { .. } | Event::Stays { .. }));
            let left = left.map(|&(at, _)| at as f64 / 24.0 - arrival);
            assert!(
                left.is_some_and(|after| after >= STANDING.min - 0.1),
                "graine {seed} : elle repart {left:?} s après son arrivée"
            );
        }
    }

    #[test]
    fn asleep_she_wakes_and_comes() {
        let (mut roamer, mut look, mut capri) = resting(6, true, false);
        let mut desk = Desk { cursor: Some(FAR), work: None, ..bare() };
        let mut frame = 1;
        let never = |_: f64| false;
        while look.rest() != (Rest::Asleep { lying: false }) {
            lived(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                false,
                frame..frame + 4,
                4,
                &never,
            );
            frame += 4;
            assert!(frame < 24 * 2400, "elle ne s'endort jamais");
        }
        // l'app la réveille tout de suite (`Look::stir`), puis sa vie la fait venir, à l'heure dite
        assert!(look.stir(&mut capri, frame));
        assert_eq!(look.rest(), Rest::Waking);
        let events = heard(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &waits(frame, frame + 24 * 60),
            frame..frame + DELAY + 1,
        );
        assert!(answers(&events) == [Answer::Comes], "{events:?}");
        assert!(look.is_traveling() && look.rest() == Rest::Awake);
    }

    // --- ce que son journal dit de ce qui la retient (`Note`) ---

    /// La boucle, comme `heard`, ses notes relevées à chaque pas (comme l'app) avec leur heure ;
    /// `update` faux : son dessin n'avance pas (une présence qui ne finit pas, comme celle qu'on
    /// soupçonne au lancement du 7 décembre 2026).
    #[allow(clippy::too_many_arguments)]
    fn noted(
        roamer: &mut Roamer,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut Desk,
        busy: Busy,
        calls: &dyn Fn(u64) -> Calls,
        update: bool,
        frames: std::ops::Range<u64>,
    ) -> (Vec<(f64, Note)>, Vec<Event>) {
        let (mut notes, mut events) = (Vec::new(), Vec::new());
        for frame in frames {
            capri.step(1.0 / 24.0, frame);
            if update {
                desk.recheck(capri, look.stature(), look.lurk_stature());
                look.set_conversing(busy.talking);
                look.update(capri, frame, false, false);
            }
            roamer.hear(calls(frame));
            let now = frame as f64 / 24.0;
            events.extend(roamer.step(look, capri, desk, busy, now, frame));
            notes.extend(roamer.take_notes().into_iter().map(|note| (now, note)));
        }
        (notes, events)
    }

    /// Jamais d'appel.
    fn silent(_: u64) -> Calls {
        Calls::default()
    }

    #[test]
    fn a_call_kept_while_she_is_not_there_is_noted_once_when_it_goes_unanswered() {
        // son arrivée ne finit pas (son dessin n'avance plus) : l'appel est gardé sans réponse, puis
        // oublié quand l'attente prend fin ; une note, une seule, avec le temps où il a été gardé
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        assert!(!look.is_here() && !look.is_hidden());
        let calls = waits(24, 24 * 90);
        let (notes, events) =
            noted(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), &calls, false, 1..24 * 130);
        assert!(
            answers(&events.iter().map(|event| (0, *event)).collect::<Vec<_>>()).is_empty(),
            "{events:?}"
        );
        let unanswered: Vec<_> =
            notes.iter().filter(|(_, note)| matches!(note, Note::Unanswered { .. })).collect();
        assert_eq!(unanswered.len(), 1, "{notes:?}");
        let (at, Note::Unanswered { kept }) = *unanswered[0] else { unreachable!() };
        assert_eq!(at, 90.0, "dite quand l'attente prend fin");
        // entendu à 1 s, gardé dès `WAITS_AT_LEAST` après
        assert!((kept - (90.0 - 1.0 - summon::WAITS_AT_LEAST)).abs() < 0.05, "{kept}");
        // sa vie aussi est retenue : dit une fois, une minute après l'heure où elle serait partie
        let held: Vec<_> = notes.iter().filter(|(_, note)| matches!(note, Note::HeldLong(_))).collect();
        assert_eq!(held.len(), 1, "{notes:?}");
        let (at, note) = *held[0];
        assert_eq!(note, Note::HeldLong(Holdup::Held(Hold::Away)));
        assert!((FIRST.min + HELD_LONG..=FIRST.max + HELD_LONG + 0.05).contains(&at), "{at}");
        assert!(roamer.take_notes().is_empty());

        // le cas ordinaire : appelée en chemin, l'appel attend qu'elle soit là, puis elle vient ; rien
        // de plus n'est noté
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = Desk { cursor: Some(FAR), ..world() };
        run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
        roamer.ask();
        let calls = waits(24 * 5 + 1, 24 * 90);
        let (notes, events) = noted(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            Busy::default(),
            &calls,
            true,
            24 * 5..24 * 95,
        );
        assert!(events.contains(&Event::Summoned(Answer::Comes)), "{events:?}");
        assert!(notes.is_empty(), "{notes:?}");
        // là, appelée : elle vient, et rien n'est noté ; l'attente finie sans elle (on se parlait),
        // rien non plus : la réponse est déjà dite
        for busy in [Busy::default(), Busy { talking: true, hovered: false, showing: false }] {
            let (mut roamer, mut look, mut capri) = launched(4, true);
            let mut desk = Desk { cursor: Some(FAR), ..world() };
            run(&mut roamer, &mut look, &mut capri, &mut desk, Busy::default(), 1..24 * 5);
            let calls = waits(24 * 5, 24 * 30);
            let (notes, events) =
                noted(&mut roamer, &mut look, &mut capri, &mut desk, busy, &calls, true, 24 * 5..24 * 35);
            assert_eq!(events.iter().filter(|event| matches!(event, Event::Summoned(_))).count(), 1);
            assert!(notes.iter().all(|(_, note)| !matches!(note, Note::Unanswered { .. })), "{notes:?}");
        }
    }

    #[test]
    fn her_life_held_a_minute_by_the_same_reason_is_noted_once_per_episode() {
        // le curseur sur elle trois minutes dès son lancement : une note, une minute après l'heure où
        // elle serait partie, et plus rien tant qu'il y reste
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        let due = roamer.next();
        let hovered = Busy { talking: false, hovered: true, showing: false };
        let (notes, events) =
            noted(&mut roamer, &mut look, &mut capri, &mut desk, hovered, &silent, true, 1..24 * 180);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(notes.len(), 1, "{notes:?}");
        let (at, note) = notes[0];
        assert_eq!(note, Note::HeldLong(Holdup::Hovered));
        assert!((due + HELD_LONG..due + HELD_LONG + 0.05).contains(&at), "{at} (due {due})");
        // on se parle ensuite : une autre raison, un autre épisode
        let talking = Busy { talking: true, hovered: false, showing: false };
        let (notes, _) =
            noted(&mut roamer, &mut look, &mut capri, &mut desk, talking, &silent, true, 24 * 180..24 * 300);
        assert_eq!(
            notes.iter().map(|(_, note)| *note).collect::<Vec<_>>(),
            [Note::HeldLong(Holdup::Held(Hold::Talking))]
        );
        // retenue moins d'une minute : rien
        let (mut roamer, mut look, mut capri) = launched(4, true);
        let mut desk = world();
        let first = (roamer.next() * 24.0).ceil() as u64;
        let (notes, _) =
            noted(&mut roamer, &mut look, &mut capri, &mut desk, hovered, &silent, true, 1..first + 24 * 50);
        assert!(notes.is_empty(), "{notes:?}");
        // sa vie ordinaire, une heure : ses gestes, ses trajets, son repos ; rien n'est noté
        for seed in [1, 4, 9] {
            let (mut roamer, mut look, mut capri) = launched(seed, true);
            let mut desk = Desk { cursor: Some(FAR), ..world() };
            let (notes, events) = noted(
                &mut roamer,
                &mut look,
                &mut capri,
                &mut desk,
                Busy::default(),
                &silent,
                true,
                1..24 * 3600,
            );
            assert!(events.iter().any(|event| matches!(event, Event::Leaves { .. })));
            assert!(notes.is_empty(), "graine {seed} : {notes:?}");
        }
        // sa vie décochée : rien ne la retient, puisqu'elle ne part pas d'elle-même
        let (mut roamer, mut look, mut capri) = launched(4, false);
        let mut desk = world();
        let (notes, _) =
            noted(&mut roamer, &mut look, &mut capri, &mut desk, hovered, &silent, true, 1..24 * 180);
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn the_cursor_on_her_while_she_rests_is_not_said_to_hold_her() {
        // allongée sur son bord, son repos la retient de toute façon (jusqu'à une heure) : le curseur
        // posé sur elle trois minutes ne la retient pas de plus, rien n'est noté
        let (mut roamer, mut look, mut capri) = resting(4, true, false);
        let mut desk = long_desk();
        let never = |_: f64| false;
        let quiet = Busy::default();
        let events =
            lived(&mut roamer, &mut look, &mut capri, &mut desk, quiet, false, 1..24 * 1500, 4, &never);
        let lay = first(&events, 0.0, |event| *event == Event::LiesDown).expect("elle s'allonge");
        assert!(roamer.take_notes().is_empty());
        assert!(lay < 1500.0 - 60.0 && look.is_resting(), "allongée ou endormie, depuis plus d'une minute");
        let from = 24 * 1500;
        let hovered = Busy { talking: false, hovered: true, showing: false };
        lived(
            &mut roamer,
            &mut look,
            &mut capri,
            &mut desk,
            hovered,
            false,
            from..from + 24 * 180,
            4,
            &never,
        );
        assert!(look.is_resting(), "elle se repose encore");
        assert_eq!(roamer.take_notes(), []);
    }

    #[test]
    fn what_holds_her_long_starts_again_after_a_gap_and_long_ordinary_reasons_are_not_said() {
        let hovered = Some(Holdup::Hovered);
        // un pas toutes les secondes, mais un trou de trois secondes au milieu : elle recommence
        let mut watch = Watch::default();
        for second in (0..40).chain(43..110) {
            watch.hold(hovered, 0.0, second as f64);
            assert_eq!(watch.held_long.is_some(), second >= 103, "{second}");
        }
        // elle ne serait partie qu'à 30 s : compté depuis
        let mut watch = Watch::default();
        for second in 0..90 {
            watch.hold(hovered, 30.0, second as f64);
            assert_eq!(watch.held_long.is_some(), second >= 90, "{second}");
        }
        // la musique, son repos, près du curseur : longs en temps normal, jamais dits
        for why in [Holdup::Held(Hold::Music), Holdup::Resting, Holdup::Beside] {
            let mut watch = Watch::default();
            for second in 0..600 {
                watch.hold(Some(why), 0.0, second as f64);
            }
            assert!(!why.is_said() && watch.held_long.is_none(), "{why:?}");
        }
        // les autres, si ; chacun avec ses mots
        for why in [
            Holdup::Held(Hold::Carried),
            Holdup::Held(Hold::Away),
            Holdup::Held(Hold::Talking),
            Holdup::Held(Hold::Walking),
            Holdup::Gesture,
            Holdup::Hovered,
        ] {
            assert!(why.is_said() && !why.describe().is_empty(), "{why:?}");
        }
        // un instant qui n'est pas un nombre ne change rien
        let mut watch = Watch::default();
        watch.hold(hovered, 0.0, 0.0);
        watch.hold(hovered, 0.0, f64::NAN);
        watch.hold(hovered, 0.0, 61.0);
        assert!(watch.held_long.is_none(), "trou de 61 s : recommencée");
    }
}
