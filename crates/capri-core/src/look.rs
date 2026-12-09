//! Son dessin : quelle case de quelle planche montrer à chaque image, où, et ce qui l'attrape.
//!
//! **Ses dessins.** Debout, la boucle de sa pose debout ([`stand`]) ; posée sur une fenêtre,
//! celles de sa pose assise ([`sheets`]), du même artiste. Quand des planches manquent, son dessin
//! d'avant ([`Drawing::Cutout`]) les remplace, comme avant : sans planches debout, c'est lui
//! qu'on voit debout ; sans planches assises, elle se tient debout sur les fenêtres.
//!
//! **Debout** : la boucle, chacun de ses dessins une image, avec le flottement que calcule
//! `body.rs` (la boucle de l'artiste ne flotte pas, voir [`stand`]) ; elle cligne des yeux à
//! certains tours seulement
//! ([`BLINKS`]). Tenue ou lancée : la même boucle, écrasée et étirée par `body.rs`, et, lancée,
//! penchée dans le sens de sa course (plus bas, son élan). Quand elle parle : sa bouche posée
//! par-dessus ([`stand::talking`]), au même endroit.
//!
//! **Assise** : posée, elle apparaît sur le bord ([`sheets::arriving`]), puis sa boucle, où elle
//! cligne aux mêmes tours. Elle parle avec [`sheets::talking`] (la même boucle, la bouche en plus),
//! et se balance quand de la musique joue ([`sheets::music`]) : parler d'abord, puis la musique,
//! puis la boucle. Elle entre dans la musique et en sort au début d'un tour de sa boucle, là où
//! leurs dessins se ressemblent le plus ; elle se met à parler tout de suite. Quand elle repart
//! d'elle-même, elle s'efface là où elle était ([`sheets::leaving`]), puis flotte de nouveau,
//! debout ; quand on l'attrape, elle est debout tout de suite, sous le curseur
//! ([`Look::grab_origin`]).
//!
//! **Le bord de la fenêtre passe sur sa ligne d'assise** ([`sheets::SEAT_Y`]) : ses jambes pendent
//! devant la fenêtre. Ce qu'il lui faut de place, assise, est dans [`Look::stature`].
//!
//! **Les deux poses à la même échelle** : sa hauteur debout ([`stand::STATURE`], des cheveux à la
//! pointe du pied) vaut la hauteur choisie, et un pixel de ses planches assises vaut
//! `1 / STAND_OVER_PERCH` pixel de ses planches debout ([`stand::perch_scale`]).
//!
//! **Apparaître et s'effacer** ([`life`]) : au lancement ([`Look::enter`]), et quand on la montre
//! après l'avoir cachée ([`Look::appear`]), elle se matérialise ([`life::arriving`]) à la place de
//! son image debout, ses pieds sur ses pieds et à la même taille ([`life::over_stand`]), sans
//! flotter (son tour s'arrête : `Capri::still`) ; puis sa boucle, par une coupe franche (ce n'est
//! pas le même dessin, voir [`life`]), et son flottement reprend là où il s'était arrêté. Quand on la
//! cache ([`Look::vanish`]), elle s'efface ([`life::leaving`]), son tour arrêté de même, puis il
//! n'y a plus rien à montrer ([`Look::is_gone`]). Assise (avec ses planches assises), elle s'efface
//! de son bord ([`sheets::leaving`]) et, toujours posée quand on la montre, y réapparaît
//! ([`sheets::arriving`]) ; sa fenêtre partie entre-temps, elle se matérialise debout. Cachée ou
//! montrée au milieu de l'une de ces suites, elle revient sur ses pas : la même suite, à l'envers,
//! du dessin où elle en est (pas de saut). Attrapée pendant qu'elle apparaît, elle est debout tout
//! de suite, là où elle apparaissait ; pendant qu'elle s'efface, rien ne l'attrape. Tant qu'une de
//! ces suites dure, elle n'est pas libre ([`Look::is_here`]). Sans ses planches de vie, ou sans sa
//! pose debout sur laquelle elles s'alignent, elle apparaît et disparaît d'un coup, comme avant.
//! Cachée pendant l'intro du lancement ([`crate::intro`]), avant d'être jamais apparue, elle est
//! partie d'un coup ([`Look::hide_unseen`]) ; montrée, elle se matérialise comme au lancement.
//!
//! **Ses intros jouées par elle** ([`crate::intro::act`], [`Look::perform`]) : à son entrée en
//! scène, ou effacée pour « Voir une intro » ([`Look::bow_out`], [`Look::is_offstage`] : comme
//! pour changer de place, la fenêtre reste montrée), elle tombe du ciel (sa planche en l'air, son
//! corps qui tombe, puis elle se relève comme lâchée), arrive en marchant (de hors de l'écran, ou
//! matérialisée plus près, puis sa marche), ou se rassemble (ses bandes, [`Drawing::Gather`], puis
//! la fin de son arrivée). Tant qu'elle la joue, elle n'est pas là ([`Look::is_here`]) mais rien
//! ne lui échappe : l'attraper la coupe (elle est tenue), la cacher la coupe net (elle est cachée,
//! à sa place), lui parler aussi ([`Look::cut_performance`] : elle se matérialise à sa place), et
//! une autre taille de même (son menu, la molette, la densité de l'écran). Comment elle a fini :
//! [`Look::take_performed`]. Après l'intro du lancement, tant que son bonjour attend, elle ne
//! commence aucun geste d'elle-même ([`Look::set_greeting_due`]).
//!
//! **Changer de place** ([`crate::roam`]) : elle s'en va d'où elle est ([`Look::travel`]), mais elle
//! n'est pas cachée : la fenêtre reste montrée. Une fois partie ([`Look::is_between`]), on la
//! déplace, puis elle apparaît là-bas ([`Look::arrive`]), assise si elle y est posée, debout sinon.
//! **Elle se téléporte dans un glitch** (décidé le 29 novembre 2026) : à chaque bout de son trajet
//! où elle est debout, toujours, et à chaque bout où elle est assise selon la façon du trajet
//! ([`Way`], que `crate::roam` décide : le glitch dès qu'un bout est debout, une fois sur deux d'un
//! bord à un autre), **son dessin du moment se défait** là où elle est, figé (sa case debout, son
//! tour arrêté ; sa case assise ; son dessin d'avant sans ses planches), et se refait de même
//! là-bas (sa boucle à l'image où elle reprendra) : [`Clip::Glitch`], le glitch de son dessin
//! ([`Picture::glitch`], [`Teleport`]) que `capri-app` calcule sur sa case
//! (`crate::intro::glitch::Glitch::teleport`), tenu en deux, une demi-seconde à chaque bout
//! (`glitch::AWAY`), son dernier dessin vide. Ses planches `arrive` et `leave` (un dessin plus
//! ancien) ne se montrent donc jamais pendant un changement de place ; il ne dépend pas d'elles :
//! sans ses planches de vie, elle se téléporte quand même. Sinon, assise, les dessins de son artiste
//! ([`sheets::leaving`], [`sheets::arriving`]), comme avant (d'un coup sans ses planches de vie) ;
//! allongée, son départ allongé ; guettant, sa glissade. À force nulle
//! (`glitch::TELEPORT_STRENGTH`, [`Look::set_teleport_strength`]), elle disparaît et apparaît
//! d'un coup. Cachée en chemin, elle finit de se défaire, ou de s'effacer, là où elle était et
//! n'ira pas plus loin : montrée, elle y réapparaît, comme quand on la montre (`arrive`). On lui
//! parle en chemin ([`Look::turn_back`]) : elle revient sur ses pas, le glitch rejoué à l'envers
//! depuis où il en est. « Cachée » ([`Look::is_hidden`]) et « en chemin » ([`Look::is_traveling`])
//! ne se confondent jamais ; ni l'une ni l'autre n'est libre ([`Look::is_away`]).
//!
//! **Elle guette** de derrière le côté d'une fenêtre, ou depuis un bord de l'écran, dans la même
//! pose (`Stance::Lurking`, où et quand : `perch` et `roam` ; ce qui suit vaut pour les deux, le bord
//! de l'écran tenant lieu du côté) : sa boucle debout, ses clignements (glitché compris) et sa bouche, rien d'autre, penchés
//! vers l'extérieur de la fenêtre et coupés net à son bord ([`Lean`], calculé à l'affichage : ses
//! images ne sont jamais modifiées, ni retournées, le même dessin des deux côtés) ; ce qui se voit
//! d'elle est dit dans [`stand`] (sa tête et ses cheveux ; à gauche, aussi son épaule, son haut, son
//! bras et un bout de sa jupe, le long de la coupe). Elle y arrive cachée derrière la fenêtre et en sort
//! en glissant ([`Clip::Slide`] : son corps glisse à la cadence de l'écran, `Capri::emerge`), et
//! s'y retire de même avant de partir ou d'être cachée ; jamais ses planches de vie sur un côté.
//! Ses gestes ne s'y jouent pas (sourire, se relever, s'endormir : dessinés dans ses planches de
//! vie, d'un dessin plus ancien, ils ne s'alignent pas sur sa hanche ni ne garantissent ses yeux) ;
//! un clic sur elle n'y fait rien. Seul le glitch d'une erreur ([`Look::jolt`]) y passe sur elle,
//! sortie tout entière : il n'est fait d'aucune planche, et se coupe au bord comme elle. Seul ce qui se voit d'elle attrape le curseur
//! ([`Look::is_over`]) ; attrapée, elle se redresse autour de ce que tient le curseur
//! ([`Look::grab_origin`]) ; son bandeau se place au-dessus de sa tête penchée ([`Look::shown`]).
//! Pendant qu'elle se retire derrière son bord pour changer de place, on peut encore l'attraper
//! ([`Look::is_retreating`]), contrairement à quand elle s'efface : on doit toujours pouvoir la
//! prendre là où elle se voit. Son côté parti, elle ne guette plus : debout, entière, là où elle est.
//!
//! **Ses gestes** ([`Gesture`]) : une suite jouée une fois par-dessus sa boucle, puis sa boucle
//! reprend, par une coupe franche. Lâchée debout après avoir été tenue ou lancée, elle se relève
//! ([`life::rising`], dans `update`) ; un clic sur elle ([`Look::poke`]) la fait sourire debout
//! ([`life::grinning`], deux tours) ou lui donne un éclat assise ([`sheets::glitching`]) ; quand
//! Claude Code finit son tour, elle sourit, debout seulement, pas plus d'une fois par
//! [`CHEER_EVERY`] ([`Look::cheer`]) ; assise, sa vie lui donne de temps en temps un éclat
//! ([`Look::fidget`], appelée par `roam`). Debout, son tour s'arrête le temps du geste (elle ne
//! flotte pas), puis reprend là où il était ; assise, sa boucle repart de son dessin 0, sur lequel
//! l'éclat finit. **Les priorités** : une prise passe avant tout (le geste s'arrête net, elle pend) ;
//! puis ce qu'on lui dit et ce qu'elle répond (`talking`, [`Look::set_conversing`] : le geste
//! s'arrête, elle parle avec sa boucle et sa bouche, et rien ne commence) ; puis ses gestes ; puis
//! sa boucle. Jamais deux gestes à la fois : un geste demandé pendant un autre ne se joue pas. Un
//! geste ne se joue que si elle est là ([`Look::is_here`]), et finit toujours, au plus tard après
//! [`LONGEST_GESTURE`] images.
//!
//! **Elle encaisse une erreur** ([`Gesture::Jolt`], [`Look::jolt`], le lot 14) : quand une commande
//! de Claude Code échoue, un gros glitch passe sur **son dessin du moment** ([`Picture::jolt`],
//! [`Jolt`], que `capri-app` calcule sur sa case : `crate::intro::glitch::Glitch::jolt`), là où il
//! est, une demi-seconde (`glitch::HIT`), sans qu'elle disparaisse ni change de place, et sans rien
//! arrêter dessous ([`Gesture::overlays`]) : sa boucle, debout comme sur son bord, son flottement,
//! la musique, tout continue, et fini, elle est exactement comme si rien n'était passé. Un de ses
//! gestes : un seul à la fois, fini à son heure, coupé par une prise ou quand on se parle ; jamais
//! plus d'un par [`JOLT_EVERY`]. Dans toutes ses poses éveillées (debout, assise, allongée,
//! guettant, coupé au bord comme elle) ; jamais cachée, tenue, lancée, en marche, en chemin ou en
//! glissade, pendant une intro ou tant que son bonjour attend, ni endormie (une erreur ne la réveille
//! pas). Sa force a sa constante (`glitch::JOLT_STRENGTH`) ; à zéro, rien ne se joue.
//!
//! **On la caresse** ([`Look::caress`], le lot 15 ; le va-et-vient, `crate::caress` le reconnaît, sur
//! ses cheveux, [`Look::on_hair`]) : debout, elle sourit (son sourire, [`Gesture::Grin`]) ; assise ou
//! allongée, où elle n'a pas de sourire, elle ferme les yeux un moment ([`Gesture::PerchEyesShut`],
//! [`Gesture::LieEyesShut`]) : son clignement de cette pose, joué jusqu'à son dessin le plus fermé
//! (`sheets::CLOSEST`, `lie::CLOSEST`, mesurés), tenu [`EYES_SHUT`], puis rouvert, par une coupe
//! franche depuis sa boucle ; sa boucle reprend au dessin qui suit son clignement
//! (`sheets::AFTER_BLINK`), là où il finit. Seulement ses dessins, tenus. Un de ses gestes : un à la
//! fois, coupé par une prise ou quand on se parle ; jamais plus d'un par [`CARESS_EVERY`] ; jamais
//! endormie (une caresse ne la réveille pas), guettant, tant que son bonjour attend, ni assise sur la
//! musique (elle s'y balance déjà les yeux fermés). Une caresse compte toujours pour sa vie comme un
//! clic ([`Look::take_attention`]), même sans réaction.
//!
//! **Tenue ou lancée** : avec sa planche en l'air ([`life::dangling`]), elle pend, tenue par sa
//! mèche ([`life::GRIP`]), et garde ce dessin en vol ; sans, sa boucle debout écrasée et étirée,
//! comme avant. La prise ([`Look::hold`]) ne la fait pas sauter : son corps ne bouge pas quand on
//! l'attrape (assise, elle se lève sous le curseur, comme avant), puis, à mesure que le curseur
//! bouge, elle glisse pour amener sa mèche sous lui (`Capri::hold_toward`) ; [`Look::grip`] dit où
//! sa mèche est dessinée.
//!
//! **Elle marche** ([`Look::walk`], décidé par `roam`) : sa planche de marche ([`life::walking`]),
//! par-dessus son image debout, son tour arrêté ; sa position avance à la cadence de l'écran
//! (`Capri::walk_to`), à la vitesse de [`life::walk_speed`], dans le sens où elle regarde
//! ([`life::FACING`]). Attrapée, elle pend ; cachée, elle s'arrête et s'efface ; quand on lui
//! parle, `roam` l'arrête ([`Look::halt`]) et elle reprend sa boucle.
//!
//! **Elle penche avec son élan** (le lot 12 ; ce qu'elle penche, son corps le décide :
//! `Capri::tilt`) : en vol, et un peu en flottant, son dessin debout est tourné autour de sa hanche
//! ([`Picture::tilt`], calculé à l'affichage : ses images ne sont jamais modifiées), tous ses calques
//! ensemble (sa boucle, son clignement, sa bouche, son dessin d'avant et sa copie violette, ses
//! planches de vie : sa planche en l'air en vol, ses gestes debout, son tour arrêté, avec
//! l'inclinaison qu'elle avait). Jamais assise, allongée, guettant (sa pose penchée d'avant, telle
//! quelle), pendant une intro qu'elle joue, en se matérialisant ou en s'effaçant, en marche ou
//! endormie debout ([`Look::leans`] : arrivant ou s'effaçant, plus rien de son élan non plus). Son
//! corps reçoit les silhouettes de tous ses dessins qui penchent ([`Look::build`]) : penchée, aucune
//! partie d'elle n'est plus loin hors de l'écran que la même partie droite, au même endroit, et son
//! inclinaison ne change pas quand son dessin passe de l'un à l'autre. Son balancement commence et cesse
//! d'un coup, avec son dessin. Seul ce qui se voit d'elle penchée l'attrape ([`Look::is_over`]) ;
//! prise, elle se redresse autour de ce que tient le curseur ([`Look::grab_origin`]) ;
//! [`Look::visible`] contient son dessin penché.
//!
//! **Ses clignements** : aux tours de [`BLINKS`] ; au tour [`GLITCHY_BLINK`] de chaque série (le
//! dernier des quatre clignements, toutes les 20 s), la variante glitchée de sa planche, debout
//! comme assise, si elle est là.
//!
//! **Le repli** : chacune de ces planches est facultative ([`Moves`]) ; sans l'une, ce qu'elle porte
//! ne se joue pas, et le reste est comme avant : sans sa planche en l'air, elle est tenue comme
//! avant ; sans sa marche, elle change de place en s'effaçant ; sans le glitch ou le sourire, rien
//! ne se joue ; sans les variantes, ses clignements d'avant. Ses planches de vie de 240 px
//! s'alignent sur sa pose debout : sans elle, aucune ne sert.
//!
//! **Elle se repose** ([`Rest`] ; quand, c'est `roam` qui le décide) : assise, elle s'allonge sur
//! son bord ([`Look::lie_down`] : l'éclat de sa pose allongée, [`lie::glitching`], par une coupe
//! franche depuis sa boucle assise, puis sa boucle allongée, la hanche à la même place, voir
//! [`lie`]), seulement s'il y a la place pour elle allongée ([`Look::set_room_to_lie`], que l'app
//! sait de la lecture des fenêtres qu'elle fait déjà) ; allongée, elle cligne, parle avec sa
//! bouche allongée, a un éclat quand on clique sur elle ([`Gesture::LieGlitch`]), et s'endort
//! ([`Look::doze`] : sa boucle de sommeil, par une coupe franche). Debout et immobile, elle s'endort
//! aussi ([`life::sleeping`], son tour arrêté : elle ne flotte plus). Elle se réveille
//! ([`Look::rouse`], [`Look::stir`]) quand on lui parle, qu'on clique sur elle, ou que Claude Code
//! attend une réponse : allongée, elle redevient allongée éveillée (coupe franche) ; debout, elle
//! se réveille ([`life::waking`]), puis sa boucle par une coupe franche. Attrapée, elle est debout
//! tout de suite, comme assise. Elle se rassoit ([`Look::sit_up`] : l'éclat de sa pose assise,
//! [`sheets::glitching`], qui finit sur sa boucle ; sans lui, une coupe franche), et, s'il n'y a
//! plus la place pour elle allongée, d'elle-même. Son bord parti sous elle, elle s'en efface
//! allongée ([`lie::leaving`]) et flotte, comme assise ; cachée ou en chemin, de même. Assise, la
//! musique l'empêche de s'allonger, et allongée, de s'endormir ; allongée, elle ne se balance pas.
//! Debout, la musique ne change rien : l'app ne la lui dit que posée (`wants_music`), pour se
//! balancer ; elle peut donc s'endormir debout pendant qu'une musique joue. Quand son repos
//! allongée s'arrête sans qu'on s'occupe d'elle (plus la place, plus posée), elle le dit
//! ([`Look::take_unsettled`]) ; sans la place, elle ne se rassoit qu'une fois là (en train de
//! réapparaître allongée, elle finit d'abord).
//!
//! **Ses planches de repos sont chargées à la demande** (elles pèsent lourd, et elle se repose peu)
//! : ce qu'elle en veut ([`Look::wants`]), dès qu'elle voudrait s'allonger ou s'endormir et tant
//! qu'elle les montre ; l'app les charge hors du thread principal et les lui donne
//! ([`Look::dress_lying`], [`Look::dress_sleeping`]), ou les reprend. Tant qu'elles ne sont pas là,
//! elle ne s'allonge pas ni ne s'endort debout (elle reste comme elle est, et attend) ; reprises,
//! elle se rassoit ou se réveille d'un coup. Celles qui manquent dès le lancement
//! ([`Look::offer`]) : elle ne le fait jamais.
//!
//! **Le temps** : l'image d'animation à 24 i/s ; ses boucles de 60 dessins (debout, assise,
//! allongée, et leurs clignements) montrent chacun de leurs dessins, une image chacun (24 par
//! seconde, [`sheets::LOOP_HOLD`]) ; ses autres dessins sont tenus deux images (12 par seconde),
//! son sourire trois (8 par seconde, sa cadence d'origine), son sommeil allongée trois (8 par
//! seconde), son sommeil debout quatre (6 par seconde, sa cadence d'origine). Rien n'est tiré au
//! hasard : la même image donne toujours le même dessin.

use crate::anim::Sheet;
use crate::body::{BANDS, Build, Capri, LurkFit, Shape, Stance, Tilt};
use crate::geom::{Rect, Vec2};
use crate::input::Grab;
use crate::intro::{self, Act, End, act, glitch};
use crate::mask::AlphaMask;
use crate::pace::Changes;
use crate::perch::{FOOT, LurkStature, Reach, Side, Stature};
use crate::roam::Hold;
use crate::sheets::{self, Aspect, lie, life, stand};

/// Un tour de sa boucle, debout comme assise : 60 images, 2,5 s.
pub const TOUR: u64 = 60;
/// Les tours de sa boucle où elle cligne des yeux, en boucle sur 8 tours (20 s) : quatre
/// clignements, espacés de 5 s, 2,5 s, 5 s puis 7,5 s. Assez pour qu'elle ait l'air vivante, pas
/// à chaque tour, qui ferait mécanique, et jamais au hasard : la même image donne le même dessin.
pub const BLINKS: [bool; 8] = [true, false, true, true, false, true, false, false];

/// Cligne-t-elle des yeux au tour n° `tour` de sa boucle ?
pub fn blinks(tour: u64) -> bool {
    BLINKS[(tour % BLINKS.len() as u64) as usize]
}

/// Le tour de chaque série de [`BLINKS`] où elle cligne avec la variante glitchée de son
/// clignement (s'il y en a une) : le dernier des quatre clignements, une fois toutes les 20 s. Une
/// règle fixe, comme ses clignements : la même image donne le même dessin.
pub const GLITCHY_BLINK: u64 = 5;

/// Cligne-t-elle avec la variante glitchée au tour n° `tour` ?
pub fn blinks_glitchy(tour: u64) -> bool {
    tour % BLINKS.len() as u64 == GLITCHY_BLINK
}

/// Quand Claude Code finit son tour, elle ne sourit pas plus d'une fois en tant d'images : une
/// minute.
pub const CHEER_EVERY: u64 = 60 * 24;

/// Quand une commande de Claude Code échoue, elle n'encaisse pas plus d'une fois en tant d'images :
/// dix secondes (les échecs viennent souvent en rafale, une commande relancée après l'autre).
pub const JOLT_EVERY: u64 = 10 * 24;

/// Caressée, elle ne réagit pas plus d'une fois en tant d'images : vingt secondes. Qu'une caresse
/// reste un plaisir, pas un jouet qu'on fait sourire en boucle (un va-et-vient demande déjà une ou
/// deux secondes, voir `crate::caress`).
pub const CARESS_EVERY: u64 = 20 * 24;

/// Caressée, assise ou allongée, ses yeux restent fermés tant d'images sur le dessin le plus fermé de
/// son clignement : une seconde (son clignement ordinaire les ferme un quart de seconde). Assez pour
/// qu'on voie qu'elle savoure, pas assez pour qu'on la croie endormie.
pub const EYES_SHUT: u32 = 24;

/// Pourquoi le glitch d'une erreur ne passe pas sur elle ([`Look::unjolted`]) : des états de son
/// dessin, pour le journal, rien de l'erreur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unjolted {
    /// Son bonjour attend d'être dit.
    Greeting,
    /// Elle en a encaissé une il y a moins de [`JOLT_EVERY`].
    TooSoon,
    /// Le glitch d'une erreur est à force nulle.
    Off,
    /// Elle n'est pas là ([`Look::absence`] : où elle en est).
    Away(Absence),
    /// On la tient, ou elle vole, ou elle tombe.
    Carried,
    /// On se parle.
    Talking,
    /// Un autre geste est en cours.
    Gesture,
    /// Elle marche.
    Walking,
    /// Elle dort, ou se réveille.
    Asleep,
    /// Là, mais dans aucune de ses poses : en glissade, ou en train de se poser sur son bord ou de
    /// le quitter.
    Unposed,
}

impl Unjolted {
    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Unjolted::Greeting => "son bonjour attend d'être dit",
            Unjolted::TooSoon => "elle vient d'en encaisser une",
            Unjolted::Off => "son glitch est à force nulle",
            Unjolted::Away(absence) => absence.describe(),
            Unjolted::Carried => "on la tient, ou elle vole",
            Unjolted::Talking => "on se parle",
            Unjolted::Gesture => "un autre geste est en cours",
            Unjolted::Walking => "elle marche",
            Unjolted::Asleep => "elle dort",
            Unjolted::Unposed => {
                "elle n'est dans aucune de ses poses : en glissade, ou sur son bord en train d'arriver ou de partir"
            }
        }
    }
}

/// Où elle en est quand elle n'est pas là ([`Look::absence`]), pour le journal : un seul état.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absence {
    /// Elle apparaît (là où elle est arrivée, ou en sortant de derrière son bord).
    Appearing,
    /// En chemin vers une autre place ([`Look::is_traveling`]) : elle s'efface pour y aller, ou elle
    /// est effacée et attend d'être déplacée.
    Traveling,
    /// Elle s'efface pour une intro (« Voir une intro »).
    Vanishing,
    /// Une intro se joue : elle en joue l'entrée, ou, effacée pour elle, l'attend.
    Intro,
    /// Cachée : elle s'efface parce qu'on la cache, ou elle est partie ([`Look::is_hidden`]).
    Hidden,
}

impl Absence {
    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Absence::Appearing => "elle apparaît",
            Absence::Traveling => "elle est en chemin",
            Absence::Vanishing => "elle s'efface pour une intro",
            Absence::Intro => "une intro se joue",
            Absence::Hidden => "elle est cachée",
        }
    }
}

/// Un geste : une suite jouée une fois par-dessus sa boucle (voir le module).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    /// Debout, lâchée après avoir été tenue ou lancée : elle se relève ([`life::rising`]).
    Rise,
    /// Debout : elle sourit ([`life::grinning`], deux tours).
    Grin,
    /// Assise : un éclat ([`sheets::glitching`]). Aussi celui avec lequel elle se rassoit.
    PerchGlitch,
    /// Allongée : un éclat ([`lie::glitching`]). Aussi celui avec lequel elle s'allonge.
    LieGlitch,
    /// Une commande de Claude Code a échoué : elle encaisse, un glitch passe sur son dessin du moment
    /// ([`Look::jolt`], `glitch::HIT`), dans toutes ses poses éveillées, sans rien arrêter dessous.
    Jolt,
    /// Assise, caressée ([`Look::caress`]) : elle ferme les yeux un moment ([`sheets::shutting`]).
    PerchEyesShut,
    /// Allongée, caressée : de même ([`lie::shutting`]).
    LieEyesShut,
}

impl Gesture {
    pub const ALL: [Gesture; 7] = [
        Gesture::Rise,
        Gesture::Grin,
        Gesture::PerchGlitch,
        Gesture::LieGlitch,
        Gesture::Jolt,
        Gesture::PerchEyesShut,
        Gesture::LieEyesShut,
    ];

    /// Combien d'images il dure, joué jusqu'au bout.
    pub fn frames(self) -> u64 {
        // ses yeux fermés : chaque dessin de son clignement une image, le plus fermé [`EYES_SHUT`]
        let shut = |count: u32| u64::from((count - 1) * sheets::LOOP_HOLD + EYES_SHUT);
        match self {
            Gesture::Rise => u64::from(life::Strip::Glitch.count() * life::Strip::Glitch.hold()),
            Gesture::Grin => life::grin_frames(),
            Gesture::PerchGlitch => u64::from(sheets::Strip::PerchGlitch.count() * sheets::HOLD),
            Gesture::LieGlitch => u64::from(lie::Strip::LieGlitch.count() * sheets::HOLD),
            Gesture::Jolt => glitch::HIT.frames(),
            Gesture::PerchEyesShut => shut(sheets::Strip::PerchBlink.count()),
            Gesture::LieEyesShut => shut(lie::Strip::LieBlink.count()),
        }
    }

    /// Se joue-t-il sur son bord (assise ou allongée) ? Son tour ne s'arrête pas alors.
    pub fn seated(self) -> bool {
        matches!(
            self,
            Gesture::PerchGlitch | Gesture::LieGlitch | Gesture::PerchEyesShut | Gesture::LieEyesShut
        )
    }

    /// Se joue-t-il par-dessus son dessin du moment, sans le remplacer ni l'arrêter (un glitch
    /// calculé sur lui) ? Son tour ne s'arrête pas, et sa boucle, debout comme sur son bord, continue
    /// dessous ; fini, rien n'est à reprendre.
    pub fn overlays(self) -> bool {
        matches!(self, Gesture::Jolt)
    }

    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Gesture::Rise => "elle se relève",
            Gesture::Grin => "elle sourit",
            Gesture::PerchGlitch => "un éclat, assise",
            Gesture::LieGlitch => "un éclat, allongée",
            Gesture::Jolt => "elle encaisse une erreur",
            Gesture::PerchEyesShut => "elle ferme les yeux, assise",
            Gesture::LieEyesShut => "elle ferme les yeux, allongée",
        }
    }

    /// Ses yeux fermés, caressée (assise ou allongée) : sa boucle reprend ensuite après son clignement
    /// (`sheets::AFTER_BLINK`), là où son clignement finit.
    pub fn shuts_her_eyes(self) -> bool {
        matches!(self, Gesture::PerchEyesShut | Gesture::LieEyesShut)
    }
}

/// Une envie de se reposer, ses planches pas encore là, reste une envie pendant tant d'images
/// (2 s) : `roam` la redit à chaque pas tant qu'elle tient ; ensuite, l'app peut reprendre ses
/// planches.
pub const WISH: u64 = 48;

/// Son repos, vu du dehors (voir le module).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    /// Éveillée, ni allongée ni endormie.
    Awake,
    /// Allongée sur son bord, éveillée (en train de s'allonger compris).
    Lying,
    /// Endormie, allongée ou debout.
    Asleep { lying: bool },
    /// Debout, elle se réveille.
    Waking,
}

/// Pourquoi son repos allongée s'est arrêté sans que personne ne s'occupe d'elle
/// ([`Look::take_unsettled`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsettled {
    /// Plus la place pour elle allongée là où elle est (son bord raccourci ou recouvert, l'écran) :
    /// elle se rassoit.
    NoRoom,
    /// Elle n'est plus posée sur son bord (sa fenêtre partie, recouverte, « S'asseoir sur les
    /// fenêtres » décochée) : elle s'en efface allongée, puis flotte.
    LedgeGone,
    /// Ses planches allongées reprises (ce que l'app ne fait pas tant qu'elle en veut) : elle se
    /// rassoit.
    Undressed,
}

impl Unsettled {
    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Unsettled::NoRoom => "plus la place pour elle allongée",
            Unsettled::LedgeGone => "elle n'est plus posée sur son bord",
            Unsettled::Undressed => "ses planches allongées reprises",
        }
    }
}

/// Les jeux de planches qu'elle charge à la demande : sa pose allongée ([`lie`]), son sommeil et
/// son réveil debout ([`life::Strip::NAP`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wants {
    pub lying: bool,
    pub sleeping: bool,
}

/// Les masques de clic de sa pose allongée, chargée à la demande : l'union de ses boucles et de son
/// clignement (cases étroites), et celle de son éclat et de son départ (cases larges).
pub struct LieMasks {
    pub narrow: AlphaMask,
    pub wide: AlphaMask,
}

/// Les masques de clic de son sommeil debout et de son réveil, chargés à la demande.
pub struct NapMasks {
    pub sleep: AlphaMask,
    pub wake: AlphaMask,
}

/// Ses planches tournées qui existent, pose par pose (le lot 7 ; leurs en-têtes lus au lancement :
/// [`Look::offer_turned`]). Sans le jeu d'une pose, elle ne se tourne jamais dans cette pose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turns {
    pub stand: bool,
    pub perch: bool,
    pub lie: bool,
}

/// Ce qu'elle veut de ses planches de chaque côté maintenant, pose par pose (rangées par
/// [`Aspect::index`] : l'ordinaire, puis le tourné) : l'app charge celles qu'elle veut, hors du thread
/// principal, et lâche les autres un moment après qu'elle n'en veut plus. Debout, ses deux côtés
/// toujours ; assise, son côté, et celui vers lequel elle va ; allongée, son côté, quand elle en veut
/// ([`Look::wants`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideWants {
    pub stand: [bool; 2],
    pub perch: [bool; 2],
    pub lie: [bool; 2],
}

/// Pourquoi elle a pris un côté ([`Look::take_side_change`]), pour le journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideWhy {
    /// Elle prend une place : vers l'intérieur de l'écran ([`SIDE_BAND`]).
    Place,
    /// Elle vient près du curseur pour Claude Code : tournée vers lui.
    Cursor,
    /// Debout et tournée, elle parle : elle n'a pas de bouche tournée.
    Talk,
    /// Elle guette : toujours de son côté ordinaire.
    Lurk,
    /// Le côté qu'elle voulait n'était pas prêt (ses planches pas encore chargées, ou absentes) :
    /// elle prend sa place de l'autre.
    Unready,
    /// Debout, elle ne se tourne pas ([`STANDS_TURNED`]) : son côté ordinaire.
    Standing,
}

/// Elle a pris un côté : lequel, et pourquoi ([`Look::take_side_change`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideChange {
    pub aspect: Aspect,
    pub why: SideWhy,
}

impl SideChange {
    /// La ligne du journal : ce qu'elle décide, en mots.
    pub fn describe(&self) -> String {
        let why = match self.why {
            SideWhy::Place => "vers l'intérieur de l'écran",
            SideWhy::Cursor => "vers le curseur",
            SideWhy::Talk => "pour parler",
            SideWhy::Lurk => "pour guetter",
            SideWhy::Unready => "l'autre côté n'étant pas prêt",
            SideWhy::Standing => "debout",
        };
        format!("elle prend {} ({why})", self.aspect.describe())
    }
}

/// Se tourne-t-elle debout ? Non, pour l'instant (décidé le 2 décembre 2026) : sa bouche n'existe que
/// de son côté ordinaire, et revenir à ce côté pour parler changeait 27 982 pixels d'un coup (163 fois
/// l'écart de deux dessins voisins de sa boucle, mesuré sur ses vraies planches). Debout, elle est donc
/// toujours de son côté ordinaire, ses planches debout tournées ne sont jamais chargées, et venue près
/// du curseur elle garde ce côté ; assise et allongée, elle se tourne vers l'intérieur de l'écran. À
/// `true`, elle se tourne aussi debout, et revient à son côté ordinaire pour parler. Les essais passent
/// par les deux valeurs ([`Look::set_stands_turned`]).
pub const STANDS_TURNED: bool = false;

/// Autour du milieu de son écran, une bande morte, de tant de sa largeur : elle y garde le côté
/// qu'elle avait. À gauche de la bande, son côté ordinaire ; à droite, son côté tourné (le lot 7 :
/// vers l'intérieur de l'écran). Un dixième : de 45 à 55 % de la largeur de l'écran.
pub const SIDE_BAND: f32 = 0.1;

/// Le côté qu'elle prend à une place d'abscisse `x` (là où elle est assise, ou ses pieds) sur un écran
/// `screen`, elle qui avait `had` : vers l'intérieur de l'écran (ordinaire dans sa moitié gauche,
/// tourné dans sa droite), le sien dans la bande morte du milieu ([`SIDE_BAND`]). Rien n'y est tiré au
/// hasard.
pub fn inward(x: f32, screen: Rect, had: Aspect) -> Aspect {
    let middle = screen.min.x + screen.size.x / 2.0;
    let half = screen.size.x * SIDE_BAND / 2.0;
    if x < middle - half {
        Aspect::Ordinary
    } else if x > middle + half {
        Aspect::Turned
    } else {
        had
    }
}

/// Le côté tourné vers le curseur en `cursor`, elle à l'abscisse `x` : à sa droite (elle regarde alors
/// vers la gauche), tournée ; à sa gauche, ordinaire ; dessus, celui qu'elle avait (`had`).
pub fn facing(x: f32, cursor: f32, had: Aspect) -> Aspect {
    if x > cursor {
        Aspect::Turned
    } else if x < cursor {
        Aspect::Ordinary
    } else {
        had
    }
}

/// Ses yeux fermés à venir, caressée ([`Look::caress`]) : lesquels (assise ou allongée), à quelle image
/// (celle où sa boucle passe par le dessin où son clignement commence, [`sheets::BLINK_FROM`]), et le
/// début de sa boucle alors (s'il change, ils n'ont plus lieu).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShutDue {
    gesture: Gesture,
    start: u64,
    since: u64,
}

/// La prochaine image, à partir de `frame`, où sa boucle (au dessin 0 à l'image `since`, chaque dessin
/// tenu une image) passe par le dessin où son clignement commence ([`sheets::BLINK_FROM`]), assise
/// comme allongée ; si son clignement ordinaire est déjà en cours, au tour suivant.
fn next_blink_start(since: u64, frame: u64) -> u64 {
    let from = u64::from(sheets::BLINK_FROM);
    let at = frame.max(since);
    let f = at - since;
    let r = f % TOUR;
    if r <= from { at + (from - r) } else { at + (TOUR - r) + from }
}

/// Où en est son repos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Repose {
    Awake,
    /// Allongée sur son bord, éveillée : sa boucle allongée, au dessin 0 à l'image `since` (son
    /// éclat d'abord, s'il se joue : [`Gesture::LieGlitch`]).
    Lying {
        since: u64,
    },
    /// Allongée, endormie : sa boucle de sommeil, au dessin 0 à l'image `since`.
    Sleeping {
        since: u64,
    },
    /// Debout, endormie depuis l'image `since`, son tour arrêté.
    Dozing {
        since: u64,
    },
    /// Debout, elle se réveille depuis l'image `since` ; son tour reprend à la fin.
    Waking {
        since: u64,
    },
}

/// De combien de pixels de ses planches son masque de clic est dilaté, dans chaque sens (un carré :
/// la marge de l'app, `GRAB_MARGIN`, pour attraper ses membres fins ; un essai de l'app vérifie
/// qu'elles sont égales).
pub const MASK_GROW: f32 = 3.0;

/// Guettant, rien ne l'attrape à moins de tant de pixels de ses planches du bord de sa fenêtre,
/// dehors : la dilatation de son masque ([`MASK_GROW`], un carré), penchée de `angle`, porte au
/// plus de `MASK_GROW · (|cos| + |sin|)` en largeur (3,9 px à 22°) ; ce qui est derrière la
/// fenêtre, juste au bord, ne doit pas déborder dehors. L'essai des vraies planches de l'app la
/// compare à la vraie portée.
pub fn lurk_edge(angle: f32) -> f32 {
    MASK_GROW * (angle.cos().abs() + angle.sin().abs())
}

/// Le plus long de ses gestes, en images : son sourire, 4 s. Aucun ne dure plus.
pub const LONGEST_GESTURE: u64 = 96;

/// Sa hanche dans son dessin d'avant (`capri-cutout.png`, 220 × 420 px), autour de laquelle elle
/// penche quand ses planches debout manquent : le milieu de son corps à la ligne 250, où ses jambes
/// se séparent (pixels pleins, alpha au-dessus de 96, des colonnes 89 à 131, sans sa main droite,
/// colonnes 150 à 160), mesuré sur l'image le 30 novembre 2026. En pixels de cette image.
pub const CUTOUT_HIP: (f32, f32) = (110.0, 250.0);

/// Un dessin d'elle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Drawing {
    /// Son dessin d'avant, entier (`capri-cutout.png`).
    Cutout,
    /// Une case de sa pose debout.
    Stand(stand::Cell),
    /// Une case de sa pose assise.
    Perch(sheets::Cell),
    /// Une case de sa pose allongée (chargée à la demande).
    Lie(lie::Cell),
    /// Une case de ses planches de vie (elle apparaît, elle s'efface), sur la toile de sa boucle
    /// debout.
    Life(life::Cell),
    /// Elle se rassemble (une intro) : la pose clé n° `key` de `intro::act::GATHER`, ses bandes
    /// étirées vers les bords de l'écran (`intro::act::bands`), sa toile en `rect`.
    Gather(u8),
}

/// Ce qu'on dessine à une image donnée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picture {
    pub drawing: Drawing,
    /// De quel côté (le lot 7, [`Look::aspect`]) : la planche de ce côté de sa pose debout, assise ou
    /// allongée. Toujours l'ordinaire pour son dessin d'avant, ses planches de vie et ses bandes d'une
    /// intro, qui n'ont qu'un côté, et pour sa bouche, posée seulement sur sa boucle ordinaire.
    pub aspect: Aspect,
    /// Où, et à quelle taille (pixels entiers).
    pub rect: Rect,
    /// Sa bouche, posée par-dessus, dans le même rectangle.
    pub mouth: Option<stand::Cell>,
    /// Le trait qui « bout » et la copie violette : pour son dessin d'avant seulement (les planches
    /// sont nettes, et ont déjà leur liseré).
    pub boil_seed: u32,
    pub ghost: Vec2,
    /// Elle guette : penchée et coupée net au bord de sa fenêtre, sa bouche avec elle ; `None` :
    /// dessinée telle quelle.
    pub lean: Option<Lean>,
    /// Elle penche avec son élan (en vol, en flottant : `Capri::tilt`), tous ses calques ensemble
    /// autour de sa hanche, sans coupe ; `None` : droite. Jamais avec [`Picture::lean`].
    pub tilt: Option<Tilt>,
    /// Elle se défait ou se refait dans un glitch pour changer de place : quel dessin de son glitch
    /// (jamais avec sa bouche) ; `None` : dessinée telle quelle.
    pub glitch: Option<Teleport>,
    /// Elle encaisse une erreur de Claude Code : quel dessin du glitch qui passe sur elle, là où elle
    /// est (jamais avec sa bouche) ; `None` : dessinée telle quelle.
    pub jolt: Option<Jolt>,
}

impl Picture {
    /// Un glitch passe-t-il sur elle (sa téléportation, ou une erreur) ?
    pub fn glitched(&self) -> bool {
        self.glitch.is_some() || self.jolt.is_some()
    }
}

/// Comment elle change de place ([`Look::travel`] ; décidé par `crate::roam`) : à chaque bout où elle
/// est assise, un glitch, ou les dessins de son artiste. Un bout où elle est debout est toujours un
/// glitch, un bout où elle guette une glissade, et son départ allongé reste le sien.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Sa téléportation : son dessin du moment se défait, et se refait là-bas.
    Glitch,
    /// Assise, ses dessins de départ et d'arrivée ([`sheets::leaving`], [`sheets::arriving`]).
    Drawn,
}

impl Way {
    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Way::Glitch => "dans un glitch",
            Way::Drawn => "par les dessins de son artiste",
        }
    }
}

/// Le glitch de sa téléportation sur son dessin : le dessin n° `drawing` de `glitch::AWAY` (0, à
/// peine déchirée ; le dernier, plus rien), tiré de la graine `seed` (celle de sa vie, mêlée à
/// l'image où ce bout de son trajet a commencé), à la force `strength`. `capri-app` le calcule sur
/// sa case (`glitch::Glitch::teleport`) : il ne change qu'avec lui, tous les `TELEPORT_HOLD`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Teleport {
    pub drawing: u32,
    pub seed: u64,
    pub strength: f32,
}

impl Teleport {
    /// Son glitch, sur son dessin de `size` pixels.
    pub fn glitch(&self, size: (u32, u32)) -> glitch::Glitch {
        glitch::Glitch::teleport(self.drawing, size, self.seed, self.strength)
    }
}

/// Le glitch d'une erreur sur son dessin du moment ([`Look::jolt`]) : le dessin n° `drawing` de
/// `glitch::HIT` (0, le coup ; le dernier, presque rien), tiré de la graine `seed` (celle de sa vie,
/// mêlée à l'image où il a commencé, autrement que sa téléportation), à la force `strength`.
/// `capri-app` le calcule sur sa case (`glitch::Glitch::jolt`) : il ne change qu'avec lui, tous les
/// `JOLT_HOLD`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jolt {
    pub drawing: u32,
    pub seed: u64,
    pub strength: f32,
}

impl Jolt {
    /// Son glitch, sur son dessin de `size` pixels.
    pub fn glitch(&self, size: (u32, u32)) -> glitch::Glitch {
        glitch::Glitch::jolt(self.drawing, size, self.seed, self.strength)
    }
}

/// La graine du glitch d'une erreur : celle de sa vie, mêlée à ce nombre (« jolt »), pour ne jamais
/// tirer le même que sa téléportation.
const JOLT_SEED: u64 = 0x6a6f_6c74;

/// Guettant, comment son dessin se montre, calculé à l'affichage (ses images ne sont jamais
/// modifiées) : tourné de `angle` radians autour de `pivot` (sa hanche, en pixels de l'overlay ; à
/// l'écran, positif dans le sens des aiguilles d'une montre), et seul ce qui est dehors du bord de
/// sa fenêtre, en x = `wall`, se voit (à gauche du bord sur le côté gauche, à droite sur le droit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    pub angle: f32,
    pub pivot: Vec2,
    pub wall: f32,
    pub side: Side,
}

impl Lean {
    /// Le point `p` de l'écran se voit-il (est-il dehors du bord) ?
    pub fn shows(&self, p: Vec2) -> bool {
        match self.side {
            Side::Left => p.x < self.wall,
            Side::Right => p.x >= self.wall,
        }
    }

    /// Le point de son image droite qui se dessine en `p` (le dessin redressé autour de sa hanche).
    pub fn upright(&self, p: Vec2) -> Vec2 {
        stand::turn(p, self.pivot, -self.angle)
    }

    /// Où se dessine le point `p` de son image droite.
    pub fn turned(&self, p: Vec2) -> Vec2 {
        stand::turn(p, self.pivot, self.angle)
    }
}

/// Les masques de clic de sa pose assise : l'union des quatre boucles (cases étroites), et celle
/// de l'arrivée et du départ (cases larges).
pub struct PerchMasks {
    pub narrow: AlphaMask,
    pub wide: AlphaMask,
}

/// Ce dont elle dispose : son dessin d'avant (toujours là), et les planches chargées, chacune
/// avec le masque de clic de sa pose (l'union des dessins de sa boucle).
pub struct Wardrobe {
    pub cutout: AlphaMask,
    /// Sa pose debout : l'union de la boucle et du clignement.
    pub stand: Option<AlphaMask>,
    pub perch: Option<PerchMasks>,
    /// Ses planches de vie : l'union des dessins de son arrivée (rien ne l'attrape quand elle
    /// s'efface).
    pub life: Option<AlphaMask>,
    /// Ses gestes et ses variantes, chacun facultatif.
    pub moves: Moves,
}

/// Ses gestes et ses variantes : chaque planche est là ou non, une à une (voir le module). Celles
/// de sa vie, de 240 px, ont chacune le masque de clic de ses dessins (l'union de ses cases) ;
/// celles de ses poses prennent le masque de leur pose.
#[derive(Default)]
pub struct Moves {
    /// Elle marche.
    pub walk: Option<AlphaMask>,
    /// Tenue ou lancée, elle pend.
    pub dangle: Option<AlphaMask>,
    /// Lâchée, elle se relève.
    pub glitch: Option<AlphaMask>,
    /// Elle sourit.
    pub grin: Option<AlphaMask>,
    /// Assise, un éclat (dans des cases larges : le masque des cases larges de sa pose assise).
    pub perch_glitch: bool,
    /// Les variantes glitchées de ses clignements, assise et debout.
    pub perch_blink_glitch: bool,
    pub stand_blink_glitch: bool,
}

/// Une suite jouée une fois pour apparaître ou s'effacer : ses planches de vie, par-dessus son
/// image debout, ou celles de sa pose assise, posée sur le bord en `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Clip {
    Arrive,
    Leave,
    PerchArrive {
        at: Vec2,
    },
    PerchLeave {
        at: Vec2,
    },
    /// Elle s'efface de son bord allongée ([`lie::leaving`]) ; à l'envers, elle y réapparaît
    /// allongée.
    LieLeave {
        at: Vec2,
    },
    /// Guettant, elle sort de derrière sa fenêtre (à l'endroit) ou s'y retire (à l'envers) : sa
    /// position glisse (`Capri::emerge`, `Capri::withdraw`), ses dessins restent sa boucle debout ;
    /// c'est son corps qui dit quand c'est fini, pas une feuille d'exposition.
    Slide,
    /// Elle change de place dans un glitch ([`Way::Glitch`]) : son dessin `drawing`, figé, se défait
    /// (à l'endroit) ou se refait (à l'envers), chaque dessin de son glitch tenu
    /// `glitch::TELEPORT_HOLD` ; assise (`seat`), posé sur son bord, debout, à la place de son image
    /// debout. `stamp` : l'image où ce bout de son trajet a commencé (la graine de son glitch) ;
    /// `pose` : assise, où en était sa pose assise à cette image-là, pour qu'elle reprenne au dessin
    /// figé quand elle se refait (voir [`Look::resume_after`]) ; `aspect` : le côté de ce dessin.
    Glitch {
        drawing: Drawing,
        aspect: Aspect,
        seat: Option<Vec2>,
        stamp: u64,
        pose: Seat,
    },
}

/// Guettant, sa glissade, à l'image `frame` : elle sort de derrière sa fenêtre (`out`) ou s'y
/// retire, d'où elle en est (son corps glisse ; voir [`Clip::Slide`]).
fn slide(capri: &mut Capri, out: bool, frame: u64) -> Run {
    if out {
        capri.emerge();
    } else {
        capri.withdraw();
    }
    Run { clip: Clip::Slide, since: frame, from: 0, len: 1, backward: !out }
}

/// Une suite jouée une fois, dans un sens ou dans l'autre : à l'image d'animation `since`, elle en
/// est à l'image `from` de sa feuille d'exposition (`len` images) ; à l'envers (`backward`), elle
/// revient sur ses pas jusqu'à l'image 0.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    clip: Clip,
    since: u64,
    from: u64,
    len: u64,
    backward: bool,
}

impl Run {
    /// Depuis le début, à l'endroit, à partir de l'image `since`.
    fn new(clip: Clip, since: u64, len: u64) -> Self {
        Self { clip, since, from: 0, len, backward: false }
    }

    /// L'image de sa feuille montrée à l'image d'animation `frame`.
    fn position(self, frame: u64) -> u64 {
        let elapsed = frame.saturating_sub(self.since);
        if self.backward {
            self.from.saturating_sub(elapsed)
        } else {
            (self.from + elapsed).min(self.len.saturating_sub(1))
        }
    }

    /// Combien d'images il lui reste à l'image `frame` ; 0 : finie.
    fn left(self, frame: u64) -> u64 {
        let elapsed = frame.saturating_sub(self.since);
        if self.backward {
            (self.from + 1).saturating_sub(elapsed)
        } else {
            self.len.saturating_sub(self.from + elapsed)
        }
    }

    /// La même, repartie dans l'autre sens à l'image `frame`, du dessin où elle en est.
    fn turned(self, frame: u64) -> Self {
        Self { since: frame, from: self.position(frame), backward: !self.backward, ..self }
    }

    /// Assise : là où elle est posée.
    fn seat(self) -> Option<Vec2> {
        match self.clip {
            Clip::PerchArrive { at } | Clip::PerchLeave { at } | Clip::LieLeave { at } => Some(at),
            Clip::Glitch { seat, .. } => seat,
            Clip::Arrive | Clip::Leave | Clip::Slide => None,
        }
    }

    /// Un glitch de sa téléportation.
    fn glitches(self) -> bool {
        matches!(self.clip, Clip::Glitch { .. })
    }

    /// Allongée.
    fn lying(self) -> bool {
        matches!(self.clip, Clip::LieLeave { .. })
    }
}

/// Pourquoi elle s'efface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exit {
    /// On la cache : une fois partie, la fenêtre peut se cacher.
    Hidden,
    /// Elle change de place, de cette façon : la fenêtre reste montrée ; une fois partie, on la
    /// déplace, puis elle apparaît là-bas ([`Look::arrive`]).
    Trip(Way),
    /// « Voir une intro » : la fenêtre reste montrée ; une fois effacée ([`Look::is_offstage`]),
    /// une intro se joue, puis elle revient.
    Encore,
}

/// Est-elle là ?
#[derive(Clone, Copy, Debug, PartialEq)]
enum Presence {
    /// Là : ses dessins de tous les jours.
    Here,
    /// Elle apparaît.
    Appearing(Run),
    /// Elle s'efface.
    Vanishing(Run, Exit),
    /// Partie, après la suite qui l'a effacée (aucune, sans ses planches de vie) : plus rien à
    /// montrer.
    Gone(Option<Run>, Exit),
    /// Elle joue une intro (voir [`Look::perform`]).
    Entering(Entrance),
}

/// Une intro qu'elle joue elle-même (`crate::intro::act`) : laquelle, depuis quelle image, sa place
/// (ses pieds, là où elle finit), et où elle en est.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Entrance {
    act: Act,
    since: u64,
    place: Vec2,
    /// Sa hauteur debout quand elle l'a commencée : une autre taille la coupe.
    height: f32,
    stage: Stage,
}

/// Où en est une intro qu'elle joue.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// Elle tombe du ciel, en pendant (`Stance::Falling`).
    Falling,
    /// Elle se matérialise là où sa marche commence.
    Appearing(Run),
    /// Elle marche jusqu'à sa place, depuis l'image `since`.
    Walking { since: u64 },
    /// Ses bandes se resserrent en elle.
    Gathering,
}

/// Où en est sa pose assise.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seat {
    /// Debout : rien de sa pose assise à montrer.
    Standing,
    /// Elle apparaît sur le bord depuis l'image `since`.
    Arriving { since: u64 },
    /// Assise ; sa boucle est au dessin 0 à l'image `since`.
    Sitting { since: u64 },
    /// Elle s'efface depuis l'image `since`, là où elle était assise (`lying` : allongée).
    Leaving { since: u64, at: Vec2, lying: bool },
}

/// Ses feuilles d'exposition, faites une fois.
struct Sheets {
    standing: Sheet<stand::Cell>,
    standing_blink: Sheet<stand::Cell>,
    standing_glitchy: Sheet<stand::Cell>,
    mouth: Sheet<stand::Cell>,
    sitting: Sheet<sheets::Cell>,
    sitting_blink: Sheet<sheets::Cell>,
    sitting_glitchy: Sheet<sheets::Cell>,
    talking: Sheet<sheets::Cell>,
    music: Sheet<sheets::Cell>,
    arriving: Sheet<sheets::Cell>,
    leaving: Sheet<sheets::Cell>,
    perch_glitch: Sheet<sheets::Cell>,
    perch_shut: Sheet<sheets::Cell>,
    life_arriving: Sheet<life::Cell>,
    life_leaving: Sheet<life::Cell>,
    walk: Sheet<life::Cell>,
    dangle: Sheet<life::Cell>,
    rise: Sheet<life::Cell>,
    grin: Sheet<life::Cell>,
    lying: Sheet<lie::Cell>,
    lying_blink: Sheet<lie::Cell>,
    lying_talk: Sheet<lie::Cell>,
    lying_asleep: Sheet<lie::Cell>,
    lying_glitch: Sheet<lie::Cell>,
    lying_leave: Sheet<lie::Cell>,
    lying_shut: Sheet<lie::Cell>,
    /// De son côté tourné : tenu à son dessin le plus fermé de ce côté (`lie::TURNED_CLOSEST`).
    lying_shut_turned: Sheet<lie::Cell>,
    nap: Sheet<life::Cell>,
    wake: Sheet<life::Cell>,
}

/// La hanche et les silhouettes de ses dessins qui peuvent pencher, pour son corps (`Capri::set_build`)
/// et son dessin ([`Look::build`]), faites une fois : son dessin debout (sa boucle, ses clignements et sa
/// bouche, [`stand::OUTLINE`], autour de sa hanche [`stand::HIP`] ; ou, sans ses planches debout, son
/// dessin d'avant : son masque de clic, autour de [`CUTOUT_HIP`]), et celles de ses planches de vie
/// qu'elle peut montrer penchée : en l'air, se relevant, souriant (leur masque de clic, posé sur son
/// image debout comme elles, [`life::STAND_LEFT`]). Son inclinaison les borne toutes ensemble : elle ne
/// change pas quand son dessin passe de l'une à l'autre (lancée, arrêtée, relevée, souriante). Son
/// arrivée et son départ, sa marche, son sommeil debout ne penchent jamais.
fn build_of(wardrobe: &Wardrobe, stand: bool, aspect: Aspect) -> Build {
    let (w, h) = (stand::CELL_WIDTH as f32, sheets::CELL_HEIGHT as f32);
    let core = if stand {
        // sa boucle : ses bandes mesurées, de `BAND` lignes depuis `TOP` (de son côté)
        let mut bands = [None; BANDS];
        let band_of = |row: u32| ((row as usize * BANDS) / h as usize).min(BANDS - 1);
        for (index, &(x0, x1)) in stand::outline(aspect).iter().enumerate() {
            let top = stand::TOP + index as u32 * stand::BAND;
            let bottom = (top + stand::BAND).min(stand::BOTTOM);
            let (first, last) = (band_of(top), band_of(bottom.saturating_sub(1)));
            for band in &mut bands[first..=last] {
                widen(band, x0 as f32 / w, (x1 + 1) as f32 / w);
            }
        }
        let (top, bottom) = (stand::TOP as f32 / h, stand::BOTTOM as f32 / h);
        Some(Shape { bands, top, bottom })
    } else {
        shape_of(&wardrobe.cutout, 0.0, wardrobe.cutout.size().0.max(1) as f32)
    };
    let hip = if stand {
        let (x, y) = stand::hip(aspect);
        Vec2::new(x / w, y / h)
    } else {
        let (cw, ch) = wardrobe.cutout.size();
        Vec2::new(CUTOUT_HIP.0 / cw.max(1) as f32, CUTOUT_HIP.1 / ch.max(1) as f32)
    };
    // ses planches de vie, de la même hauteur, décalées de `STAND_LEFT`
    let life =
        |mask: &Option<AlphaMask>| mask.as_ref().and_then(|mask| shape_of(mask, life::STAND_LEFT as f32, w));
    let moves = &wardrobe.moves;
    Build { hip, shapes: [core, life(&moves.dangle), life(&moves.glitch), life(&moves.grin)] }
}

/// Le numéro du prochain `Look` à faire ses silhouettes (`Capri::set_build_from`) : jamais 0.
static BUILDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Une bande de sa silhouette élargie jusqu'à `x0`..`x1`.
fn widen(band: &mut Option<(f32, f32)>, x0: f32, x1: f32) {
    *band = Some(band.map_or((x0, x1), |(a, b)| (a.min(x0), b.max(x1))));
}

/// La silhouette du masque `mask` (dilatation comprise), bande par bande, en largeurs de son image
/// debout (`width` pixels du masque), décalée de `shift` pixels vers la gauche ; son haut et son bas,
/// en hauteurs du masque. `None` : un masque vide.
fn shape_of(mask: &AlphaMask, shift: f32, width: f32) -> Option<Shape> {
    // ligne par ligne, en une fois : ses bandes, son haut et son bas
    let height = mask.size().1 as usize;
    let rows = mask.bands(height);
    let top = rows.iter().position(Option::is_some)?;
    let bottom = rows.iter().rposition(Option::is_some)? + 1;
    let mut bands = [None; BANDS];
    for (row, extent) in rows.into_iter().enumerate() {
        if let Some((x0, x1)) = extent {
            let band = &mut bands[(row * BANDS / height).min(BANDS - 1)];
            widen(band, (x0 as f32 - shift) / width, (x1 as f32 - shift) / width);
        }
    }
    let height = height as f32;
    Some(Shape { bands, top: top as f32 / height, bottom: bottom as f32 / height })
}

pub struct Look {
    wardrobe: Wardrobe,
    /// Sa hanche et les silhouettes de ses dessins qui peuvent pencher, pour son corps ([`build_of`]),
    /// de chacun de ses côtés (rangées par [`Aspect::index`]), et les numéros qui les distinguent de
    /// celles de tout autre `Look` (`Capri::set_build_from`).
    builds: [Build; 2],
    build_ids: [u64; 2],
    /// Son côté, à sa place (le lot 7 : voir [`Look::aspect`]).
    aspect: Aspect,
    /// Le côté qu'elle prendra sans doute à sa prochaine place (son trajet, ou tenue, là où elle est) :
    /// ses planches assises de ce côté-là sont voulues d'avance ([`Look::side_wants`]).
    heading: Option<Aspect>,
    /// Elle vient près du curseur, en x = cette abscisse : à sa prochaine place, elle se tourne vers
    /// lui ([`Look::look_toward`]).
    toward: Option<f32>,
    /// Ses planches tournées qui existent ([`Look::offer_turned`]).
    turns: Turns,
    /// Debout, de son côté tourné : le masque de clic de sa pose, une fois ses planches chargées.
    stand_turned: Option<AlphaMask>,
    /// Assise, de chaque côté : ses planches sont-elles chargées ? (L'ordinaire, au lancement ; l'app
    /// peut les lâcher et les recharger, et les masques de [`Wardrobe::perch`] restent.)
    perch_ready: [bool; 2],
    /// Assise, de son côté tourné : ses masques de clic, une fois chargés.
    perch_turned: Option<PerchMasks>,
    /// Le dernier côté qu'elle a pris, pas encore relevé ([`Look::take_side_change`]).
    side_change: Option<SideChange>,
    /// Ses planches debout tournées étaient-elles là quand elle a pris sa place ? Sinon, debout, elle
    /// reste de son côté ordinaire jusqu'à sa prochaine place, même si elles arrivent entre-temps :
    /// jamais une bascule au milieu de sa boucle.
    stand_turned_at_place: bool,
    /// Se tourne-t-elle debout ([`STANDS_TURNED`] ; les essais passent par les deux valeurs) ?
    stands_turned: bool,
    /// Assise, le jeu de ce côté a échoué à se charger : il n'existe plus pour elle jusqu'à son
    /// prochain lancement ([`Look::lose_perch`]).
    perch_lost: [bool; 2],
    /// Ce qu'il lui faut sur un bord là où elle est (relu à chaque pas, [`Look::stature_at`]) : tant
    /// qu'elle n'y est pas ([`Look::stature`]).
    here: Option<Stature>,
    /// Les silhouettes que son corps a reçues en dernier ([`Look::build`]).
    shown_build: usize,
    /// Sa hauteur debout, en pixels de l'overlay.
    height: f32,
    /// Apparaître et s'effacer.
    presence: Presence,
    seat: Seat,
    /// Le point posé sur le bord à la dernière mise à jour où elle l'était : là où elle s'efface.
    last_seat: Option<Vec2>,
    frame: u64,
    talking: bool,
    /// Assise, elle se balance (la musique se prend et se quitte au début d'un tour).
    grooving: bool,
    /// De la musique joue (que sa boucle l'ait déjà prise ou pas encore).
    music: bool,
    /// On se parle (au micro ou par écrit ; elle parle, répond ou va répondre) : un geste s'arrête,
    /// et rien ne commence ([`Look::set_conversing`]).
    conversing: bool,
    /// Le geste en cours, et l'image où il a commencé.
    act: Option<(Gesture, u64)>,
    /// Depuis quelle image on la tient (ou qu'elle vole) : le tour de sa planche en l'air.
    carried: Option<u64>,
    /// Depuis quelle image elle marche.
    walking: Option<u64>,
    /// La dernière fois qu'elle a souri parce que Claude Code finissait son tour.
    cheered: Option<u64>,
    /// La dernière fois qu'elle a encaissé une erreur de Claude Code.
    jolted: Option<u64>,
    /// La dernière fois qu'on l'a caressée et qu'elle y a répondu ([`Look::caress`]).
    caressed: Option<u64>,
    /// Ce qu'elle a commencé à jouer pour une caresse, pas encore relevé ([`Look::take_reacted`]).
    reacted: Option<Gesture>,
    /// Caressée assise ou allongée, ses yeux se fermeront au prochain passage de sa boucle par le
    /// dessin où son clignement commence ([`Look::caress`]).
    shut_due: Option<ShutDue>,
    /// Comment a fini la dernière intro jouée par elle, pas encore relevé ([`Look::take_performed`]).
    performed: Option<End>,
    /// Son bonjour attend d'être dit : pas de geste d'elle-même ([`Look::set_greeting_due`]).
    greeting_due: bool,
    /// Les jeux de planches de repos qui existent (leurs en-têtes lus au lancement : [`Look::offer`]).
    offered: Wants,
    /// Ses planches de repos, chargées (avec leurs masques de clic), ou non ; allongée, de chaque côté
    /// (rangées par [`Aspect::index`]).
    lie: [Option<LieMasks>; 2],
    nap: Option<NapMasks>,
    /// Il y a la place pour elle allongée, là où elle est posée ([`Look::set_room_to_lie`]).
    room_to_lie: bool,
    /// Son repos.
    repose: Repose,
    /// Elle voudrait s'allonger, ou s'endormir debout, ses planches pas encore là : depuis l'image.
    lie_wish: Option<u64>,
    nap_wish: Option<u64>,
    /// On s'est occupé d'elle (un clic, un réveil) depuis que `roam` l'a demandé
    /// ([`Look::take_attention`]).
    attended: bool,
    /// Son repos allongée s'est arrêté sans qu'on s'occupe d'elle, et endormie ou non, depuis que
    /// `roam` l'a demandé ([`Look::take_unsettled`]).
    unsettled: Option<(Unsettled, bool)>,
    /// La graine de sa vie, celle du glitch de sa téléportation ([`Look::set_seed`]).
    seed: u64,
    /// La force de sa téléportation (`glitch::TELEPORT_STRENGTH`) ; 0 : d'un coup.
    teleport: f32,
    /// La force du glitch d'une erreur (`glitch::JOLT_STRENGTH`) ; 0 : elle n'encaisse rien.
    jolt: f32,
    sheets: Sheets,
}

impl Look {
    /// `height` : sa hauteur debout, en pixels de l'overlay. Elle est là tout de suite ; pour
    /// qu'elle apparaisse, [`Look::enter`].
    pub fn new(wardrobe: Wardrobe, height: f32) -> Self {
        let stand = wardrobe.stand.is_some();
        let id = || BUILDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            builds: Aspect::ALL.map(|aspect| build_of(&wardrobe, stand, aspect)),
            build_ids: [id(), id()],
            aspect: Aspect::Ordinary,
            heading: None,
            toward: None,
            turns: Turns::default(),
            stand_turned: None,
            perch_ready: [wardrobe.perch.is_some(), false],
            perch_turned: None,
            side_change: None,
            stand_turned_at_place: false,
            stands_turned: STANDS_TURNED,
            perch_lost: [false; 2],
            here: None,
            shown_build: 0,
            wardrobe,
            height,
            presence: Presence::Here,
            seat: Seat::Standing,
            last_seat: None,
            frame: 0,
            talking: false,
            grooving: false,
            music: false,
            conversing: false,
            act: None,
            carried: None,
            walking: None,
            cheered: None,
            jolted: None,
            caressed: None,
            reacted: None,
            shut_due: None,
            performed: None,
            greeting_due: false,
            offered: Wants::default(),
            lie: [None, None],
            nap: None,
            room_to_lie: false,
            repose: Repose::Awake,
            lie_wish: None,
            nap_wish: None,
            attended: false,
            unsettled: None,
            seed: 0,
            teleport: glitch::TELEPORT_STRENGTH,
            jolt: glitch::JOLT_STRENGTH,
            sheets: Sheets {
                standing: stand::standing(false),
                standing_blink: stand::standing(true),
                standing_glitchy: stand::standing_glitchy(),
                mouth: stand::talking(),
                sitting: sheets::sitting(false),
                sitting_blink: sheets::sitting(true),
                sitting_glitchy: sheets::sitting_glitchy(),
                talking: sheets::talking(),
                music: sheets::music(),
                arriving: sheets::arriving(),
                leaving: sheets::leaving(),
                perch_glitch: sheets::glitching(),
                perch_shut: sheets::shutting(EYES_SHUT),
                life_arriving: life::arriving(),
                life_leaving: life::leaving(),
                walk: life::walking(),
                dangle: life::dangling(),
                rise: life::rising(),
                grin: life::grinning(),
                lying: lie::lying(false),
                lying_blink: lie::lying(true),
                lying_talk: lie::talking(),
                lying_asleep: lie::sleeping(),
                lying_glitch: lie::glitching(),
                lying_leave: lie::leaving(),
                lying_shut: lie::shutting(EYES_SHUT),
                lying_shut_turned: lie::shutting_on(EYES_SHUT, Aspect::Turned),
                nap: life::sleeping(),
                wake: life::waking(),
            },
        }
    }

    /// Ses planches de vie sont-elles là, avec sa pose debout sur laquelle elles s'alignent ?
    /// Sinon, elle apparaît et disparaît d'un coup.
    pub fn has_life(&self) -> bool {
        self.wardrobe.life.is_some() && self.has_stand()
    }

    /// La graine de sa vie (celle de `crate::roam`, prise au lancement) : celle du glitch de sa
    /// téléportation, mêlée à l'image où chaque bout de son trajet commence. 0 sans elle.
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
    }

    /// La force de sa téléportation : `glitch::TELEPORT_STRENGTH` (l'app n'en change jamais) ; à
    /// zéro (ou moins, ou pas un nombre), elle disparaît et apparaît d'un coup, là où le glitch se
    /// serait joué. Pour les essais.
    pub fn set_teleport_strength(&mut self, strength: f32) {
        self.teleport = strength;
    }

    /// La force du glitch d'une erreur : `glitch::JOLT_STRENGTH` (l'app n'en change jamais) ; à zéro
    /// (ou moins, ou pas un nombre), elle n'encaisse rien ([`Look::jolt`] ne joue rien) et son dessin
    /// est exactement celui d'avant. Pour les essais.
    pub fn set_jolt_strength(&mut self, strength: f32) {
        self.jolt = strength;
    }

    /// Elle entre en scène (au lancement), à l'image `frame` : elle apparaît, debout, ou assise si
    /// elle est posée.
    pub fn enter(&mut self, capri: &mut Capri, frame: u64) {
        self.frame = self.frame.max(frame);
        // une intro qu'elle jouait s'arrête là, comme quand on lui parle
        if let Presence::Entering(entrance) = self.presence {
            self.finish(entrance, Some(intro::Cut::Talked), frame);
        }
        self.leave_stage(capri);
        self.take_place(capri);
        self.presence = self.entrance(capri, frame);
    }

    /// On la montre, à l'image `frame` : cachée, elle apparaît ([`Look::enter`]) ; en train de
    /// s'effacer, elle revient sur ses pas. `capri` doit être à jour (sa fenêtre relue) : c'est
    /// lui qui dit si elle réapparaît assise.
    pub fn appear(&mut self, capri: &mut Capri, frame: u64) {
        self.frame = self.frame.max(frame);
        // pas cachée : là, ou en chemin vers ailleurs
        if self.is_hidden() {
            self.reverse(capri, frame);
        }
    }

    /// En chemin vers une autre place (on lui parle pendant qu'elle s'efface pour partir), ou en
    /// train de s'effacer pour une intro (on lui parle avant qu'elle ne commence), elle revient sur
    /// ses pas à l'image `frame`, comme montrée pendant qu'elle s'efface : la même suite, à
    /// l'envers, là où elle était ; effacée, elle y réapparaît. Sans effet sinon.
    pub fn turn_back(&mut self, capri: &mut Capri, frame: u64) {
        self.frame = self.frame.max(frame);
        if self.is_traveling() || self.is_bowing_out() {
            self.reverse(capri, frame);
        }
    }

    /// Elle revient sur ses pas, là où elle était : la suite qui l'efface, repartie à l'envers du
    /// dessin où elle en est ; partie, elle réapparaît (en chemin, comme elle serait arrivée
    /// là-bas : jamais ses planches de vie).
    fn reverse(&mut self, capri: &mut Capri, frame: u64) {
        // elle n'ira pas là-bas : ses planches assises de ce côté-là ne sont plus voulues d'avance
        self.heading = None;
        // en chemin : elle revient comme elle allait arriver ; sinon (cachée), comme d'habitude
        let trip = match self.presence {
            Presence::Vanishing(_, Exit::Trip(way)) | Presence::Gone(_, Exit::Trip(way)) => Some(way),
            _ => None,
        };
        let back = |look: &mut Self, capri: &mut Capri| match trip {
            Some(way) => look.trip_arrival(capri, frame, way),
            // elle apparaît : sa place
            None => {
                look.take_place(capri);
                look.entrance(capri, frame)
            }
        };
        self.presence = match self.presence {
            Presence::Here | Presence::Appearing(_) | Presence::Entering(_) => return,
            Presence::Gone(..) => back(self, capri),
            // elle se défaisait sur son bord, qu'elle a quitté depuis : elle se refait debout, d'où
            // en est son glitch
            Presence::Vanishing(run, _)
                if run.glitches() && run.seat().is_some() && capri.seat().is_none() =>
            {
                let Clip::Glitch { stamp, .. } = run.clip else { return };
                self.seat = Seat::Standing;
                let standing = self.standing(capri);
                let (drawing, aspect) = (standing.drawing, standing.aspect);
                let clip = Clip::Glitch { drawing, aspect, seat: None, stamp, pose: Seat::Standing };
                let run = Run { clip, ..run }.turned(frame);
                self.resume_after(capri, run, frame);
                Presence::Appearing(run)
            }
            // elle s'effaçait de son bord, qu'elle a quitté depuis : elle se matérialise debout
            Presence::Vanishing(run, _) if run.seat().is_some() && capri.seat().is_none() => {
                back(self, capri)
            }
            // elle se retirait derrière sa fenêtre : elle en ressort, d'où elle en est ; plus sur son
            // côté (son côté parti), elle apparaît comme d'habitude
            Presence::Vanishing(run, _) if run.clip == Clip::Slide => match capri.lurking() {
                Some(_) => Presence::Appearing(slide(capri, true, frame)),
                None => back(self, capri),
            },
            Presence::Vanishing(run, _) => {
                let run = run.turned(frame);
                self.resume_after(capri, run, frame);
                // elle s'effaçait allongée : elle y réapparaît allongée, et le reste
                if run.lying() && self.lie_masks().is_some() {
                    self.repose = Repose::Lying { since: frame + run.left(frame) };
                }
                Presence::Appearing(run)
            }
        };
    }

    /// On la cache, à l'image `frame` : elle s'efface, de là où elle est dessinée ; en train
    /// d'apparaître, elle revient sur ses pas ; en train de s'effacer pour changer de place, elle
    /// finit de s'effacer là où elle était, et n'ira pas plus loin. Sans ses planches de vie, elle
    /// est partie tout de suite ([`Look::is_gone`]).
    pub fn vanish(&mut self, capri: &mut Capri, frame: u64) {
        // cachée, elle n'ira pas là-bas : ses planches assises de ce côté-là ne sont plus voulues
        self.heading = None;
        let picture = self.drawn(capri);
        self.frame = self.frame.max(frame);
        if self.is_here() {
            // son geste s'arrête, sa marche aussi : elle s'efface de là où elle est
            self.stop(capri);
        }
        self.presence = match self.presence {
            Presence::Vanishing(_, Exit::Hidden) | Presence::Gone(_, Exit::Hidden) => return,
            Presence::Vanishing(run, Exit::Trip(_) | Exit::Encore) => Presence::Vanishing(run, Exit::Hidden),
            Presence::Gone(run, Exit::Trip(_) | Exit::Encore) => Presence::Gone(run, Exit::Hidden),
            // une intro qu'elle joue : coupée net, et elle est cachée
            Presence::Entering(entrance) => {
                self.finish(entrance, Some(intro::Cut::Hidden), frame);
                self.leave_stage(capri);
                Presence::Gone(None, Exit::Hidden)
            }
            // elle sortait de derrière sa fenêtre : elle s'y retire, d'où elle en est
            Presence::Appearing(run) if run.clip == Clip::Slide => {
                Presence::Vanishing(slide(capri, false, frame), Exit::Hidden)
            }
            Presence::Appearing(run) => {
                if run.seat().is_none() {
                    capri.still(None);
                }
                Presence::Vanishing(run.turned(frame), Exit::Hidden)
            }
            Presence::Here => match self.leaving(capri, picture.drawing, frame) {
                Some(run) => Presence::Vanishing(run, Exit::Hidden),
                None => Presence::Gone(None, Exit::Hidden),
            },
        };
    }

    /// Cachée avant d'être apparue (l'intro du lancement coupée en la cachant, voir
    /// [`crate::intro`]) : partie d'un coup à l'image `frame`, sans rien jouer. Montrée ensuite
    /// ([`Look::appear`]), elle se matérialise comme au lancement.
    pub fn hide_unseen(&mut self, capri: &mut Capri, frame: u64) {
        self.frame = self.frame.max(frame);
        self.act = None;
        self.wake_up(capri);
        if let Presence::Entering(entrance) = self.presence {
            self.finish(entrance, Some(intro::Cut::Hidden), frame);
            self.leave_stage(capri);
        }
        self.presence = Presence::Gone(None, Exit::Hidden);
    }

    /// Elle change de place à l'image `frame`, de la façon `way` (décidée par `crate::roam`) : elle
    /// s'en va de là où elle est dessinée, mais la fenêtre reste montrée. Debout, son dessin du moment
    /// se défait dans un glitch, quelle que soit `way` ; assise, de même pour [`Way::Glitch`], ou son
    /// départ assis pour [`Way::Drawn`] (d'un coup sans ses planches de vie, comme avant) ; allongée,
    /// son départ allongé ; guettant, elle se retire derrière son bord. Une fois partie
    /// ([`Look::is_between`]), on la déplace, puis elle apparaît là-bas ([`Look::arrive`]), de la même
    /// façon (un départ debout fait un trajet dans un glitch). Seulement si elle est là
    /// ([`Look::is_here`]) : rend `false` sinon, et rien ne change.
    pub fn travel(&mut self, capri: &mut Capri, frame: u64, way: Way) -> bool {
        if !self.is_here() {
            return false;
        }
        let picture = self.drawn(capri);
        self.frame = self.frame.max(frame);
        self.stop(capri);
        let (run, way) = self.departure(capri, &picture, way, frame);
        self.presence = match run {
            Some(run) => Presence::Vanishing(run, Exit::Trip(way)),
            None => Presence::Gone(None, Exit::Trip(way)),
        };
        true
    }

    /// Comment elle s'en va pour changer de place, d'après ce qui est dessiné (`drawing`) et la
    /// façon voulue (`way`) : la suite qui l'efface (aucune : partie d'un coup), et la façon de son
    /// trajet (un départ debout, ou dans un glitch, en fait un trajet dans un glitch).
    fn departure(
        &mut self,
        capri: &mut Capri,
        picture: &Picture,
        way: Way,
        frame: u64,
    ) -> (Option<Run>, Way) {
        if capri.lurking().is_some() {
            return (Some(slide(capri, false, frame)), way);
        }
        let drawing = picture.drawing;
        match (drawing, self.seated_at(capri)) {
            // allongée : son départ allongé ; assise, par les dessins de son artiste : son départ assis
            (Drawing::Lie(_), _) => (self.has_life().then(|| self.exit(capri, drawing, frame)), way),
            (Drawing::Perch(_), Some(_)) if way == Way::Drawn => {
                (self.has_life().then(|| self.exit(capri, drawing, frame)), way)
            }
            // assise, dans un glitch : sa case du moment, figée sur son bord, de son côté
            (Drawing::Perch(_), Some(at)) => {
                (self.glitch_run(drawing, picture.aspect, Some(at), frame), Way::Glitch)
            }
            // debout, toujours dans un glitch : son image debout, son tour arrêté (sa boucle figée)
            _ => {
                let standing = self.standing(capri);
                let run = self.glitch_run(standing.drawing, standing.aspect, None, frame);
                if run.is_some() {
                    capri.still(None);
                }
                (run, Way::Glitch)
            }
        }
    }

    /// Un bout de son trajet dans un glitch, sur le dessin `drawing` (assise sur le bord en `seat`,
    /// ou debout), à partir de l'image `frame`, qui se défait (à l'endroit) ; aucun à force nulle.
    fn glitch_run(&self, drawing: Drawing, aspect: Aspect, seat: Option<Vec2>, frame: u64) -> Option<Run> {
        (self.teleport > 0.0).then(|| {
            Run::new(
                Clip::Glitch { drawing, aspect, seat, stamp: frame, pose: self.seat },
                frame,
                glitch::AWAY.frames(),
            )
        })
    }

    /// Partie pour changer de place ([`Look::is_between`]), elle apparaît à l'image `frame` là où
    /// `capri` est maintenant, de la façon de son trajet : assise si elle y est posée (avec ses
    /// planches assises), debout sinon. Sans effet si elle n'est pas entre deux places.
    pub fn arrive(&mut self, capri: &mut Capri, frame: u64) {
        let Presence::Gone(_, Exit::Trip(way)) = self.presence else { return };
        self.frame = self.frame.max(frame);
        self.act = None;
        self.walking = None;
        self.wake_up(capri);
        // ce qu'elle faisait là où elle était ne compte plus : ni un départ de son bord à finir,
        // ni une boucle assise à reprendre
        match capri.seat().filter(|_| self.can_sit()) {
            Some(at) => {
                self.last_seat = Some(at);
                self.seat = Seat::Sitting { since: frame };
            }
            None => self.seat = Seat::Standing,
        }
        // sa place : son côté, avant que rien d'elle ne s'y montre
        self.take_place(capri);
        self.presence = self.trip_arrival(capri, frame, way);
    }

    /// Comment elle apparaît au bout d'un trajet fait de la façon `way`, à l'image `frame`, là où
    /// `capri` est : guettant, elle sort de derrière son bord ; assise, par les dessins de son
    /// artiste pour [`Way::Drawn`] ([`Look::entrance`], comme avant) ; sinon, debout ou assise, sa
    /// boucle se refait dans un glitch, à l'image où elle reprendra (jamais ses planches de vie) ; à
    /// force nulle, elle est là d'un coup.
    fn trip_arrival(&mut self, capri: &mut Capri, frame: u64, way: Way) -> Presence {
        let seat = capri.seat().filter(|_| self.can_sit());
        if capri.lurking().is_some() || (seat.is_some() && way == Way::Drawn) {
            return self.entrance(capri, frame);
        }
        self.act = None;
        self.wake_up(capri);
        let (drawing, aspect) = match seat {
            Some(at) => {
                self.last_seat = Some(at);
                self.seat = Seat::Sitting { since: frame };
                // sa boucle assise, à son premier dessin : là où elle reprendra, de son côté
                (Drawing::Perch(self.sitting_loop(0).at(0)), self.perch_side().unwrap_or(Aspect::Ordinary))
            }
            None => {
                self.seat = Seat::Standing;
                let standing = self.standing(capri);
                (standing.drawing, standing.aspect)
            }
        };
        match self.glitch_run(drawing, aspect, seat, frame) {
            Some(run) => {
                // à l'envers : de rien jusqu'à elle
                let run = Run { from: run.len - 1, backward: true, ..run };
                self.resume_after(capri, run, frame);
                Presence::Appearing(run)
            }
            None => Presence::Here,
        }
    }

    /// Est-elle là, ni en train d'apparaître ni de s'effacer ? Sinon, elle n'est pas libre : ce
    /// qui attend son tour au-dessus de sa tête attend encore.
    pub fn is_here(&self) -> bool {
        self.presence == Presence::Here
    }

    /// Où elle en est quand elle n'est pas là, en un seul état ; `None` exactement quand elle est
    /// là ([`Look::is_here`]). Pour le journal : rien n'en dépend.
    pub fn absence(&self) -> Option<Absence> {
        Some(match self.presence {
            Presence::Here => return None,
            Presence::Appearing(_) => Absence::Appearing,
            Presence::Vanishing(_, Exit::Hidden) | Presence::Gone(_, Exit::Hidden) => Absence::Hidden,
            Presence::Vanishing(_, Exit::Trip(_)) | Presence::Gone(_, Exit::Trip(_)) => Absence::Traveling,
            Presence::Vanishing(_, Exit::Encore) => Absence::Vanishing,
            Presence::Gone(_, Exit::Encore) | Presence::Entering(_) => Absence::Intro,
        })
    }

    /// S'efface-t-elle, ou est-elle partie, cachée ou en chemin ? Ce qu'elle dit attend son
    /// retour, et rien ne l'attrape.
    pub fn is_away(&self) -> bool {
        matches!(self.presence, Presence::Vanishing(..) | Presence::Gone(..))
    }

    /// Est-elle partie, cachée : plus rien à montrer, la fenêtre peut se cacher. Jamais quand elle
    /// change de place.
    pub fn is_gone(&self) -> bool {
        matches!(self.presence, Presence::Gone(_, Exit::Hidden))
    }

    /// Cachée : elle s'efface parce qu'on la cache, ou elle est partie.
    pub fn is_hidden(&self) -> bool {
        matches!(self.presence, Presence::Vanishing(_, Exit::Hidden) | Presence::Gone(_, Exit::Hidden))
    }

    /// En chemin vers une autre place : elle s'efface pour y aller, ou elle est effacée et attend
    /// d'être déplacée.
    pub fn is_traveling(&self) -> bool {
        matches!(self.presence, Presence::Vanishing(_, Exit::Trip(_)) | Presence::Gone(_, Exit::Trip(_)))
    }

    /// Effacée pour changer de place : il est temps de la déplacer, puis de la faire apparaître
    /// ([`Look::arrive`]).
    pub fn is_between(&self) -> bool {
        matches!(self.presence, Presence::Gone(_, Exit::Trip(_)))
    }

    /// Guettant, se retire-t-elle derrière son bord pour changer de place (sa vie, ou sa timidité :
    /// `crate::roam`) ? Elle n'est pas là (son bandeau s'en va avec elle), mais, contrairement à
    /// quand elle s'efface, on peut encore l'attraper ([`Look::is_over`], [`Look::hold`]) : elle se
    /// redresse alors sous le curseur, sans saut, et ne va pas plus loin.
    pub fn is_retreating(&self) -> bool {
        matches!(self.presence, Presence::Vanishing(run, Exit::Trip(_)) if run.clip == Clip::Slide)
    }

    /// Peut-on l'attraper ? Là, ou en train d'apparaître ; ou en train de se retirer derrière son
    /// bord pour changer de place ([`Look::is_retreating`]). Jamais quand elle s'efface ou est partie.
    fn catchable(&self) -> bool {
        !self.is_away() || self.is_retreating()
    }

    /// « Voir une intro », à l'image `frame` : elle s'efface de là où elle est dessinée, comme
    /// cachée, mais la fenêtre reste montrée ; une fois effacée ([`Look::is_offstage`]), la suite
    /// se joue : le film, puis l'entrée ([`Look::perform`], ou `Look::enter` pour « se
    /// matérialise », ou le film coupé en lui parlant). Seulement
    /// si elle est là et libre : ni tenue ni lancée, ni en marche, et on ne se parle pas
    /// ([`Look::set_conversing`], à dire juste avant) ; sinon rend
    /// ce qui la retient, et rien ne change. Un geste en cours s'arrête. Sans ses planches de vie,
    /// elle est effacée tout de suite. Cachée ensuite, elle finit de s'effacer et n'ira pas plus
    /// loin ; on lui parle avant que l'intro ne commence, elle revient sur ses pas
    /// ([`Look::turn_back`]).
    pub fn bow_out(&mut self, capri: &mut Capri, frame: u64) -> Result<(), Hold> {
        if carried(capri) {
            return Err(Hold::Carried);
        }
        if !self.is_here() {
            return Err(Hold::Away);
        }
        if self.conversing {
            return Err(Hold::Talking);
        }
        if capri.is_walking() {
            return Err(Hold::Walking);
        }
        let picture = self.drawn(capri);
        self.frame = self.frame.max(frame);
        self.stop(capri);
        self.presence = match self.leaving(capri, picture.drawing, frame) {
            Some(run) => Presence::Vanishing(run, Exit::Encore),
            None => Presence::Gone(None, Exit::Encore),
        };
        Ok(())
    }

    /// S'efface-t-elle pour une intro (« Voir une intro »), ou est-elle effacée et l'attend-elle ?
    pub fn is_bowing_out(&self) -> bool {
        matches!(self.presence, Presence::Vanishing(_, Exit::Encore) | Presence::Gone(_, Exit::Encore))
    }

    /// Effacée pour une intro : il est temps de la jouer.
    pub fn is_offstage(&self) -> bool {
        matches!(self.presence, Presence::Gone(_, Exit::Encore))
    }

    /// Peut-elle jouer cette intro, d'où elle est (`capri`) ? Tomber du ciel : sa planche en l'air
    /// et se relever ; arriver en marchant : sa marche, et assez de place pour marcher au moins
    /// `act::WALK_SHORTEST` jusqu'à sa place ; se rassembler : son arrivée.
    pub fn can_perform(&self, act: Act, capri: &Capri) -> bool {
        self.lacks(act, capri).is_none()
    }

    /// Ce qui lui manque pour jouer cette intro d'où elle est : ses planches
    /// (`Missing::Absent { found: 0 }`), ou la place (`Missing::NoRoom`).
    fn lacks(&self, act: Act, capri: &Capri) -> Option<intro::Missing> {
        let sheets = match act {
            Act::Fall => self.has_move(life::Strip::Dangle) && self.has_move(life::Strip::Glitch),
            Act::Walk => self.has_move(life::Strip::Walk),
            Act::Gather => self.has_life(),
        };
        if !sheets {
            return Some(intro::Missing::Absent { found: 0 });
        }
        (act == Act::Walk && self.walk_in(capri).is_none()).then_some(intro::Missing::NoRoom)
    }

    /// Pourquoi [`Look::perform`] refuserait cette intro maintenant : ses planches lui manquent
    /// (`Missing::Absent { found: 0 }`), ou la place d'où elle est (`Missing::NoRoom`), ou elle
    /// n'est pas prête (`Missing::NotReady` : ni à son entrée en scène ni effacée pour une intro,
    /// tenue, en marche) ; `None` si elle la jouerait. Pour que le journal dise la vraie raison.
    pub fn cannot_perform(&self, act: Act, capri: &Capri) -> Option<intro::Missing> {
        let ready = matches!(self.presence, Presence::Here | Presence::Gone(_, Exit::Encore));
        self.lacks(act, capri)
            .or_else(|| (!ready || carried(capri) || capri.is_walking()).then_some(intro::Missing::NotReady))
    }

    /// D'où elle part pour arriver en marchant à sa place (ses pieds, debout, dans l'écran), et
    /// si elle s'y matérialise d'abord (voir `act::walk_from`) ; `None` sans sa marche, ou si cette
    /// intro n'est pas possible depuis là.
    fn walk_in(&self, capri: &Capri) -> Option<(f32, bool)> {
        let speed = self.walk_speed()?;
        let mut probe = capri.clone();
        probe.set_at(probe.feet());
        let place = probe.feet();
        // sa toile de vie commence là, à gauche de ses pieds, et finit là, à leur droite
        let k = probe.size().x / stand::CELL_WIDTH as f32;
        let left = probe.size().x * self.standing_feet().x + life::STAND_LEFT as f32 * k;
        let right = life::CELL_WIDTH as f32 * k - left;
        let (offscreen, inside) =
            (act::offscreen_right(probe.bounds(), left), act::inside_right(probe.bounds(), right));
        act::walk_from(place.x, offscreen, inside, speed)
    }

    /// Elle joue l'intro `act` à l'image `frame` (voir `crate::intro::act`), vers sa place : là où
    /// sont ses pieds, debout (posée, le point posé sur son bord). Seulement à son entrée en scène
    /// (au lancement, pas encore montrée) ou effacée pour une intro ([`Look::is_offstage`]), et si
    /// ses planches le permettent ([`Look::can_perform`]) : rend `false` sinon, et rien ne change.
    /// Elle n'est pas là tant qu'elle la joue ([`Look::is_performing`]) ; l'attraper la coupe (elle
    /// est tenue), la cacher la coupe net ([`Look::vanish`]), lui parler aussi
    /// ([`Look::cut_performance`]). Comment elle a fini : [`Look::take_performed`].
    pub fn perform(&mut self, capri: &mut Capri, act: Act, frame: u64) -> bool {
        let ready = matches!(self.presence, Presence::Here | Presence::Gone(_, Exit::Encore));
        if !ready || !self.can_perform(act, capri) || carried(capri) || capri.is_walking() {
            return false;
        }
        self.frame = self.frame.max(frame);
        self.act = None;
        self.walking = None;
        self.wake_up(capri);
        self.seat = Seat::Standing;
        // debout là où sont ses pieds : sa place, dans l'écran, et son côté là
        capri.set_at(capri.feet());
        let place = capri.feet();
        self.take_place(capri);
        capri.still(None);
        let stage = match act {
            Act::Fall => {
                let from = act::fall_from(place, capri.size(), self.standing_feet(), capri.bounds());
                capri.fall(from, place.y);
                Stage::Falling
            }
            Act::Walk => {
                let speed = self.walk_speed().unwrap_or(0.0);
                // `can_perform` l'a vérifié, d'ici
                let Some((x, appears)) = self.walk_in(capri) else { return false };
                capri.set_beyond(Vec2::new(x, place.y));
                if appears && self.has_life() {
                    Stage::Appearing(Run::new(Clip::Arrive, frame, self.sheets.life_arriving.len()))
                } else {
                    capri.walk_to(place.x, speed);
                    self.walking = Some(frame);
                    Stage::Walking { since: frame }
                }
            }
            Act::Gather => Stage::Gathering,
        };
        self.presence = Presence::Entering(Entrance { act, since: frame, place, height: self.height, stage });
        true
    }

    /// Joue-t-elle une intro ([`Look::perform`]) ?
    pub fn is_performing(&self) -> bool {
        matches!(self.presence, Presence::Entering(_))
    }

    /// L'intro qu'elle joue, s'il y en a une.
    pub fn performing(&self) -> Option<Act> {
        match self.presence {
            Presence::Entering(entrance) => Some(entrance.act),
            _ => None,
        }
    }

    /// Comment a fini l'intro qu'elle jouait, une fois : jouée jusqu'au bout, ou coupée (en images
    /// d'animation depuis son début, voir `crate::intro::End`).
    pub fn take_performed(&mut self) -> Option<End> {
        self.performed.take()
    }

    /// On lui parle pendant une intro qu'elle joue, à l'image `frame` : elle s'arrête, et elle se
    /// matérialise tout de suite à sa place. Sans effet si elle n'en joue pas.
    pub fn cut_performance(&mut self, capri: &mut Capri, frame: u64) {
        let Presence::Entering(entrance) = self.presence else { return };
        self.frame = self.frame.max(frame);
        self.finish(entrance, Some(intro::Cut::Talked), frame);
        self.leave_stage(capri);
        self.take_place(capri);
        self.presence = self.entrance(capri, frame);
    }

    /// Retient comment l'intro `entrance` a fini, à l'image `frame` : jouée, ou coupée (`cut`).
    fn finish(&mut self, entrance: Entrance, cut: Option<intro::Cut>, frame: u64) {
        let lasted = frame.saturating_sub(entrance.since).min(u64::from(u32::MAX)) as u32;
        self.performed = Some(match cut {
            None => End::Played { shown: lasted },
            Some(why) => End::Cut { why, at: Some(lasted) },
        });
    }

    /// Une intro qu'elle jouait s'arrête là : debout à sa place (sauf tenue), sa marche ou sa
    /// chute arrêtées, son tour repris (une suite qui commence l'arrête de nouveau). Sans effet si
    /// elle n'en jouait pas ; sa présence est à l'appelant.
    fn leave_stage(&mut self, capri: &mut Capri) {
        let Presence::Entering(entrance) = self.presence else { return };
        self.walking = None;
        if !capri.is_held() {
            capri.set_at(entrance.place);
            // sa chute arrêtée n'est pas un lâcher : elle ne se relève pas
            self.carried = None;
        }
        capri.unstill();
    }

    /// Un pas d'une intro qu'elle joue, à l'image `frame`, dans `update` : ce qui suit.
    fn on_stage(&mut self, capri: &mut Capri, entrance: Entrance, frame: u64) -> Presence {
        // attrapée : tenue, comme d'habitude
        if capri.is_held() {
            self.finish(entrance, Some(intro::Cut::Grabbed), frame);
            self.walking = None;
            return Presence::Here;
        }
        // sa taille a changé (son menu, la molette, la densité de l'écran) : comme quand on lui
        // parle, elle est à sa place tout de suite
        if self.height != entrance.height {
            self.finish(entrance, Some(intro::Cut::Resized), frame);
            self.leave_stage(capri);
            self.take_place(capri);
            return self.entrance(capri, frame);
        }
        let going = Presence::Entering(entrance);
        match entrance.stage {
            Stage::Falling if capri.is_falling() => going,
            Stage::Walking { .. } if capri.is_walking() => going,
            Stage::Appearing(run) if run.left(frame) > 0 => going,
            Stage::Gathering if frame < entrance.since + act::GATHER_FRAMES => going,
            // en bas de sa chute : son tour reprend, et elle se relève (`gestures`, comme lâchée)
            Stage::Falling => {
                self.finish(entrance, None, frame);
                capri.unstill();
                Presence::Here
            }
            // matérialisée là où sa marche commence : elle marche jusqu'à sa place, en
            // `act::WALK_LONGEST` au plus (une autre taille l'aurait coupée, plus haut)
            Stage::Appearing(_) => {
                let walks = self.walk_speed().is_some_and(|speed| capri.walk_to(entrance.place.x, speed));
                if walks {
                    self.walking = Some(frame);
                    Presence::Entering(Entrance { stage: Stage::Walking { since: frame }, ..entrance })
                } else {
                    self.finish(entrance, None, frame);
                    capri.unstill();
                    Presence::Here
                }
            }
            // arrivée (ou arrêtée par une nouvelle taille) : sa boucle reprend (`gestures`)
            Stage::Walking { .. } => {
                self.finish(entrance, None, frame);
                Presence::Here
            }
            // rassemblée : son arrivée reprend après la dernière case de ses bandes
            Stage::Gathering => {
                self.finish(entrance, None, frame);
                let run = Run {
                    clip: Clip::Arrive,
                    since: frame,
                    from: act::ARRIVE_FROM,
                    len: self.sheets.life_arriving.len(),
                    backward: false,
                };
                self.resume_after(capri, run, frame);
                Presence::Appearing(run)
            }
        }
    }

    /// Ce qu'elle dessine pendant une intro qu'elle joue.
    fn on_stage_picture(&self, capri: &Capri, entrance: Entrance) -> Picture {
        let frame = self.frame;
        match entrance.stage {
            Stage::Falling => self.alive(capri, self.sheets.dangle.at(frame.saturating_sub(entrance.since))),
            Stage::Appearing(run) => self.played(capri, run),
            Stage::Walking { since } => self.alive(capri, self.sheets.walk.at(frame.saturating_sub(since))),
            Stage::Gathering => Picture {
                drawing: Drawing::Gather(act::gather_key(frame.saturating_sub(entrance.since))),
                aspect: Aspect::Ordinary,
                rect: life::over_stand(capri.pose().rect),
                mouth: None,
                boil_seed: 0,
                ghost: Vec2::ZERO,
                lean: None,
                tilt: None,
                glitch: None,
                jolt: None,
            },
        }
    }

    /// Son geste et sa marche s'arrêtent là, et son tour reprend s'ils l'avaient arrêté (s'effacer
    /// l'arrête de nouveau, voir [`Look::exit`]).
    fn stop(&mut self, capri: &mut Capri) {
        let standing = self.act.take().is_some_and(|(gesture, _)| !gesture.seated() && !gesture.overlays());
        let walked = self.walking.take().is_some();
        if walked {
            capri.halt();
        }
        if standing || walked {
            capri.unstill();
        }
        // son repos aussi : elle s'efface de là où elle est dessinée (allongée : de son bord)
        self.wake_up(capri);
    }

    /// Son repos s'arrête là, d'un coup : ni allongée, ni endormie, ni envie de l'être. Endormie
    /// debout, son tour reprend (une suite qui commence l'arrête de nouveau).
    fn wake_up(&mut self, capri: &mut Capri) {
        if matches!(self.repose, Repose::Dozing { .. } | Repose::Waking { .. }) {
            capri.unstill();
        }
        self.repose = Repose::Awake;
        self.lie_wish = None;
        self.nap_wish = None;
    }

    /// Comment elle apparaît : assise sur son bord si elle y est posée (avec ses planches
    /// assises), sinon debout, son tour arrêté le temps de son arrivée ; d'un coup sans ses
    /// planches de vie.
    fn entrance(&mut self, capri: &mut Capri, frame: u64) -> Presence {
        self.act = None;
        self.wake_up(capri);
        // guettant : elle sort de derrière sa fenêtre, sa boucle debout en marche (rien de ses
        // planches de vie ne se montre sur un côté)
        if capri.lurking().is_some() {
            self.seat = Seat::Standing;
            capri.unstill();
            return Presence::Appearing(slide(capri, true, frame));
        }
        if !self.has_life() {
            // là d'un coup : son tour reprend (le glitch d'un trajet l'avait peut-être arrêté)
            capri.unstill();
            return Presence::Here;
        }
        let run = match capri.seat().filter(|_| self.can_sit()) {
            Some(at) => {
                self.last_seat = Some(at);
                Run::new(Clip::PerchArrive { at }, frame, self.sheets.arriving.len())
            }
            None => {
                self.seat = Seat::Standing;
                Run::new(Clip::Arrive, frame, self.sheets.life_arriving.len())
            }
        };
        self.resume_after(capri, run, frame);
        Presence::Appearing(run)
    }

    /// Ce qui reprend une fois la suite `run` finie : son tour, toujours, là où il s'était
    /// arrêté (même assise : il a pu s'arrêter pendant qu'elle s'effaçait debout, avant d'être
    /// posée, et doit tourner quand elle repartira de son bord) ; assise, sa boucle aussi, au
    /// dessin 0, que la fin de l'arrivée et le début du départ recouvrent ; assise dans un glitch,
    /// au dessin figé (sa boucle, ou son arrivée sur son bord, là où elle en était), sans saut.
    fn resume_after(&mut self, capri: &mut Capri, run: Run, frame: u64) {
        let end = frame + run.left(frame);
        capri.still(Some(end));
        match run.clip {
            // assise, dans un glitch : sa pose assise reprend au dessin où elle s'était figée (sa
            // boucle, ou son arrivée sur son bord), décalée du temps que son glitch a duré
            Clip::Glitch { seat: Some(_), pose, stamp, .. } => {
                let paused = end.saturating_sub(stamp);
                self.seat = match pose {
                    Seat::Sitting { since } => Seat::Sitting { since: since + paused },
                    Seat::Arriving { since } => Seat::Arriving { since: since + paused },
                    Seat::Standing | Seat::Leaving { .. } => Seat::Sitting { since: end },
                };
            }
            _ if run.seat().is_some() => self.seat = Seat::Sitting { since: end },
            _ => {}
        }
    }

    /// Où dessiner une suite assise commencée sur le bord en `was` : sur son bord tant qu'elle y
    /// est posée (il suit sa fenêtre), sinon là où elle l'était en dernier, comme son départ
    /// ordinaire ([`Seat::Leaving`]).
    fn run_seat(&self, capri: &Capri, was: Vec2) -> Vec2 {
        capri.seat().or(self.last_seat).unwrap_or(was)
    }

    /// Comment elle s'en va de là où elle est (`drawing` : ce qui est dessiné) : guettant, elle se
    /// retire derrière sa fenêtre ; sinon elle s'efface ([`Look::exit`]) ; sans ses planches de vie,
    /// `None` : elle est partie tout de suite.
    fn leaving(&self, capri: &mut Capri, drawing: Drawing, frame: u64) -> Option<Run> {
        if capri.lurking().is_some() {
            return Some(slide(capri, false, frame));
        }
        self.has_life().then(|| self.exit(capri, drawing, frame))
    }

    /// Comment elle s'efface, d'après ce qui est dessiné (`drawing`) : assise, de son bord (en
    /// train d'y arriver, elle revient sur ses pas ; en train d'en repartir, elle continue) ;
    /// debout, ses planches de vie, son tour arrêté.
    fn exit(&self, capri: &mut Capri, drawing: Drawing, frame: u64) -> Run {
        let (arrive, leave) = (self.sheets.arriving.len(), self.sheets.leaving.len());
        let lain = self.sheets.lying_leave.len();
        match (drawing, self.seat, self.seated_at(capri)) {
            // allongée : de son bord, allongée ; en train d'en repartir, elle continue
            (Drawing::Lie(_), Seat::Leaving { since, at, .. }, _) => {
                Run::new(Clip::LieLeave { at }, since, lain)
            }
            (Drawing::Lie(_), _, Some(at)) => Run::new(Clip::LieLeave { at }, frame, lain),
            (Drawing::Perch(_), Seat::Arriving { since }, Some(at)) => {
                Run::new(Clip::PerchArrive { at }, since, arrive).turned(frame)
            }
            (Drawing::Perch(_), Seat::Leaving { since, at, .. }, _) => {
                Run::new(Clip::PerchLeave { at }, since, leave)
            }
            (Drawing::Perch(_), _, Some(at)) => Run::new(Clip::PerchLeave { at }, frame, leave),
            _ => {
                capri.still(None);
                Run::new(Clip::Leave, frame, self.sheets.life_leaving.len())
            }
        }
    }

    /// Ses planches debout sont-elles là ?
    pub fn has_stand(&self) -> bool {
        self.wardrobe.stand.is_some()
    }

    /// Ses planches assises sont-elles là (celles d'un de ses côtés au moins, qui n'a pas échoué à se
    /// charger) ?
    pub fn has_perch(&self) -> bool {
        Aspect::ALL.into_iter().any(|aspect| self.perch_offered(aspect))
    }

    /// Peut-elle se montrer assise maintenant : ses planches assises là, et celles d'un de ses côtés
    /// chargées ([`Look::perch_side`]) ? Toujours, sans ses planches tournées ; sinon, elle se tient
    /// debout sur son bord le temps qu'elles se rechargent, comme sans planches assises, puis s'y
    /// assoit (ce qui n'arrive qu'après un chargement qui échoue, ou entre deux pas).
    fn can_sit(&self) -> bool {
        self.has_perch() && self.perch_side().is_some()
    }

    /// Cette planche de sa vie est-elle là, avec sa pose debout sur laquelle elle s'aligne ?
    pub fn has_move(&self, strip: life::Strip) -> bool {
        self.has_stand() && self.life_mask(strip).is_some()
    }

    /// Ses gestes et ses variantes, tels que chargés.
    pub fn moves(&self) -> &Moves {
        &self.wardrobe.moves
    }

    /// Le masque de clic d'une planche de sa vie, si elle est là.
    fn life_mask(&self, strip: life::Strip) -> Option<&AlphaMask> {
        let moves = &self.wardrobe.moves;
        match strip {
            life::Strip::Arrive | life::Strip::Leave => self.wardrobe.life.as_ref(),
            life::Strip::Walk => moves.walk.as_ref(),
            life::Strip::Dangle => moves.dangle.as_ref(),
            life::Strip::Glitch => moves.glitch.as_ref(),
            life::Strip::Grin => moves.grin.as_ref(),
            life::Strip::Sleep => self.nap.as_ref().map(|masks| &masks.sleep),
            life::Strip::Wake => self.nap.as_ref().map(|masks| &masks.wake),
        }
    }

    /// Ce geste peut-il se jouer (sa planche est-elle là) ?
    pub fn can(&self, gesture: Gesture) -> bool {
        match gesture {
            Gesture::Rise => self.has_move(life::Strip::Glitch),
            Gesture::Grin => self.has_move(life::Strip::Grin),
            Gesture::PerchGlitch => self.has_perch() && self.wardrobe.moves.perch_glitch,
            Gesture::LieGlitch => self.has_perch() && self.lie_masks().is_some(),
            // aucune planche : un glitch calculé sur son dessin du moment, s'il a une force
            Gesture::Jolt => self.jolt > 0.0,
            // son clignement, qui fait partie de sa pose assise, ou allongée
            Gesture::PerchEyesShut => self.has_perch(),
            Gesture::LieEyesShut => self.has_perch() && self.lie_masks().is_some(),
        }
    }

    /// Le geste en cours, s'il y en a un.
    pub fn gesture(&self) -> Option<Gesture> {
        self.act.map(|(gesture, _)| gesture)
    }

    /// L'image où le geste en cours a commencé, s'il y en a un.
    pub fn gesture_since(&self) -> Option<u64> {
        self.act.map(|(_, since)| since)
    }

    /// On se parle (on lui parle au micro ou par écrit, elle parle, répond ou va répondre) : un
    /// geste en cours s'arrête au prochain pas, et aucun ne commence. À dire avant chaque pas.
    pub fn set_conversing(&mut self, conversing: bool) {
        self.conversing = conversing;
    }

    /// Son bonjour attend-il d'être dit (après l'intro du lancement) ? Tant qu'il attend, elle ne
    /// commence aucun geste d'elle-même (sourire pour Claude Code, éclat de sa vie) : le bonjour
    /// passe avant. Un clic, et se relever en bas de sa chute (qui fait partie de l'intro), si. À
    /// dire avant chaque pas.
    pub fn set_greeting_due(&mut self, due: bool) {
        self.greeting_due = due;
    }

    /// Libre pour un geste ou une marche : là, aucun geste en cours, on ne se parle pas, ni tenue,
    /// ni lancée, ni en marche.
    fn free(&self, capri: &Capri) -> bool {
        self.is_here()
            && self.act.is_none()
            && !self.talking
            && !self.conversing
            && !carried(capri)
            && !capri.is_walking()
    }

    /// Assise (avec ses planches), sa boucle en cours : ni en train d'arriver ni de repartir, ni
    /// allongée.
    fn is_sitting(&self, capri: &Capri) -> bool {
        matches!(self.seat, Seat::Sitting { .. })
            && self.has_perch()
            && capri.seat().is_some()
            && self.repose == Repose::Awake
    }

    /// Allongée sur son bord, éveillée (ses planches là).
    fn is_lying(&self, capri: &Capri) -> bool {
        matches!(self.seat, Seat::Sitting { .. })
            && capri.seat().is_some()
            && self.lie_masks().is_some()
            && matches!(self.repose, Repose::Lying { .. })
    }

    /// Debout et immobile, éveillée : elle flotte, ou se tient debout sur un bord faute de pose
    /// assise.
    fn standing_still(&self, capri: &Capri) -> bool {
        matches!(self.seat, Seat::Standing)
            && self.repose == Repose::Awake
            && match capri.stance() {
                Stance::Floating => true,
                Stance::Perched { .. } => !self.has_perch(),
                // guettant, ses gestes ne se jouent pas (voir le module)
                Stance::Held { .. }
                | Stance::Thrown { .. }
                | Stance::Walking { .. }
                | Stance::Falling { .. }
                | Stance::Lurking { .. } => false,
            }
    }

    /// Le geste `gesture` commence à l'image `frame`, si sa planche est là et qu'elle est libre ;
    /// debout, son tour s'arrête le temps du geste.
    fn begin(&mut self, capri: &mut Capri, gesture: Gesture, frame: u64) -> bool {
        let posed = match gesture {
            Gesture::PerchGlitch | Gesture::PerchEyesShut => self.is_sitting(capri),
            Gesture::LieGlitch | Gesture::LieEyesShut => self.is_lying(capri),
            Gesture::Rise | Gesture::Grin => self.standing_still(capri),
            Gesture::Jolt => self.awake(capri),
        };
        if !posed || !self.can(gesture) || !self.free(capri) {
            return false;
        }
        self.frame = self.frame.max(frame);
        self.act = Some((gesture, frame));
        if !gesture.seated() && !gesture.overlays() {
            capri.still(Some(frame + gesture.frames()));
        }
        true
    }

    /// Éveillée, là, dans l'une de ses poses : debout et immobile, assise, allongée, ou guettant,
    /// sortie tout entière (sans glisser). Ni endormie, ni en train de se réveiller, ni d'apparaître
    /// ou de s'effacer sur son bord. Là où le glitch d'une erreur peut passer sur elle.
    fn awake(&self, capri: &Capri) -> bool {
        let lurking = matches!(self.seat, Seat::Standing)
            && self.repose == Repose::Awake
            && capri.lurk_out() == Some(1.0)
            && !capri.is_gliding();
        self.standing_still(capri) || self.is_sitting(capri) || self.is_lying(capri) || lurking
    }

    /// Un clic sur elle (un appui bref, relâché sans la déplacer), à l'image `frame` : assise, un
    /// éclat ; allongée, un éclat allongée ; debout, elle sourit. Seulement si elle est libre et
    /// que la planche est là. Endormie, elle se réveille, sans geste. Rend le geste joué.
    pub fn poke(&mut self, capri: &mut Capri, frame: u64) -> Option<Gesture> {
        if self.stir(capri, frame) {
            return None;
        }
        let gesture = if self.is_lying(capri) {
            Gesture::LieGlitch
        } else if self.is_sitting(capri) {
            Gesture::PerchGlitch
        } else {
            Gesture::Grin
        };
        self.begin(capri, gesture, frame).then_some(gesture)
    }

    /// On s'occupe d'elle à l'image `frame` (un clic, ou Claude Code qui attend une réponse) :
    /// endormie, elle se réveille ([`Look::rouse`]). Compte comme une attention
    /// ([`Look::take_attention`]). Rend `true` si elle dormait.
    pub fn stir(&mut self, capri: &mut Capri, frame: u64) -> bool {
        self.attended = true;
        self.rouse(capri, frame)
    }

    /// Endormie, elle se réveille à l'image `frame` : allongée, elle est allongée éveillée (une
    /// coupe franche) ; debout, elle se réveille ([`life::waking`]), puis sa boucle. Rend `true` si
    /// elle dormait.
    pub fn rouse(&mut self, capri: &mut Capri, frame: u64) -> bool {
        self.frame = self.frame.max(frame);
        match self.repose {
            Repose::Sleeping { .. } => self.repose = Repose::Lying { since: frame },
            Repose::Dozing { .. } => {
                capri.still(Some(frame + self.sheets.wake.len()));
                self.repose = Repose::Waking { since: frame };
            }
            Repose::Awake | Repose::Lying { .. } | Repose::Waking { .. } => return false,
        }
        true
    }

    /// A-t-on fait attention à elle (un clic, un réveil) depuis le dernier appel ? Rendu une
    /// seule fois. `roam` en tient compte pour savoir depuis quand elle est tranquille.
    pub fn take_attention(&mut self) -> bool {
        std::mem::take(&mut self.attended)
    }

    /// Son repos allongée s'est-il arrêté sans qu'on s'occupe d'elle depuis le dernier appel : pourquoi,
    /// et dormait-elle ? Rendu une seule fois. `roam` le dit au journal, plutôt qu'un réveil.
    pub fn take_unsettled(&mut self) -> Option<(Unsettled, bool)> {
        self.unsettled.take()
    }

    /// Les jeux de planches de repos qui existent (leurs en-têtes lus au lancement, et la pose qui
    /// les porte : assise pour s'allonger, debout pour dormir debout). Sans eux, elle ne s'allonge
    /// ni ne s'endort debout. Sans effet sur ce qu'elle fait déjà.
    pub fn offer(&mut self, wants: Wants) {
        self.offered =
            Wants { lying: wants.lying && self.has_perch(), sleeping: wants.sleeping && self.has_stand() };
    }

    /// Les jeux de planches de repos qui existent ([`Look::offer`]).
    pub fn offered(&self) -> Wants {
        self.offered
    }

    /// Ses planches allongées sont là (leurs masques de clic), ou plus : reprises pendant qu'elle
    /// est allongée, elle se rassoit d'un coup, au pas suivant. De son côté ordinaire
    /// ([`Look::dress_lying_on`]).
    pub fn dress_lying(&mut self, masks: Option<LieMasks>) {
        self.dress_lying_on(Aspect::Ordinary, masks);
    }

    /// [`Look::dress_lying`], de son côté `aspect` : elle ne s'allonge que de son côté, ses planches
    /// de ce côté-là chargées.
    pub fn dress_lying_on(&mut self, aspect: Aspect, masks: Option<LieMasks>) {
        self.lie[aspect.index()] = masks;
    }

    /// Ses masques de clic allongée, de son côté, s'ils sont chargés : ce qui dit qu'elle peut se
    /// montrer allongée.
    fn lie_masks(&self) -> Option<&LieMasks> {
        self.lie[self.aspect.index()].as_ref()
    }

    /// Peut-elle s'allonger de ce côté (ses planches de ce côté existent) ?
    fn lie_offered(&self, aspect: Aspect) -> bool {
        match aspect {
            Aspect::Ordinary => self.offered.lying,
            Aspect::Turned => self.turns.lie && self.has_perch(),
        }
    }

    /// Son côté, à sa place (le lot 7) : elle le prend en prenant une place (au bout d'un trajet, en
    /// se posant sur un bord, lâchée ou au bout d'un lancer, en apparaissant), vers l'intérieur de
    /// l'écran ([`inward`]), ou vers le curseur quand elle vient près de lui pour Claude Code
    /// ([`Look::look_toward`]), et n'en change plus tant qu'elle reste là ; seule exception, debout et
    /// tournée, elle revient à son côté ordinaire en se mettant à parler (elle n'a pas de bouche
    /// tournée). Guettant, toujours l'ordinaire. Elle ne prend un côté que si ses planches de la pose
    /// où elle prend sa place sont prêtes ; sinon, celui qu'elle a (ou l'autre, s'il ne l'est pas non
    /// plus). Chaque pose dessine de son côté seulement si ses planches de ce côté sont là
    /// ([`Picture::aspect`]) ; sinon de l'ordinaire.
    pub fn aspect(&self) -> Aspect {
        self.aspect
    }

    /// Ses planches tournées qui existent, pose par pose (leurs en-têtes lus au lancement ; ou plus,
    /// quand un chargement a échoué) : seulement avec la pose ordinaire qu'elles retournent. Sans
    /// effet sur ce qu'elle fait déjà.
    pub fn offer_turned(&mut self, turns: Turns) {
        self.turns = Turns {
            stand: turns.stand && self.has_stand(),
            perch: turns.perch && self.has_perch(),
            lie: turns.lie && self.has_perch(),
        };
        if !self.turns.stand {
            self.stand_turned = None;
        }
        if !self.turns.perch {
            self.perch_turned = None;
            self.perch_ready[1] = false;
        }
        if !self.turns.lie {
            self.lie[1] = None;
        }
    }

    /// Ses planches tournées qui existent ([`Look::offer_turned`]).
    pub fn turns(&self) -> Turns {
        self.turns
    }

    /// Debout, ses planches tournées sont là (le masque de clic de leur pose), ou plus.
    pub fn dress_stand_turned(&mut self, mask: Option<AlphaMask>) {
        self.stand_turned = mask.filter(|_| self.turns.stand);
    }

    /// Se tourne-t-elle debout ? [`STANDS_TURNED`] (l'app n'en change jamais). Pour les essais, qui
    /// passent par les deux valeurs.
    pub fn set_stands_turned(&mut self, on: bool) {
        self.stands_turned = on;
    }

    /// Se tourne-t-elle debout ([`Look::set_stands_turned`]) ?
    pub fn stands_turned(&self) -> bool {
        self.stands_turned
    }

    /// Assise, ses planches de son côté `aspect` ont échoué à se charger (ou à se recharger) : ce jeu
    /// n'existe plus pour elle jusqu'à son prochain lancement, et elle s'assoit de l'autre côté (sans
    /// aucun, elle se tient debout sur les fenêtres, comme sans planches assises).
    pub fn lose_perch(&mut self, aspect: Aspect) {
        self.perch_lost[aspect.index()] = true;
        self.dress_perch(aspect, None);
    }

    /// Assise, ses planches de son côté `aspect` sont là, ou plus (lâchées : elles se rechargent quand
    /// elle en veut). De son côté ordinaire, ses masques de clic restent ceux du lancement
    /// ([`Wardrobe::perch`]) : seul compte qu'elles soient là ou non.
    pub fn dress_perch(&mut self, aspect: Aspect, masks: Option<PerchMasks>) {
        match aspect {
            Aspect::Ordinary => self.perch_ready[0] = masks.is_some() && self.perch_offered(aspect),
            Aspect::Turned => {
                self.perch_turned = masks.filter(|_| self.turns.perch);
                self.perch_ready[1] = self.perch_turned.is_some();
            }
        }
    }

    /// Ses planches de chaque côté, sont-elles là (pour les essais et le journal) : debout, assise,
    /// allongée.
    pub fn sides_dressed(&self) -> SideWants {
        let stand = [self.stand_ready(Aspect::Ordinary), self.stand_ready(Aspect::Turned)];
        let perch = Aspect::ALL.map(|aspect| self.perch_ready_on(aspect));
        let lie = Aspect::ALL.map(|aspect| self.lie[aspect.index()].is_some());
        SideWants { stand, perch, lie }
    }

    /// Ce qu'elle veut de ses planches de chaque côté maintenant ([`SideWants`]) : debout, ses deux
    /// côtés, toujours (ils ne pèsent pas lourd), si elle se tourne debout ([`STANDS_TURNED`]) ;
    /// assise, le côté où elle s'assiérait à sa place, celui où elle s'assiérait sans doute à sa
    /// prochaine (en chemin, ou tenue ; jamais cachée), et, tant que son côté n'est pas chargé, celui
    /// qui l'est (jamais lâché : elle s'y assoit en attendant) ; allongée, son côté, tant qu'elle en
    /// veut ([`Look::wants`]).
    pub fn side_wants(&self) -> SideWants {
        let stand = [self.has_stand(), self.has_stand() && self.turns.stand && self.stands_turned];
        let mut perch = [false; 2];
        if let Some(own) = self.sits(self.aspect) {
            perch[own.index()] = true;
            if let Some(heading) = self.heading.filter(|_| !self.is_hidden()).and_then(|h| self.sits(h)) {
                perch[heading.index()] = true;
            }
            if !self.perch_ready_on(own)
                && let Some(ready) = self.perch_side()
            {
                perch[ready.index()] = true;
            }
        }
        let mut lie = [false; 2];
        if self.wants().lying && self.lie_offered(self.aspect) {
            lie[self.aspect.index()] = true;
        }
        SideWants { stand, perch, lie }
    }

    /// Elle va changer de place, vers l'abscisse `x` de l'écran `screen` (`crate::roam` le dit en la
    /// faisant partir) : ses planches assises du côté qu'elle y prendrait sont voulues d'avance
    /// ([`Look::side_wants`]). Rien n'est décidé ici : son côté se prend à son arrivée.
    pub fn head_for(&mut self, x: f32, screen: Rect) {
        self.heading = Some(inward(x, screen, self.aspect));
    }

    /// Elle vient près du curseur, en x = `cursor` (`crate::roam`, pour Claude Code) : à sa prochaine
    /// place, elle se tourne vers lui ([`facing`]) plutôt que vers l'intérieur de l'écran.
    pub fn look_toward(&mut self, cursor: f32) {
        self.toward = Some(cursor);
        self.heading = None;
    }

    /// Le dernier côté qu'elle a pris, une fois (pour le journal).
    pub fn take_side_change(&mut self) -> Option<SideChange> {
        self.side_change.take()
    }

    /// Ses planches debout de ce côté sont-elles là (et, tournée, se tourne-t-elle debout) ?
    fn stand_ready(&self, aspect: Aspect) -> bool {
        match aspect {
            Aspect::Ordinary => self.has_stand(),
            Aspect::Turned => {
                self.stands_turned && self.has_stand() && self.turns.stand && self.stand_turned.is_some()
            }
        }
    }

    /// Ses planches assises de ce côté existent-elles (et n'ont pas échoué à se charger) ?
    fn perch_offered(&self, aspect: Aspect) -> bool {
        let there = match aspect {
            Aspect::Ordinary => true,
            Aspect::Turned => self.turns.perch,
        };
        there && self.wardrobe.perch.is_some() && !self.perch_lost[aspect.index()]
    }

    /// Le côté où elle s'assiérait si elle voulait celui-ci : lui, si son jeu existe ; sinon l'autre ;
    /// `None` sans aucun.
    fn sits(&self, aspect: Aspect) -> Option<Aspect> {
        [aspect, aspect.other()].into_iter().find(|&side| self.perch_offered(side))
    }

    /// Ses planches assises de ce côté sont-elles là (chargées) ?
    fn perch_ready_on(&self, aspect: Aspect) -> bool {
        self.perch_offered(aspect) && self.perch_ready[aspect.index()]
    }

    /// Le côté de ses dessins debout (sans savoir si elle guette) : le sien, si ses planches debout
    /// de ce côté sont là ; sinon l'ordinaire.
    fn stand_aspect(&self) -> Aspect {
        let turned = self.aspect == Aspect::Turned && self.stand_turned_at_place;
        if turned && self.stand_ready(Aspect::Turned) { Aspect::Turned } else { Aspect::Ordinary }
    }

    /// Le côté de ses dessins debout maintenant : [`Look::stand_aspect`] ; guettant, toujours
    /// l'ordinaire.
    fn stand_side(&self, capri: &Capri) -> Aspect {
        if capri.lurking().is_some() { Aspect::Ordinary } else { self.stand_aspect() }
    }

    /// Le côté de ses dessins assis : le sien, si ses planches assises de ce côté sont là ; sinon
    /// l'autre, s'il l'est (ce qui n'arrive qu'après un chargement qui échoue) ; `None` : aucun, elle
    /// ne se dessine pas assise.
    fn perch_side(&self) -> Option<Aspect> {
        [self.aspect, self.aspect.other()].into_iter().find(|&aspect| self.perch_ready_on(aspect))
    }

    /// Elle prend sa place, là où `capri` est maintenant (voir [`Look::aspect`]) : son côté, d'après
    /// la place et ses planches prêtes ; son corps reçoit tout de suite ses silhouettes de ce côté
    /// (pour son élan). Rien n'est tiré au hasard.
    fn take_place(&mut self, capri: &mut Capri) {
        self.place_side(capri);
        self.stand_turned_at_place = self.stand_ready(Aspect::Turned);
        self.here = Some(self.stature_here(capri));
        let side = self.stand_side(capri).index();
        self.shown_build = side;
        capri.set_build_from(self.build_ids[side], &self.builds[side]);
    }

    /// Ce qu'il lui faut sur un bord là où `capri` est (son point posé, ou ses pieds).
    fn stature_here(&self, capri: &Capri) -> Stature {
        let x = capri.seat().map_or(capri.feet().x, |seat| seat.x);
        self.stature_at(x, capri.bounds())
    }

    /// Ce qu'il lui faut sur un bord où elle prendrait ce côté : celle de ce côté, ses planches
    /// chargées ; sinon, elle pourrait y prendre celui qui l'est ([`Look::place_side`]) : de quoi
    /// tenir de l'un et de l'autre.
    fn needs_on(&self, side: Aspect) -> Stature {
        let own = seated_stature_on(self.height, side);
        match self.perch_side() {
            Some(ready) if ready != side && !self.perch_ready_on(side) => {
                wider(own, seated_stature_on(self.height, ready))
            }
            _ => own,
        }
    }

    /// Le côté qu'elle prendrait sur un bord d'abscisse `x` de l'écran `screen`, ses planches prêtes ou
    /// non : vers l'intérieur de l'écran ([`inward`]), parmi ceux dont le jeu existe.
    fn side_at(&self, x: f32, screen: Rect) -> Aspect {
        self.sits(inward(x, screen, self.aspect)).unwrap_or(Aspect::Ordinary)
    }

    /// Le côté qu'elle prend à sa place (voir [`Look::take_place`]).
    fn place_side(&mut self, capri: &Capri) {
        self.heading = None;
        let toward = self.toward.take();
        if capri.lurking().is_some() {
            self.set_aspect(Aspect::Ordinary, SideWhy::Lurk);
            return;
        }
        let seat = capri.seat().filter(|_| self.has_perch());
        // debout, elle ne se tourne pas (`STANDS_TURNED`) : son côté ordinaire, où qu'elle soit
        if seat.is_none() && !self.stands_turned {
            self.set_aspect(Aspect::Ordinary, SideWhy::Standing);
            return;
        }
        let x = seat.map_or(capri.feet().x, |seat| seat.x);
        let (wanted, why) = match toward {
            Some(cursor) => (facing(x, cursor, self.aspect), SideWhy::Cursor),
            None => (inward(x, capri.bounds(), self.aspect), SideWhy::Place),
        };
        let ready = |aspect: Aspect| match seat {
            Some(_) => self.perch_ready_on(aspect),
            None => self.stand_ready(aspect),
        };
        let (aspect, why) = if ready(wanted) {
            (wanted, why)
        } else if ready(wanted.other()) {
            (wanted.other(), SideWhy::Unready)
        } else if seat.is_some() {
            // posée, aucun côté de sa pose assise chargé (au lancement, avant le premier pas) : celui
            // de sa place, parmi ceux qui existent, qu'elle voudra ; debout sur son bord jusque-là
            (self.sits(wanted).unwrap_or(wanted), why)
        } else {
            (self.aspect, why)
        };
        self.set_aspect(aspect, why);
    }

    /// Elle prend ce côté, pour cette raison ; le journal l'apprendra s'il change.
    fn set_aspect(&mut self, aspect: Aspect, why: SideWhy) {
        if aspect != self.aspect {
            self.aspect = aspect;
            self.side_change = Some(SideChange { aspect, why });
        }
    }

    /// Ce qu'il lui faut sur un bord d'abscisse `x` de l'écran `screen` (son point posé) : celle du
    /// côté qu'elle y prendra ([`inward`]) ; si ses planches de ce côté ne sont pas encore chargées
    /// (elles se chargent pendant qu'elle y va), de quoi tenir aussi du côté qui l'est, qu'elle
    /// prendrait si elles n'arrivaient pas à temps. Sans planches assises, debout, comme avant. Pour
    /// choisir un bord, s'y poser lâchée, ou vérifier celui où elle arrive (`crate::roam`).
    pub fn stature_at(&self, x: f32, screen: Rect) -> Stature {
        if !self.has_perch() {
            return self.stature_standing();
        }
        self.needs_on(self.side_at(x, screen))
    }

    /// Les parts de l'écran `screen` où elle prendrait chacun de ses côtés sur un bord, et ce qu'il lui
    /// faut sur un bord dans chacune ([`Look::stature_at`]) : de gauche à droite, `(ce qu'il faut, de
    /// x, à x)` (bornes comprises). Une seule, tout l'écran, sans son côté tourné assis. Pour choisir un
    /// bord (`crate::roam`) : chaque morceau de bord y est mesuré du côté qu'elle y aura.
    pub fn seated_regions(&self, screen: Rect) -> Vec<(Stature, f32, f32)> {
        if !self.has_perch() {
            return vec![(self.stature_standing(), f32::NEG_INFINITY, f32::INFINITY)];
        }
        let (ordinary, turned) = (self.sits(Aspect::Ordinary), self.sits(Aspect::Turned));
        if ordinary == turned {
            let side = ordinary.unwrap_or(Aspect::Ordinary);
            return vec![(self.needs_on(side), f32::NEG_INFINITY, f32::INFINITY)];
        }
        // la limite d'`inward` : la bande morte va au côté qu'elle a
        let middle = screen.min.x + screen.size.x / 2.0;
        let half = screen.size.x * SIDE_BAND / 2.0;
        let (left_end, right_start) = match self.aspect {
            Aspect::Ordinary => (middle + half, (middle + half).next_up()),
            Aspect::Turned => ((middle - half).next_down(), middle - half),
        };
        vec![
            (self.needs_on(Aspect::Ordinary), f32::NEG_INFINITY, left_end),
            (self.needs_on(Aspect::Turned), right_start, f32::INFINITY),
        ]
    }

    /// Debout, ce qu'il lui faut sur un bord (sans planches assises).
    fn stature_standing(&self) -> Stature {
        Stature::standing(self.standing_size(), self.standing_feet(), self.height)
    }

    /// Ses planches pour dormir debout sont là, ou plus : reprises pendant qu'elle dort debout, elle
    /// est éveillée d'un coup, au pas suivant.
    pub fn dress_sleeping(&mut self, masks: Option<NapMasks>) {
        self.nap = masks;
    }

    /// Ses planches allongées, son sommeil debout : sont-elles là ?
    pub fn dressed(&self) -> Wants {
        Wants { lying: self.lie_masks().is_some(), sleeping: self.nap.is_some() }
    }

    /// Ce qu'elle veut de ses planches de repos maintenant : celles qu'elle montre (allongée,
    /// endormie, en train de s'effacer ou de réapparaître allongée ; endormie ou se réveillant
    /// debout), et celles qu'elle voudrait, pour s'allonger ou s'endormir ([`WISH`]). L'app les
    /// charge, ou les garde ; les autres, elle peut les reprendre.
    pub fn wants(&self) -> Wants {
        let wished = |wish: Option<u64>| wish.is_some_and(|at| self.frame < at.saturating_add(WISH));
        let run_lying = match self.presence {
            Presence::Appearing(run) | Presence::Vanishing(run, _) => run.lying(),
            _ => false,
        };
        let lying = matches!(self.repose, Repose::Lying { .. } | Repose::Sleeping { .. })
            || matches!(self.seat, Seat::Leaving { lying: true, .. })
            || run_lying
            || wished(self.lie_wish);
        let sleeping =
            matches!(self.repose, Repose::Dozing { .. } | Repose::Waking { .. }) || wished(self.nap_wish);
        Wants { lying, sleeping }
    }

    /// Là où elle est posée, il y a la place pour elle allongée, ou plus (son bord, l'écran) : l'app
    /// le sait de sa dernière lecture des fenêtres, à dire avant chaque pas. Allongée, sans la
    /// place, elle se rassoit.
    pub fn set_room_to_lie(&mut self, room: bool) {
        self.room_to_lie = room;
    }

    /// Ce qu'il lui faut sur son bord pour s'y allonger (`perch::fits`), si elle peut s'allonger :
    /// de son côté (elle s'allonge du côté qu'elle avait assise), la place de l'autre côté de son
    /// point posé que celui de son côté ordinaire quand elle est tournée.
    pub fn lying_stature(&self) -> Option<Stature> {
        self.lie_offered(self.aspect).then(|| lying_stature_on(self.height, self.aspect))
    }

    /// Son repos (voir le module).
    pub fn rest(&self) -> Rest {
        match self.repose {
            Repose::Awake => Rest::Awake,
            Repose::Lying { .. } => Rest::Lying,
            Repose::Sleeping { .. } => Rest::Asleep { lying: true },
            Repose::Dozing { .. } => Rest::Asleep { lying: false },
            Repose::Waking { .. } => Rest::Waking,
        }
    }

    /// Allongée, endormie, ou en train de se réveiller : elle ne change pas de place d'elle-même.
    pub fn is_resting(&self) -> bool {
        self.repose != Repose::Awake
    }

    /// De la musique joue-t-elle (ce qu'a dit le dernier pas) ? L'app ne le dit que posée
    /// (`wants_music`) : debout, toujours faux.
    pub fn hears_music(&self) -> bool {
        self.music
    }

    /// Assise, libre, sans musique, et la place pour elle allongée : elle s'allonge sur son bord à
    /// l'image `frame` ([`Gesture::LieGlitch`], puis sa boucle allongée). Ses planches pas encore
    /// là, elle en a envie ([`Look::wants`]) et reste assise : rend `false`, comme quand elle ne
    /// le peut pas. Rend `true` si elle s'allonge.
    pub fn lie_down(&mut self, capri: &mut Capri, frame: u64) -> bool {
        if !self.lie_offered(self.aspect)
            || !self.room_to_lie
            || !self.is_sitting(capri)
            || !self.free(capri)
            || self.music
            || self.grooving
        {
            return false;
        }
        self.frame = self.frame.max(frame);
        if self.lie_masks().is_none() {
            self.lie_wish = Some(frame);
            return false;
        }
        self.lie_wish = None;
        self.repose = Repose::Lying { since: frame + Gesture::LieGlitch.frames() };
        self.act = Some((Gesture::LieGlitch, frame));
        true
    }

    /// Elle s'endort à l'image `frame` : allongée et libre (sa boucle de sommeil, par une coupe
    /// franche), ou debout, immobile et libre (son sommeil debout, son tour arrêté ; ses planches
    /// pas encore là, elle en a envie et reste éveillée). Jamais pendant qu'on se parle ; allongée,
    /// jamais sur la musique (debout, la musique ne change rien : l'app ne la lui dit que posée).
    /// Rend `true` si elle s'endort.
    pub fn doze(&mut self, capri: &mut Capri, frame: u64) -> bool {
        if !self.free(capri) || self.music {
            return false;
        }
        self.frame = self.frame.max(frame);
        if self.is_lying(capri) {
            self.repose = Repose::Sleeping { since: frame };
            return true;
        }
        if !self.offered.sleeping || !self.standing_still(capri) || capri.stance() != Stance::Floating {
            return false;
        }
        if self.nap.is_none() {
            self.nap_wish = Some(frame);
            return false;
        }
        self.nap_wish = None;
        capri.still(None);
        self.repose = Repose::Dozing { since: frame };
        true
    }

    /// Allongée (endormie : elle se réveille dans le même pas), elle se rassoit à l'image `frame`,
    /// là où elle était assise : l'éclat de sa pose assise s'il est là, sinon une coupe franche.
    /// Seulement si elle est là, et pendant aucun autre geste que son éclat allongée. Rend `true`
    /// si elle se rassoit.
    pub fn sit_up(&mut self, capri: &mut Capri, frame: u64) -> bool {
        let lying = matches!(self.repose, Repose::Lying { .. } | Repose::Sleeping { .. });
        let busy = self.act.is_some_and(|(gesture, _)| gesture != Gesture::LieGlitch);
        if !lying || busy || !self.is_here() || capri.seat().is_none() {
            return false;
        }
        self.frame = self.frame.max(frame);
        self.seated_again(frame);
        true
    }

    /// Elle est assise de nouveau, à l'image `frame`, sa boucle au dessin 0 (l'éclat de sa pose
    /// assise d'abord, s'il est là : il finit sur ce dessin).
    fn seated_again(&mut self, frame: u64) {
        self.repose = Repose::Awake;
        self.seat = Seat::Sitting { since: frame };
        self.act = self.can(Gesture::PerchGlitch).then_some((Gesture::PerchGlitch, frame));
    }

    /// Claude Code vient de finir son tour (dans la session principale), à l'image `frame` :
    /// debout et libre, elle sourit, pas plus d'une fois par [`CHEER_EVERY`] ; assise, ou son bonjour
    /// pas encore dit ([`Look::set_greeting_due`]), rien. Rend `true` si elle sourit.
    pub fn cheer(&mut self, capri: &mut Capri, frame: u64) -> bool {
        if self.greeting_due || self.cheered.is_some_and(|at| frame < at.saturating_add(CHEER_EVERY)) {
            return false;
        }
        let cheered = self.begin(capri, Gesture::Grin, frame);
        if cheered {
            self.cheered = Some(frame);
        }
        cheered
    }

    /// Une commande de Claude Code vient d'échouer (dans la session principale, et pas parce que
    /// l'utilisateur l'a interrompue : `capri_claude`), à l'image `frame` : elle encaisse, un glitch
    /// passe sur son dessin du moment ([`Gesture::Jolt`], `glitch::HIT`, une demi-seconde), là où il
    /// est, sans qu'elle disparaisse ni change de place, sans rien arrêter dessous. Seulement libre
    /// (là, aucun geste en cours, on ne se parle pas, ni tenue ni lancée, ni en marche), éveillée dans
    /// l'une de ses poses (debout, assise, allongée, guettant sortie tout entière), son bonjour dit
    /// s'il y en avait un, et pas plus d'une fois par [`JOLT_EVERY`]. Jamais cachée, en chemin ou en
    /// glissade, pendant une intro, ni endormie : une erreur ne la réveille pas. À force nulle
    /// ([`Look::set_jolt_strength`]), rien. Rend `true` s'il se joue.
    pub fn jolt(&mut self, capri: &mut Capri, frame: u64) -> bool {
        if self.greeting_due || self.jolted.is_some_and(|at| frame < at.saturating_add(JOLT_EVERY)) {
            return false;
        }
        let jolted = self.begin(capri, Gesture::Jolt, frame);
        if jolted {
            self.jolted = Some(frame);
        }
        jolted
    }

    /// Pourquoi [`Look::jolt`] refuserait, à l'image `frame`, d'après les seuls états de son dessin :
    /// `None` exactement quand il jouerait. Rien n'est changé : c'est pour le journal (une commande
    /// a échoué et elle n'encaisse pas). Les conditions sont celles de `jolt` et de `begin`, dans un
    /// ordre choisi pour dire la plus parlante d'abord ; un essai vérifie qu'elles ne s'écartent pas.
    pub fn unjolted(&self, capri: &Capri, frame: u64) -> Option<Unjolted> {
        let why = if self.greeting_due {
            Unjolted::Greeting
        } else if self.jolted.is_some_and(|at| frame < at.saturating_add(JOLT_EVERY)) {
            Unjolted::TooSoon
        } else if !self.can(Gesture::Jolt) {
            Unjolted::Off
        } else if let Some(absence) = self.absence() {
            // exactement quand elle n'est pas là (`is_here` faux)
            Unjolted::Away(absence)
        } else if carried(capri) {
            Unjolted::Carried
        } else if self.talking || self.conversing {
            Unjolted::Talking
        } else if self.act.is_some() {
            Unjolted::Gesture
        } else if capri.is_walking() {
            Unjolted::Walking
        } else if self.awake(capri) {
            return None;
        } else if !matches!(self.repose, Repose::Awake | Repose::Lying { .. }) {
            Unjolted::Asleep
        } else {
            Unjolted::Unposed
        };
        Some(why)
    }

    /// Assise et libre, sans musique, son bonjour dit s'il y en avait un : un éclat, à l'image
    /// `frame` (sa vie le lui fait faire de temps en temps, voir `roam`). Rend `true` s'il se joue.
    pub fn fidget(&mut self, capri: &mut Capri, frame: u64) -> bool {
        !self.greeting_due && !self.music && !self.grooving && self.begin(capri, Gesture::PerchGlitch, frame)
    }

    /// On la caresse, à l'image `frame` : le curseur est allé et venu sur ses cheveux, sans bouton
    /// enfoncé (`crate::caress::Strokes` le reconnaît, [`Look::on_hair`] dit où sont ses cheveux).
    /// Compte toujours comme une attention, comme un clic ([`Look::take_attention`]), mais ne la
    /// réveille jamais. Elle réagit seulement libre (là, aucun geste en cours, on ne se parle pas, ni
    /// tenue ni lancée, ni en marche), éveillée, son bonjour dit s'il y en avait un, et pas plus d'une
    /// fois par [`CARESS_EVERY`] : debout, elle sourit ([`Gesture::Grin`]) ; assise, sans musique,
    /// elle ferme les yeux un moment ([`Gesture::PerchEyesShut`]) ; allongée, de même
    /// ([`Gesture::LieEyesShut`]). Rien endormie (elle dort), cachée, en chemin, en glissade, guettant
    /// (elle n'y a pas de geste), pendant une intro. Rend le geste joué.
    pub fn caress(&mut self, capri: &mut Capri, frame: u64) -> Option<Gesture> {
        self.frame = self.frame.max(frame);
        // on s'occupe d'elle, comme un clic : sa vie le voit (`roam`), mais elle ne se réveille pas
        self.attended = true;
        if self.greeting_due || self.caressed.is_some_and(|at| frame < at.saturating_add(CARESS_EVERY)) {
            return None;
        }
        let gesture = if self.is_lying(capri) {
            Gesture::LieEyesShut
        } else if self.is_sitting(capri) {
            // en musique, elle se balance déjà les yeux fermés
            if self.music || self.grooving {
                return None;
            }
            Gesture::PerchEyesShut
        } else {
            Gesture::Grin
        };
        if !gesture.shuts_her_eyes() {
            let played = self.begin(capri, gesture, frame);
            if played {
                self.caressed = Some(frame);
                self.reacted = Some(gesture);
            }
            return played.then_some(gesture);
        }
        // assise ou allongée : ses yeux se fermeront sans saut de dessin, au prochain passage de sa
        // boucle par le début de son clignement (2,5 s au plus) ; la caresse compte dès maintenant
        let since = self.loop_since(gesture)?;
        if !self.can(gesture) || !self.free(capri) || self.shut_due.is_some() {
            return None;
        }
        self.shut_due = Some(ShutDue { gesture, start: next_blink_start(since, frame), since });
        self.caressed = Some(frame);
        Some(gesture)
    }

    /// Le début de sa boucle (son dessin 0), assise pour `Gesture::PerchEyesShut`, allongée pour
    /// `Gesture::LieEyesShut` : `None` si elle n'y est pas.
    fn loop_since(&self, gesture: Gesture) -> Option<u64> {
        match (gesture, self.seat, self.repose) {
            (Gesture::PerchEyesShut, Seat::Sitting { since }, Repose::Awake) => Some(since),
            (Gesture::LieEyesShut, Seat::Sitting { .. }, Repose::Lying { since }) => Some(since),
            _ => None,
        }
    }

    /// Ses yeux fermés à venir (caressée) : lesquels, et à quelle image.
    pub fn eyes_shut_due(&self) -> Option<(Gesture, u64)> {
        self.shut_due.map(|due| (due.gesture, due.start))
    }

    /// Un pas de ses yeux fermés à venir, dans `update` : ils commencent à leur image, sans saut ; ou
    /// ils n'ont plus lieu, si quelque chose l'en empêche d'ici là (un autre geste, une prise, on se
    /// parle, cachée ou en chemin, elle s'allonge ou se rassoit, la musique, assise).
    fn shut_step(&mut self, capri: &mut Capri, frame: u64, talking: bool) {
        let Some(due) = self.shut_due else { return };
        let posed = match due.gesture {
            Gesture::PerchEyesShut => self.is_sitting(capri) && !self.music && !self.grooving,
            _ => self.is_lying(capri),
        };
        let kept = posed
            && self.loop_since(due.gesture) == Some(due.since)
            && self.act.is_none()
            && !talking
            && self.free(capri)
            && self.can(due.gesture);
        if !kept {
            self.shut_due = None;
            return;
        }
        if frame >= due.start.saturating_add(due.gesture.frames()) {
            // son image passée depuis longtemps (pas de pas entre-temps) : au prochain passage
            self.shut_due = Some(ShutDue { start: next_blink_start(due.since, frame), ..due });
        } else if frame >= due.start {
            // à son image (ou juste après : il est déjà où il en serait), sans saut
            self.shut_due = None;
            if self.begin(capri, due.gesture, due.start) {
                self.reacted = Some(due.gesture);
            }
        }
    }

    /// Ce qu'elle a commencé à jouer pour une caresse depuis le dernier appel, s'il y a quelque chose :
    /// la ligne du journal (`crate::caress::journal`). Rendu une seule fois.
    pub fn take_reacted(&mut self) -> Option<Gesture> {
        self.reacted.take()
    }

    /// Sa vitesse de marche, en pixels par seconde, si elle sait marcher (sa planche est là).
    pub fn walk_speed(&self) -> Option<f32> {
        self.has_move(life::Strip::Walk).then(|| life::walk_speed(self.height))
    }

    /// Elle marche jusqu'à ce que ses pieds soient en x = `to`, à partir de l'image `frame` :
    /// seulement debout, libre, en flottant, et si elle sait marcher. Son tour s'arrête le temps de
    /// la marche. Rend `false` sinon, et rien ne change.
    pub fn walk(&mut self, capri: &mut Capri, frame: u64, to: f32) -> bool {
        let Some(speed) = self.walk_speed() else { return false };
        if !self.free(capri)
            || capri.stance() != Stance::Floating
            || !matches!(self.seat, Seat::Standing)
            || self.repose != Repose::Awake
        {
            return false;
        }
        if !capri.walk_to(to, speed) {
            return false;
        }
        self.frame = self.frame.max(frame);
        capri.still(None);
        self.walking = Some(frame);
        true
    }

    /// Marche-t-elle ?
    pub fn is_walking(&self, capri: &Capri) -> bool {
        self.walking.is_some() && capri.is_walking()
    }

    /// Elle s'arrête de marcher là où elle est, et reprend sa boucle (on lui parle). Sans effet si
    /// elle ne marche pas.
    pub fn halt(&mut self, capri: &mut Capri) {
        if self.walking.take().is_some() {
            capri.halt();
            if !capri.is_held() {
                capri.unstill();
            }
        }
    }

    /// Tenue ou lancée, avec sa planche en l'air : elle pend.
    pub fn is_dangling(&self, capri: &Capri) -> bool {
        carried(capri) && self.has_move(life::Strip::Dangle) && self.is_here()
    }

    /// Tenue ou lancée, avec sa planche en l'air : là où est dessiné le point par où on la tient
    /// ([`life::GRIP`]), qui doit être sous le curseur quand on la tient.
    pub fn grip(&self, capri: &Capri) -> Option<Vec2> {
        if !self.is_dangling(capri) {
            return None;
        }
        let rect = life::over_stand(capri.pose().rect);
        Some(
            rect.min
                + Vec2::new(
                    life::GRIP.0 * rect.size.x / life::CELL_WIDTH as f32,
                    life::GRIP.1 * rect.size.y / sheets::CELL_HEIGHT as f32,
                ),
        )
    }

    /// Sa hauteur debout a changé (sa taille, ou la densité de l'écran).
    pub fn set_height(&mut self, height: f32) {
        self.height = height;
    }

    /// La taille à l'écran de son image debout (une case de sa boucle, ou son dessin d'avant),
    /// pour qu'elle mesure sa hauteur debout.
    pub fn standing_size(&self) -> Vec2 {
        if self.has_stand() {
            return stand::cell_size(self.height);
        }
        let (width, height) = self.wardrobe.cutout.size();
        Vec2::new(width as f32 * self.height / height.max(1) as f32, self.height)
    }

    /// Où sont ses pieds dans son image debout (coordonnées normalisées).
    pub fn standing_feet(&self) -> Vec2 {
        if self.has_stand() { stand::feet_uv() } else { self.wardrobe.cutout.feet() }
    }

    /// Combien d'images dure son départ d'un bord (voir `Capri::set_leave_frames`) : le temps de
    /// s'effacer, si elle a une pose assise.
    pub fn leave_frames(&self) -> u64 {
        if self.has_perch() { self.sheets.leaving.len() } else { 0 }
    }

    /// Ce qu'il lui faut sur un bord pour s'y poser, ou y rester : assise, sa ligne d'assise sur
    /// le bord, la place de ses cheveux au-dessus et de ses jambes en dessous, et ce qui repose sur
    /// le bord (de sa main à son genou) ; sans planches assises, debout, comme avant.
    pub fn stature(&self) -> Stature {
        if !self.has_perch() {
            return self.stature_standing();
        }
        // sur son bord, de son côté ; ailleurs, celui qu'elle prendrait sur un bord là où elle est
        match (self.seat, self.perch_side()) {
            (Seat::Arriving { .. } | Seat::Sitting { .. }, Some(aspect)) if !self.is_traveling() => {
                seated_stature_on(self.height, aspect)
            }
            _ => self.here.unwrap_or_else(|| self.needs_on(self.aspect)),
        }
    }

    /// Ce qu'il lui faut sur le côté d'une fenêtre pour y guetter ([`lurking_stature`]), si elle le
    /// peut : seulement avec ses planches debout, les seules qu'elle montre là.
    pub fn lurk_stature(&self) -> Option<LurkStature> {
        self.has_stand().then(|| lurking_stature(self.height))
    }

    /// Guettant, comment son image se place ([`lurk_fit`]), si elle peut guetter (ses planches
    /// debout là).
    pub fn lurk_fit(&self) -> Option<LurkFit> {
        self.has_stand().then(lurk_fit)
    }

    /// Posée, avec ses planches assises : c'est alors seulement que la musique peut la faire se
    /// balancer.
    pub fn wants_music(&self, capri: &Capri) -> bool {
        self.has_perch() && capri.perched().is_some()
    }

    /// Se balance-t-elle en ce moment ?
    pub fn is_grooving(&self) -> bool {
        self.grooving
            && matches!(self.seat, Seat::Sitting { .. })
            && !self.talking
            && self.is_here()
            && self.act.is_none()
            && self.repose == Repose::Awake
    }

    /// À chaque pas, après celui de Capri et le suivi de sa fenêtre : l'image d'animation
    /// `frame`, si elle parle, et si de la musique joue. Son geste finit ou s'arrête ici, et, lâchée
    /// debout après avoir été tenue ou lancée, elle se relève.
    pub fn update(&mut self, capri: &mut Capri, frame: u64, talking: bool, music: bool) {
        let previous = std::mem::replace(&mut self.frame, frame);
        self.talking = talking;
        self.music = music;
        let seat = capri.seat().filter(|_| self.can_sit());
        let (arrive, leave) = (self.sheets.arriving.len(), self.sheets.leaving.len());
        // allongée (ses planches là), elle s'efface de son bord allongée
        let lying = matches!(self.repose, Repose::Lying { .. } | Repose::Sleeping { .. })
            && self.lie_masks().is_some();
        let landed = matches!((self.seat, seat), (Seat::Standing | Seat::Leaving { .. }, Some(_)));
        self.seat = match (self.seat, seat) {
            // on l'attrape : debout tout de suite, sans s'effacer
            (_, None) if capri.is_held() => Seat::Standing,
            (Seat::Standing | Seat::Leaving { .. }, Some(_)) => Seat::Arriving { since: frame },
            (Seat::Arriving { since }, Some(_)) if frame >= since + arrive => {
                Seat::Sitting { since: since + arrive }
            }
            (Seat::Arriving { .. } | Seat::Sitting { .. }, None) => match self.last_seat {
                Some(at) => Seat::Leaving { since: frame, at, lying },
                None => Seat::Standing,
            },
            (Seat::Leaving { since, .. }, None) if frame >= since + leave => Seat::Standing,
            (unchanged, _) => unchanged,
        };
        if seat.is_some() {
            self.last_seat = seat;
        }
        // elle se pose sur un bord (lâchée, au bout d'un lancer) : elle y prend son côté, avant que son
        // arrivée ne se montre ; tenue, le côté qu'elle prendrait là où elle est, pour que ses planches
        // assises de ce côté soient prêtes
        if landed {
            self.take_place(capri);
        } else if carried(capri) {
            self.heading = Some(inward(capri.feet().x, capri.bounds(), self.aspect));
        }
        // apparaître ou s'effacer : jusqu'au bout de la suite, sauf si on l'attrape pendant
        // qu'elle apparaît, ou si elle n'est plus là où elle apparaissait (posée, ou plus posée)
        self.presence = match self.presence {
            Presence::Appearing(_) if capri.is_held() => Presence::Here,
            // sortie de derrière sa fenêtre : là ; ou elle ne guette plus (son côté parti), et elle
            // est là, debout
            Presence::Appearing(run) if run.clip == Clip::Slide => match capri.lurk_out() {
                Some(out) if out < 1.0 => Presence::Appearing(run),
                _ => Presence::Here,
            },
            // attrapée pendant qu'elle se retirait pour changer de place : là, tenue (elle n'ira pas
            // plus loin)
            Presence::Vanishing(run, Exit::Trip(_)) if run.clip == Clip::Slide && capri.is_held() => {
                Presence::Here
            }
            // retirée derrière sa fenêtre, rien ne se voit d'elle : partie ; son côté parti en
            // chemin, debout, elle s'efface comme d'habitude (pour changer de place : dans un glitch)
            Presence::Vanishing(run, exit) if run.clip == Clip::Slide => match capri.lurk_out() {
                Some(out) if out > 0.0 => Presence::Vanishing(run, exit),
                Some(_) => Presence::Gone(Some(run), exit),
                None if matches!(exit, Exit::Trip(_)) => {
                    let cutout = Picture { drawing: Drawing::Cutout, ..self.standing(capri) };
                    let (run, way) = self.departure(capri, &cutout, Way::Glitch, frame);
                    match run {
                        Some(run) => Presence::Vanishing(run, Exit::Trip(way)),
                        None => Presence::Gone(None, Exit::Trip(way)),
                    }
                }
                None => match self.leaving(capri, Drawing::Cutout, frame) {
                    Some(run) => Presence::Vanishing(run, exit),
                    None => Presence::Gone(None, exit),
                },
            },
            Presence::Appearing(run) if run.seat().is_some() != seat.is_some() => Presence::Here,
            Presence::Appearing(run) if run.left(frame) == 0 => Presence::Here,
            Presence::Vanishing(run, exit) if run.left(frame) == 0 => Presence::Gone(Some(run), exit),
            Presence::Entering(entrance) => self.on_stage(capri, entrance, frame),
            unchanged => unchanged,
        };
        self.resting(capri, frame, talking);
        self.gestures(capri, frame, talking);
        // debout et tournée, elle parle : elle revient à son côté ordinaire (sa seule bouche), et y
        // reste jusqu'à sa prochaine place ; guettant, elle y est déjà
        if talking
            && self.stands_turned
            && self.aspect == Aspect::Turned
            && matches!(self.seat, Seat::Standing)
        {
            self.set_aspect(Aspect::Ordinary, SideWhy::Talk);
        }
        // la musique se prend et se quitte au début d'un tour de sa boucle ; en parlant, elle ne
        // se balance pas, et n'y revient qu'au tour suivant ; allongée, elle ne se balance pas
        match self.seat {
            Seat::Sitting { .. } if talking || self.repose != Repose::Awake => self.grooving = false,
            Seat::Sitting { since } => {
                let tour = |f: u64| f.saturating_sub(since) / TOUR;
                if previous < since || tour(frame) != tour(previous) {
                    self.grooving = music;
                }
            }
            _ => self.grooving = false,
        }
        // son balancement, pour son corps : il commence et cesse avec son dessin ; ses silhouettes, qui
        // bornent son inclinaison ; et, arrivant ou s'effaçant (toujours droite), plus rien de son élan
        let drawing = self.drawn(capri).drawing;
        capri.set_swaying(self.sways(capri, drawing));
        // ses silhouettes : de son côté debout ; ses planches de vie, qui n'ont qu'un côté, toujours
        // autour de sa hanche ordinaire. Et le côté qu'elle prendrait sur un bord là où elle est
        let side = match drawing {
            Drawing::Life(_) => Aspect::Ordinary.index(),
            _ => self.stand_side(capri).index(),
        };
        self.shown_build = side;
        capri.set_build_from(self.build_ids[side], &self.builds[side]);
        self.here = self.has_perch().then(|| self.stature_here(capri));
        if matches!(drawing, Drawing::Life(cell) if matches!(cell.strip, life::Strip::Arrive | life::Strip::Leave))
        {
            capri.straighten();
        }
    }

    /// Se balance-t-elle ? Debout en flottant, éveillée (ni endormie ni en train de se réveiller),
    /// hors d'une intro qu'elle joue, ni en train de se matérialiser ou de s'effacer (ses planches
    /// `arrive` et `leave` : au lancement, la fin de ses intros, cachée ou montrée), et dessinée
    /// debout : sa boucle, son dessin d'avant, ses gestes debout (son tour arrêté : son balancement
    /// s'y fige avec son flottement, et reprend où il était), le glitch d'un trajet sur son dessin du
    /// moment. Jamais assise, allongée, guettant, tenue, lancée, en marche, ni sur un dessin qui ne
    /// penche pas ([`Look::leans`]).
    fn sways(&self, capri: &Capri, drawing: Drawing) -> bool {
        let appearing = matches!(
            self.presence,
            Presence::Appearing(run) | Presence::Vanishing(run, _) | Presence::Gone(Some(run), _)
                if matches!(run.clip, Clip::Arrive | Clip::Leave)
        );
        capri.stance() == Stance::Floating
            && self.repose == Repose::Awake
            && !appearing
            && !matches!(self.presence, Presence::Entering(_))
            && Self::leans(drawing)
    }

    /// Sa hanche et les silhouettes de ses dessins qui peuvent pencher ([`build_of`]), pour son corps
    /// (`Capri::set_build`) : au lancement, et à chaque pas ([`Look::update`]).
    pub fn build(&self) -> Build {
        self.builds[self.shown_build]
    }

    /// La silhouette de ce dessin, parmi celles qui bornent son inclinaison ([`Look::build`]) : son
    /// dessin debout ou son dessin d'avant, sa planche en l'air, celle où elle se relève, son sourire ;
    /// `None` pour un dessin qui ne penche jamais ([`Look::leans`]), ou dont la planche manque.
    pub fn shape_for(&self, drawing: Drawing) -> Option<Shape> {
        self.shape_on(drawing, Aspect::Ordinary)
    }

    /// [`Look::shape_for`], de son côté `aspect` (sa silhouette debout de ce côté ; ses planches de
    /// vie n'en ont qu'un).
    pub fn shape_on(&self, drawing: Drawing, aspect: Aspect) -> Option<Shape> {
        let index = match drawing {
            Drawing::Stand(_) | Drawing::Cutout => 0,
            Drawing::Life(cell) => match cell.strip {
                life::Strip::Dangle => 1,
                life::Strip::Glitch => 2,
                life::Strip::Grin => 3,
                _ => return None,
            },
            Drawing::Perch(_) | Drawing::Lie(_) | Drawing::Gather(_) => return None,
        };
        self.builds[aspect.index()].shapes[index]
    }

    /// Ce dessin penche-t-il avec elle ? Debout (sa boucle, ses clignements, sa bouche, son dessin
    /// d'avant), en l'air, se relevant, souriant ; pas en arrivant ni en s'effaçant, en marchant, en
    /// dormant debout ou en s'y réveillant, ni hors de ses dessins debout.
    pub fn leans(drawing: Drawing) -> bool {
        match drawing {
            Drawing::Stand(_) | Drawing::Cutout => true,
            Drawing::Life(cell) => {
                matches!(cell.strip, life::Strip::Dangle | life::Strip::Glitch | life::Strip::Grin)
            }
            Drawing::Perch(_) | Drawing::Lie(_) | Drawing::Gather(_) => false,
        }
    }

    /// Un pas de son repos, dans `update` : ce qui la réveille, ou la fait se rasseoir.
    fn resting(&mut self, capri: &mut Capri, frame: u64, talking: bool) {
        let disturbed = talking || self.conversing;
        let carried = carried(capri);
        // en train de réapparaître allongée (elle revient sur ses pas), elle l'est encore ; assise
        // (`self.seat`, revu plus haut dans `update`), elle est posée, et donc ni tenue ni lancée
        let on_ledge = matches!(self.seat, Seat::Sitting { .. }) && !self.is_away();
        let standing = matches!(self.seat, Seat::Standing)
            && capri.stance() == Stance::Floating
            && !self.is_away()
            && !carried;
        let asleep = matches!(self.repose, Repose::Sleeping { .. });
        match self.repose {
            Repose::Awake => {}
            // attrapée (on s'occupe d'elle : `roam` le voit), cachée de nouveau pendant qu'elle
            // réapparaissait allongée (un geste aussi), ou plus posée sur son bord (elle s'en efface
            // allongée, `Seat::Leaving`) : elle n'est plus allongée
            Repose::Lying { .. } | Repose::Sleeping { .. } if !on_ledge => {
                if !carried && !self.is_away() {
                    self.unsettled = Some((Unsettled::LedgeGone, asleep));
                }
                self.repose = Repose::Awake;
            }
            // ses planches reprises, ou plus la place pour elle allongée : elle se rassoit, une fois
            // là (en train de réapparaître allongée, elle finit d'abord : sa boucle assise repart
            // alors de son début)
            Repose::Lying { .. } | Repose::Sleeping { .. }
                if (self.lie_masks().is_none() || !self.room_to_lie) && self.is_here() =>
            {
                let why = if self.lie_masks().is_none() { Unsettled::Undressed } else { Unsettled::NoRoom };
                self.unsettled = Some((why, asleep));
                self.seated_again(frame);
            }
            // on lui parle : elle se réveille, allongée
            Repose::Sleeping { .. } if disturbed => self.repose = Repose::Lying { since: frame },
            // attrapée (son tour a déjà repris), plus debout immobile, ou ses planches reprises
            Repose::Dozing { .. } | Repose::Waking { .. } if !standing || self.nap.is_none() => {
                if !carried {
                    capri.unstill();
                }
                self.repose = Repose::Awake;
            }
            // on lui parle : elle se réveille, debout
            Repose::Dozing { .. } if disturbed => {
                self.rouse(capri, frame);
            }
            Repose::Waking { since } if frame >= since + self.sheets.wake.len() => {
                self.repose = Repose::Awake
            }
            Repose::Lying { .. }
            | Repose::Sleeping { .. }
            | Repose::Dozing { .. }
            | Repose::Waking { .. } => {}
        }
    }

    /// Un pas de ses gestes, dans `update` : tenue ou lancée, depuis quand ; sa marche finie ; le
    /// geste en cours fini ou interrompu (une prise, on se parle, elle n'est plus là, ou plus dans
    /// la pose du geste) ; lâchée debout, elle se relève.
    fn gestures(&mut self, capri: &mut Capri, frame: u64, talking: bool) {
        let carried = carried(capri);
        let released = match (self.carried, carried) {
            (None, true) => {
                self.carried = Some(frame);
                false
            }
            (Some(_), false) => {
                self.carried = None;
                true
            }
            _ => false,
        };
        // arrivée, arrêtée au bord de l'écran, attrapée : sa marche est finie, et son tour reprend
        if self.walking.is_some() && !capri.is_walking() {
            self.walking = None;
            if self.is_here() && !carried {
                capri.unstill();
            }
            // au bout de sa marche : sa place
            if !carried {
                self.take_place(capri);
            }
        }
        // lâchée, ou au bout d'un lancer, ailleurs que sur un bord (posée, elle l'a pris en s'y posant) :
        // sa place
        if released && matches!(self.seat, Seat::Standing) {
            self.take_place(capri);
        }
        if let Some((gesture, since)) = self.act {
            let end = since.saturating_add(gesture.frames());
            let sitting = matches!(self.seat, Seat::Sitting { .. });
            let lying = sitting && matches!(self.repose, Repose::Lying { .. });
            let posed = match gesture {
                Gesture::PerchGlitch | Gesture::PerchEyesShut => sitting && self.repose == Repose::Awake,
                Gesture::LieGlitch | Gesture::LieEyesShut => lying,
                Gesture::Rise | Gesture::Grin => matches!(self.seat, Seat::Standing),
                Gesture::Jolt => self.awake(capri),
            };
            let cut = carried || talking || self.conversing || !self.is_here() || !posed;
            if cut || frame >= end {
                self.act = None;
                // ses yeux rouverts, sa boucle reprend au dessin qui suit son clignement, là où il
                // finit : elle était figée le temps de la tenue (`EYES_SHUT`), et reprend dans le même
                // tour, sans saut (coupés plus tôt, une coupe franche vers ce dessin)
                let blink = u64::from(sheets::AFTER_BLINK - sheets::BLINK_FROM);
                let reopened =
                    |loop_since: u64| (loop_since + (end.min(frame) - since)).saturating_sub(blink);
                if gesture.overlays() {
                    // rien ne s'était arrêté dessous : sa boucle, son tour continuent
                } else if let (Gesture::LieEyesShut, true, Repose::Lying { since: loop_since }) =
                    (gesture, lying, self.repose)
                {
                    self.repose = Repose::Lying { since: reopened(loop_since) };
                } else if let (Gesture::PerchEyesShut, Seat::Sitting { since: loop_since }, Repose::Awake) =
                    (gesture, self.seat, self.repose)
                {
                    self.seat = Seat::Sitting { since: reopened(loop_since) };
                } else if gesture == Gesture::LieGlitch && lying {
                    // sa boucle allongée repart de son dessin 0, sur lequel l'éclat finit
                    self.repose = Repose::Lying { since: end.min(frame) };
                } else if gesture.seated() && sitting && self.repose == Repose::Awake {
                    // sa boucle repart de son dessin 0, sur lequel l'éclat finit
                    self.seat = Seat::Sitting { since: end.min(frame) };
                } else if !gesture.seated() && cut && !carried && self.is_here() {
                    // fini plus tôt : son tour reprend tout de suite (une prise l'a déjà repris)
                    capri.unstill();
                }
            }
        }
        if released && capri.stance() == Stance::Floating && self.act.is_none() {
            self.begin(capri, Gesture::Rise, frame);
        }
        self.shut_step(capri, frame, talking);
    }

    /// Les images d'animation où son dessin peut changer, pour que la boucle se réveille au repos
    /// exactement à leur début (`crate::pace::rest_wake`) : endormie (allongée ou debout, ses
    /// planches là, rien d'autre en cours), seulement au début de chaque dessin de son sommeil ;
    /// sinon, à chaque image (ses boucles montrent un dessin par image).
    pub fn changes(&self) -> Changes {
        let busy = self.act.is_some() || self.walking.is_some() || !matches!(self.presence, Presence::Here);
        match self.repose {
            Repose::Sleeping { since } if self.lie_masks().is_some() && !busy => {
                Changes { since, every: u64::from(lie::SLEEP_HOLD) }
            }
            Repose::Dozing { since } if self.nap.is_some() && !busy => {
                Changes { since, every: u64::from(life::SLEEP_HOLD) }
            }
            _ => Changes::EVERY_FRAME,
        }
    }

    /// Ce qu'on dessine maintenant : son dessin, et le glitch d'une erreur s'il passe sur elle.
    pub fn picture(&self, capri: &Capri) -> Picture {
        let picture = self.drawn(capri);
        let picture = Picture { tilt: self.tilted(capri, &picture), ..picture };
        match self.jolting(capri) {
            Some(jolt) => Picture { mouth: None, jolt: Some(jolt), ..picture },
            None => picture,
        }
    }

    /// Penchée avec son élan, dessinée `picture` (son dessin du moment, sans élan) : un dessin qui penche
    /// ([`Look::leans`]), pas guettant, ce que son corps penche (`Capri::tilt`), borné par ses
    /// silhouettes ([`Look::build`], que son corps reçoit à chaque pas) ; sinon droite.
    fn tilted(&self, capri: &Capri, picture: &Picture) -> Option<Tilt> {
        if !Self::leans(picture.drawing) || picture.lean.is_some() {
            return None;
        }
        capri.tilt()
    }

    /// Le glitch d'une erreur qui passe sur elle maintenant ([`Look::jolt`]) : le dessin de
    /// `glitch::HIT` où il en est, tenu `JOLT_HOLD` ; seulement là, ni tenue ni lancée (au pas
    /// suivant, il est coupé).
    fn jolting(&self, capri: &Capri) -> Option<Jolt> {
        let Some((Gesture::Jolt, since)) = self.act else { return None };
        if !self.is_here() || carried(capri) {
            return None;
        }
        let at = self.frame.saturating_sub(since) / u64::from(glitch::JOLT_HOLD);
        Some(Jolt {
            drawing: at.min(u64::from(glitch::HIT.len().saturating_sub(1))) as u32,
            seed: self.seed ^ JOLT_SEED ^ since.wrapping_mul(0x9e37_79b9_7f4a_7c15),
            strength: self.jolt,
        })
    }

    /// Son dessin maintenant, sans le glitch d'une erreur.
    fn drawn(&self, capri: &Capri) -> Picture {
        let frame = self.frame;
        match self.presence {
            // une intro qu'elle joue (tenue, elle pend, plus bas)
            Presence::Entering(entrance) if !capri.is_held() => {
                return self.on_stage_picture(capri, entrance);
            }
            // tenue, elle est debout tout de suite
            Presence::Appearing(run) if !capri.is_held() => return self.played(capri, run),
            Presence::Vanishing(run, _) | Presence::Gone(Some(run), _) => return self.played(capri, run),
            _ => {}
        }
        // tenue ou lancée : elle pend, tenue par sa mèche
        if carried(capri) && self.has_move(life::Strip::Dangle) {
            let since = self.carried.unwrap_or(frame);
            return self.alive(capri, self.sheets.dangle.at(frame.saturating_sub(since)));
        }
        if !capri.is_held() {
            let at = capri.seat().or(self.last_seat);
            match (self.seat, at) {
                (Seat::Arriving { since }, Some(at)) => {
                    let cell = at_most(&self.sheets.arriving, frame.saturating_sub(since));
                    return self.seated(at, cell);
                }
                (Seat::Sitting { since }, Some(at)) => {
                    if let Some(picture) = self.lying_picture(at) {
                        return picture;
                    }
                    if let Some((Gesture::PerchGlitch, start)) = self.act {
                        let cell = at_most(&self.sheets.perch_glitch, frame.saturating_sub(start));
                        return self.seated(at, cell);
                    }
                    if let Some((Gesture::PerchEyesShut, start)) = self.act {
                        let cell = at_most(&self.sheets.perch_shut, frame.saturating_sub(start));
                        return self.seated(at, cell);
                    }
                    let f = frame.saturating_sub(since);
                    let sheet = if self.talking {
                        &self.sheets.talking
                    } else if self.grooving {
                        &self.sheets.music
                    } else {
                        self.sitting_loop(f / TOUR)
                    };
                    return self.seated(at, sheet.at(f));
                }
                (Seat::Leaving { since, at, lying: true }, _) if self.lie_masks().is_some() => {
                    return self.lain(at, at_most(&self.sheets.lying_leave, frame.saturating_sub(since)));
                }
                (Seat::Leaving { since, at, .. }, _) => {
                    return self.seated(at, at_most(&self.sheets.leaving, frame.saturating_sub(since)));
                }
                _ => {}
            }
        }
        self.standing(capri)
    }

    /// Sa boucle assise au tour n° `tour`, ni parlante ni en musique : ses clignements aux tours de
    /// [`BLINKS`] (la variante glitchée à son tour, si elle est là).
    fn sitting_loop(&self, tour: u64) -> &Sheet<sheets::Cell> {
        if blinks_glitchy(tour) && self.wardrobe.moves.perch_blink_glitch {
            &self.sheets.sitting_glitchy
        } else if blinks(tour) {
            &self.sheets.sitting_blink
        } else {
            &self.sheets.sitting
        }
    }

    /// Allongée sur son bord en `at` (ses planches là) : son éclat, sa boucle (parlante, ou ses
    /// clignements aux tours de [`BLINKS`]), ou son sommeil. `None` si elle n'est pas allongée.
    fn lying_picture(&self, at: Vec2) -> Option<Picture> {
        let frame = self.frame;
        self.lie_masks()?;
        match self.repose {
            Repose::Lying { since } => {
                if let Some((Gesture::LieGlitch, start)) = self.act {
                    return Some(
                        self.lain(at, at_most(&self.sheets.lying_glitch, frame.saturating_sub(start))),
                    );
                }
                if let Some((Gesture::LieEyesShut, start)) = self.act {
                    // tenu à son dessin le plus fermé de son côté
                    let shut = match self.aspect {
                        Aspect::Ordinary => &self.sheets.lying_shut,
                        Aspect::Turned => &self.sheets.lying_shut_turned,
                    };
                    return Some(self.lain(at, at_most(shut, frame.saturating_sub(start))));
                }
                let f = frame.saturating_sub(since);
                let sheet = if self.talking {
                    &self.sheets.lying_talk
                } else if blinks(f / TOUR) {
                    &self.sheets.lying_blink
                } else {
                    &self.sheets.lying
                };
                Some(self.lain(at, sheet.at(f)))
            }
            Repose::Sleeping { since } => {
                Some(self.lain(at, self.sheets.lying_asleep.at(frame.saturating_sub(since))))
            }
            Repose::Awake | Repose::Dozing { .. } | Repose::Waking { .. } => None,
        }
    }

    /// Est-elle dessinée sur son bord (en train d'y arriver, assise, allongée, ou de s'effacer) ?
    pub fn is_seated(&self, capri: &Capri) -> bool {
        matches!(self.drawn(capri).drawing, Drawing::Perch(_) | Drawing::Lie(_))
    }

    /// Le curseur est-il sur elle ? Au pixel près, d'après le masque de la pose dessinée (avec
    /// une petite marge pour attraper ses membres fins). Jamais quand elle s'efface ; guettant, aussi
    /// pendant qu'elle se retire derrière son bord pour changer de place ([`Look::is_retreating`]).
    pub fn is_over(&self, capri: &Capri, cursor: Vec2) -> bool {
        if !self.catchable() {
            return false;
        }
        let picture = self.picture(capri);
        let cutout = &self.wardrobe.cutout;
        // de son côté : les masques faits de ses planches de ce côté
        let turned = picture.aspect == Aspect::Turned;
        let mask = match picture.drawing {
            Drawing::Cutout => cutout,
            Drawing::Stand(_) if turned => match &self.stand_turned {
                Some(mask) => mask,
                None => return false,
            },
            Drawing::Stand(_) => self.wardrobe.stand.as_ref().unwrap_or(cutout),
            Drawing::Perch(cell) => {
                match if turned { self.perch_turned.as_ref() } else { self.wardrobe.perch.as_ref() } {
                    Some(masks) if cell.strip.cell().0 == sheets::WIDE => &masks.wide,
                    Some(masks) => &masks.narrow,
                    None if turned => return false,
                    None => cutout,
                }
            }
            Drawing::Lie(cell) => match &self.lie[picture.aspect.index()] {
                Some(masks) if cell.strip.cell().0 == lie::WIDE => &masks.wide,
                Some(masks) => &masks.narrow,
                None => return false,
            },
            Drawing::Life(cell) => match self.life_mask(cell.strip) {
                Some(mask) => mask,
                None => return false,
            },
            // ses bandes, d'un bord à l'autre de l'écran : rien ne l'attrape, elle n'est pas là
            Drawing::Gather(_) => return false,
        };
        // guettant : ce qui est derrière sa fenêtre laisse passer le clic, et la marge de son masque
        // ne passe pas le bord ; ce qui se voit, son dessin redressé le dit ; penchée avec son élan,
        // de même, sans coupe
        let cursor = match (picture.lean, picture.tilt) {
            (Some(lean), _) => {
                let edge = lurk_edge(lean.angle) * picture.rect.size.x / stand::CELL_WIDTH as f32;
                if !lean.shows(Vec2::new(cursor.x - lean.side.outward() * edge, cursor.y)) {
                    return false;
                }
                lean.upright(cursor)
            }
            (None, Some(tilt)) => tilt.upright(cursor),
            (None, None) => cursor,
        };
        picture.rect.to_unit(cursor).is_some_and(|uv| mask.hit(uv))
    }

    /// Où est le curseur en `cursor`, pour une caresse (`crate::caress`) : sur ses cheveux
    /// ([`Look::on_hair`]) ; autour d'eux (à côté, à leur hauteur, ou au-dessus, dans
    /// `crate::caress::MARGIN` de sa hauteur autour de la boîte de ses cheveux : [`stand::HAIR`],
    /// [`sheets::HAIR`], [`lie::HAIR`]) ; sous la ligne de ses yeux, dans la même largeur ; ou au-delà.
    /// Dans son dessin redressé, comme ses cheveux. Seulement là ; sans cheveux mesurés (son dessin
    /// d'avant, ses planches de vie, ses bandes), toujours au-delà.
    pub fn hair_spot(&self, capri: &Capri, cursor: Vec2) -> crate::caress::Spot {
        use crate::caress::{MARGIN, Spot};
        if !self.is_here() {
            return Spot::Away;
        }
        let picture = self.picture(capri);
        let (hair, (width, height), shift) = match picture.drawing {
            Drawing::Stand(_) => (stand::HAIR, (stand::CELL_WIDTH, sheets::CELL_HEIGHT), 0),
            Drawing::Perch(cell) => {
                let shift = if cell.strip.cell().0 == sheets::WIDE { sheets::WIDE_SHIFT } else { 0 };
                (sheets::HAIR, cell.strip.cell(), shift)
            }
            Drawing::Lie(cell) => {
                let shift = if cell.strip.cell().0 == lie::WIDE { lie::WIDE_SHIFT } else { 0 };
                (lie::HAIR, cell.strip.cell(), shift)
            }
            Drawing::Cutout | Drawing::Life(_) | Drawing::Gather(_) => return Spot::Away,
        };
        let upright = match (picture.lean, picture.tilt) {
            (Some(lean), _) => lean.upright(cursor),
            (None, Some(tilt)) => tilt.upright(cursor),
            (None, None) => cursor,
        };
        // de son côté tourné, ses cheveux sont le miroir de ceux de son côté ordinaire (mesuré) : le
        // curseur retourné dans sa case, puis ce qui en est dit retourné de même
        let turned = picture.aspect == Aspect::Turned;
        let flip = |x: f32| if turned { 2.0 * picture.rect.min.x + picture.rect.size.x - x } else { x };
        let upright = Vec2::new(flip(upright.x), upright.y);
        // en pixels de sa case, dans chaque sens (tenue ou lancée, son image est étirée)
        let (kx, ky) = (picture.rect.size.x / width as f32, picture.rect.size.y / height as f32);
        if !(kx > 0.0 && ky > 0.0) {
            return Spot::Away;
        }
        let at = upright - picture.rect.min;
        let at = Vec2::new(at.x / kx, at.y / ky);
        let (margin_x, margin_y) = (MARGIN * self.height / kx, MARGIN * self.height / ky);
        let ((x0, y0), (x1, y1)) = hair;
        let (x0, x1) = ((x0 + shift) as f32 - margin_x, (x1 + shift + 1) as f32 + margin_x);
        let line = (y1 + 1) as f32;
        if at.x < x0 || at.x > x1 {
            return Spot::Away;
        }
        if at.y >= line {
            return Spot::Below;
        }
        if at.y < y0 as f32 - margin_y {
            return Spot::Away;
        }
        // Sa place pour une caresse est celle du curseur lui-même, à l'écran : c'est la main qui
        // caresse. Dans son dessin redressé, un curseur immobile irait et viendrait à mesure qu'elle
        // se balance, et son balancement compterait comme des passages (à 2°, un tremblement de trois
        // pixels suffisait à la caresser à sa plus petite taille : trouvé sur ses vraies planches le
        // 7 décembre 2026). Ses cheveux à cette hauteur, de gauche à droite, sont ramenés au même
        // repère : décalés de ce dont son inclinaison déplace ce point-là.
        let slid = cursor.x - flip(upright.x);
        let band = (at.y >= y0 as f32).then(|| {
            let (a, b) =
                (picture.rect.min.x + (x0 + margin_x) * kx, picture.rect.min.x + (x1 - margin_x) * kx);
            (flip(a).min(flip(b)) + slid, flip(a).max(flip(b)) + slid)
        });
        Spot::Near { x: cursor.x, band }
    }

    /// Le curseur en `cursor` est-il sur ses cheveux ? Sur ce qui se voit d'elle ([`Look::is_over`]), et,
    /// dans son dessin du moment redressé (penchée par son élan, ou guettant : la zone suit son dessin),
    /// au-dessus du haut de ses yeux : debout [`stand::EYES`], assise [`sheets::EYES`], allongée
    /// [`lie::EYES`] (au-dessus d'eux, rien d'elle que ses cheveux, mesuré) ; allongée, à gauche de sa
    /// hanche ([`lie::HIP`]) : son genou replié, à droite, arrive à un pixel de la ligne de ses yeux, et
    /// la marge de son masque de clic l'y ferait toucher. Seulement là ([`Look::is_here`]) ; jamais sur
    /// son dessin d'avant, ses planches de vie (ses yeux n'y sont pas mesurés, et un geste s'y joue déjà,
    /// ou elle y dort) ni ses bandes d'une intro.
    pub fn on_hair(&self, capri: &Capri, cursor: Vec2) -> bool {
        if !self.is_here() || !self.is_over(capri, cursor) {
            return false;
        }
        let picture = self.picture(capri);
        let upright = match (picture.lean, picture.tilt) {
            (Some(lean), _) => lean.upright(cursor),
            (None, Some(tilt)) => tilt.upright(cursor),
            (None, None) => cursor,
        };
        let Some(uv) = picture.rect.to_unit(upright) else { return false };
        // de son côté tourné : le miroir de son côté ordinaire, ses yeux à la même hauteur (mesuré)
        let uv = if picture.aspect == Aspect::Turned { Vec2::new(1.0 - uv.x, uv.y) } else { uv };
        match picture.drawing {
            Drawing::Stand(_) => uv.y * (sheets::CELL_HEIGHT as f32) < stand::EYES.0.1 as f32,
            // ses cases larges ont la même hauteur que les étroites, le même dessin décalé de côté
            Drawing::Perch(_) => uv.y * (sheets::CELL_HEIGHT as f32) < sheets::EYES.0.1 as f32,
            Drawing::Lie(cell) => {
                let (width, shift) = match cell.strip.cell().0 {
                    lie::WIDE => (lie::WIDE as f32, lie::WIDE_SHIFT as f32),
                    narrow => (narrow as f32, 0.0),
                };
                uv.y * (lie::CELL_HEIGHT as f32) < lie::EYES.0.1 as f32 && uv.x * width - shift < lie::HIP
            }
            Drawing::Cutout | Drawing::Life(_) | Drawing::Gather(_) => false,
        }
    }

    /// Ce qu'elle occupe à l'écran, sans son flottement ni ses gestes : de quoi placer son
    /// bandeau au-dessus d'elle et le champ de saisie sous ses pieds.
    pub fn shown(&self, capri: &Capri) -> Rect {
        let picture = self.drawn(capri);
        if let Some(lean) = picture.lean {
            return self.lurk_shown(picture.rect, lean);
        }
        let drawing = picture.drawing;
        // de son côté : son point posé et sa largeur de ce côté
        let aspect = picture.aspect;
        if let (Drawing::Lie(_), Some(at)) = (drawing, self.seated_at(capri)) {
            let k = lie::scale(self.height);
            let seat = lie::Strip::Lie.seat_on(aspect).0;
            let (a, b) =
                (aspect.x(lie::SPAN.0 as f32, lie::NARROW), aspect.x(lie::SPAN.1 as f32, lie::NARROW));
            let left = (seat - a.min(b)) * k;
            return Rect::new(
                Vec2::new(at.x - left, at.y - (lie::SEAT_Y - lie::TOP) as f32 * k),
                Vec2::new((lie::SPAN.1 - lie::SPAN.0) as f32 * k, (lie::BOTTOM - lie::TOP) as f32 * k),
            );
        }
        if let (Drawing::Perch(_), Some(at)) = (drawing, self.seated_at(capri)) {
            let k = stand::perch_scale(self.height);
            let (span, seat) = (sheets::span(aspect), sheets::Strip::Perch.seat_on(aspect).0);
            let left = (seat - span.0) as f32 * k;
            return Rect::new(
                Vec2::new(at.x - left, at.y - sheets::HEADROOM as f32 * k),
                Vec2::new((span.1 - span.0) as f32 * k, (sheets::HEADROOM + sheets::HANG) as f32 * k),
            );
        }
        let (top, tall) = self.standing_content();
        Rect::new(capri.position() + Vec2::new(0.0, top), Vec2::new(capri.size().x, tall))
    }

    /// Ce qui se voit d'elle à l'écran : guettant, sa part dehors de sa fenêtre (sa silhouette
    /// penchée, un peu plus large que le vrai) ; penchée avec son élan, son dessin entier penché (ses
    /// quatre coins tournés, et ce qui les contient) ; sinon, son dessin entier (`Picture::rect`). Pas
    /// ce qui place son bandeau ([`Look::shown`]).
    pub fn visible(&self, capri: &Capri) -> Rect {
        let picture = self.picture(capri);
        match (picture.lean, picture.tilt) {
            (Some(lean), _) => lurk_seen(picture.rect, lean),
            (None, Some(tilt)) => tilt.bounds(picture.rect),
            (None, None) => picture.rect,
        }
    }

    /// Guettant, de quoi placer son bandeau et son champ de saisie : la hauteur de ce qui se voit
    /// d'elle ([`lurk_seen`]) ; en largeur, autour de sa tête penchée, aussi loin que ce qui se voit
    /// d'elle de part et d'autre : son bandeau se centre au-dessus de sa tête, son champ de saisie en
    /// dessous.
    fn lurk_shown(&self, rect: Rect, lean: Lean) -> Rect {
        let seen = lurk_seen(rect, lean);
        let (left, right) = (seen.min.x, seen.max().x);
        let k = rect.size.x / stand::CELL_WIDTH as f32;
        // sa tête : le milieu de ses yeux, penché
        let ((x0, y0), (x1, y1)) = stand::EYES;
        let eyes = Vec2::new((x0 + x1 + 1) as f32 / 2.0, (y0 + y1 + 1) as f32 / 2.0);
        let head = lean.turned(rect.min + eyes * k).x.clamp(left, right);
        let half = (head - left).min(right - head);
        Rect::new(Vec2::new(head - half, seen.min.y), Vec2::new(2.0 * half, seen.size.y))
    }

    /// Une prise (`input::Grab`, faite par l'app au moment où un appui en devient une) : là où
    /// l'appui a commencé, son corps sans bouger (assise, elle se lève sous le curseur :
    /// [`Look::grab_origin`]) ; avec sa planche en l'air, elle glisse ensuite vers sa mèche sous le
    /// curseur ([`Look::grip_offset`]). Rien si elle s'efface ou est partie (rien ne l'attrape
    /// alors) : rend `false`. Guettant, en train de se retirer derrière son bord pour changer de place
    /// ([`Look::is_retreating`]), elle est prise comme guettant ; à son pas suivant, elle est là, tenue.
    pub fn hold(&self, capri: &mut Capri, grab: &Grab) -> bool {
        if !self.catchable() {
            return false;
        }
        let origin = self.grab_origin(capri, grab.at);
        let toward = self.grip_offset(capri);
        grab.take(capri, origin, toward);
        true
    }

    /// Avec sa planche en l'air : l'écart entre le curseur et le coin haut gauche de son image
    /// debout qui met sa mèche sous le curseur ([`life::grip`]).
    pub fn grip_offset(&self, capri: &Capri) -> Option<Vec2> {
        self.has_move(life::Strip::Dangle).then(|| life::grip(capri.size()))
    }

    /// On l'attrape assise, le curseur en `cursor` : où mettre le coin haut gauche de son image
    /// debout pour que le curseur tienne le même endroit d'elle (sa tête, ses pieds…), à
    /// proportion de sa silhouette. Guettant : son image redressée autour du point d'elle que
    /// tient le curseur, qui reste sous lui. Penchée avec son élan, de même : le point de son image
    /// debout que tient le curseur (sur son image telle qu'elle est dessinée, flottement et
    /// étirement compris) reste sous lui, tenue droite. `None` si elle n'est dessinée ni assise ni
    /// penchée.
    pub fn grab_origin(&self, capri: &Capri, cursor: Vec2) -> Option<Vec2> {
        let picture = self.picture(capri);
        // guettant : elle se redresse autour de ce que tient le curseur, qui reste sous lui
        if let Some(lean) = picture.lean {
            return Some(picture.rect.min + (cursor - lean.upright(cursor)));
        }
        // penchée : de même, d'après son image debout dessinée (ses planches de vie s'y alignent)
        if let Some(tilt) = picture.tilt {
            let (drawn, size) = (capri.pose().rect, capri.size());
            let held = tilt.upright(cursor) - drawn.min;
            let (u, v) = (held.x / drawn.size.x.max(1.0), held.y / drawn.size.y.max(1.0));
            return Some(cursor - Vec2::new(u * size.x, v * size.y));
        }
        if !self.is_seated(capri) {
            return None;
        }
        let from = self.shown(capri);
        let u = ((cursor.x - from.min.x) / from.size.x.max(1.0)).clamp(0.0, 1.0);
        let v = ((cursor.y - from.min.y) / from.size.y.max(1.0)).clamp(0.0, 1.0);
        let (top, tall) = self.standing_content();
        Some(Vec2::new(cursor.x - u * capri.size().x, cursor.y - top - v * tall))
    }

    /// Dans son image debout : où commence sa silhouette en hauteur, et combien elle mesure.
    fn standing_content(&self) -> (f32, f32) {
        let size = self.standing_size();
        if self.has_stand() {
            let s = size.y / sheets::CELL_HEIGHT as f32;
            (stand::TOP as f32 * s, stand::STATURE as f32 * s)
        } else {
            (0.0, size.y)
        }
    }

    /// Là où elle est (ou était) assise.
    fn seated_at(&self, capri: &Capri) -> Option<Vec2> {
        if let Presence::Appearing(run) | Presence::Vanishing(run, _) | Presence::Gone(Some(run), _) =
            self.presence
            && let Some(at) = run.seat()
        {
            return Some(self.run_seat(capri, at));
        }
        match self.seat {
            Seat::Leaving { at, .. } => Some(at),
            _ => capri.seat().or(self.last_seat),
        }
    }

    /// Debout : la boucle (ou son dessin d'avant) là où `body.rs` la met.
    fn standing(&self, capri: &Capri) -> Picture {
        let pose = capri.pose();
        if !self.has_stand() {
            return Picture {
                drawing: Drawing::Cutout,
                aspect: Aspect::Ordinary,
                rect: pose.rect,
                mouth: None,
                boil_seed: pose.boil_seed,
                ghost: pose.ghost,
                lean: None,
                tilt: None,
                glitch: None,
                jolt: None,
            };
        }
        // en marche, ou un geste : ses planches de vie, par-dessus son image debout
        if let Some(since) = self.walking.filter(|_| capri.is_walking() && self.has_move(life::Strip::Walk)) {
            return self.alive(capri, self.sheets.walk.at(self.frame.saturating_sub(since)));
        }
        if let Some((gesture, since)) = self.act {
            let f = self.frame.saturating_sub(since).min(gesture.frames().saturating_sub(1));
            match gesture {
                Gesture::Rise => return self.alive(capri, at_most(&self.sheets.rise, f)),
                Gesture::Grin => return self.alive(capri, self.sheets.grin.at(f)),
                // une erreur : sa boucle telle quelle, le glitch passe dessus (`Look::picture`) ; ses
                // gestes sur son bord ne se dessinent pas debout
                Gesture::PerchGlitch
                | Gesture::LieGlitch
                | Gesture::Jolt
                | Gesture::PerchEyesShut
                | Gesture::LieEyesShut => {}
            }
        }
        // endormie debout, ou en train de se réveiller (ses planches là)
        if self.nap.is_some() {
            match self.repose {
                Repose::Dozing { since } => {
                    return self.alive(capri, self.sheets.nap.at(self.frame.saturating_sub(since)));
                }
                Repose::Waking { since } => {
                    return self.alive(capri, at_most(&self.sheets.wake, self.frame.saturating_sub(since)));
                }
                Repose::Awake | Repose::Lying { .. } | Repose::Sleeping { .. } => {}
            }
        }
        // la boucle suit son tour, que partage son flottement (il s'arrête quand elle apparaît ou
        // s'efface) ; sa bouche, l'image d'animation
        let tour = capri.tour();
        let sheet = if blinks_glitchy(tour / TOUR) && self.wardrobe.moves.stand_blink_glitch {
            &self.sheets.standing_glitchy
        } else if blinks(tour / TOUR) {
            &self.sheets.standing_blink
        } else {
            &self.sheets.standing
        };
        // de son côté ; sa bouche, seulement de son côté ordinaire (il n'y en a pas d'autre)
        let aspect = self.stand_side(capri);
        Picture {
            drawing: Drawing::Stand(sheet.at(tour)),
            aspect,
            rect: pose.rect,
            mouth: (self.talking && aspect == Aspect::Ordinary).then(|| self.sheets.mouth.at(self.frame)),
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: lean(capri, pose.rect),
            tilt: None,
            glitch: None,
            jolt: None,
        }
    }

    /// Une suite jouée pour apparaître ou s'effacer, au dessin où elle en est. Assise, sur son
    /// bord ([`Look::run_seat`]).
    fn played(&self, capri: &Capri, run: Run) -> Picture {
        let at = run.position(self.frame);
        let seat = |was: Vec2| self.run_seat(capri, was);
        match run.clip {
            Clip::Arrive => self.alive(capri, self.sheets.life_arriving.at(at)),
            Clip::Leave => self.alive(capri, self.sheets.life_leaving.at(at)),
            Clip::PerchArrive { at: was } => self.seated(seat(was), self.sheets.arriving.at(at)),
            Clip::PerchLeave { at: was } => self.seated(seat(was), self.sheets.leaving.at(at)),
            // ses planches allongées reprises entre-temps (ce que l'app ne fait pas tant qu'elle les
            // veut) : son départ assis, au même endroit, plutôt que rien
            Clip::LieLeave { at: was } if self.lie_masks().is_some() => {
                self.lain(seat(was), self.sheets.lying_leave.at(at))
            }
            Clip::LieLeave { at: was } => self.seated(seat(was), self.sheets.leaving.at(at)),
            // sa boucle debout, penchée et coupée, là où sa glissade la met
            Clip::Slide => self.standing(capri),
            // son dessin figé, dans le dessin de son glitch où elle en est ; jamais sa bouche
            Clip::Glitch { drawing, aspect, seat: was, stamp, .. } => {
                let picture = match (drawing, was) {
                    (Drawing::Perch(cell), Some(was)) => self.seated_on(seat(was), cell, aspect),
                    _ => self.standing_as(capri, drawing, aspect),
                };
                let teleport = Teleport {
                    drawing: (at / u64::from(glitch::TELEPORT_HOLD)) as u32,
                    seed: self.seed ^ stamp.wrapping_mul(0x9e37_79b9_7f4a_7c15),
                    strength: self.teleport,
                };
                Picture { mouth: None, glitch: Some(teleport), ..picture }
            }
        }
    }

    /// Debout, son dessin `drawing` (une case de sa boucle de son côté `aspect`, ou son dessin d'avant)
    /// là où `body.rs` met son image debout, sans bouche ni penchée ; tout autre dessin : sa boucle
    /// telle qu'elle est.
    fn standing_as(&self, capri: &Capri, drawing: Drawing, aspect: Aspect) -> Picture {
        let pose = capri.pose();
        match drawing {
            Drawing::Stand(_) => Picture {
                drawing,
                aspect,
                rect: pose.rect,
                mouth: None,
                boil_seed: 0,
                ghost: Vec2::ZERO,
                lean: None,
                tilt: None,
                glitch: None,
                jolt: None,
            },
            Drawing::Cutout => Picture {
                drawing,
                aspect: Aspect::Ordinary,
                rect: pose.rect,
                mouth: None,
                boil_seed: pose.boil_seed,
                ghost: pose.ghost,
                lean: None,
                tilt: None,
                glitch: None,
                jolt: None,
            },
            _ => self.standing(capri),
        }
    }

    /// Allongée, la case `cell` posée sur le bord en `at` : sa hanche là où elle était assise,
    /// la ligne du bord de ses planches sur le bord ([`lie::Strip::seat_on`]) ; de son côté (elle ne se
    /// montre allongée que ses planches de son côté chargées).
    fn lain(&self, at: Vec2, cell: lie::Cell) -> Picture {
        let k = lie::scale(self.height);
        let aspect = self.aspect;
        let ((w, h), (x, y)) = (cell.strip.cell(), cell.strip.seat_on(aspect));
        Picture {
            drawing: Drawing::Lie(cell),
            aspect,
            rect: Rect::new(
                Vec2::new((at.x - x * k).round(), (at.y - y as f32 * k).round()),
                Vec2::new((w as f32 * k).round(), (h as f32 * k).round()),
            ),
            mouth: None,
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: None,
            tilt: None,
            glitch: None,
            jolt: None,
        }
    }

    /// Une case de ses planches de vie, à la place de son image debout telle que `body.rs` la
    /// place : ses pieds sur ses pieds ; penchée comme son image debout, autour du même point.
    fn alive(&self, capri: &Capri, cell: life::Cell) -> Picture {
        Picture {
            drawing: Drawing::Life(cell),
            aspect: Aspect::Ordinary,
            rect: life::over_stand(capri.pose().rect),
            mouth: None,
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: None,
            tilt: None,
            glitch: None,
            jolt: None,
        }
    }

    /// Assise, la case `cell` posée sur le bord en `at` : sa ligne d'assise sur le bord ; de son côté
    /// ([`Look::perch_side`]).
    fn seated(&self, at: Vec2, cell: sheets::Cell) -> Picture {
        self.seated_on(at, cell, self.perch_side().unwrap_or(Aspect::Ordinary))
    }

    /// [`Look::seated`], de son côté `aspect` : son point posé de ce côté ([`sheets::Strip::seat_on`])
    /// sur le bord, sa ligne d'assise sur le bord.
    fn seated_on(&self, at: Vec2, cell: sheets::Cell, aspect: Aspect) -> Picture {
        let k = stand::perch_scale(self.height);
        let ((w, h), (x, y)) = (cell.strip.cell(), cell.strip.seat_on(aspect));
        Picture {
            drawing: Drawing::Perch(cell),
            aspect,
            rect: Rect::new(
                Vec2::new((at.x - x as f32 * k).round(), (at.y - y as f32 * k).round()),
                Vec2::new((w as f32 * k).round(), (h as f32 * k).round()),
            ),
            mouth: None,
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: None,
            tilt: None,
            glitch: None,
            jolt: None,
        }
    }
}

/// Guettant, ce qui se voit d'elle, son dessin debout en `rect` penché selon `lean` : sa silhouette
/// penchée ([`stand::lurk_bounds`], un peu plus large que le vrai), là où sa glissade la met, et
/// rien derrière sa fenêtre (en train de glisser, ce qui se voit est plus étroit ; cachée, vide).
fn lurk_seen(rect: Rect, lean: Lean) -> Rect {
    let k = rect.size.x / stand::CELL_WIDTH as f32;
    let side = lean.side;
    // son point d'accroche dans sa case penchée : sur la coupe, à la hauteur de sa hanche (qui ne
    // bouge pas quand elle se penche)
    let anchor = lean.pivot + Vec2::new((stand::cut(side) - stand::HIP.0) * k, 0.0);
    let bounds = stand::lurk_bounds(side);
    let (lo, hi) = (anchor + bounds.min * k, anchor + bounds.max() * k);
    let (left, right) = match side {
        Side::Left => (lo.x.min(lean.wall), hi.x.min(lean.wall)),
        Side::Right => (lo.x.max(lean.wall), hi.x.max(lean.wall)),
    };
    Rect::new(Vec2::new(left, lo.y), Vec2::new(right - left, hi.y - lo.y))
}

/// Guettant (`capri` derrière le côté d'une fenêtre), son dessin debout en `rect` : penché autour de
/// sa hanche vers l'extérieur de la fenêtre, et coupé au bord ; `None` sinon.
fn lean(capri: &Capri, rect: Rect) -> Option<Lean> {
    let lurk = capri.lurking()?;
    let side = lurk.spot.side;
    let pivot = rect.min
        + Vec2::new(
            stand::HIP.0 * rect.size.x / stand::CELL_WIDTH as f32,
            stand::HIP.1 * rect.size.y / sheets::CELL_HEIGHT as f32,
        );
    Some(Lean { angle: stand::lean(side), pivot, wall: lurk.at.x, side })
}

/// Ce qui se voit d'elle quand elle guette, pour une hauteur debout de `height` pixels, autour de
/// son point d'accroche (sur le côté de la fenêtre, à la hauteur de sa hanche), de chaque côté
/// ([`stand::lurk_bounds`]), et deux pixels de plus ([`ROUNDING`] : son image est posée au pixel
/// entier) ; rien derrière la fenêtre.
pub fn lurking_stature(height: f32) -> LurkStature {
    let k = stand::scale(height);
    let reach = |side: Side| {
        let bounds = stand::lurk_bounds(side);
        let (lo, hi) = (bounds.min * k, bounds.max() * k);
        let out = |v: f32| if v > 0.0 { v + ROUNDING } else { 0.0 };
        Reach { left: out(-lo.x), up: -lo.y + ROUNDING, right: out(hi.x), down: hi.y + ROUNDING }
    };
    LurkStature { height, left: reach(Side::Left), right: reach(Side::Right) }
}

/// Son image est posée au pixel entier, et à une taille en pixels entiers ([`crate::body::Pose`]) :
/// ce qui se voit d'elle peut être plus loin que prévu, d'un demi-pixel par sa place, et jusqu'à
/// 1,35 pixel par sa taille arrondie, qui étire ce qui est loin de sa hanche (un demi-pixel de
/// largeur sur ses 116, porté sur les quelque 230 pixels de planche entre ses cheveux penchés et sa
/// hanche, et un demi-pixel de hauteur sur ses 384, porté sur les 240 au-dessus de sa hanche) :
/// 1,85 au plus. Guettant, la place qu'il lui faut compte
/// deux pixels. (Un seul, avant le 30 novembre 2026, ne comptait que sa place : des essais au
/// hasard l'ont vue dépasser de l'écran de quatre centièmes de pixel.)
pub const ROUNDING: f32 = 2.0;

/// Guettant, comment son image debout se place, pour [`Capri::lurk_on`] : sa hanche
/// ([`stand::HIP`]), de combien elle est dehors ([`stand::hip_out`]), et de combien elle glisse pour
/// que rien ne se voie d'elle (ce qui se voit d'elle de plus loin, et un pixel de ses planches).
pub fn lurk_fit() -> LurkFit {
    let w = stand::CELL_WIDTH as f32;
    let reach = |side: Side| {
        let bounds = stand::lurk_bounds(side);
        (-bounds.min.x).max(bounds.max().x)
    };
    LurkFit {
        hip: Vec2::new(stand::HIP.0 / w, stand::HIP.1 / sheets::CELL_HEIGHT as f32),
        hip_out: Side::ALL.map(|side| stand::hip_out(side) / w),
        slide: Side::ALL.map(|side| (reach(side) + 1.0) / w),
    }
}

/// Ce qu'il lui faut sur un bord, assise, pour une hauteur debout de `height` pixels : sa ligne
/// d'assise sur le bord, la place de ses cheveux au-dessus ([`sheets::HEADROOM`]) et de ses
/// jambes en dessous ([`sheets::HANG`]), sa largeur ([`sheets::SPAN`]), et ce qui repose sur le
/// bord, de sa main à son genou ([`sheets::REST`]), jamais moins que pour ses pieds debout.
pub fn seated_stature(height: f32) -> Stature {
    let k = stand::perch_scale(height);
    let px = |pixels: u32| pixels as f32 * k;
    let foot = FOOT * height;
    Stature {
        height,
        reach: Reach {
            left: px(sheets::SEAT_X - sheets::SPAN.0),
            up: px(sheets::HEADROOM),
            right: px(sheets::SPAN.1 - sheets::SEAT_X),
            down: px(sheets::HANG),
        },
        rest: (px(sheets::SEAT_X - sheets::REST.0).max(foot), px(sheets::REST.1 - sheets::SEAT_X).max(foot)),
    }
}

/// [`seated_stature`], de son côté `aspect` : tournée, le miroir de son côté ordinaire autour de son
/// point posé (ce qui repose sur le bord, sa tête et ses jambes), sauf sa largeur, mesurée sur ses
/// planches tournées ([`sheets::TURNED_SPAN`]) : 117 pixels de planche à gauche du point posé (le
/// miroir des 117 à droite de son côté ordinaire), 71 à droite (le miroir en ferait 69).
pub fn seated_stature_on(height: f32, aspect: Aspect) -> Stature {
    let ordinary = seated_stature(height);
    if aspect == Aspect::Ordinary {
        return ordinary;
    }
    let k = stand::perch_scale(height);
    let (span, seat) = (sheets::span(aspect), sheets::Strip::Perch.seat_on(aspect).0);
    Stature {
        height,
        reach: Reach {
            left: seat.saturating_sub(span.0) as f32 * k,
            up: ordinary.reach.up,
            right: span.1.saturating_sub(seat) as f32 * k,
            down: ordinary.reach.down,
        },
        rest: (ordinary.rest.1, ordinary.rest.0),
    }
}

/// De quoi tenir de `a` et de `b` : de chaque côté de son point posé, le plus des deux.
pub fn wider(a: Stature, b: Stature) -> Stature {
    Stature {
        height: a.height,
        reach: Reach {
            left: a.reach.left.max(b.reach.left),
            up: a.reach.up.max(b.reach.up),
            right: a.reach.right.max(b.reach.right),
            down: a.reach.down.max(b.reach.down),
        },
        rest: (a.rest.0.max(b.rest.0), a.rest.1.max(b.rest.1)),
    }
}

/// [`lying_stature`], de son côté `aspect` : tournée, son miroir autour de son point posé (sa tête et
/// ses cheveux à droite : la place qu'il lui faut, et ce qui repose sur le bord, de l'autre côté).
pub fn lying_stature_on(height: f32, aspect: Aspect) -> Stature {
    let ordinary = lying_stature(height);
    match aspect {
        Aspect::Ordinary => ordinary,
        Aspect::Turned => Stature {
            height,
            reach: Reach { left: ordinary.reach.right, right: ordinary.reach.left, ..ordinary.reach },
            rest: (ordinary.rest.1, ordinary.rest.0),
        },
    }
}

/// Ce qu'il lui faut sur un bord pour s'y allonger, là où elle est assise, pour une hauteur debout
/// de `height` pixels : la place de ses cheveux au-dessus ([`lie::TOP`]) et de ses jambes et ses
/// cheveux en dessous ([`lie::BOTTOM`]), sa largeur ([`lie::SPAN`], surtout à gauche du point
/// posé), et ce qui repose sur le bord, de son épaule ([`lie::SHOULDER`]) au point posé, jamais
/// moins que pour ses pieds debout.
pub fn lying_stature(height: f32) -> Stature {
    let k = lie::scale(height);
    let foot = FOOT * height;
    Stature {
        height,
        reach: Reach {
            left: (lie::SEAT_X - lie::SPAN.0 as f32) * k,
            up: (lie::SEAT_Y - lie::TOP) as f32 * k,
            right: (lie::SPAN.1 as f32 - lie::SEAT_X) * k,
            down: (lie::BOTTOM - lie::SEAT_Y) as f32 * k,
        },
        rest: (((lie::SEAT_X - lie::SHOULDER as f32) * k).max(foot), foot),
    }
}

/// Une suite jouée une fois : le dessin de l'image `frame`, ou le dernier une fois finie.
fn at_most<T: Copy>(sheet: &Sheet<T>, frame: u64) -> T {
    sheet.at(frame.min(sheet.len() - 1))
}

/// Tenue, lancée, ou en train de tomber du ciel (une intro) : en bas, elle se relève, comme
/// lâchée.
fn carried(capri: &Capri) -> bool {
    matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. } | Stance::Falling { .. })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Stance;
    use crate::input::Grab;
    use crate::perch::{Perch, Spot};
    use crate::sheets::Strip;
    use crate::sheets::stand::Strip as StandStrip;

    /// Un masque plein, de la taille donnée.
    fn full(width: u32, height: u32) -> AlphaMask {
        AlphaMask::from_rgba(width, height, &vec![255; (width * height * 4) as usize], 96, 0)
    }

    /// Un masque vide sauf un rectangle plein (en pixels de l'image).
    fn block(width: u32, height: u32, (x0, y0, x1, y1): (u32, u32, u32, u32)) -> AlphaMask {
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        for y in y0..y1 {
            for x in x0..x1 {
                rgba[((y * width + x) * 4 + 3) as usize] = 255;
            }
        }
        AlphaMask::from_rgba(width, height, &rgba, 96, 0)
    }

    fn wardrobe(stand: bool, perch: bool, life: bool) -> Wardrobe {
        Wardrobe {
            cutout: full(220, 420),
            stand: stand.then(|| full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: perch.then(|| PerchMasks {
                narrow: block(sheets::NARROW, sheets::CELL_HEIGHT, (10, 40, 150, 370)),
                wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
            }),
            // l'union de son arrivée : plein de (30, 15) à (210, 370), comme les vraies planches
            life: life.then(|| block(life::CELL_WIDTH, sheets::CELL_HEIGHT, (30, 15, 210, 370))),
            moves: Moves::default(),
        }
    }

    /// Debout, 300 points de haut sur un écran Retina.
    const HEIGHT: f32 = 600.0;

    /// Avec ses planches de vie : tant qu'on ne la cache ni ne la fait entrer, elles ne changent
    /// rien.
    fn dressed(stand: bool, perch: bool) -> Look {
        Look::new(wardrobe(stand, perch, true), HEIGHT)
    }

    fn capri(look: &Look) -> Capri {
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut capri = Capri::new(look.standing_size(), screen, Vec2::new(1000.0, 800.0));
        capri.set_feet(look.standing_feet());
        capri.set_leave_frames(look.leave_frames());
        capri
    }

    const SPOT: Spot = Spot { window: 7, along: 400.0, left: 600.0, width: 1600.0 };
    const EDGE: Vec2 = Vec2::new(1000.0, 1200.0);

    /// Fait avancer Capri et son dessin jusqu'à l'image `frame`.
    fn at(look: &mut Look, capri: &mut Capri, frame: u64, talking: bool, music: bool) -> Picture {
        capri.step(0.0, frame);
        look.update(capri, frame, talking, music);
        look.picture(capri)
    }

    #[test]
    fn standing_she_plays_every_drawing_of_her_loop_and_blinks_only_on_chosen_tours() {
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        let mut blinked_tours = Vec::new();
        for frame in 0..TOUR * 8 {
            let picture = at(&mut look, &mut c, frame, false, false);
            let Drawing::Stand(cell) = picture.drawing else { panic!("debout : {picture:?}") };
            // chacun de ses dessins, un par image
            let drawing = (frame % TOUR) as u32;
            if cell.strip == StandStrip::StandBlink {
                assert_eq!(cell.index, drawing - stand::BLINK_FROM, "image {frame}");
                if blinked_tours.last() != Some(&(frame / TOUR)) {
                    blinked_tours.push(frame / TOUR);
                }
            } else {
                assert_eq!(cell, stand::Cell { strip: StandStrip::Stand, index: drawing }, "image {frame}");
            }
            assert_eq!((picture.mouth, picture.boil_seed, picture.ghost), (None, 0, Vec2::ZERO));
        }
        assert_eq!(blinked_tours, [0, 2, 3, 5], "quatre clignements en 20 s, toujours aux mêmes tours");
        // la même image donne le même dessin
        let again = look.picture(&c);
        look.update(&mut c, look.frame, false, false);
        assert_eq!(look.picture(&c), again);
    }

    /// Où en est sa boucle : sa planche (boucle, parole, musique, clignement…) et le numéro de son
    /// dessin dans la boucle (la case d'un clignement compte pour le dessin qu'elle remplace).
    fn in_loop(drawing: Drawing) -> Option<(&'static str, u32)> {
        Some(match drawing {
            Drawing::Stand(cell) => match cell.strip {
                StandStrip::Stand => ("debout", cell.index),
                StandStrip::StandBlink => ("debout, clignement", stand::BLINK_FROM + cell.index),
                StandStrip::StandBlinkGlitch => {
                    ("debout, clignement à glitch", stand::BLINK_FROM + cell.index)
                }
                StandStrip::StandMouth => return None,
            },
            Drawing::Perch(cell) => match cell.strip {
                Strip::Perch => ("assise", cell.index),
                Strip::PerchTalk => ("assise, parole", cell.index),
                Strip::PerchMusic => ("assise, musique", cell.index),
                Strip::PerchBlink => ("assise, clignement", sheets::BLINK_FROM + cell.index),
                Strip::PerchBlinkGlitch => ("assise, clignement à glitch", sheets::BLINK_FROM + cell.index),
                Strip::PerchArrive | Strip::PerchLeave | Strip::PerchGlitch => return None,
            },
            Drawing::Lie(cell) => match cell.strip {
                lie::Strip::Lie => ("allongée", cell.index),
                lie::Strip::LieTalk => ("allongée, parole", cell.index),
                lie::Strip::LieBlink => ("allongée, clignement", lie::BLINK_FROM + cell.index),
                lie::Strip::LieSleep | lie::Strip::LieGlitch | lie::Strip::LieLeave => return None,
            },
            Drawing::Cutout | Drawing::Life(_) | Drawing::Gather(_) => return None,
        })
    }

    /// Un tour entier de sa boucle, image par image à partir de `from` (le début d'un tour) : chaque
    /// image montre le dessin suivant, du dessin 0 au dessin 59, dans la planche attendue
    /// (`expected`, d'après le numéro du dessin) ; `step` fait avancer d'une image.
    fn a_whole_tour(
        what: &str,
        from: u64,
        mut step: impl FnMut(u64) -> Picture,
        expected: impl Fn(u32) -> &'static str,
    ) {
        for frame in from..from + TOUR {
            let picture = step(frame);
            let Some((strip, drawing)) = in_loop(picture.drawing) else {
                panic!("{what}, image {frame} : {picture:?}")
            };
            assert_eq!(drawing as u64, frame - from, "{what} : le dessin {drawing} à l'image {frame}");
            assert_eq!(strip, expected(drawing), "{what} : le dessin {drawing}");
        }
    }

    /// La planche attendue d'un tour : `plain`, sauf `blink` pour les dessins `range`.
    fn blinking(
        plain: &'static str,
        blink: &'static str,
        range: std::ops::Range<u32>,
    ) -> impl Fn(u32) -> &'static str {
        move |drawing| if range.contains(&drawing) { blink } else { plain }
    }

    #[test]
    fn every_loop_advances_one_drawing_per_frame_on_every_tour_and_variant() {
        let (from, to) = (stand::BLINK_FROM, stand::BLINK_FROM + 8);
        // debout : un tour où elle cligne (0), un sans (1), un à glitch (5), un où elle parle
        let mut look = moving();
        let mut c = capri(&look);
        for (tour, talking, expected) in [
            (0, false, "debout, clignement"),
            (1, false, "debout"),
            (5, false, "debout, clignement à glitch"),
            (6, true, "debout"),
        ] {
            let what = format!("debout, tour {tour}");
            a_whole_tour(
                &what,
                tour * TOUR,
                |frame| at(&mut look, &mut c, frame, talking, false),
                blinking("debout", expected, from..to),
            );
        }

        // assise : un tour où elle cligne, un sans, un à glitch, un où elle parle, un en musique
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        let since = sheets::arriving().len();
        let (from, to) = (sheets::BLINK_FROM, sheets::BLINK_FROM + 8);
        for (tour, talking, music, plain, blink) in [
            (0, false, false, "assise", "assise, clignement"),
            (1, false, false, "assise", "assise"),
            (5, false, false, "assise", "assise, clignement à glitch"),
            (6, true, false, "assise, parole", "assise, parole"),
            (7, false, true, "assise, musique", "assise, musique"),
            (8, true, true, "assise, parole", "assise, parole"),
            (9, false, true, "assise, musique", "assise, musique"),
        ] {
            let what = format!("assise, tour {tour}");
            a_whole_tour(
                &what,
                since + tour * TOUR,
                |frame| at(&mut look, &mut c, frame, talking, music),
                blinking(plain, blink, from..to),
            );
        }

        // allongée : un tour où elle cligne, un sans, un où elle parle
        let (mut look, mut c, since) = lying();
        let (from, to) = (lie::BLINK_FROM, lie::BLINK_FROM + 8);
        for (tour, talking, plain, blink) in [
            (0, false, "allongée", "allongée, clignement"),
            (1, false, "allongée", "allongée"),
            (2, false, "allongée", "allongée, clignement"),
            (6, true, "allongée, parole", "allongée, parole"),
        ] {
            let what = format!("allongée, tour {tour}");
            a_whole_tour(
                &what,
                since + tour * TOUR,
                |frame| at(&mut look, &mut c, frame, talking, false),
                blinking(plain, blink, from..to),
            );
        }

        // elle guette : sa boucle debout, penchée, sur des tours où elle cligne, à glitch ou non
        let (from, to) = (stand::BLINK_FROM, stand::BLINK_FROM + 8);
        for side in Side::ALL {
            let mut look = moving();
            let mut c = capri(&look);
            let mut frame = to_a_side(&mut look, &mut c, side);
            while !look.is_here() || c.is_gliding() {
                frame += 1;
                glide(&mut look, &mut c, frame);
                assert!(frame < 400, "{side:?}");
            }
            // jusqu'au début d'un tour de sa boucle
            while !c.tour().is_multiple_of(TOUR) {
                frame += 1;
                glide(&mut look, &mut c, frame);
            }
            let first = c.tour() / TOUR;
            for tour in first..first + 8 {
                let blink = if blinks_glitchy(tour) {
                    "debout, clignement à glitch"
                } else if blinks(tour) {
                    "debout, clignement"
                } else {
                    "debout"
                };
                let what = format!("guettant {side:?}, tour {tour}");
                a_whole_tour(
                    &what,
                    frame,
                    |frame| {
                        let picture = glide(&mut look, &mut c, frame);
                        assert!(picture.lean.is_some(), "{what} : penchée");
                        picture
                    },
                    blinking("debout", blink, from..to),
                );
                frame += TOUR;
            }
        }
    }

    #[test]
    fn her_float_and_her_hair_share_one_tour() {
        let (mut look, mut c) = (dressed(true, false), capri(&dressed(true, false)));
        let tops: Vec<f32> =
            (0..TOUR).map(|frame| at(&mut look, &mut c, frame, false, false).rect.min.y).collect();
        let lowest = tops.iter().cloned().fold(f32::MIN, f32::max);
        let highest = tops.iter().cloned().fold(f32::MAX, f32::min);
        // au plus bas (y le plus grand) quand ses cheveux sont au plus bas (dessins 24 à 30)
        assert!((24..30).all(|frame| tops[frame] == lowest), "{tops:?}");
        assert!((54..60).all(|frame| tops[frame] == highest), "{tops:?}");
        // et le tour suivant recommence pareil
        assert_eq!(at(&mut look, &mut c, TOUR + 26, false, false).rect.min.y, lowest);
    }

    #[test]
    fn standing_she_moves_her_mouth_only_while_she_talks() {
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        let quiet = at(&mut look, &mut c, 10, false, false);
        assert_eq!(quiet.mouth, None);
        let talking = at(&mut look, &mut c, 10, true, false);
        assert_eq!(talking.drawing, quiet.drawing, "la boucle continue dessous");
        assert_eq!(talking.rect, quiet.rect, "la bouche au même endroit qu'elle");
        let mouths: std::collections::HashSet<u32> = (10..40)
            .map(|frame| at(&mut look, &mut c, frame, true, false).mouth.expect("elle parle").index)
            .collect();
        assert!(mouths.len() >= 4, "{mouths:?}");
        // tenue, elle parle encore ; la musique ne change rien debout
        c.grab(Vec2::new(1050.0, 900.0), 0.0);
        let held = at(&mut look, &mut c, 41, true, true);
        assert!(matches!(held.drawing, Drawing::Stand(_)) && held.mouth.is_some());
    }

    /// Lâchée près du bord : elle s'y pose.
    fn land(look: &mut Look, c: &mut Capri, frame: u64) {
        c.step(0.0, frame);
        c.land(Perch { spot: SPOT, feet: EDGE });
        look.update(c, frame, false, false);
    }

    #[test]
    fn landing_she_appears_on_the_edge_then_sits_her_seat_on_it() {
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        at(&mut look, &mut c, 0, false, false);
        land(&mut look, &mut c, 5);
        let arrive = sheets::arriving().len();
        for frame in 5..5 + arrive {
            let picture = at(&mut look, &mut c, frame, false, false);
            let Drawing::Perch(cell) = picture.drawing else { panic!("{picture:?}") };
            assert_eq!(cell, sheets::Cell { strip: Strip::PerchArrive, index: (frame - 5) as u32 / 2 });
            // sa ligne d'assise sur le bord, à moins d'un pixel
            let seat = picture.rect.min + Vec2::new(picture.rect.size.x * cell.strip.seat_uv().x, 0.0);
            let seat_y = picture.rect.min.y + picture.rect.size.y * cell.strip.seat_uv().y;
            assert!((seat.x - EDGE.x).abs() <= 1.0 && (seat_y - EDGE.y).abs() <= 1.0, "{picture:?}");
        }
        // puis sa boucle, du dessin 0
        let first = at(&mut look, &mut c, 5 + arrive, false, false);
        assert_eq!(first.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 }));
        let k = stand::perch_scale(HEIGHT);
        assert_eq!(first.rect.size, Vec2::new((196.0 * k).round(), (384.0 * k).round()));
        let seat_y = first.rect.min.y + first.rect.size.y * Strip::Perch.seat_uv().y;
        assert!((seat_y - EDGE.y).abs() <= 1.0);
        // sa fenêtre bouge : elle suit
        c.ride(Perch { spot: SPOT, feet: EDGE + Vec2::new(30.0, -10.0) });
        let moved = at(&mut look, &mut c, 5 + arrive + 1, false, false);
        assert_eq!(moved.rect.min, first.rect.min + Vec2::new(30.0, -10.0));
    }

    #[test]
    fn she_leaves_by_fading_out_where_she_sat_but_stands_at_once_when_grabbed() {
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        land(&mut look, &mut c, 0);
        let sitting = 100;
        at(&mut look, &mut c, sitting, false, false);
        let seated_rect = look.picture(&c).rect;
        // sa fenêtre se ferme : elle s'efface là où elle était, puis flotte debout
        c.take_off();
        look.update(&mut c, sitting, false, false);
        let leave = sheets::leaving().len();
        for frame in sitting..sitting + leave {
            let picture = at(&mut look, &mut c, frame, false, false);
            let Drawing::Perch(cell) = picture.drawing else { panic!("image {frame} : {picture:?}") };
            assert_eq!(cell.strip, Strip::PerchLeave);
            assert_eq!(picture.rect.min.y, seated_rect.min.y, "au même endroit");
            assert_eq!(c.stance(), Stance::Floating);
            let size = Vec2::new(c.size().x.round(), c.size().y.round());
            assert_eq!(c.pose().rect.size, size, "pas d'étirement tant qu'elle s'efface");
        }
        let after = at(&mut look, &mut c, sitting + leave, false, false);
        assert!(matches!(after.drawing, Drawing::Stand(_)), "{after:?}");
        assert!(after.rect.size.y > c.size().y, "puis un petit étirement");
        assert!((c.feet() - EDGE).length() < 0.5, "debout, les pieds là où elle était assise");

        // assise de nouveau, on l'attrape : debout tout de suite, sous le curseur
        land(&mut look, &mut c, 300);
        at(&mut look, &mut c, 400, false, false);
        let cursor = look.shown(&c).min + Vec2::new(10.0, 10.0); // le haut de ses cheveux
        let origin = look.grab_origin(&c, cursor).expect("assise");
        c.grab_at(cursor, origin, 0.0);
        let held = at(&mut look, &mut c, 401, false, false);
        assert!(matches!(held.drawing, Drawing::Stand(_)), "{held:?}");
        let top = look.shown(&c).min.y;
        assert!(cursor.y - top < 30.0 && cursor.y >= top, "elle tient par les cheveux ({top})");
    }

    #[test]
    fn seated_she_talks_then_sways_to_music_on_a_tour_boundary_and_talking_comes_first() {
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        land(&mut look, &mut c, 0);
        let since = sheets::arriving().len();
        let strip =
            |look: &mut Look, c: &mut Capri, frame, talking, music| match at(look, c, frame, talking, music)
                .drawing
            {
                Drawing::Perch(cell) => (cell.strip, cell.index),
                other => panic!("{other:?}"),
            };
        // assise, elle parle : la même boucle, la bouche en plus, image pour image (chacun de ses
        // dessins, un par image)
        assert_eq!(strip(&mut look, &mut c, since + 10, true, false), (Strip::PerchTalk, 10));
        assert_eq!(strip(&mut look, &mut c, since + 11, false, false), (Strip::Perch, 11));
        assert_eq!(strip(&mut look, &mut c, since + 12, true, false), (Strip::PerchTalk, 12));
        // la musique commence au milieu d'un tour : elle attend le début du suivant
        assert_eq!(strip(&mut look, &mut c, since + 20, false, true).0, Strip::Perch);
        // son dernier dessin (59), puis le premier de la musique : les deux boucles se raccordent là
        assert_eq!(strip(&mut look, &mut c, since + TOUR - 1, false, true), (Strip::Perch, 59));
        assert_eq!(strip(&mut look, &mut c, since + TOUR, false, true), (Strip::PerchMusic, 0));
        assert!(look.is_grooving());
        // elle se met à parler : tout de suite
        assert_eq!(strip(&mut look, &mut c, since + TOUR + 8, true, true), (Strip::PerchTalk, 8));
        // elle se tait : sa boucle, jusqu'au tour suivant, où la musique reprend
        assert_eq!(strip(&mut look, &mut c, since + TOUR + 20, false, true).0, Strip::Perch);
        assert_eq!(strip(&mut look, &mut c, since + 2 * TOUR, false, true), (Strip::PerchMusic, 0));
        // la musique s'arrête : elle finit son tour, puis revient à sa boucle
        assert_eq!(strip(&mut look, &mut c, since + 2 * TOUR + 30, false, false).0, Strip::PerchMusic);
        assert_eq!(strip(&mut look, &mut c, since + 3 * TOUR - 1, false, false), (Strip::PerchMusic, 59));
        assert_eq!(strip(&mut look, &mut c, since + 3 * TOUR, false, false), (Strip::Perch, 0));
        assert!(!look.is_grooving());
        // une image sautée (elle était cachée) ne la perd pas
        assert_eq!(strip(&mut look, &mut c, since + 7 * TOUR + 3, false, true).0, Strip::PerchMusic);
    }

    #[test]
    fn seated_she_blinks_on_the_same_tours_as_standing() {
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        land(&mut look, &mut c, 0);
        let since = sheets::arriving().len();
        for tour in 0..8 {
            let frame = since + tour * TOUR + u64::from(sheets::BLINK_FROM) + 2;
            let Drawing::Perch(cell) = at(&mut look, &mut c, frame, false, false).drawing else { panic!() };
            assert_eq!(cell.strip == Strip::PerchBlink, blinks(tour), "tour {tour}");
        }
    }

    #[test]
    fn without_her_sheets_she_is_drawn_as_before() {
        // ni debout ni assise : son dessin d'avant, qui bout, avec sa copie violette, et elle se
        // tient debout sur les fenêtres
        let (mut look, mut c) = (dressed(false, false), capri(&dressed(false, false)));
        assert_eq!(look.standing_size(), Vec2::new(220.0 * HEIGHT / 420.0, HEIGHT));
        let picture = at(&mut look, &mut c, 3, true, true);
        assert_eq!(picture.drawing, Drawing::Cutout);
        assert_eq!(picture.mouth, None, "pas de bouche sur son dessin d'avant");
        assert!(picture.ghost != Vec2::ZERO);
        assert_eq!(look.leave_frames(), 0);
        land(&mut look, &mut c, 10);
        let perched = at(&mut look, &mut c, 11, false, true);
        assert_eq!(perched.drawing, Drawing::Cutout);
        assert!(!look.wants_music(&c), "sans pose assise, la musique ne sert à rien");
        assert_eq!(look.stature(), Stature::standing(look.standing_size(), look.standing_feet(), HEIGHT));

        // debout seulement : sa boucle debout, debout sur les fenêtres
        let (mut look, mut c) = (dressed(true, false), capri(&dressed(true, false)));
        land(&mut look, &mut c, 10);
        assert!(matches!(at(&mut look, &mut c, 40, false, false).drawing, Drawing::Stand(_)));
        assert_eq!(c.pose().rect, look.picture(&c).rect, "debout sur le bord, comme avant");

        // assise seulement : son dessin d'avant debout, ses planches assises sur les fenêtres
        let (mut look, mut c) = (dressed(false, true), capri(&dressed(false, true)));
        assert_eq!(at(&mut look, &mut c, 1, false, false).drawing, Drawing::Cutout);
        land(&mut look, &mut c, 2);
        assert!(matches!(at(&mut look, &mut c, 3, false, false).drawing, Drawing::Perch(_)));
        assert!(look.wants_music(&c));
    }

    #[test]
    fn seated_she_needs_much_less_room_above_the_edge() {
        let look = dressed(true, true);
        let stature = look.stature();
        let k = stand::perch_scale(HEIGHT);
        assert_eq!(stature.height, HEIGHT);
        assert!((stature.reach.up - 237.0 * k).abs() < 1e-3 && (stature.reach.down - 114.0 * k).abs() < 1e-3);
        // à la taille d'origine sur un écran Retina : 341 pixels (171 points) au-dessus du bord,
        // contre 300 points (et plus, avec la marge de sa case) debout
        assert!((341.0..342.0).contains(&stature.reach.up), "{stature:?}");
        let standing = Stature::standing(look.standing_size(), look.standing_feet(), HEIGHT);
        assert!(standing.reach.up > HEIGHT && stature.reach.up < HEIGHT * 0.62, "{standing:?}");
        // de sa main à son genou, sur le bord : 66 pixels de planche de chaque côté
        assert!((stature.rest.0 - 66.0 * k).abs() < 1e-3 && (stature.rest.1 - 66.0 * k).abs() < 1e-3);
        // et toujours plus que ce qu'il faut à ses pieds debout
        assert!(stature.rest.0 >= FOOT * HEIGHT);
    }

    #[test]
    fn she_is_caught_by_the_mask_of_the_pose_drawn() {
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        let standing = at(&mut look, &mut c, 0, false, false).rect;
        let middle = standing.min + standing.size * 0.5;
        assert!(look.is_over(&c, middle));
        assert!(!look.is_over(&c, standing.min - Vec2::new(5.0, 5.0)));
        land(&mut look, &mut c, 1);
        let since = 1 + sheets::arriving().len();
        let seated = at(&mut look, &mut c, since + 2, false, false).rect;
        let px = |x: u32, y: u32| {
            seated.min + Vec2::new(seated.size.x * x as f32 / 196.0, seated.size.y * y as f32 / 384.0)
        };
        // le masque assis : plein de (10, 40) à (150, 370) seulement
        assert!(look.is_over(&c, px(80, 200)));
        assert!(!look.is_over(&c, px(170, 200)), "hors de sa silhouette assise");
        assert!(!look.is_over(&c, px(80, 20)));
    }

    /// Le dessin de ses planches de vie, s'il en est un.
    fn life_cell(picture: &Picture) -> Option<life::Cell> {
        match picture.drawing {
            Drawing::Life(cell) => Some(cell),
            _ => None,
        }
    }

    #[test]
    fn at_launch_she_materializes_over_her_standing_image_then_floats_without_a_jump() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.enter(&mut c, 0);
        let arrive = life::arriving().len();
        let still = c.pose().rect;
        for frame in 0..arrive {
            let picture = at(&mut look, &mut c, frame, false, false);
            let cell = life_cell(&picture).unwrap_or_else(|| panic!("image {frame} : {picture:?}"));
            assert_eq!(cell, life::Cell { strip: life::Strip::Arrive, index: frame as u32 / 2 }, "en deux");
            // par-dessus son image debout, qui ne flotte pas pendant ce temps
            assert_eq!(c.pose().rect, still, "image {frame}");
            assert_eq!(picture.rect, life::over_stand(still));
            assert!(!look.is_here(), "pas libre tant qu'elle apparaît");
            assert_eq!(picture.mouth, None, "même en parlant, pas de bouche posée sur l'arrivée");
        }
        // puis sa boucle, du début de son tour, à la même place : la toile de l'arrivée recouvre
        // exactement son image debout
        let first = at(&mut look, &mut c, arrive, false, false);
        assert_eq!(first.drawing, Drawing::Stand(stand::Cell { strip: StandStrip::Stand, index: 0 }));
        assert_eq!(first.rect, still, "pas de saut");
        assert_eq!(life::over_stand(first.rect), life::over_stand(still));
        assert!(look.is_here());
        // et son flottement reprend : le dessin suivant six images plus tard
        assert_eq!(at(&mut look, &mut c, arrive + 5, false, false).rect, still);
        assert_ne!(at(&mut look, &mut c, arrive + 6, false, false).rect, still);
    }

    /// Elle entre à l'image 0, puis va jusqu'à l'image `frame`, là.
    fn entered(look: &mut Look, c: &mut Capri, frame: u64) -> Picture {
        c.step(0.0, 0);
        look.enter(c, 0);
        for f in [1, frame] {
            at(look, c, f, false, false);
        }
        assert!(look.is_here());
        look.picture(c)
    }

    #[test]
    fn hidden_she_fades_out_where_she_stands_and_shown_again_she_materializes_there() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let before = entered(&mut look, &mut c, 100);
        let tour = c.tour();
        look.vanish(&mut c, 100);
        let leave = life::leaving().len();
        for frame in 100..100 + leave {
            let picture = at(&mut look, &mut c, frame, false, false);
            let cell = life_cell(&picture).unwrap_or_else(|| panic!("image {frame} : {picture:?}"));
            assert_eq!(cell, life::Cell { strip: life::Strip::Leave, index: (frame - 100) as u32 / 2 });
            assert_eq!(picture.rect, life::over_stand(before.rect), "là où elle était, sans flotter");
            assert!(!look.is_here() && !look.is_gone());
            // rien ne l'attrape, pas même au milieu de son dessin
            let middle = picture.rect.min + picture.rect.size * 0.5;
            assert!(!look.is_over(&c, middle) && !look.is_over(&c, before.rect.min + before.rect.size * 0.5));
        }
        at(&mut look, &mut c, 100 + leave, false, false);
        assert!(look.is_gone(), "puis plus rien à montrer");
        // on la montre bien plus tard : elle se matérialise au même endroit, et son tour reprend
        // là où il s'était arrêté
        c.step(0.0, 900);
        look.appear(&mut c, 900);
        let back = at(&mut look, &mut c, 900, false, false);
        assert_eq!(life_cell(&back), Some(life::Cell { strip: life::Strip::Arrive, index: 0 }));
        assert_eq!(back.rect, life::over_stand(before.rect));
        let arrive = life::arriving().len();
        let standing = at(&mut look, &mut c, 900 + arrive, false, false);
        assert_eq!(standing.rect, before.rect, "pas de saut");
        assert_eq!(c.tour(), tour, "son tour reprend là où il s'était arrêté");
        assert!(look.is_here());
    }

    #[test]
    fn shown_or_hidden_halfway_she_goes_back_on_her_steps_without_a_jump() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let here = entered(&mut look, &mut c, 100);
        look.vanish(&mut c, 100);
        let leave = |index| Some(life::Cell { strip: life::Strip::Leave, index });
        assert_eq!(life_cell(&at(&mut look, &mut c, 110, false, false)), leave(5));
        // montrée de nouveau : le même dessin, puis les précédents, jusqu'au premier
        look.appear(&mut c, 110);
        assert!(!look.is_away() && !look.is_here());
        let shown: Vec<_> =
            (110..121).map(|frame| life_cell(&at(&mut look, &mut c, frame, false, false))).collect();
        assert_eq!(shown[0], leave(5));
        assert_eq!(shown[1], leave(4));
        assert_eq!(shown[10], leave(0));
        let standing = at(&mut look, &mut c, 121, false, false);
        assert!(matches!(standing.drawing, Drawing::Stand(_)) && look.is_here());
        assert_eq!(standing.rect, here.rect, "elle n'a pas bougé");

        // cachée pendant qu'elle apparaît : l'arrivée à l'envers, jusqu'au trait, puis plus rien
        c.step(0.0, 300);
        look.vanish(&mut c, 300);
        at(&mut look, &mut c, 330, false, false);
        assert!(look.is_gone());
        c.step(0.0, 400);
        look.appear(&mut c, 400);
        let arrive = |index| Some(life::Cell { strip: life::Strip::Arrive, index });
        assert_eq!(life_cell(&at(&mut look, &mut c, 407, false, false)), arrive(3));
        look.vanish(&mut c, 407);
        assert!(look.is_away());
        assert_eq!(life_cell(&at(&mut look, &mut c, 407, false, false)), arrive(3));
        assert_eq!(life_cell(&at(&mut look, &mut c, 409, false, false)), arrive(2));
        assert_eq!(life_cell(&at(&mut look, &mut c, 414, false, false)), arrive(0));
        assert!(!look.is_gone());
        at(&mut look, &mut c, 415, false, false);
        assert!(look.is_gone());
        // cacher ce qui est caché, montrer ce qui est là : rien ne change
        look.vanish(&mut c, 416);
        assert!(look.is_gone());
        look.appear(&mut c, 500);
        let appearing = look.presence;
        look.appear(&mut c, 501);
        assert_eq!(look.presence, appearing);
    }

    #[test]
    fn hidden_before_she_ever_appeared_she_is_gone_at_once_and_materializes_when_shown() {
        // l'intro coupée en la cachant : elle n'était pas encore là, rien ne se joue
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        c.step(0.0, 30);
        look.hide_unseen(&mut c, 30);
        assert!(look.is_gone() && look.is_hidden() && look.is_away() && !look.is_traveling());
        assert!(!look.is_over(&c, c.position() + c.size() * 0.5), "rien ne l'attrape");
        // la cacher encore ne change rien ; montrée, elle se matérialise là où elle se tient
        look.vanish(&mut c, 40);
        assert!(look.is_gone());
        c.step(0.0, 200);
        look.appear(&mut c, 200);
        let back = at(&mut look, &mut c, 200, false, false);
        assert_eq!(life_cell(&back), Some(life::Cell { strip: life::Strip::Arrive, index: 0 }));
        at(&mut look, &mut c, 200 + life::arriving().len(), false, false);
        assert!(look.is_here());
        // sans ses planches de vie : là d'un coup, comme avant
        let mut look = dressed(true, false);
        look.wardrobe.life = None;
        let mut c = capri(&look);
        look.hide_unseen(&mut c, 0);
        assert!(look.is_gone());
        look.appear(&mut c, 10);
        assert!(look.is_here());
    }

    #[test]
    fn grabbed_while_she_materializes_she_stands_at_once_where_she_was() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.enter(&mut c, 0);
        let picture = at(&mut look, &mut c, 12, false, false);
        assert!(life_cell(&picture).is_some());
        // le masque de son arrivée l'attrape, pas le coin de sa case
        let middle = picture.rect.min + picture.rect.size * 0.5;
        assert!(look.is_over(&c, middle));
        assert!(!look.is_over(&c, picture.rect.min + Vec2::new(2.0, 2.0)));
        assert_eq!(look.grab_origin(&c, middle), None, "debout : elle reste où elle est");
        let (position, tour) = (c.position(), c.tour());
        c.grab(middle, 0.0);
        let held = at(&mut look, &mut c, 13, false, false);
        assert!(matches!(held.drawing, Drawing::Stand(_)), "debout tout de suite : {held:?}");
        assert!(look.is_here());
        assert_eq!(c.position(), position);
        // lâchée, elle flotte : son tour a repris dès qu'on l'a attrapée, à l'image 12
        c.release(0.01);
        at(&mut look, &mut c, 20, false, false);
        assert_eq!(c.tour(), tour + 8);
    }

    #[test]
    fn seated_she_fades_from_her_edge_and_comes_back_on_it_if_it_is_still_there() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        let sitting = at(&mut look, &mut c, 100, false, false);
        assert!(matches!(sitting.drawing, Drawing::Perch(cell) if cell.strip == Strip::Perch));
        let seat_line = |picture: &Picture| {
            let Drawing::Perch(cell) = picture.drawing else { panic!("{picture:?}") };
            let uv = cell.strip.seat_uv();
            picture.rect.min + Vec2::new(picture.rect.size.x * uv.x, picture.rect.size.y * uv.y)
        };
        look.vanish(&mut c, 100);
        let leave = sheets::leaving().len();
        for frame in 100..100 + leave {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(
                picture.drawing,
                Drawing::Perch(sheets::Cell { strip: Strip::PerchLeave, index: (frame - 100) as u32 / 2 })
            );
            assert!((seat_line(&picture) - EDGE).length() <= 1.0, "sur son bord");
            assert!(!look.is_over(&c, seat_line(&picture) - Vec2::new(0.0, 40.0)));
        }
        at(&mut look, &mut c, 100 + leave, false, false);
        assert!(look.is_gone());
        assert!(c.perched().is_some(), "toujours posée, cachée, comme avant");
        // montrée, toujours posée : elle réapparaît sur son bord, puis sa boucle du début
        look.appear(&mut c, 300);
        let arrive = sheets::arriving().len();
        for frame in 300..300 + arrive {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(
                picture.drawing,
                Drawing::Perch(sheets::Cell { strip: Strip::PerchArrive, index: (frame - 300) as u32 / 2 })
            );
            assert!(!look.is_here());
        }
        let back = at(&mut look, &mut c, 300 + arrive, false, false);
        assert_eq!(back.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 }));
        assert!(look.is_here() && (seat_line(&back) - EDGE).length() <= 1.0);
        // sa fenêtre bouge pendant qu'elle y apparaît ou s'en efface : elle la suit
        let moved = EDGE + Vec2::new(40.0, -20.0);
        look.vanish(&mut c, 400);
        c.ride(Perch { spot: SPOT, feet: moved });
        assert!((seat_line(&at(&mut look, &mut c, 404, false, false)) - moved).length() <= 1.0);
        look.appear(&mut c, 406);
        c.ride(Perch { spot: SPOT, feet: EDGE });
        assert!((seat_line(&at(&mut look, &mut c, 408, false, false)) - EDGE).length() <= 1.0);
        at(&mut look, &mut c, 420, false, false);
        assert!(look.is_here());

        // cachée assise, puis sa fenêtre part pendant qu'elle est cachée : montrée, elle se
        // matérialise debout, ses pieds là où elle était assise
        look.vanish(&mut c, 500);
        at(&mut look, &mut c, 500 + leave, false, false);
        assert!(look.is_gone());
        c.take_off();
        c.step(0.0, 700);
        look.appear(&mut c, 700);
        let standing = at(&mut look, &mut c, 700, false, false);
        assert_eq!(life_cell(&standing), Some(life::Cell { strip: life::Strip::Arrive, index: 0 }));
        assert!((c.feet() - EDGE).length() < 0.5);
    }

    #[test]
    fn hidden_while_she_lands_or_takes_off_she_fades_from_the_drawing_shown() {
        // en train d'arriver sur son bord : l'arrivée assise à l'envers, du dessin montré
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land(&mut look, &mut c, 1);
        assert_eq!(
            at(&mut look, &mut c, 9, false, false).drawing,
            Drawing::Perch(sheets::Cell { strip: Strip::PerchArrive, index: 4 })
        );
        look.vanish(&mut c, 9);
        assert_eq!(
            at(&mut look, &mut c, 11, false, false).drawing,
            Drawing::Perch(sheets::Cell { strip: Strip::PerchArrive, index: 3 })
        );
        at(&mut look, &mut c, 18, false, false);
        assert!(look.is_gone());

        // en train d'en repartir : son départ continue, là où il en était
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        c.take_off();
        look.update(&mut c, 100, false, false);
        at(&mut look, &mut c, 110, false, false);
        look.vanish(&mut c, 110);
        assert_eq!(
            at(&mut look, &mut c, 112, false, false).drawing,
            Drawing::Perch(sheets::Cell { strip: Strip::PerchLeave, index: 6 })
        );
        at(&mut look, &mut c, 124, false, false);
        assert!(look.is_gone());
        // montrée : sa fenêtre est loin, elle se matérialise debout
        look.appear(&mut c, 200);
        assert!(life_cell(&at(&mut look, &mut c, 200, false, false)).is_some());
    }

    #[test]
    fn without_her_life_sheets_she_comes_and_goes_at_once_in_every_wardrobe() {
        for stand in [false, true] {
            for perch in [false, true] {
                for life in [false, true] {
                    let case = format!("debout {stand}, assise {perch}, vie {life}");
                    let mut look = Look::new(wardrobe(stand, perch, life), HEIGHT);
                    let mut c = capri(&look);
                    c.step(0.0, 0);
                    look.enter(&mut c, 0);
                    let animated = stand && life;
                    assert_eq!(look.has_life(), animated, "{case}");
                    let first = at(&mut look, &mut c, 0, false, false);
                    assert_eq!(life_cell(&first).is_some(), animated, "{case} : {first:?}");
                    assert_eq!(look.is_here(), !animated, "{case}");
                    let here = at(&mut look, &mut c, 40, false, false);
                    assert!(look.is_here() && life_cell(&here).is_none(), "{case}");
                    // debout, puis posée sur une fenêtre
                    for (frame, perched) in [(40, false), (200, true)] {
                        if perched {
                            land(&mut look, &mut c, frame - 100);
                            at(&mut look, &mut c, frame, false, false);
                        }
                        look.vanish(&mut c, frame);
                        assert_eq!(look.is_gone(), !animated, "{case}, posée {perched}");
                        at(&mut look, &mut c, frame + 30, false, false);
                        assert!(look.is_gone(), "{case}, posée {perched}");
                        look.appear(&mut c, frame + 40);
                        assert_eq!(look.is_here(), !animated, "{case}, posée {perched}");
                        at(&mut look, &mut c, frame + 80, false, false);
                        assert!(look.is_here(), "{case}, posée {perched}");
                        if !animated {
                            // comme avant : son dessin d'avant, ses planches debout ou assises
                            let picture = look.picture(&c);
                            assert!(!matches!(picture.drawing, Drawing::Life(_)), "{case} : {picture:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn landed_while_she_fades_shown_seated_then_off_her_edge_she_floats_again() {
        // on la traîne et on la cache avant de la lâcher : elle s'efface debout, son tour arrêté
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        c.grab(c.position() + Vec2::new(50.0, 50.0), 0.0);
        at(&mut look, &mut c, 100, false, false);
        look.vanish(&mut c, 100);
        // lâchée doucement sur le haut d'une fenêtre pendant qu'elle s'efface : elle s'y pose
        c.step(0.0, 105);
        c.release(10.0);
        c.land(Perch { spot: SPOT, feet: EDGE });
        look.update(&mut c, 105, false, false);
        at(&mut look, &mut c, 140, false, false);
        assert!(look.is_gone());
        // montrée, toujours posée : elle réapparaît assise
        c.step(0.0, 500);
        look.appear(&mut c, 500);
        at(&mut look, &mut c, 600, false, false);
        assert!(look.is_here() && look.is_seated(&c));
        // sa fenêtre se ferme : debout, elle flotte de nouveau, sa boucle et son tour avancent
        c.take_off();
        look.update(&mut c, 600, false, false);
        let picture = at(&mut look, &mut c, 640, false, false);
        let tour = c.tour();
        let later = at(&mut look, &mut c, 700, false, false);
        assert_eq!(c.tour(), tour + 60, "son tour avance");
        assert!(matches!(later.drawing, Drawing::Stand(_)));
        let heights: std::collections::HashSet<i64> =
            (700..760).map(|frame| at(&mut look, &mut c, frame, false, false).rect.min.y as i64).collect();
        assert!(heights.len() > 1, "elle flotte : {heights:?} ; {picture:?}");
    }

    #[test]
    fn her_edge_moving_then_leaving_while_she_fades_she_stays_where_it_went() {
        let seat_line = |picture: &Picture| {
            let Drawing::Perch(cell) = picture.drawing else { panic!("{picture:?}") };
            let uv = cell.strip.seat_uv();
            picture.rect.min + Vec2::new(picture.rect.size.x * uv.x, picture.rect.size.y * uv.y)
        };
        let moved = EDGE + Vec2::new(300.0, 0.0);
        // cachée assise : elle s'efface de son bord ; il glisse, puis sa fenêtre se ferme
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        look.vanish(&mut c, 100);
        c.step(0.0, 104);
        c.ride(Perch { spot: SPOT, feet: moved });
        look.update(&mut c, 104, false, false);
        assert!((seat_line(&look.picture(&c)) - moved).length() <= 1.0, "elle suit son bord");
        c.step(0.0, 106);
        c.take_off();
        assert!((seat_line(&look.picture(&c)) - moved).length() <= 1.0, "avant le pas suivant");
        look.update(&mut c, 106, false, false);
        let picture = look.picture(&c);
        assert!((seat_line(&picture) - moved).length() <= 1.0, "là où il est allé : {picture:?}");

        // cachée pendant qu'elle arrive sur son bord : de même
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land(&mut look, &mut c, 1);
        at(&mut look, &mut c, 9, false, false);
        look.vanish(&mut c, 9);
        c.ride(Perch { spot: SPOT, feet: moved });
        look.update(&mut c, 10, false, false);
        c.take_off();
        look.update(&mut c, 11, false, false);
        assert!((seat_line(&look.picture(&c)) - moved).length() <= 1.0);
    }

    /// Là où passe sa ligne d'assise, dessinée assise.
    fn seat_line(picture: &Picture) -> Vec2 {
        let Drawing::Perch(cell) = picture.drawing else { panic!("{picture:?}") };
        let uv = cell.strip.seat_uv();
        picture.rect.min + Vec2::new(picture.rect.size.x * uv.x, picture.rect.size.y * uv.y)
    }

    #[test]
    fn changing_place_she_fades_out_here_then_appears_there_never_hidden() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        // d'un bord à un autre : son départ assis là où elle est, la fenêtre montrée
        assert!(look.travel(&mut c, 100, Way::Drawn));
        let leave = sheets::leaving().len();
        for frame in 100..100 + leave {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(
                picture.drawing,
                Drawing::Perch(sheets::Cell { strip: Strip::PerchLeave, index: (frame - 100) as u32 / 2 })
            );
            assert!((seat_line(&picture) - EDGE).length() <= 1.0);
            assert!(look.is_traveling() && look.is_away() && !look.is_hidden() && !look.is_gone());
            assert!(!look.is_over(&c, seat_line(&picture) - Vec2::new(0.0, 40.0)), "rien ne l'attrape");
        }
        assert!(!look.travel(&mut c, 110, Way::Drawn), "déjà en chemin");
        at(&mut look, &mut c, 100 + leave, false, false);
        assert!(look.is_between() && !look.is_gone(), "effacée, pas cachée : la fenêtre reste");
        // déplacée sur un autre bord : elle y apparaît assise, puis sa boucle, du début
        let there = Vec2::new(2000.0, 900.0);
        c.set_on(Perch { spot: Spot { window: 9, ..SPOT }, feet: there });
        look.arrive(&mut c, 100 + leave);
        assert!(!look.is_between() && !look.is_traveling() && !look.is_here());
        let arrive = sheets::arriving().len();
        let start = 100 + leave;
        for frame in start..start + arrive {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(
                picture.drawing,
                Drawing::Perch(sheets::Cell { strip: Strip::PerchArrive, index: (frame - start) as u32 / 2 })
            );
            assert!((seat_line(&picture) - there).length() <= 1.0, "là-bas, jamais ici");
        }
        let seated = at(&mut look, &mut c, start + arrive, false, false);
        assert_eq!(seated.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 }));
        assert!(look.is_here());

        // son départ assis, puis debout ailleurs (le bord où elle allait parti) : son arrivée debout
        // est un glitch quand même, jamais ses planches de vie ; son tour reprend à la fin
        let start = start + arrive + 50;
        at(&mut look, &mut c, start, false, false);
        assert!(look.travel(&mut c, start, Way::Drawn));
        at(&mut look, &mut c, start + leave, false, false);
        assert!(look.is_between());
        let feet = Vec2::new(600.0, 1800.0);
        c.set_at(feet);
        look.arrive(&mut c, start + leave);
        let start = start + leave;
        let first = at(&mut look, &mut c, start, false, false);
        assert!(matches!(first.drawing, Drawing::Stand(_)) && first.glitch.is_some(), "{first:?}");
        assert!((c.feet() - feet).length() < 0.5);
        let tour = c.tour();
        let standing = at(&mut look, &mut c, start + glitch::AWAY.frames() + 30, false, false);
        assert!(matches!(standing.drawing, Drawing::Stand(_)) && look.is_here() && standing.glitch.is_none());
        assert_eq!(c.tour(), tour + 30, "son tour a repris à la fin de son arrivée");
    }

    /// Le dessin de son glitch, s'il y en a un.
    fn glitch_of(picture: &Picture) -> Option<u32> {
        picture.glitch.map(|teleport| teleport.drawing)
    }

    #[test]
    fn standing_her_drawing_comes_apart_in_a_glitch_then_comes_together_there_never_her_life_sheets() {
        for way in [Way::Glitch, Way::Drawn] {
            let mut look = dressed(true, true);
            look.set_seed(77);
            let mut c = capri(&look);
            let before = entered(&mut look, &mut c, 100);
            let Drawing::Stand(cell) = before.drawing else { panic!("{before:?}") };
            let (place, tour) = (before.rect, c.tour());
            // debout : toujours dans un glitch, quelle que soit la façon voulue
            assert!(look.travel(&mut c, 100, way));
            let frames = glitch::AWAY.frames();
            assert_eq!(frames, 12, "une demi-seconde");
            for frame in 100..100 + frames {
                // (on lui parle à une image : roam la ferait revenir sur ses pas, mais sa bouche ne
                // se pose jamais sur son glitch)
                let picture = at(&mut look, &mut c, frame, frame == 104, false);
                // son dessin du moment, figé, là où il était (son tour arrêté), sans bouche
                assert_eq!(
                    (picture.drawing, picture.rect, picture.mouth),
                    (Drawing::Stand(cell), place, None)
                );
                // chaque dessin de son glitch tenu deux images, du premier au dernier (vide)
                assert_eq!(glitch_of(&picture), Some(((frame - 100) / 2) as u32), "image {frame}");
                assert!(look.is_traveling() && look.is_away() && !look.is_hidden() && !look.is_gone());
                assert!(!look.is_over(&c, place.min + place.size * 0.5), "rien ne l'attrape");
                assert_eq!(c.tour(), tour, "son tour arrêté");
            }
            // le dessin vide, le dernier : plus rien d'elle
            let last = glitch::Glitch::teleport(5, (stand::CELL_WIDTH, sheets::CELL_HEIGHT), 1, 1.0);
            assert!(last.is_empty());
            at(&mut look, &mut c, 100 + frames, false, false);
            assert!(look.is_between() && !look.is_gone(), "partie, pas cachée : la fenêtre reste");
            // déplacée : elle s'y refait, de rien jusqu'à sa boucle, à l'image où elle reprendra
            let feet = Vec2::new(600.0, 1800.0);
            c.set_at(feet);
            look.arrive(&mut c, 100 + frames);
            let start = 100 + frames;
            let mut stamp = None;
            for frame in start..start + frames {
                let picture = at(&mut look, &mut c, frame, false, false);
                assert_eq!(glitch_of(&picture), Some(5 - ((frame - start) / 2) as u32), "image {frame}");
                assert_eq!(picture.drawing, Drawing::Stand(cell), "sa boucle, là où son tour s'est arrêté");
                assert!((c.feet() - feet).length() < 0.5 && !look.is_here() && !look.is_traveling());
                // l'autre bout de son trajet : une autre graine que celle de son départ
                let seed = picture.glitch.map(|teleport| teleport.seed);
                assert!(stamp.is_none_or(|was| Some(was) == seed));
                stamp = seed;
            }
            let here = at(&mut look, &mut c, start + frames, false, false);
            assert!(look.is_here() && here.glitch.is_none() && here.drawing == Drawing::Stand(cell));
            assert_eq!(c.tour(), tour, "son tour reprend là où il s'était arrêté");
            let next = at(&mut look, &mut c, start + frames + 1, false, false);
            assert_eq!(c.tour(), tour + 1);
            assert_ne!(next.drawing, Drawing::Stand(cell), "sa boucle reprend");
        }
    }

    #[test]
    fn seated_in_a_glitch_her_seated_drawing_comes_apart_on_her_edge_and_together_on_the_next() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        let before = at(&mut look, &mut c, 105, false, false);
        let Drawing::Perch(cell) = before.drawing else { panic!("{before:?}") };
        assert!(look.travel(&mut c, 105, Way::Glitch));
        let frames = glitch::AWAY.frames();
        for frame in 105..105 + frames {
            let picture = at(&mut look, &mut c, frame, false, false);
            // sa case du moment, figée, sur son bord
            assert_eq!(picture.drawing, Drawing::Perch(cell), "image {frame}");
            assert_eq!(picture.rect, before.rect);
            assert!((seat_line(&picture) - EDGE).length() <= 1.0);
            assert_eq!(glitch_of(&picture), Some(((frame - 105) / 2) as u32));
        }
        at(&mut look, &mut c, 105 + frames, false, false);
        assert!(look.is_between());
        // sur un autre bord : sa boucle assise à son premier dessin se refait là-bas, puis repart de lui
        let there = Vec2::new(2000.0, 900.0);
        c.set_on(Perch { spot: Spot { window: 9, ..SPOT }, feet: there });
        let start = 105 + frames;
        look.arrive(&mut c, start);
        let first = sheets::sitting(true).at(0);
        for frame in start..start + frames {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(picture.drawing, Drawing::Perch(first), "image {frame}");
            assert!((seat_line(&picture) - there).length() <= 1.0, "là-bas, jamais ici");
            assert_eq!(glitch_of(&picture), Some(5 - ((frame - start) / 2) as u32));
        }
        let seated = at(&mut look, &mut c, start + frames, false, false);
        assert!(look.is_here() && seated.glitch.is_none() && seated.drawing == Drawing::Perch(first));
        let next = at(&mut look, &mut c, start + frames + 1, false, false);
        assert_eq!(next.drawing, Drawing::Perch(sheets::sitting(true).at(1)), "sa boucle repart de là");
        // d'un bord vers debout : le glitch aux deux bouts (son départ assis dans un glitch)
        let start = start + frames + 50;
        at(&mut look, &mut c, start, false, false);
        assert!(look.travel(&mut c, start, Way::Glitch));
        let leaving = at(&mut look, &mut c, start, false, false);
        assert!(matches!(leaving.drawing, Drawing::Perch(_)) && glitch_of(&leaving) == Some(0));
    }

    #[test]
    fn on_a_trip_her_life_sheets_never_show_whatever_happens_on_the_way() {
        // chaque façon, chaque bout, avec ou sans ses planches de vie, cachée ou parlée en chemin
        for life in [true, false] {
            for way in [Way::Glitch, Way::Drawn] {
                for seated_here in [true, false] {
                    for seated_there in [true, false] {
                        for turn in [None, Some(3u64), Some(15)] {
                            let mut look = Look::new(wardrobe(true, true, life), HEIGHT);
                            let mut c = capri(&look);
                            if seated_here {
                                land(&mut look, &mut c, 0);
                                at(&mut look, &mut c, 100, false, false);
                            } else {
                                entered(&mut look, &mut c, 100);
                            }
                            assert!(look.travel(&mut c, 100, way));
                            let mut frame = 100;
                            let mut moved = false;
                            while !look.is_here() {
                                if look.is_between() && !moved {
                                    moved = true;
                                    if seated_there {
                                        c.set_on(Perch {
                                            spot: Spot { window: 9, ..SPOT },
                                            feet: Vec2::new(2000.0, 900.0),
                                        });
                                    } else {
                                        c.set_at(Vec2::new(600.0, 1800.0));
                                    }
                                    look.arrive(&mut c, frame);
                                }
                                if turn == Some(frame - 100) {
                                    look.turn_back(&mut c, frame);
                                }
                                let picture = at(&mut look, &mut c, frame, false, false);
                                let case =
                                    format!("vie {life}, {way:?}, {seated_here} → {seated_there}, {turn:?}");
                                if let Drawing::Life(cell) = picture.drawing {
                                    panic!("{case}, image {frame} : {cell:?}");
                                }
                                // debout, toujours un glitch ; assise, la façon voulue
                                let standing = !matches!(picture.drawing, Drawing::Perch(_));
                                let glitched = picture.glitch.is_some();
                                if standing && !look.is_here() {
                                    assert!(glitched, "{case}, image {frame} : {picture:?}");
                                }
                                if !standing && way == Way::Drawn && seated_here && !look.is_here() {
                                    assert!(!glitched, "{case}, image {frame} : {picture:?}");
                                }
                                frame += 1;
                                assert!(frame < 200, "{case}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn talked_to_while_she_comes_apart_she_comes_back_together_from_where_her_glitch_is() {
        for seated in [false, true] {
            let mut look = dressed(true, true);
            let mut c = capri(&look);
            if seated {
                land(&mut look, &mut c, 0);
                at(&mut look, &mut c, 100, false, false);
            } else {
                entered(&mut look, &mut c, 100);
            }
            let before = look.picture(&c);
            assert!(look.travel(&mut c, 100, Way::Glitch));
            assert_eq!(glitch_of(&at(&mut look, &mut c, 107, false, false)), Some(3));
            look.turn_back(&mut c, 107);
            assert!(!look.is_traveling() && !look.is_hidden() && !look.is_here());
            // à l'envers, d'où il en est, sans saut : le même dessin, à la même place
            let mut last = 3;
            for frame in 108..115 {
                let picture = at(&mut look, &mut c, frame, false, false);
                let Some(drawing) = glitch_of(&picture) else { break };
                assert!(drawing <= last, "image {frame} : {drawing} après {last}");
                last = drawing;
                assert_eq!((picture.drawing, picture.rect), (before.drawing, before.rect), "{seated}");
            }
            // là où elle était, à l'image où son glitch finit (son tour reprend alors)
            let back = at(&mut look, &mut c, 115, false, false);
            assert!(look.is_here() && back.glitch.is_none() && back.rect == before.rect, "là où elle était");
        }
        // assise, son bord parti pendant qu'elle se défaisait : elle se refait debout, d'où il en est
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        at(&mut look, &mut c, 106, false, false);
        c.take_off();
        look.turn_back(&mut c, 106);
        let picture = at(&mut look, &mut c, 106, false, false);
        assert!(
            matches!(picture.drawing, Drawing::Stand(_)) && glitch_of(&picture) == Some(3),
            "{picture:?}"
        );
        // son dessin debout figé le temps qu'elle se refait (son tour arrêté), puis son tour reprend
        let (tour, rect) = (c.tour(), picture.rect);
        let mut frame = 106;
        while !look.is_here() {
            frame += 1;
            let picture = at(&mut look, &mut c, frame, false, false);
            if look.is_here() {
                break;
            }
            assert_eq!((c.tour(), picture.rect), (tour, rect), "image {frame} : figée");
            assert!(frame < 130);
        }
        assert_eq!(c.tour(), tour, "là : son tour reprend d'où il s'était arrêté");
        at(&mut look, &mut c, frame + 5, false, false);
        assert_eq!(c.tour(), tour + 5, "et tourne");
        // partie, pas encore déplacée : elle se refait là, de rien
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        at(&mut look, &mut c, 112, false, false);
        assert!(look.is_between());
        look.turn_back(&mut c, 112);
        assert_eq!(glitch_of(&at(&mut look, &mut c, 112, false, false)), Some(5));
    }

    #[test]
    fn seated_and_brought_back_in_her_glitch_her_loop_goes_on_from_the_drawing_it_froze_on() {
        let arrive = sheets::arriving().len();
        // assise depuis un moment (sa boucle au dessin 13, 17, 25, 42), ou en train d'arriver sur son
        // bord ; on lui parle, ou on la cache puis on la montre, son bord toujours là
        for (at, sitting) in
            [(arrive + 13, true), (arrive + 17, true), (arrive + 25, true), (arrive + 42, true), (10, false)]
        {
            for hidden in [false, true] {
                let mut look = dressed(true, true);
                let mut c = capri(&look);
                land(&mut look, &mut c, 0);
                let before = at_frame(&mut look, &mut c, at);
                let Drawing::Perch(frozen) = before.drawing else { panic!("{before:?}") };
                assert!(look.travel(&mut c, at, Way::Glitch));
                at_frame(&mut look, &mut c, at + 5);
                if hidden {
                    look.vanish(&mut c, at + 5);
                    look.appear(&mut c, at + 5);
                } else {
                    look.turn_back(&mut c, at + 5);
                }
                let mut frame = at + 5;
                let mut last = before;
                while !look.is_here() {
                    frame += 1;
                    last = at_frame(&mut look, &mut c, frame);
                    assert!(frame < at + 40);
                }
                let case = format!("assise {sitting}, à l'image {at}, cachée {hidden}");
                // là : exactement le dessin où elle s'était figée, sans saut, puis la suite de sa boucle
                // (ou de son arrivée)
                assert_eq!(last.drawing, Drawing::Perch(frozen), "{case} : {last:?}");
                let next = |look: &mut Look, c: &mut Capri, frame| match at_frame(look, c, frame).drawing {
                    Drawing::Perch(cell) => cell,
                    other => panic!("{case} : {other:?}"),
                };
                if sitting {
                    let f0 = at - arrive;
                    let expected: Vec<_> =
                        (1..=2).map(|k| look.sitting_loop((f0 + k) / TOUR).at(f0 + k)).collect();
                    assert_eq!(next(&mut look, &mut c, frame + 1), expected[0], "{case}");
                    assert_eq!(next(&mut look, &mut c, frame + 2), expected[1], "{case}");
                } else {
                    assert_eq!(next(&mut look, &mut c, frame + 2), sheets::arriving().at(12), "{case}");
                }
            }
        }
    }

    #[test]
    fn lying_she_leaves_by_her_lying_drawings_whatever_the_way() {
        for way in [Way::Glitch, Way::Drawn] {
            let (mut look, mut c, frame) = lying();
            assert!(look.travel(&mut c, frame, way));
            for f in frame..frame + 6 {
                let picture = at(&mut look, &mut c, f, false, false);
                let Drawing::Lie(cell) = picture.drawing else { panic!("{way:?}, image {f} : {picture:?}") };
                assert_eq!(cell.strip, lie::Strip::LieLeave, "{way:?}");
                assert!(picture.glitch.is_none(), "{way:?} : son départ allongé, jamais un glitch");
            }
        }
    }

    #[test]
    fn on_a_ledge_without_her_seated_sheets_she_comes_together_standing() {
        // posée sur un bord, sans ses planches assises : elle s'y refait debout, dans un glitch
        for way in [Way::Glitch, Way::Drawn] {
            let mut look = dressed(true, false);
            let mut c = capri(&look);
            let before = entered(&mut look, &mut c, 100);
            let Drawing::Stand(_) = before.drawing else { panic!("{before:?}") };
            assert!(look.travel(&mut c, 100, way));
            at(&mut look, &mut c, 112, false, false);
            assert!(look.is_between());
            c.set_on(Perch { spot: Spot { window: 9, ..SPOT }, feet: Vec2::new(2000.0, 900.0) });
            look.arrive(&mut c, 112);
            for frame in 112..124 {
                let picture = at(&mut look, &mut c, frame, false, false);
                assert!(matches!(picture.drawing, Drawing::Stand(_)), "{way:?}, image {frame} : {picture:?}");
                assert!(picture.glitch.is_some(), "{way:?}, image {frame}");
            }
            let here = at(&mut look, &mut c, 124, false, false);
            assert!(look.is_here() && matches!(here.drawing, Drawing::Stand(_)) && here.glitch.is_none());
        }
    }

    #[test]
    fn hidden_while_she_leaves_her_edge_by_her_drawings_she_finishes_there_and_comes_back_there() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        assert!(look.travel(&mut c, 100, Way::Drawn));
        let leaving = |picture: Picture| match picture.drawing {
            Drawing::Perch(cell) if cell.strip == Strip::PerchLeave => cell.index,
            other => panic!("{other:?}"),
        };
        assert_eq!(leaving(at(&mut look, &mut c, 104, false, false)), 2);
        // cachée : son départ assis continue, cachée, sur son bord, sans glitch
        look.vanish(&mut c, 104);
        assert!(look.is_hidden() && !look.is_traveling());
        let mut frame = 104;
        let mut last = 2;
        while !look.is_gone() {
            frame += 1;
            let picture = at(&mut look, &mut c, frame, false, false);
            if look.is_gone() {
                break;
            }
            assert!(picture.glitch.is_none() && (seat_line(&picture) - EDGE).length() <= 1.0);
            let index = leaving(picture);
            assert!(index >= last, "image {frame} : {index} après {last}");
            last = index;
            assert!(frame < 200);
        }
        assert_eq!(last as u64 + 1, sheets::leaving().len() / 2, "jusqu'au bout de son départ");
        // montrée : sur son bord, toujours là, par son arrivée assise (comme quand on la montre)
        look.appear(&mut c, 300);
        let back = at(&mut look, &mut c, 300, false, false);
        assert_eq!(back.drawing, Drawing::Perch(sheets::Cell { strip: Strip::PerchArrive, index: 0 }));
        assert!((seat_line(&back) - EDGE).length() <= 1.0 && back.glitch.is_none());
    }

    /// Fait avancer Capri et son dessin jusqu'à l'image `frame` (ni parole ni musique).
    fn at_frame(look: &mut Look, c: &mut Capri, frame: u64) -> Picture {
        at(look, c, frame, false, false)
    }

    #[test]
    fn hidden_on_a_glitched_trip_she_comes_apart_where_she_was_and_nothing_of_her_stays() {
        // cachée en se défaisant : le même glitch continue, cachée ; son dernier dessin, vide, puis partie
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let before = entered(&mut look, &mut c, 100);
        let position = c.position();
        assert!(look.travel(&mut c, 100, Way::Glitch));
        assert_eq!(glitch_of(&at(&mut look, &mut c, 104, false, false)), Some(2));
        look.vanish(&mut c, 104);
        assert!(look.is_hidden() && !look.is_traveling());
        assert_eq!(glitch_of(&at(&mut look, &mut c, 106, false, false)), Some(3));
        let last = at(&mut look, &mut c, 111, false, false);
        assert_eq!(glitch_of(&last), Some(5), "le dernier dessin présenté : vide");
        at(&mut look, &mut c, 112, false, false);
        assert!(look.is_gone());
        // montrée : elle réapparaît là où elle était, comme quand on la montre (ses planches de vie)
        look.appear(&mut c, 200);
        let back = at(&mut look, &mut c, 200, false, false);
        assert!(life_cell(&back).is_some() && c.position() == position && back.glitch.is_none());
        assert_eq!(back.rect.min.x, life::over_stand(before.rect).min.x);
        // cachée en se refaisant là-bas : elle se défait de nouveau, d'où elle en est, puis partie
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        at(&mut look, &mut c, 112, false, false);
        c.set_at(Vec2::new(600.0, 1800.0));
        look.arrive(&mut c, 112);
        assert_eq!(glitch_of(&at(&mut look, &mut c, 118, false, false)), Some(2));
        look.vanish(&mut c, 118);
        let mut drawn = Vec::new();
        for frame in 119..140 {
            let picture = at(&mut look, &mut c, frame, false, false);
            if look.is_gone() {
                break;
            }
            drawn.push(glitch_of(&picture).expect("son glitch"));
        }
        assert!(look.is_gone() && drawn.windows(2).all(|pair| pair[0] <= pair[1]), "{drawn:?}");
        assert_eq!(drawn.last(), Some(&5), "le dernier dessin présenté : vide");
        // montrée pendant qu'elle se défait (cachée) : elle se refait d'où elle en est
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        at(&mut look, &mut c, 106, false, false);
        look.vanish(&mut c, 106);
        look.appear(&mut c, 106);
        assert!(!look.is_hidden() && !look.is_traveling());
        assert_eq!(glitch_of(&at(&mut look, &mut c, 107, false, false)), Some(2));
    }

    #[test]
    fn at_zero_strength_she_leaves_and_appears_at_once_and_her_drawn_way_is_unchanged() {
        for strength in [0.0, -1.0, f32::NAN] {
            let mut look = dressed(true, true);
            look.set_teleport_strength(strength);
            let mut c = capri(&look);
            entered(&mut look, &mut c, 100);
            assert!(look.travel(&mut c, 100, Way::Glitch) && look.is_between(), "partie d'un coup");
            c.set_at(Vec2::new(600.0, 1800.0));
            look.arrive(&mut c, 100);
            let here = at(&mut look, &mut c, 100, false, false);
            assert!(look.is_here() && here.glitch.is_none() && matches!(here.drawing, Drawing::Stand(_)));
            // assise, dans un glitch : d'un coup aussi ; par les dessins de son artiste : comme avant
            land(&mut look, &mut c, 200);
            at(&mut look, &mut c, 300, false, false);
            assert!(look.travel(&mut c, 300, Way::Glitch) && look.is_between());
            c.set_on(Perch { spot: Spot { window: 9, ..SPOT }, feet: Vec2::new(2000.0, 900.0) });
            look.arrive(&mut c, 300);
            let seated = at(&mut look, &mut c, 300, false, false);
            assert!(look.is_here() && seated.drawing == Drawing::Perch(sheets::sitting(true).at(0)));
            at(&mut look, &mut c, 400, false, false);
            assert!(look.travel(&mut c, 400, Way::Drawn));
            let leaving = at(&mut look, &mut c, 401, false, false);
            assert_eq!(leaving.drawing, Drawing::Perch(sheets::Cell { strip: Strip::PerchLeave, index: 0 }));
        }
    }

    #[test]
    fn without_her_sheets_she_teleports_all_the_same_with_the_drawing_she_has() {
        // sans ses planches de vie, debout, et son dessin d'avant sans aucune planche
        for (stand_sheets, perch_sheets) in [(true, true), (false, true), (false, false), (true, false)] {
            let mut look = Look::new(wardrobe(stand_sheets, perch_sheets, false), HEIGHT);
            let mut c = capri(&look);
            at(&mut look, &mut c, 100, false, false);
            assert!(look.travel(&mut c, 100, Way::Glitch));
            let picture = at(&mut look, &mut c, 100, false, false);
            let expected = if stand_sheets {
                matches!(picture.drawing, Drawing::Stand(_))
            } else {
                picture.drawing == Drawing::Cutout
            };
            assert!(
                expected && glitch_of(&picture) == Some(0),
                "{stand_sheets} {perch_sheets} : {picture:?}"
            );
            // son dessin d'avant garde son trait qui bout et sa copie violette
            if !stand_sheets {
                assert!(picture.ghost != Vec2::ZERO);
            }
            at(&mut look, &mut c, 112, false, false);
            assert!(look.is_between());
            c.set_at(Vec2::new(600.0, 1800.0));
            look.arrive(&mut c, 112);
            assert_eq!(glitch_of(&at(&mut look, &mut c, 112, false, false)), Some(5));
            assert!(!look.is_here());
        }
    }

    #[test]
    fn without_her_life_sheets_hidden_in_her_glitch_then_shown_her_tour_goes_on() {
        // (trouvé par les gestes au hasard : son tour, arrêté par son glitch, restait figé)
        for (stand_sheets, arriving) in [(true, true), (true, false), (false, true), (false, false)] {
            let mut look = Look::new(wardrobe(stand_sheets, true, false), HEIGHT);
            let mut c = capri(&look);
            at(&mut look, &mut c, 100, false, false);
            assert!(look.travel(&mut c, 100, Way::Glitch));
            let mut frame = 100;
            if arriving {
                at(&mut look, &mut c, 112, false, false);
                c.set_at(Vec2::new(600.0, 1800.0));
                look.arrive(&mut c, 112);
                frame = 115;
            } else {
                frame += 3;
            }
            at(&mut look, &mut c, frame, false, false);
            look.vanish(&mut c, frame);
            while !look.is_gone() {
                frame += 1;
                at(&mut look, &mut c, frame, false, false);
                assert!(frame < 200);
            }
            // montrée : là d'un coup (sans ses planches de vie), et son tour reprend
            look.appear(&mut c, 300);
            at(&mut look, &mut c, 300, false, false);
            assert!(look.is_here());
            let tour = c.tour();
            at(&mut look, &mut c, 310, false, false);
            assert_eq!(c.tour(), tour + 10, "{stand_sheets} {arriving} : son tour figé");
        }
    }

    #[test]
    fn her_glitch_is_the_same_for_the_same_frames_and_another_on_each_end_and_trip() {
        let trip = |seed: u64, from: u64| {
            let mut look = dressed(true, true);
            look.set_seed(seed);
            let mut c = capri(&look);
            entered(&mut look, &mut c, from);
            assert!(look.travel(&mut c, from, Way::Glitch));
            let mut seen = Vec::new();
            for frame in from..from + 24 {
                if look.is_between() {
                    c.set_at(Vec2::new(600.0, 1800.0));
                    look.arrive(&mut c, frame);
                }
                seen.push(at(&mut look, &mut c, frame, false, false).glitch.expect("son glitch"));
            }
            seen
        };
        assert_eq!(trip(5, 100), trip(5, 100), "la même vie, le même glitch");
        let one = trip(5, 100);
        assert_ne!(one[0].seed, one[23].seed, "son départ et son arrivée");
        assert_ne!(one[0].seed, trip(5, 300)[0].seed, "un autre trajet");
        assert_ne!(one[0].seed, trip(6, 100)[0].seed, "une autre vie");
        assert!(one.iter().all(|teleport| teleport.strength == glitch::TELEPORT_STRENGTH));
    }

    /// Sur le côté `side` d'une fenêtre (n° 4), son point d'accroche en (1500, 900).
    fn side_of(side: Side) -> crate::perch::Lurk {
        let spot = crate::perch::FlankSpot {
            support: crate::perch::Support::Window(4),
            side,
            along: 700.0,
            top: 200.0,
            height: 1400.0,
        };
        crate::perch::Lurk { spot, at: Vec2::new(1500.0, 900.0) }
    }

    /// Effacée pour changer de place, puis mise derrière le côté `side` d'une fenêtre : elle y
    /// arrive à l'image rendue.
    fn to_a_side(look: &mut Look, c: &mut Capri, side: Side) -> u64 {
        entered(look, c, 100);
        assert!(look.travel(c, 100, Way::Glitch));
        let mut frame = 100;
        while !look.is_between() {
            frame += 1;
            at(look, c, frame, false, false);
            assert!(frame < 300, "effacée");
        }
        c.lurk_on(side_of(side), look.lurk_fit().expect("ses planches debout"));
        look.arrive(c, frame);
        frame
    }

    /// Un pas : son corps avance d'un vingt-quatrième de seconde, puis son dessin.
    fn glide(look: &mut Look, c: &mut Capri, frame: u64) -> Picture {
        c.step(1.0 / 24.0, frame);
        look.update(c, frame, false, false);
        look.picture(c)
    }

    #[test]
    fn lurking_she_glides_out_leaning_cut_at_the_edge_then_back_and_never_her_life_sheets() {
        for side in Side::ALL {
            let mut look = dressed(true, true);
            let mut c = capri(&look);
            let mut frame = to_a_side(&mut look, &mut c, side);
            let o = side.outward();
            assert!(!look.is_here() && !look.is_traveling() && !look.is_hidden());
            // elle sort de derrière la fenêtre : sa boucle debout, penchée, coupée au bord ; sa
            // position glisse vers l'extérieur, sans jamais reculer
            let mut last = None;
            let mut steps = 0;
            while !look.is_here() {
                frame += 1;
                steps += 1;
                let picture = glide(&mut look, &mut c, frame);
                assert!(matches!(picture.drawing, Drawing::Stand(_)), "{side:?} : {picture:?}");
                let lean = picture.lean.expect("penchée");
                assert_eq!((lean.wall, lean.side, lean.angle), (1500.0, side, stand::lean(side)));
                if let Some(last) = last {
                    assert!((lean.pivot.x - last) * o >= 0.0, "{side:?} : elle recule");
                }
                last = Some(lean.pivot.x);
                // derrière la fenêtre, rien ne l'attrape
                assert!(!look.is_over(&c, Vec2::new(1500.0 - o * 3.0, lean.pivot.y)));
                assert!(steps < 40, "{side:?} : elle n'en finit pas de sortir");
            }
            assert!((steps as f32 / 24.0 - crate::body::GLIDE).abs() < 0.1, "{side:?} : {steps} pas");
            // sortie : sa hanche derrière le bord, ses yeux dehors, à `EYE_MARGIN` du bord au plus près
            let picture = look.picture(&c);
            let lean = picture.lean.expect("penchée");
            let k = picture.rect.size.x / stand::CELL_WIDTH as f32;
            assert!(((lean.pivot.x - 1500.0) * o - stand::hip_out(side) * k).abs() <= 1.0, "{lean:?}");
            assert!((lean.pivot.y - 900.0).abs() <= 1.0);
            let ((x0, y0), (x1, y1)) = stand::EYES;
            for (x, y) in [(x0, y0), (x1 + 1, y0), (x1 + 1, y1 + 1), (x0, y1 + 1)] {
                let eye = lean.turned(picture.rect.min + Vec2::new(x as f32, y as f32) * k);
                assert!((eye.x - 1500.0) * o >= stand::EYE_MARGIN * k - 1.0, "{side:?} : {eye:?}");
                assert!(lean.shows(eye));
            }
            // ce qui se voit d'elle l'attrape : le milieu de ses yeux
            let eyes = Vec2::new((x0 + x1 + 1) as f32 / 2.0, (y0 + y1 + 1) as f32 / 2.0);
            let face = lean.turned(picture.rect.min + eyes * k);
            assert!(look.is_over(&c, face), "{side:?}");
            // son bandeau : au-dessus de sa tête penchée, rien derrière la fenêtre
            let shown = look.shown(&c);
            assert!(shown.min.x <= face.x && face.x <= shown.max().x, "{side:?} : {shown:?}");
            assert!((shown.min.x - 1500.0) * o >= -0.01 && (shown.max().x - 1500.0) * o >= -0.01);
            assert!(shown.min.y < face.y - 50.0 * k && shown.max().y > face.y, "{side:?} : {shown:?}");
            // ni sourire, ni sommeil, ni marche : un clic n'y fait rien
            assert_eq!(look.poke(&mut c, frame), None);
            assert!(!look.cheer(&mut c, frame) && !look.walk(&mut c, frame, 100.0));
            // elle parle : sa bouche, penchée avec elle
            c.step(1.0 / 24.0, frame + 1);
            look.update(&mut c, frame + 1, true, false);
            let talking = look.picture(&c);
            assert!(talking.mouth.is_some() && talking.lean == Some(lean));
            // elle repart : elle se retire derrière la fenêtre, toujours sa boucle, jamais sa vie
            frame += 2;
            assert!(look.travel(&mut c, frame, Way::Glitch));
            let mut steps = 0;
            while !look.is_between() {
                frame += 1;
                steps += 1;
                let picture = glide(&mut look, &mut c, frame);
                assert!(
                    matches!(picture.drawing, Drawing::Stand(_)) && picture.lean.is_some(),
                    "{picture:?}"
                );
                assert!(look.is_traveling() && !look.is_here());
                assert!(steps < 40);
            }
            // partie : rien ne se voit d'elle
            let shown = look.shown(&c);
            assert!(shown.size.x.abs() < 0.01, "{side:?} : {shown:?}");
        }
    }

    #[test]
    fn hidden_or_shown_while_she_glides_she_turns_back_from_where_she_is() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Left);
        for _ in 0..5 {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        let out = c.lurk_out().unwrap();
        assert!(out > 0.2 && out < 0.9, "{out}");
        // cachée en sortant : elle se retire d'où elle en est
        let before = c.position();
        look.vanish(&mut c, frame);
        assert!(look.is_hidden() && !look.is_gone());
        frame += 1;
        glide(&mut look, &mut c, frame);
        assert!(c.lurk_out().unwrap() < out && (c.position() - before).length() < 30.0);
        // montrée en se retirant : elle ressort
        look.appear(&mut c, frame);
        assert!(!look.is_hidden());
        let back = c.lurk_out().unwrap();
        frame += 1;
        glide(&mut look, &mut c, frame);
        assert!(c.lurk_out().unwrap() > back);
        // cachée jusqu'au bout : partie, la fenêtre peut se cacher ; montrée, elle ressort
        look.vanish(&mut c, frame);
        while !look.is_gone() {
            frame += 1;
            glide(&mut look, &mut c, frame);
            assert!(frame < 1000);
        }
        assert_eq!(c.lurk_out(), Some(0.0));
        look.appear(&mut c, frame);
        while !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
            assert!(frame < 1000);
        }
        assert_eq!(c.lurk_out(), Some(1.0));
    }

    #[test]
    fn her_side_gone_while_she_glides_she_stands_whole_where_she_is() {
        // en sortant : debout, là, tout de suite
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Right);
        frame += 3;
        glide(&mut look, &mut c, frame);
        c.take_off();
        let picture = glide(&mut look, &mut c, frame + 1);
        assert!(look.is_here() && picture.lean.is_none() && matches!(picture.drawing, Drawing::Stand(_)));
        // en se retirant pour partir : debout, elle s'efface comme d'habitude, et part
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Right);
        while !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        assert!(look.travel(&mut c, frame, Way::Glitch));
        frame += 2;
        glide(&mut look, &mut c, frame);
        c.take_off();
        frame += 1;
        // (pour changer de place : debout, elle se défait dans un glitch, jamais ses planches de vie)
        let picture = glide(&mut look, &mut c, frame);
        assert!(
            matches!(picture.drawing, Drawing::Stand(_))
                && picture.glitch.is_some()
                && picture.lean.is_none(),
            "{picture:?}"
        );
        while !look.is_between() {
            frame += 1;
            let picture = glide(&mut look, &mut c, frame);
            assert!(life_cell(&picture).is_none() && look.is_traveling());
            assert!(frame < 1000);
        }
        // cachée en se retirant, son côté parti : debout, elle s'efface comme quand on la cache
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Right);
        while !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        look.vanish(&mut c, frame);
        frame += 2;
        glide(&mut look, &mut c, frame);
        c.take_off();
        frame += 1;
        let picture = glide(&mut look, &mut c, frame);
        assert!(life_cell(&picture).is_some_and(|cell| cell.strip == life::Strip::Leave), "{picture:?}");
        // partie derrière sa fenêtre, qui s'en va : rien à montrer, comme d'habitude
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Left);
        look.vanish(&mut c, frame);
        while !look.is_gone() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        c.take_off();
        glide(&mut look, &mut c, frame + 1);
        assert!(look.is_gone());
    }

    #[test]
    fn lurking_her_click_mask_stops_short_of_the_edge_by_its_turned_margin() {
        // la dilatation de son masque (un carré), penchée de 22°, porte de 3·(cos + sin) en largeur
        let edge = lurk_edge(stand::lean(Side::Left));
        assert!((edge - 3.0 * (22f32.to_radians().cos() + 22f32.to_radians().sin())).abs() < 1e-4);
        assert!((edge - 3.906).abs() < 1e-3 && lurk_edge(0.0) == MASK_GROW);
        for side in Side::ALL {
            let mut look = dressed(true, true);
            let mut c = capri(&look);
            let mut frame = to_a_side(&mut look, &mut c, side);
            while !look.is_here() {
                frame += 1;
                glide(&mut look, &mut c, frame);
            }
            // son masque est plein : seule la distance au bord décide, à la hauteur de sa hanche
            let picture = look.picture(&c);
            let k = picture.rect.size.x / stand::CELL_WIDTH as f32;
            let lean = picture.lean.unwrap();
            let at = |gap: f32| Vec2::new(1500.0 + side.outward() * gap, lean.pivot.y);
            assert!(!look.is_over(&c, at(edge * k - 0.2)), "{side:?} : dans la marge");
            assert!(look.is_over(&c, at(edge * k + 0.2)), "{side:?} : au-delà");
        }
    }

    #[test]
    fn grabbed_lurking_she_straightens_around_what_the_cursor_holds() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Left);
        while !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        let picture = look.picture(&c);
        let lean = picture.lean.unwrap();
        // le curseur sur ses yeux
        let k = picture.rect.size.x / stand::CELL_WIDTH as f32;
        let held = Vec2::new(65.0, 115.0);
        let cursor = lean.turned(picture.rect.min + held * k);
        let origin = look.grab_origin(&c, cursor).expect("guettant");
        c.grab_at(cursor, origin, 0.0);
        let after = at(&mut look, &mut c, frame + 1, false, false);
        assert!(after.lean.is_none() && c.lurking().is_none() && c.is_held());
        // le même endroit d'elle sous le curseur, à un pixel près (son image arrondie)
        let now = after.rect.min + held * k;
        assert!((now - cursor).length() <= 1.5, "{now:?} / {cursor:?}");
    }

    #[test]
    fn grabbed_lurking_near_the_edges_of_the_screen_what_the_cursor_holds_stays_under_it() {
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        for height in [240.0, 480.0, 840.0] {
            let mut look = Look::new(wardrobe(true, true, true), height);
            let (need, fit) = (look.lurk_stature().unwrap(), look.lurk_fit().unwrap());
            // son côté au plus près du bord de l'écran qu'il permet, et le haut de la fenêtre tout en haut
            let left = need.on(Side::Left).left + 0.5;
            let right = screen.max().x - need.on(Side::Right).right - 0.5;
            let windows = [
                crate::perch::Seen {
                    id: 1,
                    rect: Rect::new(Vec2::new(left, 0.0), Vec2::new(1500.0, 1964.0)),
                },
                crate::perch::Seen {
                    id: 2,
                    rect: Rect::new(Vec2::new(right - 1500.0, 0.0), Vec2::new(1500.0, 1964.0)),
                },
            ];
            for (index, window) in windows.iter().enumerate() {
                let flanks = crate::perch::flanks(&windows[index..=index], screen, need);
                for flank in &flanks {
                    for y in [flank.lo, flank.hi] {
                        let mut c = Capri::new(look.standing_size(), screen, Vec2::new(1000.0, 800.0));
                        c.set_feet(look.standing_feet());
                        c.step(0.0, 0);
                        look.enter(&mut c, 0);
                        c.lurk_on(flank.at(y), fit);
                        c.emerge();
                        for frame in 1..40 {
                            glide(&mut look, &mut c, frame);
                        }
                        assert!(look.is_here(), "{window:?}");
                        let picture = look.picture(&c);
                        let lean = picture.lean.unwrap();
                        let k = picture.rect.size.x / stand::CELL_WIDTH as f32;
                        for held in [
                            Vec2::new(66.0, 30.0),
                            Vec2::new(66.0, 60.0),
                            Vec2::new(40.0, 80.0),
                            Vec2::new(66.0, 115.0),
                        ] {
                            let cursor = lean.turned(picture.rect.min + held * k);
                            if !look.is_over(&c, cursor) {
                                continue;
                            }
                            let mut h = c.clone();
                            assert!(look.hold(&mut h, &Grab { at: cursor, since: 0.0, trail: Vec::new() }));
                            let now = h.position() + held * k;
                            assert!(
                                (now - cursor).length() < 1e-2,
                                "{height} px, {:?} : le point tenu à {} px du curseur",
                                flank.side,
                                (now - cursor).length()
                            );
                        }
                    }
                }
            }
        }
    }

    /// Ses tailles sur un écran Retina : 40 %, 80 %, 100 % et 140 % de sa hauteur d'origine.
    const SIZES: [f32; 4] = [240.0, 480.0, 600.0, 840.0];

    /// À la hauteur `height`, effacée pour changer de place, puis mise au bord de l'écran de la pose
    /// `side` (le gauche pour `Side::Right`), son point d'accroche à la hauteur `along` de ce bord
    /// (de 0, son haut, à 1, son bas) ; elle en sort à l'image rendue.
    fn to_an_edge(height: f32, side: Side, along: f32) -> (Look, Capri, u64) {
        let mut look = Look::new(wardrobe(true, true, true), height);
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        let mut frame = 100;
        while !look.is_between() {
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
            assert!(frame < 300, "effacée");
        }
        let edge = crate::perch::edges(c.bounds(), look.lurk_stature().unwrap())
            .into_iter()
            .find(|edge| edge.side == side)
            .expect("un bord de l'écran où elle tient");
        c.lurk_on(edge.at(edge.lo + (edge.hi - edge.lo) * along), look.lurk_fit().unwrap());
        look.arrive(&mut c, frame);
        (look, c, frame)
    }

    #[test]
    fn from_an_edge_of_the_screen_she_leans_inward_and_only_what_is_inside_shows_and_catches() {
        for height in SIZES {
            for side in Side::ALL {
                for along in [0.0, 0.5, 1.0] {
                    let (mut look, mut c, mut frame) = to_an_edge(height, side, along);
                    let screen = c.bounds();
                    let wall = if side == Side::Right { screen.min.x } else { screen.max().x };
                    // elle sort en glissant : ce qui se voit d'elle, toujours dans l'écran
                    while !look.is_here() {
                        frame += 1;
                        let picture = glide(&mut look, &mut c, frame);
                        assert!(matches!(picture.drawing, Drawing::Stand(_)));
                        let seen = look.visible(&c);
                        assert!(
                            seen.min.x >= screen.min.x - 0.01 && seen.max().x <= screen.max().x + 0.01,
                            "{height}, {side:?} : {seen:?}"
                        );
                        assert!(frame < 200);
                    }
                    let picture = look.picture(&c);
                    let lean = picture.lean.expect("penchée");
                    // penchée vers l'intérieur de l'écran, coupée à son bord ; son corps dépasse de
                    // l'écran, ce qui se voit d'elle jamais, et jamais vide
                    assert_eq!((lean.wall, lean.side, lean.angle), (wall, side, stand::lean(side)));
                    let inward = if side == Side::Right { 1.0 } else { -1.0 };
                    assert_eq!(side.outward(), inward, "{side:?} : vers l'intérieur de l'écran");
                    assert!(c.position().x < screen.min.x || c.position().x + c.size().x > screen.max().x);
                    let seen = look.visible(&c);
                    assert!(seen.size.x > 1.0 && seen.size.y > 1.0, "{height}, {side:?} : {seen:?}");
                    assert!(
                        seen.min.x >= screen.min.x - 0.01
                            && seen.max().x <= screen.max().x + 0.01
                            && seen.min.y >= screen.min.y
                            && seen.max().y <= screen.max().y,
                        "{height}, {side:?}, {along} : {seen:?}"
                    );
                    // ses yeux dans l'écran ; ils l'attrapent ; au-delà du bord, rien
                    let k = picture.rect.size.x / stand::CELL_WIDTH as f32;
                    let ((x0, y0), (x1, y1)) = stand::EYES;
                    let eyes = Vec2::new((x0 + x1 + 1) as f32 / 2.0, (y0 + y1 + 1) as f32 / 2.0);
                    let face = lean.turned(picture.rect.min + eyes * k);
                    assert!(lean.shows(face) && look.is_over(&c, face), "{height}, {side:?}");
                    assert!(!look.is_over(&c, Vec2::new(wall - inward * 2.0, face.y)));
                    // son bandeau, au-dessus de sa tête, dans ce qui se voit d'elle
                    let shown = look.shown(&c);
                    assert!(shown.min.x >= seen.min.x - 0.01 && shown.max().x <= seen.max().x + 0.01);
                    assert!(shown.min.x <= face.x && face.x <= shown.max().x, "{height}, {side:?}");
                }
            }
        }
    }

    #[test]
    fn retreating_to_change_places_she_can_still_be_caught_where_she_shows_without_a_jump() {
        for height in SIZES {
            for side in Side::ALL {
                for edge_of_screen in [false, true] {
                    let (mut look, mut c, mut frame) = if edge_of_screen {
                        to_an_edge(height, side, 0.5)
                    } else {
                        let mut look = Look::new(wardrobe(true, true, true), height);
                        let mut c = capri(&look);
                        let frame = to_a_side(&mut look, &mut c, side);
                        (look, c, frame)
                    };
                    while !look.is_here() {
                        frame += 1;
                        glide(&mut look, &mut c, frame);
                    }
                    assert!(!look.is_retreating());
                    // elle se retire pour changer de place : partie pour son bandeau, mais pas pour la main
                    assert!(look.travel(&mut c, frame, Way::Glitch));
                    assert!(look.is_retreating() && look.is_away() && look.is_traveling());
                    for _ in 0..6 {
                        frame += 1;
                        glide(&mut look, &mut c, frame);
                    }
                    assert!(look.is_retreating() && c.is_gliding(), "{height}, {side:?}");
                    let seen = look.visible(&c);
                    let cursor = seen.min + seen.size * 0.5;
                    assert!(look.is_over(&c, cursor), "{height}, {side:?} : ce qui se voit d'elle l'attrape");
                    let picture = look.picture(&c);
                    let held = picture.lean.expect("penchée").upright(cursor) - picture.rect.min;
                    assert!(look.hold(&mut c, &Grab { at: cursor, since: 0.0, trail: Vec::new() }));
                    assert!((c.position() + held - cursor).length() < 1e-2, "{height}, {side:?} : un saut");
                    // au pas suivant : là, tenue, redressée, et elle n'ira pas plus loin
                    frame += 1;
                    let after = glide(&mut look, &mut c, frame);
                    assert!(look.is_here() && !look.is_traveling() && c.is_held() && after.lean.is_none());
                }
            }
        }
        // cachée en se retirant, ou retirée tout entière : rien ne l'attrape plus
        let (mut look, mut c, mut frame) = to_an_edge(HEIGHT, Side::Right, 0.5);
        while !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        let face = look.visible(&c).min + look.visible(&c).size * 0.5;
        look.vanish(&mut c, frame);
        frame += 1;
        glide(&mut look, &mut c, frame);
        assert!(look.is_hidden() && !look.is_retreating());
        assert!(
            !look.is_over(&c, face)
                && !look.hold(&mut c.clone(), &Grab { at: face, since: 0.0, trail: Vec::new() })
        );
        look.appear(&mut c, frame);
        while !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        assert!(look.travel(&mut c, frame, Way::Glitch));
        while !look.is_between() {
            frame += 1;
            glide(&mut look, &mut c, frame);
            assert!(frame < 1000);
        }
        assert!(!look.is_retreating() && !look.is_over(&c, face));
    }

    #[test]
    fn she_glides_without_her_life_sheets_and_cannot_lurk_without_her_standing_ones() {
        let mut look = Look::new(wardrobe(true, true, false), HEIGHT);
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        // debout, elle se défait dans un glitch, même sans ses planches de vie
        assert!(look.travel(&mut c, 0, Way::Glitch) && !look.is_between());
        let mut frame = 0;
        while !look.is_between() {
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
            assert!(frame < 40);
        }
        c.lurk_on(side_of(Side::Right), look.lurk_fit().unwrap());
        look.arrive(&mut c, frame);
        assert!(!look.is_here(), "elle glisse quand même");
        while !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
            assert!(frame < 40);
        }
        // sans ses planches debout, rien
        let bare = Look::new(wardrobe(false, true, true), HEIGHT);
        assert!(bare.lurk_fit().is_none() && bare.lurk_stature().is_none());
    }

    #[test]
    fn what_she_needs_to_lurk_scales_with_her_and_hides_her_whole_at_the_start() {
        let fit = lurk_fit();
        for height in [240.0, 600.0, 840.0] {
            let need = lurking_stature(height);
            let k = stand::scale(height);
            for side in Side::ALL {
                let bounds = stand::lurk_bounds(side);
                let reach = need.on(side);
                assert!((reach.up + bounds.min.y * k - ROUNDING).abs() < 1e-3);
                assert_eq!(reach.left.min(reach.right), 0.0, "rien derrière la fenêtre");
                let out = (-bounds.min.x).max(bounds.max().x) * k + ROUNDING;
                assert!((reach.left.max(reach.right) - out).abs() < 1e-3);
            }
        }
        // cachée au départ de sa glissade : chaque coin de sa silhouette penchée derrière le bord
        for side in Side::ALL {
            let i = side.index();
            let w = stand::CELL_WIDTH as f32;
            let shift = (fit.hip_out[i] - fit.slide[i]) * w; // hanche dehors, glissée vers l'intérieur
            let hip = Vec2::new(stand::HIP.0, stand::HIP.1);
            for (band, &(x0, x1)) in stand::OUTLINE.iter().enumerate() {
                let y = (stand::TOP + band as u32 * stand::BAND) as f32;
                for corner in [Vec2::new(x0 as f32, y), Vec2::new((x1 + 1) as f32, y + stand::BAND as f32)] {
                    let p = stand::turn(corner, hip, stand::lean(side));
                    // en x, depuis le bord, vers l'extérieur
                    let out = (p.x - stand::HIP.0) * side.outward() + shift;
                    assert!(out < 0.0, "{side:?} : {corner:?} dépasse de {out}");
                }
            }
        }
    }

    #[test]
    fn hidden_on_the_way_she_finishes_leaving_where_she_was_and_comes_back_there() {
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let before = entered(&mut look, &mut c, 100);
        let position = c.position();
        assert!(look.travel(&mut c, 100, Way::Glitch));
        assert_eq!(at(&mut look, &mut c, 106, false, false).glitch.map(|t| t.drawing), Some(3));
        // cachée : le même glitch continue (elle ne revient pas sur ses pas), cachée cette fois
        look.vanish(&mut c, 106);
        assert!(look.is_hidden() && !look.is_traveling());
        assert_eq!(at(&mut look, &mut c, 108, false, false).glitch.map(|t| t.drawing), Some(4));
        // montrée de nouveau pendant qu'elle se défait : elle revient sur ses pas, là où elle était
        look.appear(&mut c, 108);
        assert!(!look.is_hidden() && !look.is_traveling());
        assert_eq!(at(&mut look, &mut c, 110, false, false).glitch.map(|t| t.drawing), Some(3));
        at(&mut look, &mut c, 140, false, false);
        assert!(look.is_here() && c.position() == position, "pas déplacée");
        // cachée une fois partie, entre deux places : partie, et elle réapparaîtra ici
        assert!(look.travel(&mut c, 200, Way::Glitch));
        at(&mut look, &mut c, 200 + glitch::AWAY.frames(), false, false);
        assert!(look.is_between());
        look.vanish(&mut c, 212);
        assert!(look.is_gone() && !look.is_between());
        look.arrive(&mut c, 213);
        assert!(look.is_gone(), "cachée, elle n'apparaît pas ailleurs");
        // montrée : comme quand on la montre, ses planches de vie, là où elle était
        look.appear(&mut c, 300);
        let back = at(&mut look, &mut c, 300, false, false);
        assert!(life_cell(&back).is_some() && c.position() == position, "elle réapparaît là où elle était");
        assert_eq!(back.rect.min.x, life::over_stand(before.rect).min.x);
        // montrer ce qui n'est pas caché ne change rien, en chemin non plus
        at(&mut look, &mut c, 400, false, false);
        assert!(look.travel(&mut c, 400, Way::Glitch));
        look.appear(&mut c, 401);
        assert!(look.is_traveling());
    }

    #[test]
    fn turning_back_on_the_way_she_reappears_where_she_was() {
        // assise : son départ de son bord, à l'envers, du dessin où elle en est
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        assert!(look.travel(&mut c, 100, Way::Drawn));
        let cell = |picture: Picture| match picture.drawing {
            Drawing::Perch(cell) => (cell.strip, cell.index),
            other => panic!("{other:?}"),
        };
        assert_eq!(cell(at(&mut look, &mut c, 110, false, false)), (Strip::PerchLeave, 5));
        look.turn_back(&mut c, 110);
        assert!(!look.is_traveling() && !look.is_hidden() && !look.is_here());
        assert_eq!(cell(at(&mut look, &mut c, 112, false, false)), (Strip::PerchLeave, 4));
        let back = at(&mut look, &mut c, 130, false, false);
        assert!(look.is_here() && (seat_line(&back) - EDGE).length() <= 1.0, "sur son bord");
        // effacée, pas encore déplacée : elle réapparaît là ; ni cachée, ni en chemin, sans effet
        assert!(look.travel(&mut c, 200, Way::Drawn));
        at(&mut look, &mut c, 200 + sheets::leaving().len(), false, false);
        assert!(look.is_between());
        look.turn_back(&mut c, 224);
        assert!(!look.is_between() && !look.is_here());
        let again = at(&mut look, &mut c, 224, false, false);
        assert_eq!(cell(again), (Strip::PerchArrive, 0));
        let presence = look.presence;
        look.turn_back(&mut c, 225);
        assert_eq!(look.presence, presence);
        look.vanish(&mut c, 300);
        look.turn_back(&mut c, 301);
        assert!(look.is_hidden(), "cachée, elle ne revient pas pour autant");
    }

    #[test]
    fn without_her_life_sheets_she_leaves_her_edge_at_once_and_teleports_standing() {
        let mut look = Look::new(wardrobe(true, true, false), HEIGHT);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        // assise, par les dessins de son artiste : d'un coup, comme avant
        assert!(look.travel(&mut c, 100, Way::Drawn));
        assert!(look.is_between(), "effacée d'un coup");
        // debout ailleurs : rien de sa pose assise ne reste à finir là où elle était ; elle s'y refait
        // dans un glitch, puis sa boucle debout
        c.set_at(Vec2::new(600.0, 1800.0));
        look.arrive(&mut c, 100);
        for frame in 100..130 {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert!(matches!(picture.drawing, Drawing::Stand(_)), "{frame}");
            assert_eq!(picture.glitch.is_some(), frame < 100 + glitch::AWAY.frames(), "{frame}");
        }
        assert!(look.is_here());
        // debout vers un bord : dans un glitch aux deux bouts, puis sa boucle assise de son début
        assert!(look.travel(&mut c, 130, Way::Drawn));
        let mut frame = 130;
        while !look.is_between() {
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        assert_eq!(frame, 130 + glitch::AWAY.frames());
        let there = Vec2::new(2000.0, 900.0);
        c.set_on(Perch { spot: SPOT, feet: there });
        look.arrive(&mut c, frame);
        let arriving = at(&mut look, &mut c, frame, false, false);
        assert!(matches!(arriving.drawing, Drawing::Perch(_)) && arriving.glitch.is_some());
        let start = frame + glitch::AWAY.frames();
        // sa boucle de son début : le dessin 0 à l'image où elle est là, puis le suivant
        let seated = at(&mut look, &mut c, start, false, false);
        assert!(look.is_here() && seated.glitch.is_none());
        assert_eq!(seated.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 }));
        assert!((seat_line(&seated) - there).length() <= 1.0);
        let next = at(&mut look, &mut c, start + 1, false, false);
        assert_eq!(next.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 1 }));
        assert_eq!(next.rect, seated.rect, "au même endroit");
    }

    #[test]
    fn a_run_plays_once_either_way() {
        let run = Run::new(Clip::Leave, 10, 24);
        assert_eq!((run.position(10), run.position(33), run.position(90)), (0, 23, 23));
        assert_eq!((run.left(10), run.left(33), run.left(34)), (24, 1, 0));
        let back = run.turned(15);
        assert_eq!((back.position(15), back.position(20), back.position(21)), (5, 0, 0));
        assert_eq!((back.left(15), back.left(20), back.left(21)), (6, 1, 0));
        let again = back.turned(17);
        assert_eq!((again.position(17), again.position(18), again.left(17)), (3, 4, 21));
    }

    // --- ses gestes, tenue en l'air, sa marche ---

    /// Toutes ses planches de gestes et de variantes, ou aucune.
    fn every_move(all: bool) -> Moves {
        let body = || block(life::CELL_WIDTH, sheets::CELL_HEIGHT, (30, 15, 210, 370));
        Moves {
            walk: all.then(body),
            dangle: all.then(body),
            glitch: all.then(body),
            grin: all.then(body),
            perch_glitch: all,
            perch_blink_glitch: all,
            stand_blink_glitch: all,
        }
    }

    /// Debout et assise, ses planches de vie, et ses gestes.
    fn moving() -> Look {
        let mut wardrobe = wardrobe(true, true, true);
        wardrobe.moves = every_move(true);
        Look::new(wardrobe, HEIGHT)
    }

    /// Le dessin de ses planches de vie : (planche, case).
    fn life_of(picture: &Picture) -> Option<(life::Strip, u32)> {
        life_cell(picture).map(|cell| (cell.strip, cell.index))
    }

    /// Une prise faite à l'appui même (aucun pas entre l'appui et la prise).
    fn grab_at(at: Vec2, since: f64) -> Grab {
        Grab { at, since, trail: Vec::new() }
    }

    /// Le curseur va de `cursor` par pas de `step`, de l'image `from` à l'image `to` : sa mèche
    /// s'en approche à chaque pas sans jamais s'en éloigner, son corps bouge à chaque pas, et sa
    /// planche en l'air tourne, tenue en deux depuis l'image `since`. Rend le curseur, et l'écart
    /// de sa mèche à la fin.
    fn drag(
        look: &mut Look,
        c: &mut Capri,
        cursor: Vec2,
        step: Vec2,
        frames: std::ops::Range<u64>,
        since: u64,
    ) -> (Vec2, f32) {
        let mut cursor = cursor;
        let mut gap = (look.grip(c).expect("elle pend") - cursor).length();
        for frame in frames {
            let before = c.position();
            cursor += step;
            c.drag_to(cursor, frame as f64 / 24.0);
            let picture = at(look, c, frame, false, false);
            assert_eq!(
                life_of(&picture),
                Some((life::Strip::Dangle, ((frame - since) % 48) as u32 / 2)),
                "image {frame}"
            );
            assert_eq!(picture.mouth, None);
            assert!(c.position() != before, "image {frame} : son corps n'a pas bougé");
            let now = (look.grip(c).expect("elle pend") - cursor).length();
            assert!(now <= gap.max(1.5) + 1.5, "image {frame} : sa mèche s'éloigne ({gap} → {now})");
            gap = now;
        }
        (cursor, gap)
    }

    #[test]
    fn held_she_dangles_and_glides_until_her_grip_is_under_the_cursor_and_keeps_it_in_flight() {
        let mut look = moving();
        let mut c = capri(&look);
        let before = entered(&mut look, &mut c, 100);
        // attrapée par les pieds : son corps ne bouge pas, elle pend
        let cursor = before.rect.min + Vec2::new(100.0, 600.0);
        assert!(look.is_over(&c, cursor));
        let position = c.position();
        // le point de son image debout que tient le curseur (penchée par son balancement : redressée)
        let drawn = c.pose().rect;
        let held = before.tilt.map_or(cursor, |tilt| tilt.upright(cursor)) - drawn.min;
        let held = Vec2::new(held.x / drawn.size.x, held.y / drawn.size.y);
        assert!(look.hold(&mut c, &grab_at(cursor, 100.0 / 24.0)));
        if before.tilt.is_none() {
            assert_eq!(c.position(), position, "pas de saut à la prise");
        }
        let now = c.position() + Vec2::new(held.x * c.size().x, held.y * c.size().y);
        assert!((now - cursor).length() < 1e-2 || before.tilt.is_none(), "pas de saut à la prise : {now:?}");
        let held = at(&mut look, &mut c, 101, false, false);
        assert_eq!(life_of(&held), Some((life::Strip::Dangle, 0)));
        assert_eq!(held.rect, life::over_stand(c.pose().rect), "par-dessus son image debout");
        assert!(look.is_dangling(&c) && look.is_here());
        // le curseur l'emmène : elle le suit à chaque pas, et sa mèche finit sous lui
        let (cursor, gap) = drag(&mut look, &mut c, cursor, Vec2::new(7.0, -3.0), 102..260, 101);
        assert!(gap <= 1.5, "sa mèche sous le curseur : {gap}");
        // curseur immobile : elle ne bouge pas
        let still = c.position();
        c.drag_to(cursor, 10.82);
        assert_eq!(c.position(), still);
        // lancée : sa planche en l'air, étirée dans le sens de sa course
        c.drag_to(cursor + Vec2::new(400.0, 0.0), 10.87);
        c.release(10.88);
        assert!(matches!(c.stance(), Stance::Thrown { .. }));
        let flying = at(&mut look, &mut c, 260, false, false);
        assert_eq!(life_of(&flying).map(|(strip, _)| strip), Some(life::Strip::Dangle));
        assert_eq!(flying.rect, life::over_stand(c.pose().rect));
        // ce qu'on dit pendant qu'on la tient ne change rien : elle pend
        c.grab(cursor, 400.0);
        assert_eq!(
            life_of(&at(&mut look, &mut c, 261, true, false)).map(|(s, _)| s),
            Some(life::Strip::Dangle)
        );

        // assise, on l'attrape : elle se lève sous le curseur (comme avant), pend, puis glisse
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        let cursor = look.shown(&c).min + Vec2::new(60.0, 200.0);
        let origin = look.grab_origin(&c, cursor).expect("assise");
        assert!(look.hold(&mut c, &grab_at(cursor, 100.0 / 24.0)));
        assert_eq!(c.position(), origin);
        at(&mut look, &mut c, 101, false, false);
        assert!(look.is_dangling(&c) && c.perched().is_none());
        let (_, gap) = drag(&mut look, &mut c, cursor, Vec2::new(-4.0, -5.0), 102..220, 101);
        assert!(gap <= 1.5, "sa mèche sous le curseur : {gap}");
        // s'effaçant, rien ne l'attrape
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        look.vanish(&mut c, 100);
        let grab = grab_at(c.position(), 5.0);
        assert!(!look.hold(&mut c, &grab) && !c.is_held());
    }

    #[test]
    fn grabbed_near_an_edge_she_never_jumps_nor_waits() {
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        for dangle in [false, true] {
            let mut wardrobe = wardrobe(true, true, true);
            wardrobe.moves = Moves {
                dangle: dangle.then(|| full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
                ..Moves::default()
            };
            let mut look = Look::new(wardrobe, HEIGHT);
            // debout en bas de l'écran, à sa place habituelle : prise de la tête aux pieds
            let mut c = capri(&look);
            let floor = Stature::standing(look.standing_size(), look.standing_feet(), HEIGHT);
            c.set_at(Vec2::new(1500.0, screen.max().y - crate::roam::FLOOR * HEIGHT - floor.reach.down));
            at(&mut look, &mut c, 0, false, false);
            for v in [0.2f32, 0.4, 0.6, 0.8, 0.95] {
                let mut held = c.clone();
                let before = held.position();
                let cursor = before + Vec2::new(held.size().x * 0.5, held.size().y * v);
                // penchée par son balancement : redressée autour du point tenu, qui reste sous le
                // curseur (`leaning_only_what_is_seen_of_her_catches_the_cursor…`) ; droite, rien ne
                // bouge
                let tilted = look.picture(&held).tilt.is_some();
                let at_grab =
                    if tilted { look.grab_origin(&held, cursor).expect("penchée") } else { before };
                assert!(look.hold(&mut held, &grab_at(cursor, 0.0)));
                assert_eq!(held.position(), at_grab, "en l'air {dangle}, prise à {v} : pas de saut");
                held.drag_to(cursor - Vec2::new(0.0, 1.0), 0.02);
                assert!(
                    held.position().y < at_grab.y,
                    "en l'air {dangle}, prise à {v} : elle monte aussitôt"
                );
            }
            // assise sur une fenêtre tout en haut de l'écran : prise à mi-corps ou aux pieds, elle
            // se lève sous le curseur et le suit dès qu'il descend
            let stature = look.stature();
            let top = stature.reach.up + 2.0;
            let mut c = capri(&look);
            c.step(0.0, 0);
            c.land(Perch { spot: SPOT, feet: Vec2::new(1500.0, top) });
            for frame in 0..40 {
                at(&mut look, &mut c, frame, false, false);
            }
            assert!(look.is_seated(&c));
            let shown = look.shown(&c);
            for v in [0.5f32, 0.9] {
                let mut held = c.clone();
                let cursor = shown.min + Vec2::new(shown.size.x * 0.5, shown.size.y * v);
                assert!(look.hold(&mut held, &grab_at(cursor, 0.0)));
                let at_grab = held.position();
                held.drag_to(cursor + Vec2::new(0.0, 1.0), 0.02);
                assert!(
                    held.position().y > at_grab.y,
                    "en l'air {dangle}, assise, prise à {v} : elle descend aussitôt"
                );
            }
        }
    }

    /// Tenue à l'image `frame`, par le milieu de son image debout.
    fn hold(look: &mut Look, c: &mut Capri, frame: u64) -> Vec2 {
        let picture = at(look, c, frame, false, false);
        let cursor = picture.rect.min + picture.rect.size * 0.5;
        assert!(look.hold(c, &grab_at(cursor, frame as f64 / 24.0)));
        at(look, c, frame, false, false);
        cursor
    }

    #[test]
    fn let_go_standing_she_rises_once_then_her_loop_and_on_an_edge_nothing_changes() {
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        hold(&mut look, &mut c, 100);
        c.release(100.0); // lâchée doucement, bien plus tard
        let start = at(&mut look, &mut c, 120, false, false);
        assert_eq!(look.gesture(), Some(Gesture::Rise));
        assert_eq!(life_of(&start), Some((life::Strip::Glitch, 0)));
        let (rect, tour, standing) = (start.rect, c.tour(), c.pose().rect);
        assert_eq!(rect, life::over_stand(standing));
        for frame in 120..140 {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(
                life_of(&picture),
                Some((life::Strip::Glitch, (frame - 120) as u32 / 2)),
                "image {frame}"
            );
            assert_eq!(picture.rect, rect, "elle ne flotte pas pendant qu'elle se relève");
            assert!(!look.is_grooving() && look.is_here());
        }
        // puis sa boucle, son tour repris là où il était
        let after = at(&mut look, &mut c, 140, false, false);
        assert!(matches!(after.drawing, Drawing::Stand(_)), "{after:?}");
        assert_eq!(look.gesture(), None);
        assert_eq!(c.tour(), tour);
        assert_eq!(c.pose().rect, standing, "pas de saut");
        assert_eq!(at(&mut look, &mut c, 150, false, false).drawing, Drawing::Stand(standing_cell(c.tour())));

        // lancée, elle pend en vol, puis se relève là où elle s'arrête
        hold(&mut look, &mut c, 200);
        let grip = c.position() + Vec2::new(10.0, 10.0);
        c.drag_to(grip + Vec2::new(300.0, -50.0), 200.0 / 24.0 + 0.04);
        c.release(200.0 / 24.0 + 0.05);
        assert!(matches!(c.stance(), Stance::Thrown { .. }));
        let mut frame = 201;
        while matches!(c.stance(), Stance::Thrown { .. }) {
            c.step(1.0 / 24.0, frame);
            look.update(&mut c, frame, false, false);
            if matches!(c.stance(), Stance::Thrown { .. }) {
                assert_eq!(life_of(&look.picture(&c)).map(|(s, _)| s), Some(life::Strip::Dangle));
            }
            frame += 1;
            assert!(frame < 600, "le lancer finit");
        }
        assert_eq!(look.gesture(), Some(Gesture::Rise));

        // lâchée sur le haut d'une fenêtre : elle s'y pose, comme avant
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        hold(&mut look, &mut c, 100);
        c.release(100.0);
        c.land(Perch { spot: SPOT, feet: EDGE });
        let landed = at(&mut look, &mut c, 101, false, false);
        assert_eq!(look.gesture(), None);
        assert!(
            matches!(landed.drawing, Drawing::Perch(cell) if cell.strip == Strip::PerchArrive),
            "{landed:?}"
        );
    }

    /// Le dessin de sa boucle debout au tour `tour`, sans clignement (essais hors des tours où elle
    /// cligne).
    fn standing_cell(tour: u64) -> stand::Cell {
        let sheet = if blinks_glitchy(tour / TOUR) {
            stand::standing_glitchy()
        } else {
            stand::standing(blinks(tour / TOUR))
        };
        sheet.at(tour)
    }

    #[test]
    fn a_click_makes_her_grin_standing_and_glitch_seated_and_nothing_else_moves() {
        let mut look = moving();
        let mut c = capri(&look);
        let before = entered(&mut look, &mut c, 100);
        let (position, tour) = (c.position(), c.tour());
        assert_eq!(look.poke(&mut c, 100), Some(Gesture::Grin));
        let grin = at(&mut look, &mut c, 100, false, false);
        let rect = grin.rect;
        assert_eq!(rect, life::over_stand(before.rect));
        for frame in 100..100 + Gesture::Grin.frames() {
            let picture = at(&mut look, &mut c, frame, false, false);
            // tenu en trois, deux tours
            assert_eq!(
                life_of(&picture),
                Some((life::Strip::Grin, ((frame - 100) % 48) as u32 / 3)),
                "image {frame}"
            );
            assert_eq!(picture.rect, rect);
            // jamais deux gestes à la fois
            assert_eq!(look.poke(&mut c, frame), None);
            assert!(!look.cheer(&mut c, frame));
        }
        let after = at(&mut look, &mut c, 196, false, false);
        assert!(matches!(after.drawing, Drawing::Stand(_)));
        assert_eq!(
            (c.position(), c.tour()),
            (position, tour),
            "pas déplacée, son tour repris là où il était"
        );
        assert_eq!(after.rect, before.rect);

        // assise : un éclat sur son bord, puis sa boucle de son dessin 0 ; elle reste posée
        land(&mut look, &mut c, 300);
        at(&mut look, &mut c, 400, false, false);
        assert_eq!(look.poke(&mut c, 400), Some(Gesture::PerchGlitch));
        for frame in 400..420 {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(
                picture.drawing,
                Drawing::Perch(sheets::Cell { strip: Strip::PerchGlitch, index: (frame - 400) as u32 / 2 })
            );
            assert!((seat_line(&picture) - EDGE).length() <= 1.0, "sur son bord");
            assert!(
                look.is_over(&c, seat_line(&picture) - Vec2::new(0.0, 40.0)),
                "le masque des cases larges"
            );
            assert!(!look.is_grooving());
        }
        let back = at(&mut look, &mut c, 420, false, false);
        assert_eq!(back.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 }));
        assert!(c.perched().is_some() && look.gesture().is_none());
    }

    #[test]
    fn talking_or_a_grab_stops_a_gesture_at_once_and_none_starts_while_we_talk() {
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        let tour = c.tour();
        assert_eq!(look.poke(&mut c, 100), Some(Gesture::Grin));
        at(&mut look, &mut c, 110, false, false);
        // elle parle : sa boucle et sa bouche, tout de suite, et son tour reprend
        let talking = at(&mut look, &mut c, 111, true, false);
        assert!(matches!(talking.drawing, Drawing::Stand(_)) && talking.mouth.is_some(), "{talking:?}");
        assert_eq!(look.gesture(), None);
        assert_eq!(at(&mut look, &mut c, 121, true, false).drawing, Drawing::Stand(standing_cell(tour + 10)));
        assert_eq!(c.tour(), tour + 10);
        // pendant qu'elle parle, ou qu'on lui parle, aucun geste ne commence
        assert_eq!(look.poke(&mut c, 121), None);
        at(&mut look, &mut c, 130, false, false);
        look.set_conversing(true);
        assert_eq!(look.poke(&mut c, 130), None);
        assert!(!look.cheer(&mut c, 130));
        look.set_conversing(false);
        // on lui parle pendant qu'elle sourit : il s'arrête au pas suivant
        assert_eq!(look.poke(&mut c, 140), Some(Gesture::Grin));
        look.set_conversing(true);
        at(&mut look, &mut c, 141, false, false);
        assert_eq!(look.gesture(), None);
        look.set_conversing(false);
        // une prise : elle pend tout de suite
        assert_eq!(look.poke(&mut c, 150), Some(Gesture::Grin));
        hold(&mut look, &mut c, 152);
        assert_eq!(look.gesture(), None);
        assert!(look.is_dangling(&c));

        // assise : elle parle pendant son éclat, sa boucle parlante repart de son dessin 0
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        assert!(look.fidget(&mut c, 100));
        at(&mut look, &mut c, 106, false, false);
        let talk = at(&mut look, &mut c, 107, true, false);
        assert_eq!(talk.drawing, Drawing::Perch(sheets::Cell { strip: Strip::PerchTalk, index: 0 }));
        // cachée pendant un éclat : son départ de son bord, de là
        at(&mut look, &mut c, 150, false, false);
        assert!(look.fidget(&mut c, 200));
        at(&mut look, &mut c, 204, false, false);
        look.vanish(&mut c, 204);
        assert_eq!(look.gesture(), None);
        let leaving = at(&mut look, &mut c, 204, false, false);
        assert_eq!(leaving.drawing, Drawing::Perch(sheets::Cell { strip: Strip::PerchLeave, index: 0 }));
    }

    #[test]
    fn when_claude_finishes_she_grins_standing_at_most_once_a_minute() {
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.cheer(&mut c, 100));
        assert_eq!(look.gesture(), Some(Gesture::Grin));
        at(&mut look, &mut c, 300, false, false);
        assert_eq!(look.gesture(), None);
        // moins d'une minute plus tard : rien ; puis de nouveau
        assert!(!look.cheer(&mut c, 100 + CHEER_EVERY - 1));
        assert!(look.gesture().is_none());
        assert!(look.cheer(&mut c, 100 + CHEER_EVERY));
        // un clic n'y compte pas
        at(&mut look, &mut c, 100 + CHEER_EVERY + 100, false, false);
        assert_eq!(look.poke(&mut c, 100 + CHEER_EVERY + 100), Some(Gesture::Grin));
        // assise, rien
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        assert!(!look.cheer(&mut c, 100));
        assert!(look.gesture().is_none());
        // en train d'apparaître : pas libre
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.enter(&mut c, 0);
        at(&mut look, &mut c, 5, false, false);
        assert!(!look.cheer(&mut c, 5));
    }

    #[test]
    fn while_her_greeting_waits_she_starts_no_gesture_of_her_own() {
        // debout : pas de sourire pour Claude Code tant que son bonjour attend ; un clic, si
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        look.set_greeting_due(true);
        assert!(!look.cheer(&mut c, 100), "le bonjour passe avant");
        assert!(look.gesture().is_none());
        assert_eq!(look.poke(&mut c, 100), Some(Gesture::Grin), "un clic est un geste de l'utilisateur");
        // son bonjour dit : de nouveau
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        look.set_greeting_due(true);
        assert!(!look.cheer(&mut c, 100));
        look.set_greeting_due(false);
        assert!(look.cheer(&mut c, 101), "pas compté comme un sourire : la minute ne commence pas");
        // tombée du ciel, elle se relève quand même : cela fait partie de l'intro
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Fall, 0));
        look.set_greeting_due(true);
        let mut frame = 0;
        while look.is_performing() {
            frame += 1;
            staged(&mut look, &mut c, frame);
        }
        assert_eq!(look.gesture(), Some(Gesture::Rise));
        // assise : pas d'éclat d'elle-même tant qu'il attend
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        let since = sheets::arriving().len();
        at(&mut look, &mut c, since + 3 * TOUR, false, false);
        look.set_greeting_due(true);
        assert!(!look.fidget(&mut c, since + 3 * TOUR));
        look.set_greeting_due(false);
        assert!(look.fidget(&mut c, since + 3 * TOUR));
        // une erreur de Claude Code non plus : elle encaisse une fois son bonjour dit
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        look.set_greeting_due(true);
        assert!(!look.jolt(&mut c, 100));
        look.set_greeting_due(false);
        assert!(look.jolt(&mut c, 101), "refusé, il ne compte pas");
    }

    /// Un glitch d'erreur qui commence à l'image `from`, sur `look`, et sa jumelle `twin` à qui rien
    /// n'arrive (la même, aux mêmes images) : à chaque image, son dessin du moment, là où il est,
    /// celui de sa jumelle, le glitch en plus ; fini, elle est exactement comme sa jumelle (rien ne
    /// s'était arrêté dessous). `dt` : l'avance de son corps à chaque image.
    fn jolted_beside_her_twin(
        (look, c): (&mut Look, &mut Capri),
        (twin, t): (&mut Look, &mut Capri),
        from: u64,
        dt: f32,
        what: &str,
    ) {
        let step = |look: &mut Look, c: &mut Capri, frame: u64| {
            c.step(dt, frame);
            look.update(c, frame, false, false);
            look.picture(c)
        };
        assert_eq!(look.picture(c), twin.picture(t), "{what} : jumelles");
        assert!(look.jolt(c, from), "{what}");
        assert_eq!(look.gesture(), Some(Gesture::Jolt), "{what}");
        let mut seeds = Vec::new();
        for frame in from..from + Gesture::Jolt.frames() {
            let picture = step(look, c, frame);
            let plain = step(twin, t, frame);
            let jolt = picture.jolt.unwrap_or_else(|| panic!("{what}, image {frame} : pas de glitch"));
            assert_eq!(
                Picture { jolt: None, ..picture },
                plain,
                "{what}, image {frame} : son dessin du moment"
            );
            assert_eq!(jolt.drawing, ((frame - from) / u64::from(glitch::JOLT_HOLD)) as u32, "{what}");
            assert_eq!(jolt.strength, glitch::JOLT_STRENGTH);
            assert!(picture.glitch.is_none() && picture.mouth.is_none() && picture.glitched(), "{what}");
            assert_eq!(
                (c.position(), c.tour()),
                (t.position(), t.tour()),
                "{what} : ni déplacée, ni arrêtée"
            );
            seeds.push(jolt.seed);
        }
        assert!(seeds.windows(2).all(|pair| pair[0] == pair[1]), "{what} : une graine pour tout le glitch");
        let end = from + Gesture::Jolt.frames();
        let after = step(look, c, end);
        assert_eq!(after, step(twin, t, end), "{what} : fini, comme sa jumelle");
        assert!(look.gesture().is_none() && !after.glitched(), "{what}");
    }

    #[test]
    fn when_a_command_fails_a_glitch_runs_over_her_drawing_of_the_moment_in_each_awake_pose() {
        // debout : sa boucle et son flottement continuent dessous
        let (mut look, mut twin) = (moving(), moving());
        let (mut c, mut t) = (capri(&look), capri(&twin));
        entered(&mut look, &mut c, 100);
        entered(&mut twin, &mut t, 100);
        jolted_beside_her_twin((&mut look, &mut c), (&mut twin, &mut t), 100, 0.0, "debout");
        assert_eq!(Gesture::Jolt.frames(), 12, "une demi-seconde, un nombre entier d'images");
        // assise : sa boucle assise continue (elle ne repart pas de son dessin 0) ; en musique aussi
        let since = sheets::arriving().len();
        for music in [false, true] {
            let (mut look, mut twin) = (moving(), moving());
            let (mut c, mut t) = (capri(&look), capri(&twin));
            land(&mut look, &mut c, 0);
            land(&mut twin, &mut t, 0);
            let from = since + TOUR + 17;
            at(&mut look, &mut c, from, false, music);
            at(&mut twin, &mut t, from, false, music);
            assert!(look.is_sitting(&c));
            if music {
                assert!(look.is_grooving());
                let step = |look: &mut Look, c: &mut Capri, frame| at(look, c, frame, false, true);
                assert!(look.jolt(&mut c, from));
                for frame in from..from + 13 {
                    let picture = step(&mut look, &mut c, frame);
                    let plain = step(&mut twin, &mut t, frame);
                    assert_eq!(Picture { jolt: None, ..picture }, plain, "en musique, image {frame}");
                    assert_eq!(picture.jolt.is_some(), frame < from + 12);
                }
            } else {
                jolted_beside_her_twin((&mut look, &mut c), (&mut twin, &mut t), from, 0.0, "assise");
            }
        }
        // allongée
        let ((mut look, mut c, from), (mut twin, mut t, _)) = (lying(), lying());
        jolted_beside_her_twin((&mut look, &mut c), (&mut twin, &mut t), from + 30, 0.0, "allongée");
        // guettant, sortie tout entière : penchée et coupée au bord, comme elle
        for side in Side::ALL {
            let (mut look, mut twin) = (dressed(true, true), dressed(true, true));
            let (mut c, mut t) = (capri(&look), capri(&twin));
            let mut frame = to_a_side(&mut look, &mut c, side);
            to_a_side(&mut twin, &mut t, side);
            while !look.is_here() {
                frame += 1;
                glide(&mut look, &mut c, frame);
                glide(&mut twin, &mut t, frame);
            }
            assert!(look.picture(&c).lean.is_some());
            let what = format!("guettant, {side:?}");
            jolted_beside_her_twin((&mut look, &mut c), (&mut twin, &mut t), frame + 1, 1.0 / 24.0, &what);
        }
        // son dessin d'avant, sans aucune planche
        let (mut look, mut twin) = (Look::new(wardrobe(false, false, false), HEIGHT), {
            Look::new(wardrobe(false, false, false), HEIGHT)
        });
        let (mut c, mut t) = (capri(&look), capri(&twin));
        entered(&mut look, &mut c, 100);
        entered(&mut twin, &mut t, 100);
        assert_eq!(look.picture(&c).drawing, Drawing::Cutout);
        jolted_beside_her_twin((&mut look, &mut c), (&mut twin, &mut t), 100, 0.0, "son dessin d'avant");
    }

    #[test]
    fn an_error_never_jolts_her_hidden_held_talking_on_her_way_in_an_intro_or_asleep() {
        let here = || {
            let mut look = moving();
            let mut c = capri(&look);
            entered(&mut look, &mut c, 100);
            (look, c)
        };
        // cachée : en train de s'effacer, puis partie
        let (mut look, mut c) = here();
        look.vanish(&mut c, 100);
        assert!(!look.jolt(&mut c, 100));
        at(&mut look, &mut c, 200, false, false);
        assert!(look.is_gone() && !look.jolt(&mut c, 200));
        // tenue, puis lancée
        let (mut look, mut c) = here();
        let cursor = hold(&mut look, &mut c, 100);
        assert!(!look.jolt(&mut c, 100));
        c.drag_to(cursor + Vec2::new(-300.0, -20.0), 100.0 / 24.0 + 0.03);
        c.release(100.0 / 24.0 + 0.04);
        assert!(matches!(c.stance(), Stance::Thrown { .. }), "{:?}", c.stance());
        assert!(!look.jolt(&mut c, 101));
        // on se parle, elle parle
        let (mut look, mut c) = here();
        look.set_conversing(true);
        assert!(!look.jolt(&mut c, 100));
        look.set_conversing(false);
        at(&mut look, &mut c, 101, true, false);
        assert!(!look.jolt(&mut c, 101));
        // en chemin : elle se défait, partie, elle se refait
        let (mut look, mut c) = here();
        assert!(look.travel(&mut c, 100, Way::Glitch));
        let mut frame = 100;
        while !look.is_between() {
            assert!(!look.jolt(&mut c, frame), "image {frame}");
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        assert!(!look.jolt(&mut c, frame));
        c.set_at(c.feet() - Vec2::new(300.0, 0.0));
        look.arrive(&mut c, frame);
        while !look.is_here() {
            assert!(!look.jolt(&mut c, frame), "image {frame}");
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        // guettant, en train de glisser hors de son bord
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Right);
        while !look.is_here() {
            assert!(!look.jolt(&mut c, frame), "image {frame}");
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        // pendant une intro qu'elle joue
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Fall, 0));
        assert!(!look.jolt(&mut c, 0));
        staged(&mut look, &mut c, 3);
        assert!(!look.jolt(&mut c, 3));
        // en marche
        let (mut look, mut c) = here();
        let to = c.feet().x - 300.0;
        assert!(look.walk(&mut c, 100, to));
        assert!(!look.jolt(&mut c, 100));
        // pendant un autre geste
        let (mut look, mut c) = here();
        assert_eq!(look.poke(&mut c, 100), Some(Gesture::Grin));
        assert!(!look.jolt(&mut c, 101) && look.gesture() == Some(Gesture::Grin));
        // endormie, allongée ou debout : rien, et une erreur ne la réveille pas
        let (mut look, mut c, frame) = lying();
        assert!(look.doze(&mut c, frame));
        assert!(!look.jolt(&mut c, frame + 1));
        at(&mut look, &mut c, frame + 2, false, false);
        assert_eq!(look.rest(), Rest::Asleep { lying: true });
        let mut look = moving();
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.doze(&mut c, 100));
        assert!(!look.jolt(&mut c, 101));
        at(&mut look, &mut c, 102, false, false);
        assert_eq!(look.rest(), Rest::Asleep { lying: false });
        // en train de se réveiller debout : pas encore
        assert!(look.rouse(&mut c, 103));
        assert!(!look.jolt(&mut c, 104) && look.rest() == Rest::Waking);
        // à force nulle : rien, et son dessin exactement celui d'avant
        let (mut look, mut c) = here();
        look.set_jolt_strength(0.0);
        assert!(!look.can(Gesture::Jolt) && !look.jolt(&mut c, 100));
        let plain = look.picture(&c);
        assert!(plain.jolt.is_none() && !plain.glitched());
        for strength in [-1.0, f32::NAN] {
            look.set_jolt_strength(strength);
            assert!(!look.jolt(&mut c, 100));
        }
    }

    /// Ce que le journal dit d'une erreur qui ne la fait pas encaisser (`Look::unjolted`) : la raison
    /// attendue dans chaque cas où `jolt` refuse, et rien exactement quand il joue (essayé à la
    /// suite, sur le même état : `unjolted` ne change rien).
    #[test]
    fn why_an_error_does_not_jolt_her_is_said_and_agrees_with_jolt() {
        fn check(look: &mut Look, c: &mut Capri, frame: u64, expected: Option<Unjolted>) {
            let said = look.unjolted(c, frame);
            assert_eq!(said, expected, "image {frame}");
            assert_eq!(look.unjolted(c, frame), said, "rien n'a changé");
            assert_eq!(look.jolt(c, frame), expected.is_none(), "image {frame} : {expected:?}");
        }
        let here = || {
            let mut look = moving();
            let mut c = capri(&look);
            entered(&mut look, &mut c, 100);
            (look, c)
        };
        // là, libre : elle encaisse, puis c'est trop tôt
        let (mut look, mut c) = here();
        check(&mut look, &mut c, 100, None);
        at(&mut look, &mut c, 100 + Gesture::Jolt.frames(), false, false);
        check(&mut look, &mut c, 100 + JOLT_EVERY - 1, Some(Unjolted::TooSoon));
        // son bonjour attend
        let (mut look, mut c) = here();
        look.set_greeting_due(true);
        check(&mut look, &mut c, 100, Some(Unjolted::Greeting));
        // à force nulle
        let (mut look, mut c) = here();
        look.set_jolt_strength(0.0);
        check(&mut look, &mut c, 100, Some(Unjolted::Off));
        // en train de s'effacer, puis cachée
        let (mut look, mut c) = here();
        look.vanish(&mut c, 100);
        check(&mut look, &mut c, 100, Some(Unjolted::Away(Absence::Hidden)));
        at(&mut look, &mut c, 200, false, false);
        assert!(look.is_gone());
        check(&mut look, &mut c, 200, Some(Unjolted::Away(Absence::Hidden)));
        // en chemin, jusqu'à ce qu'elle soit là
        let (mut look, mut c) = here();
        assert!(look.travel(&mut c, 100, Way::Glitch));
        let mut frame = 100;
        while !look.is_between() {
            check(&mut look, &mut c, frame, Some(Unjolted::Away(Absence::Traveling)));
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        check(&mut look, &mut c, frame, Some(Unjolted::Away(Absence::Traveling)));
        c.set_at(c.feet() - Vec2::new(300.0, 0.0));
        look.arrive(&mut c, frame);
        while !look.is_here() {
            check(&mut look, &mut c, frame, Some(Unjolted::Away(Absence::Appearing)));
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        check(&mut look, &mut c, frame, None);
        // tenue
        let (mut look, mut c) = here();
        hold(&mut look, &mut c, 100);
        check(&mut look, &mut c, 100, Some(Unjolted::Carried));
        // on se parle, elle parle
        let (mut look, mut c) = here();
        look.set_conversing(true);
        check(&mut look, &mut c, 100, Some(Unjolted::Talking));
        look.set_conversing(false);
        at(&mut look, &mut c, 101, true, false);
        check(&mut look, &mut c, 101, Some(Unjolted::Talking));
        // un autre geste
        let (mut look, mut c) = here();
        assert_eq!(look.poke(&mut c, 100), Some(Gesture::Grin));
        check(&mut look, &mut c, 101, Some(Unjolted::Gesture));
        // en marche
        let (mut look, mut c) = here();
        let to = c.feet().x - 300.0;
        assert!(look.walk(&mut c, 100, to));
        check(&mut look, &mut c, 100, Some(Unjolted::Walking));
        // guettant, en train de glisser hors de son bord (pas encore là), puis sortie
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Right);
        while !look.is_here() {
            check(&mut look, &mut c, frame, Some(Unjolted::Away(Absence::Appearing)));
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        check(&mut look, &mut c, frame, None);
        // endormie, allongée ou debout, et en train de se réveiller
        let (mut look, mut c, frame) = lying();
        assert!(look.doze(&mut c, frame));
        at(&mut look, &mut c, frame + 2, false, false);
        check(&mut look, &mut c, frame + 2, Some(Unjolted::Asleep));
        let mut look = moving();
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.doze(&mut c, 100));
        at(&mut look, &mut c, 102, false, false);
        check(&mut look, &mut c, 102, Some(Unjolted::Asleep));
        assert!(look.rouse(&mut c, 103));
        check(&mut look, &mut c, 104, Some(Unjolted::Asleep));
        // pendant une intro qu'elle joue
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Fall, 0));
        assert_eq!(look.unjolted(&c, 0), Some(Unjolted::Away(Absence::Intro)));
        assert!(!look.jolt(&mut c, 0));
        // « Voir une intro » : elle s'efface pour elle, puis l'attend effacée
        let (mut look, mut c) = here();
        assert_eq!(look.bow_out(&mut c, 100), Ok(()));
        let mut frame = 100;
        while !look.is_offstage() {
            check(&mut look, &mut c, frame, Some(Unjolted::Away(Absence::Vanishing)));
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        check(&mut look, &mut c, frame, Some(Unjolted::Away(Absence::Intro)));
        // un seul état pour chaque façon de ne pas être là, et aucun quand elle est là
        let (look, _) = here();
        assert_eq!(look.absence(), None);
        // chaque raison a ses mots, sans rien de l'erreur
        for why in [
            Unjolted::Greeting,
            Unjolted::TooSoon,
            Unjolted::Off,
            Unjolted::Away(Absence::Appearing),
            Unjolted::Away(Absence::Traveling),
            Unjolted::Away(Absence::Vanishing),
            Unjolted::Away(Absence::Intro),
            Unjolted::Away(Absence::Hidden),
            Unjolted::Carried,
            Unjolted::Talking,
            Unjolted::Gesture,
            Unjolted::Walking,
            Unjolted::Asleep,
            Unjolted::Unposed,
        ] {
            // dans la ligne « elle n'encaisse pas (…) » : pas de parenthèses en plus
            assert!(!why.describe().is_empty() && !why.describe().contains(['(', ')']), "{why:?}");
        }
    }

    #[test]
    fn an_error_jolts_her_at_most_once_in_ten_seconds_and_her_jolt_ends_or_gives_way() {
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.jolt(&mut c, 100));
        // pendant le sien, aucun autre geste
        assert_eq!(look.poke(&mut c, 101), None);
        assert!(!look.cheer(&mut c, 101));
        assert!(!look.jolt(&mut c, 101));
        at(&mut look, &mut c, 100 + Gesture::Jolt.frames(), false, false);
        assert_eq!(look.gesture(), None, "fini à son heure");
        // moins de dix secondes après : rien ; puis de nouveau
        assert!(!look.jolt(&mut c, 100 + JOLT_EVERY - 1));
        assert!(look.gesture().is_none());
        assert!(look.jolt(&mut c, 100 + JOLT_EVERY));
        assert_eq!(JOLT_EVERY, 240);
        // une prise le coupe tout de suite : plus rien ne se voit du glitch, avant même son pas
        // suivant, puis elle pend
        let frame = 100 + JOLT_EVERY + 3;
        let picture = at(&mut look, &mut c, frame, false, false);
        assert!(picture.jolt.is_some());
        let cursor = picture.rect.min + picture.rect.size * 0.5;
        assert!(look.hold(&mut c, &grab_at(cursor, frame as f64 / 24.0)));
        assert!(look.picture(&c).jolt.is_none(), "tenue : plus de glitch, tout de suite");
        at(&mut look, &mut c, frame, false, false);
        assert_eq!(look.gesture(), None);
        assert!(look.is_dangling(&c) && look.picture(&c).jolt.is_none());
        // on lui parle : coupé, sa bouche tout de suite
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.jolt(&mut c, 100));
        at(&mut look, &mut c, 103, false, false);
        let talking = at(&mut look, &mut c, 104, true, false);
        assert!(look.gesture().is_none() && talking.jolt.is_none() && talking.mouth.is_some());
        // cachée pendant : coupé, elle s'efface de là
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.jolt(&mut c, 100));
        at(&mut look, &mut c, 103, false, false);
        look.vanish(&mut c, 103);
        let leaving = at(&mut look, &mut c, 104, false, false);
        assert!(look.gesture().is_none() && leaving.jolt.is_none() && look.is_hidden());
        // elle change de place pendant : coupé, sa téléportation commence là
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.jolt(&mut c, 100));
        at(&mut look, &mut c, 103, false, false);
        assert!(look.travel(&mut c, 103, Way::Glitch));
        let away = at(&mut look, &mut c, 104, false, false);
        assert!(look.gesture().is_none() && away.jolt.is_none() && away.glitch.is_some());
        // assise, son bord parti sous elle pendant : coupé, son départ de son bord
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        let from = sheets::arriving().len() + 5;
        at(&mut look, &mut c, from, false, false);
        assert!(look.jolt(&mut c, from));
        c.take_off();
        let leaving = at(&mut look, &mut c, from + 1, false, false);
        assert!(look.gesture().is_none() && leaving.jolt.is_none(), "{leaving:?}");
    }

    #[test]
    fn she_fidgets_seated_only_when_free_and_without_music() {
        let mut look = moving();
        let mut c = capri(&look);
        assert!(!look.fidget(&mut c, 0), "debout");
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 10, false, false);
        assert!(!look.fidget(&mut c, 10), "elle arrive encore sur son bord");
        let since = sheets::arriving().len();
        at(&mut look, &mut c, since + 5, false, true);
        assert!(!look.fidget(&mut c, since + 5), "la musique joue");
        at(&mut look, &mut c, since + TOUR + 5, false, true);
        assert!(look.is_grooving() && !look.fidget(&mut c, since + TOUR + 5));
        at(&mut look, &mut c, since + 3 * TOUR, false, false);
        assert!(look.fidget(&mut c, since + 3 * TOUR));
        assert!(!look.fidget(&mut c, since + 3 * TOUR + 1), "un seul à la fois");
    }

    #[test]
    fn her_glitchy_blink_comes_on_its_tour_when_its_sheet_is_there() {
        for with in [false, true] {
            let mut wardrobe = wardrobe(true, true, true);
            wardrobe.moves = Moves { stand_blink_glitch: with, perch_blink_glitch: with, ..Moves::default() };
            let mut look = Look::new(wardrobe, HEIGHT);
            let mut c = capri(&look);
            let mut glitchy = Vec::new();
            for tour in 0..16 {
                let frame = tour * TOUR + u64::from(stand::BLINK_FROM) + 2;
                let Drawing::Stand(cell) = at(&mut look, &mut c, frame, false, false).drawing else {
                    panic!()
                };
                if cell.strip == StandStrip::StandBlinkGlitch {
                    glitchy.push(tour);
                }
                assert_eq!(cell.strip != StandStrip::Stand, blinks(tour), "tour {tour}");
            }
            assert_eq!(glitchy, if with { vec![5, 13] } else { vec![] }, "debout");
            land(&mut look, &mut c, 16 * TOUR);
            let since = 16 * TOUR + sheets::arriving().len();
            let mut glitchy = Vec::new();
            for tour in 0..16 {
                let frame = since + tour * TOUR + u64::from(sheets::BLINK_FROM) + 2;
                let Drawing::Perch(cell) = at(&mut look, &mut c, frame, false, false).drawing else {
                    panic!()
                };
                if cell.strip == Strip::PerchBlinkGlitch {
                    glitchy.push(tour);
                }
                assert_eq!(cell.strip != Strip::Perch, blinks(tour), "tour {tour}");
            }
            assert_eq!(glitchy, if with { vec![5, 13] } else { vec![] }, "assise");
        }
        assert!(blinks(GLITCHY_BLINK), "c'est un tour où elle cligne");
    }

    #[test]
    fn she_walks_over_her_standing_image_then_her_loop_resumes() {
        let mut look = moving();
        let mut c = capri(&look);
        let before = entered(&mut look, &mut c, 100);
        let (tour, feet) = (c.tour(), c.feet());
        let to = feet.x - 300.0;
        assert!(look.walk(&mut c, 100, to));
        assert!(look.is_walking(&c) && c.is_walking());
        let speed = look.walk_speed().unwrap();
        let mut last = feet.x;
        let mut frame = 100;
        let mut seconds = 0.0;
        while c.is_walking() {
            c.step(1.0 / 24.0, frame);
            seconds += 1.0 / 24.0;
            look.update(&mut c, frame, false, false);
            let picture = look.picture(&c);
            if c.is_walking() {
                assert_eq!(
                    life_of(&picture),
                    Some((life::Strip::Walk, ((frame - 100) % 24) as u32 / 2)),
                    "image {frame}"
                );
                assert_eq!(picture.rect.min.y, life::over_stand(before.rect).min.y, "à la même hauteur");
                assert!(c.feet().x <= last, "jamais à reculons");
                assert!(!look.is_over(&c, Vec2::new(-1.0, -1.0)));
            }
            last = c.feet().x;
            frame += 1;
            assert!(frame < 2000);
        }
        assert!((seconds - 300.0 / f64::from(speed)).abs() < 0.1, "{seconds} s à {speed} px/s");
        assert!((c.feet().x - to).abs() < 1e-3, "{:?}", c.feet());
        let arrived = at(&mut look, &mut c, frame, false, false);
        assert!(matches!(arrived.drawing, Drawing::Stand(_)) && !look.is_walking(&c));
        // son tour a repris là où il était, à l'image de son arrivée (une image plus tôt)
        assert_eq!(c.tour(), tour + 1);
        // pas pendant qu'elle parle
        at(&mut look, &mut c, frame + 1, true, false);
        assert!(!look.walk(&mut c, frame + 1, to - 100.0), "elle parle");

        // arrêtée en chemin : sa boucle, là
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        let to = c.feet().x - 300.0;
        assert!(look.walk(&mut c, 100, to));
        for frame in 100..110 {
            c.step(1.0 / 24.0, frame);
            look.update(&mut c, frame, false, false);
        }
        let x = c.feet().x;
        look.halt(&mut c);
        let stopped = at(&mut look, &mut c, 111, false, false);
        assert!(
            matches!(stopped.drawing, Drawing::Stand(_)) && c.feet().x == x && c.stance() == Stance::Floating
        );
        // attrapée en chemin : elle pend ; cachée en chemin : elle s'efface là
        let to = c.feet().x - 300.0;
        assert!(look.walk(&mut c, 120, to));
        at(&mut look, &mut c, 125, false, false);
        hold(&mut look, &mut c, 126);
        assert!(look.is_dangling(&c) && !c.is_walking());
        c.release(1000.0);
        at(&mut look, &mut c, 200, false, false);
        at(&mut look, &mut c, 260, false, false);
        let to = c.feet().x - 300.0;
        assert!(look.walk(&mut c, 260, to));
        at(&mut look, &mut c, 265, false, false);
        let x = c.feet().x;
        look.vanish(&mut c, 265);
        let leaving = at(&mut look, &mut c, 266, false, false);
        assert_eq!(life_of(&leaving).map(|(s, _)| s), Some(life::Strip::Leave));
        assert!(!c.is_walking() && c.feet().x == x);
    }

    #[test]
    fn every_move_is_optional_one_by_one() {
        // les sept planches, chacune là ou non, avec ou sans sa pose debout
        for bits in 0..(1u32 << 7) {
            for stand_sheets in [true, false] {
                let on = |bit: u32| bits & (1 << bit) != 0;
                let body = || block(life::CELL_WIDTH, sheets::CELL_HEIGHT, (30, 15, 210, 370));
                let mut wardrobe = wardrobe(stand_sheets, true, true);
                wardrobe.moves = Moves {
                    walk: on(0).then(body),
                    dangle: on(1).then(body),
                    glitch: on(2).then(body),
                    grin: on(3).then(body),
                    perch_glitch: on(4),
                    perch_blink_glitch: on(5),
                    stand_blink_glitch: on(6),
                };
                let case = format!("planches {bits:07b}, debout {stand_sheets}");
                let mut look = Look::new(wardrobe, HEIGHT);
                let mut c = capri(&look);
                entered(&mut look, &mut c, 100);
                let lives = stand_sheets;
                // un clic debout : son sourire, ou rien
                assert_eq!(look.poke(&mut c, 100).is_some(), lives && on(3), "{case}");
                at(&mut look, &mut c, 300, false, false);
                // tenue : en l'air, ou sa boucle (ou son dessin d'avant)
                hold(&mut look, &mut c, 300);
                let held = look.picture(&c);
                assert_eq!(life_of(&held).is_some(), lives && on(1), "{case} : {held:?}");
                assert_eq!(look.grip(&c).is_some(), lives && on(1), "{case}");
                // lâchée : elle se relève, ou rien
                c.release(1000.0);
                at(&mut look, &mut c, 301, false, false);
                assert_eq!(look.gesture() == Some(Gesture::Rise), lives && on(2), "{case}");
                at(&mut look, &mut c, 400, false, false);
                // elle marche, ou pas
                let to = c.feet().x - 100.0;
                let walks = look.walk(&mut c, 400, to);
                assert_eq!(walks, lives && on(0), "{case}");
                look.halt(&mut c);
                // assise : un éclat, ou rien
                land(&mut look, &mut c, 500);
                at(&mut look, &mut c, 600, false, false);
                assert_eq!(look.poke(&mut c, 600).is_some(), on(4), "{case}");
                // rien ne plante, rien ne reste coincé
                for frame in 600..800 {
                    let picture = at(&mut look, &mut c, frame, false, false);
                    if let Drawing::Life(cell) = picture.drawing {
                        assert!(look.has_move(cell.strip) || look.has_life(), "{case} : {picture:?}");
                    }
                }
                assert!(look.gesture().is_none() && look.is_here(), "{case}");
            }
        }
    }

    /// Un pas de l'app pendant une intro qu'elle joue : son corps à la cadence de l'animation.
    fn staged(look: &mut Look, c: &mut Capri, frame: u64) -> Picture {
        c.step(1.0 / 24.0, frame);
        look.update(c, frame, false, false);
        look.picture(c)
    }

    #[test]
    fn falling_from_the_sky_she_dangles_down_to_her_place_then_rises_and_loops() {
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        let place = c.feet();
        assert!(look.perform(&mut c, Act::Fall, 0));
        assert!(look.is_performing() && !look.is_here() && !look.is_away() && !look.is_hidden());
        assert_eq!(look.performing(), Some(Act::Fall));
        let first = look.picture(&c);
        assert_eq!(life_of(&first).map(|(strip, _)| strip), Some(life::Strip::Dangle));
        assert!(first.rect.max().y <= 0.0, "au-dessus de l'écran : {:?}", first.rect);
        let mut frame = 0;
        let mut last = c.feet().y;
        while look.is_performing() {
            frame += 1;
            assert!(frame <= 31, "elle finit de tomber");
            let picture = staged(&mut look, &mut c, frame);
            if look.is_performing() {
                assert_eq!(life_of(&picture).map(|(strip, _)| strip), Some(life::Strip::Dangle), "{frame}");
                assert!(c.feet().y > last, "elle descend : image {frame}");
                assert!(look.gesture().is_none());
            }
            last = c.feet().y;
        }
        assert!((c.feet() - place).length() < 1e-3, "à sa place : {:?} contre {place:?}", c.feet());
        assert_eq!(look.take_performed(), Some(End::Played { shown: frame as u32 }));
        assert_eq!(look.take_performed(), None, "une fois");
        // en bas, elle se relève, puis sa boucle
        assert_eq!(look.gesture(), Some(Gesture::Rise));
        assert!(look.is_here());
        let end = frame + Gesture::Rise.frames();
        let picture = at(&mut look, &mut c, end, false, false);
        assert!(matches!(picture.drawing, Drawing::Stand(_)), "{picture:?}");
        let tour = c.tour();
        at(&mut look, &mut c, end + 10, false, false);
        assert!(c.tour() > tour, "son tour reprend");
    }

    #[test]
    fn grabbed_hidden_or_talked_to_while_she_falls_her_intro_stops() {
        // attrapée : tenue, comme d'habitude, et elle pend
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        let place = c.feet();
        assert!(look.perform(&mut c, Act::Fall, 0));
        let mut picture = look.picture(&c);
        for frame in 1..=26 {
            picture = staged(&mut look, &mut c, frame);
        }
        let middle = picture.rect.min + picture.rect.size * 0.5;
        assert!(look.is_over(&c, middle), "on peut l'attraper en l'air");
        assert!(look.hold(&mut c, &grab_at(middle, 1.0)));
        staged(&mut look, &mut c, 27);
        assert!(look.is_here() && c.is_held() && look.is_dangling(&c));
        assert_eq!(look.take_performed(), Some(End::Cut { why: intro::Cut::Grabbed, at: Some(27) }));
        // on lui parle : elle se matérialise tout de suite à sa place
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Fall, 0));
        staged(&mut look, &mut c, 5);
        look.cut_performance(&mut c, 5);
        assert!(!look.is_performing() && (c.feet() - place).length() < 1e-3);
        assert_eq!(c.stance(), Stance::Floating);
        assert_eq!(look.take_performed(), Some(End::Cut { why: intro::Cut::Talked, at: Some(5) }));
        let picture = at(&mut look, &mut c, 6, false, false);
        assert_eq!(life_of(&picture).map(|(strip, _)| strip), Some(life::Strip::Arrive));
        at(&mut look, &mut c, 6 + life::arriving().len(), false, false);
        assert!(look.is_here() && look.gesture().is_none(), "elle ne se relève pas : elle n'est pas tombée");
        // cachée : coupée net, cachée ; montrée, elle se matérialise à sa place
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Fall, 0));
        staged(&mut look, &mut c, 5);
        look.vanish(&mut c, 5);
        assert!(look.is_gone() && look.is_hidden() && !look.is_performing());
        assert_eq!(look.take_performed(), Some(End::Cut { why: intro::Cut::Hidden, at: Some(5) }));
        assert!((c.feet() - place).length() < 1e-3 && c.stance() == Stance::Floating);
        look.appear(&mut c, 50);
        assert_eq!(
            life_of(&at(&mut look, &mut c, 50, false, false)).map(|(s, _)| s),
            Some(life::Strip::Arrive)
        );
    }

    #[test]
    fn grabbed_while_she_enters_partly_off_the_screen_she_does_not_jump() {
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        for (act, frame) in [(Act::Fall, 5u64), (Act::Walk, 24)] {
            let mut look = moving();
            let mut c = Capri::new(look.standing_size(), screen, Vec2::new(2700.0, 1300.0));
            c.set_feet(look.standing_feet());
            c.step(0.0, 0);
            assert!(look.perform(&mut c, act, 0));
            let mut picture = look.picture(&c);
            for f in 1..=frame {
                picture = staged(&mut look, &mut c, f);
            }
            // la part d'elle qui se voit
            let visible =
                Rect::new(Vec2::new(picture.rect.min.x.max(0.0), picture.rect.min.y.max(0.0)), Vec2::ZERO);
            let seen = Vec2::new(
                (visible.min.x + picture.rect.max().x.min(3024.0)) * 0.5,
                (visible.min.y + picture.rect.max().y.min(1964.0)) * 0.5,
            );
            let before = c.position();
            assert!(before.y < 0.0 || before.x + c.size().x > 3024.0, "{act:?} : en partie dehors");
            assert!(look.is_over(&c, seen), "{act:?} : on l'attrape par ce qui se voit");
            assert!(look.hold(&mut c, &grab_at(seen, 1.0)));
            assert_eq!(c.position(), before, "{act:?} : pas de saut à la prise");
            staged(&mut look, &mut c, frame + 1);
            assert_eq!(
                look.take_performed(),
                Some(End::Cut { why: intro::Cut::Grabbed, at: Some(frame as u32 + 1) })
            );
            // le curseur va vers l'intérieur de l'écran : elle le suit, sans saut
            let inward = if act == Act::Fall { Vec2::new(0.0, 20.0) } else { Vec2::new(-20.0, 0.0) };
            c.drag_to(seen + inward, 1.1);
            let moved = c.position() - before;
            // au plus le chemin du curseur, et la moitié de plus (son glissé vers sa mèche)
            assert!(moved.length() > 0.0 && moved.length() <= 30.0 + 1e-3, "{act:?} : {moved:?}");
        }
    }

    #[test]
    fn walking_in_from_closer_she_always_appears_whole_on_the_screen() {
        // sa place à 400 px du bord droit : 4 s de marche la feraient apparaître en partie dehors
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut look = moving();
        let size = look.standing_size();
        let feet = look.standing_feet();
        let mut c = Capri::new(size, screen, Vec2::new(2624.0 - size.x * feet.x, 1300.0));
        c.set_feet(feet);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Walk, 0));
        let appearing = look.picture(&c);
        assert_eq!(life_of(&appearing), Some((life::Strip::Arrive, 0)), "elle se matérialise d'abord");
        assert!(appearing.rect.max().x <= 3024.0 + 1.0, "entière dans l'écran : {:?}", appearing.rect);
        assert!(appearing.rect.min.x >= 0.0);
    }

    #[test]
    fn a_new_size_while_she_plays_her_intro_cuts_it_and_puts_her_at_her_place() {
        for (act, frame) in [(Act::Fall, 10u64), (Act::Walk, 40), (Act::Gather, 6)] {
            let mut look = moving();
            let mut c = capri(&look);
            c.step(0.0, 0);
            let place = c.feet();
            assert!(look.perform(&mut c, act, 0));
            for f in 1..=frame {
                staged(&mut look, &mut c, f);
            }
            assert!(look.is_performing(), "{act:?}");
            // sa taille change (son menu, la molette, ou la densité de l'écran), comme dans l'app
            look.set_height(360.0);
            c.set_size(look.standing_size());
            staged(&mut look, &mut c, frame + 1);
            assert_eq!(
                look.take_performed(),
                Some(End::Cut { why: intro::Cut::Resized, at: Some(frame as u32 + 1) }),
                "{act:?}"
            );
            assert!((c.feet() - place).length() < 1e-3, "{act:?} : à sa place, {:?}", c.feet());
            assert!(!look.is_performing() && look.gesture().is_none(), "{act:?} : ni intro ni geste");
            assert_eq!(c.stance(), Stance::Floating);
            // elle se matérialise à sa place, comme quand on lui parle
            let picture = look.picture(&c);
            assert_eq!(life_of(&picture).map(|(strip, _)| strip), Some(life::Strip::Arrive), "{act:?}");
        }
        // sans ses planches de vie (elle est là d'un coup) : coupée en tombant, par sa taille ou
        // parce qu'on lui parle, elle ne se relève pas pour autant (ce n'est pas un lâcher)
        for resized in [true, false] {
            let mut wardrobe = wardrobe(true, true, false);
            wardrobe.moves = every_move(true);
            let mut look = Look::new(wardrobe, HEIGHT);
            let mut c = capri(&look);
            c.step(0.0, 0);
            assert!(look.perform(&mut c, Act::Fall, 0));
            staged(&mut look, &mut c, 10);
            if resized {
                look.set_height(360.0);
                c.set_size(look.standing_size());
            } else {
                look.cut_performance(&mut c, 10);
            }
            staged(&mut look, &mut c, 11);
            staged(&mut look, &mut c, 12);
            assert!(look.is_here() && look.gesture().is_none(), "taille {resized} : {:?}", look.gesture());
        }
    }

    #[test]
    fn walking_in_she_enters_from_the_right_edge_or_appears_closer_then_walks_to_her_place() {
        // sa place près du bord droit : elle entre en marchant, de hors de l'écran
        let mut look = moving();
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut c = Capri::new(look.standing_size(), screen, Vec2::new(2700.0, 1300.0));
        c.set_feet(look.standing_feet());
        c.step(0.0, 0);
        let place = c.feet();
        assert!(look.perform(&mut c, Act::Walk, 0));
        let first = look.picture(&c);
        assert_eq!(life_of(&first).map(|(strip, _)| strip), Some(life::Strip::Walk));
        assert!(first.rect.min.x >= 3024.0, "hors de l'écran : {:?}", first.rect);
        let mut frame = 0;
        let mut last = c.feet().x;
        while look.is_performing() {
            frame += 1;
            assert!(frame <= 4 * 24 + 1, "4 s au plus");
            let picture = staged(&mut look, &mut c, frame);
            assert!(c.feet().x < last || !look.is_performing(), "vers la gauche : image {frame}");
            last = c.feet().x;
            if look.is_performing() {
                assert_eq!(life_of(&picture).map(|(strip, _)| strip), Some(life::Strip::Walk));
            }
        }
        assert!((c.feet() - place).length() < 1e-3);
        assert!(matches!(look.take_performed(), Some(End::Played { .. })));
        assert!(look.is_here() && c.stance() == Stance::Floating && !look.is_walking(&c));
        let tour = c.tour();
        at(&mut look, &mut c, frame + 10, false, false);
        assert!(c.tour() > tour, "sa boucle reprend");

        // sa place loin du bord : elle se matérialise à 4 s de marche, puis marche
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        let place = c.feet();
        assert!(look.perform(&mut c, Act::Walk, 0));
        let speed = look.walk_speed().expect("sa marche");
        assert!((c.feet().x - place.x - act::WALK_LONGEST * speed).abs() < 1e-2, "{:?}", c.feet());
        let appearing = look.picture(&c);
        assert_eq!(life_of(&appearing), Some((life::Strip::Arrive, 0)));
        let mut frame = 0;
        while look.is_performing() {
            frame += 1;
            assert!(frame <= life::arriving().len() + 4 * 24 + 1);
            let picture = staged(&mut look, &mut c, frame);
            if look.is_performing() && frame > life::arriving().len() {
                assert_eq!(life_of(&picture).map(|(strip, _)| strip), Some(life::Strip::Walk), "{frame}");
            }
        }
        assert!((c.feet() - place).length() < 1e-3);
        assert!(look.is_here());
    }

    #[test]
    fn gathering_her_bands_close_in_on_her_then_her_arrival_ends() {
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Gather, 0));
        let mut keys = Vec::new();
        for frame in 0..act::GATHER_FRAMES {
            let picture = at(&mut look, &mut c, frame, false, false);
            let Drawing::Gather(key) = picture.drawing else { panic!("{picture:?}") };
            keys.push(key);
            assert!(!look.is_over(&c, picture.rect.min + picture.rect.size * 0.5), "rien ne l'attrape");
            assert_eq!(picture.rect, life::over_stand(c.pose().rect));
        }
        assert_eq!(keys, [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8]);
        // puis son arrivée, de sa case 9 à la fin, et sa boucle
        let picture = at(&mut look, &mut c, act::GATHER_FRAMES, false, false);
        assert_eq!(life_of(&picture), Some((life::Strip::Arrive, 9)));
        assert_eq!(look.take_performed(), Some(End::Played { shown: act::GATHER_FRAMES as u32 }));
        assert!(!look.is_performing() && !look.is_here());
        at(&mut look, &mut c, act::GATHER_FRAMES + 10, false, false);
        assert!(look.is_here());
    }

    #[test]
    fn see_an_intro_she_fades_out_then_plays_it_and_is_refused_when_busy() {
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.update(&mut c, 0, false, false);
        let place = c.feet();
        assert_eq!(look.bow_out(&mut c, 0), Ok(()));
        assert!(look.is_bowing_out() && !look.is_offstage() && !look.is_hidden() && !look.is_traveling());
        assert_eq!(look.bow_out(&mut c, 1), Err(Hold::Away), "déjà en train de s'effacer");
        at(&mut look, &mut c, life::leaving().len(), false, false);
        assert!(look.is_offstage() && !look.is_gone() && !look.is_between());
        assert!(look.perform(&mut c, Act::Gather, 30));
        assert!(look.is_performing() && (c.feet() - place).length() < 1e-3);
        // « se matérialise », ou le film coupé en lui parlant : elle se matérialise ensuite
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.bow_out(&mut c, 0).expect("libre");
        at(&mut look, &mut c, 40, false, false);
        look.enter(&mut c, 40);
        at(&mut look, &mut c, 40 + life::arriving().len(), false, false);
        assert!(look.is_here());
        // on lui parle avant que l'intro ne commence : elle revient sur ses pas
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.bow_out(&mut c, 0).expect("libre");
        at(&mut look, &mut c, 6, false, false);
        look.turn_back(&mut c, 6);
        assert!(!look.is_bowing_out());
        // cachée pendant qu'elle s'efface : cachée, sans intro
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.bow_out(&mut c, 0).expect("libre");
        look.vanish(&mut c, 3);
        assert!(look.is_hidden() && !look.is_bowing_out());
        at(&mut look, &mut c, 60, false, false);
        assert!(look.is_gone() && !look.is_offstage());
        assert!(!look.perform(&mut c, Act::Fall, 60), "cachée, pas d'intro");
        // refusée : tenue, on se parle, en marche
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.update(&mut c, 0, false, false);
        look.set_conversing(true);
        assert_eq!(look.bow_out(&mut c, 1), Err(Hold::Talking));
        look.set_conversing(false);
        let to = c.feet().x - 300.0;
        assert!(look.walk(&mut c, 1, to));
        assert_eq!(look.bow_out(&mut c, 2), Err(Hold::Walking));
        look.halt(&mut c);
        c.grab(c.position() + Vec2::new(10.0, 10.0), 0.0);
        assert_eq!(look.bow_out(&mut c, 3), Err(Hold::Carried));
        assert!(look.is_here(), "refusée, rien n'a changé");
        // sans ses planches de vie : effacée tout de suite
        let mut look = dressed(true, false);
        look.wardrobe.life = None;
        let mut c = capri(&look);
        assert_eq!(look.bow_out(&mut c, 0), Ok(()));
        assert!(look.is_offstage());
    }

    #[test]
    fn an_intro_she_plays_needs_its_sheets_and_otherwise_changes_nothing() {
        let mut bare = dressed(true, true);
        let mut c = capri(&bare);
        for act in Act::ALL {
            assert_eq!(bare.can_perform(act, &c), act == Act::Gather, "{act:?}");
        }
        assert!(!bare.perform(&mut c, Act::Fall, 0));
        assert!(!bare.perform(&mut c, Act::Walk, 0));
        assert!(bare.is_here() && !bare.is_performing());
        let mut lifeless = Look::new(Wardrobe { life: None, ..wardrobe(true, true, false) }, HEIGHT);
        assert!(!lifeless.perform(&mut c, Act::Gather, 0));
        // seulement à son entrée en scène, ou effacée pour une intro
        let mut look = moving();
        let mut c = capri(&look);
        look.enter(&mut c, 0);
        assert!(!look.perform(&mut c, Act::Fall, 1), "en train d'apparaître");
        look.hide_unseen(&mut c, 2);
        assert!(!look.perform(&mut c, Act::Fall, 3), "cachée");
        // assise : elle joue l'intro debout, ses pieds sur le point où elle était posée
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        assert!(c.perched().is_some());
        look.bow_out(&mut c, 100).expect("libre");
        at(&mut look, &mut c, 200, false, false);
        assert!(look.perform(&mut c, Act::Walk, 200));
        assert!(c.perched().is_none() && !look.is_seated(&c));
    }

    /// Elle, effacée pour « Voir une intro » (`encore`), ou telle qu'au lancement, pas encore
    /// entrée en scène : prête pour la suite d'une intro, à l'image rendue.
    fn before_the_suite(look: &mut Look, c: &mut Capri, encore: bool) -> u64 {
        c.step(0.0, 0);
        if !encore {
            return 0;
        }
        look.bow_out(c, 0).expect("libre");
        let frame = life::leaving().len() + 2;
        at(look, c, frame, false, false);
        assert!(look.is_offstage());
        frame
    }

    /// Elle apparaît (son arrivée, d'abord), puis elle est là, en moins de deux secondes : jamais
    /// laissée là où elle était (pas encore entrée en scène, ou effacée pour toujours).
    fn appears(look: &mut Look, c: &mut Capri, from: u64, what: &str) {
        assert!(!look.is_here() && !look.is_away() && !look.is_offstage(), "{what} : elle n'apparaît pas");
        assert!(!look.is_performing(), "{what}");
        let here = (from + 1..from + 48).find(|&frame| {
            at(look, c, frame, false, false);
            look.is_here()
        });
        assert!(here.is_some(), "{what} : jamais là");
    }

    #[test]
    fn after_the_film_the_suite_makes_her_appear_play_her_entry_or_stay_hidden() {
        use crate::intro::{After, Cut, Missing, Suite, by_key, plain};
        let played = End::Played { shown: 22 };
        let falls = by_key("tombe").expect("tombe du ciel");
        let walks = by_key("marche").expect("arrive en marchant");
        // arriver en marchant n'est jamais impossible faute de place d'où elle est, dans l'écran :
        // il faudrait ses pieds à la fois à plus de 4 s de marche du bord droit, sa toile de vie
        // comprise, et à moins d'une seconde de là où sa toile y tient entière ; ses proportions
        // (à gauche et à droite de ses pieds, sa vitesse) l'excluent, à toute taille
        let look = moving();
        for width in [3024.0, 1400.0, 700.0, 300.0] {
            let screen = Rect::new(Vec2::ZERO, Vec2::new(width, 1964.0));
            for x in (0..width as u32).step_by(3) {
                let mut c = Capri::new(look.standing_size(), screen, Vec2::new(0.0, 800.0));
                c.set_feet(look.standing_feet());
                c.set_at(Vec2::new(x as f32, 1500.0));
                assert_ne!(look.cannot_perform(Act::Walk, &c), Some(Missing::NoRoom), "{width} {x}");
            }
        }
        for encore in [false, true] {
            let when = if encore { "« Voir une intro »" } else { "au lancement" };
            // le film joué, puis « se matérialise » : elle apparaît, la suite est finie
            let (mut look, mut c) = (moving(), capri(&moving()));
            let frame = before_the_suite(&mut look, &mut c, encore);
            let mut suite = Suite::new(plain(), true, !encore);
            assert_eq!(suite.film_over(played, &mut look, &mut c, frame), Some(After::Entry));
            assert!(suite.is_over() && suite.greets() == !encore, "{when}");
            assert_eq!(suite.entry_end(), Some(End::Played { shown: 0 }));
            appears(&mut look, &mut c, frame, &format!("{when}, après le film, « se matérialise »"));
            // le film coupé parce qu'on lui parle : elle apparaît à sa place, sans entrée
            let (mut look, mut c) = (moving(), capri(&moving()));
            let frame = before_the_suite(&mut look, &mut c, encore);
            let mut suite = Suite::new(falls, true, !encore);
            let talked = End::Cut { why: Cut::Talked, at: Some(5) };
            assert_eq!(suite.film_over(talked, &mut look, &mut c, frame), Some(After::Here));
            assert!(suite.is_over() && !suite.greets() && suite.entry_end().is_none(), "{when}");
            appears(&mut look, &mut c, frame, &format!("{when}, le film coupé en lui parlant"));
            // le film coupé en la cachant : cachée, sans s'être montrée
            let (mut look, mut c) = (moving(), capri(&moving()));
            let frame = before_the_suite(&mut look, &mut c, encore);
            let mut suite = Suite::new(falls, true, !encore);
            let hidden = End::Cut { why: Cut::Hidden, at: Some(5) };
            assert_eq!(suite.film_over(hidden, &mut look, &mut c, frame), Some(After::Hidden));
            assert!(look.is_gone() && look.is_hidden() && suite.hides(), "{when}");
            // le film joué, puis une entrée qu'elle joue : elle la joue ; finie, la suite aussi
            let (mut look, mut c) = (moving(), capri(&moving()));
            let frame = before_the_suite(&mut look, &mut c, encore);
            let mut suite = Suite::new(falls, true, !encore);
            suite.film_over(played, &mut look, &mut c, frame);
            assert!(look.is_performing() && !suite.is_over(), "{when}");
            let end = (frame + 1..frame + 200).find_map(|frame| {
                c.step(1.0 / 24.0, frame);
                look.update(&mut c, frame, false, false);
                look.take_performed().map(|end| (end, frame))
            });
            let (end, ended) = end.expect("finie");
            suite.entry_over(end, &mut look, &mut c, ended);
            assert!(suite.is_over() && suite.greets() == !encore, "{when} : {end:?}");
            // sans le film (ses images absentes) : l'entrée tout de suite
            let (mut look, mut c) = (moving(), capri(&moving()));
            let frame = before_the_suite(&mut look, &mut c, encore);
            let mut alone = Suite::new(plain(), false, !encore);
            alone.begin_entry(&mut look, &mut c, frame);
            assert!(alone.is_over());
            appears(&mut look, &mut c, frame, &format!("{when}, sans film"));
        }
        // une entrée qu'elle n'est pas prête à jouer (déjà en train d'apparaître) : elle se
        // matérialise, et le journal dira pourquoi (pas « pas de planches ») ; elle dit bonjour
        // (le film s'est joué)
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.enter(&mut c, 0);
        let mut suite = Suite::new(falls, true, true);
        suite.film_over(played, &mut look, &mut c, 1);
        assert_eq!(suite.entry_end(), Some(End::Missing(Missing::NotReady)));
        assert!(suite.greets() && !look.is_performing());
        // sans sa planche de marche : « pas de planches »
        let mut bare = dressed(true, true);
        let mut c = capri(&bare);
        c.step(0.0, 0);
        assert_eq!(bare.cannot_perform(Act::Walk, &c), Some(Missing::Absent { found: 0 }));
        let mut suite = Suite::new(walks, true, true);
        suite.film_over(played, &mut bare, &mut c, 0);
        assert_eq!(suite.entry_end(), Some(End::Missing(Missing::Absent { found: 0 })));
        appears(&mut bare, &mut c, 0, "sans sa planche de marche");
        // prête, rien ne manque ; en train d'apparaître, pas prête
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert_eq!(look.cannot_perform(Act::Fall, &c), None);
        look.enter(&mut c, 0);
        assert_eq!(look.cannot_perform(Act::Fall, &c), Some(Missing::NotReady));
    }

    #[test]
    fn no_gesture_lasts_longer_than_the_longest() {
        let longest = Gesture::ALL.iter().map(|gesture| gesture.frames()).max();
        assert_eq!(longest, Some(LONGEST_GESTURE));
        assert_eq!(Gesture::Rise.frames(), life::rising().len());
        assert_eq!(Gesture::PerchGlitch.frames(), sheets::glitching().len());
        assert_eq!(Gesture::LieGlitch.frames(), lie::glitching().len());
        assert_eq!(Gesture::Grin.frames(), life::grinning().len() * life::GRIN_TOURS);
        assert_eq!(Gesture::PerchEyesShut.frames(), sheets::shutting(EYES_SHUT).len());
        assert_eq!(Gesture::LieEyesShut.frames(), lie::shutting(EYES_SHUT).len());
        // ses yeux fermés : un peu plus d'une seconde et quart en tout
        assert_eq!(Gesture::PerchEyesShut.frames(), 7 + 24);
    }

    // --- son élan (le lot 12) ---

    /// Capri telle que l'app la crée, sa hanche et sa silhouette comprises.
    fn built(look: &Look) -> Capri {
        let mut c = capri(look);
        c.set_build(look.build());
        c
    }

    /// Un pas d'un vingt-quatrième de seconde de son corps, puis son dessin, à l'image `frame`.
    fn tick(look: &mut Look, c: &mut Capri, frame: u64) -> Picture {
        c.step(1.0 / 24.0, frame);
        look.update(c, frame, false, false);
        look.picture(c)
    }

    /// Sa hanche sur son image debout dessinée, à l'écran.
    fn hip_on(c: &Capri) -> Vec2 {
        let (rect, hip) = (c.pose().rect, c.build().hip);
        rect.min + Vec2::new(rect.size.x * hip.x, rect.size.y * hip.y)
    }

    #[test]
    fn all_her_layers_lean_together_around_her_hip_floating_flying_and_with_her_old_drawing() {
        // debout, son balancement : sa boucle et sa bouche, un seul angle, autour de sa hanche
        let mut look = moving();
        let mut c = built(&look);
        entered(&mut look, &mut c, 100);
        let mut leaned = 0;
        for frame in 101..200 {
            let picture = tick(&mut look, &mut c, frame);
            assert!(matches!(picture.drawing, Drawing::Stand(_)), "{picture:?}");
            assert_eq!(picture.tilt, c.tilt(), "image {frame}");
            assert_eq!(picture.lean, None);
            if let Some(tilt) = picture.tilt {
                leaned += 1;
                assert!(tilt.angle.abs() <= crate::body::SWAY_DEGREES.to_radians() + 1e-6);
                assert!((tilt.pivot - hip_on(&c)).length() <= 1.0, "image {frame} : sa hanche");
            }
        }
        assert!(leaned > 50, "elle se balance : {leaned}");
        // elle parle : sa bouche sur le même dessin, du même angle
        let talking = at(&mut look, &mut c, 200, true, false);
        assert!(talking.mouth.is_some() && talking.tilt == c.tilt());
        // lancée : sa planche en l'air, penchée de son élan, autour du même point
        let cursor = c.position() + Vec2::new(60.0, 200.0);
        assert!(look.hold(&mut c, &grab_at(cursor, 9.0)));
        assert_eq!(at(&mut look, &mut c, 201, false, false).tilt, None, "tenue, droite");
        c.drag_to(cursor + Vec2::new(-100.0, 0.0), 9.05);
        c.release(9.06);
        let (mut flown, mut bounced) = (0, false);
        let mut frame = 202;
        loop {
            let picture = tick(&mut look, &mut c, frame);
            if !carried(&c) {
                // lâchée au bout de son vol, elle se relève : penchée de ce qui reste de son élan
                assert_eq!(life_of(&picture).map(|(strip, _)| strip), Some(life::Strip::Glitch));
                assert_eq!(picture.tilt, c.tilt());
                break;
            }
            bounced |= matches!(c.stance(), Stance::Thrown { vel } if vel.x > 0.0);
            if let Some(tilt) = picture.tilt {
                // vers la gauche, sa tête à gauche (avant de rebondir)
                assert!(bounced || tilt.angle < 0.0, "{}°", tilt.angle.to_degrees());
                flown += 1;
                assert_eq!(life_of(&picture).map(|(strip, _)| strip), Some(life::Strip::Dangle));
                assert_eq!(picture.tilt, c.tilt());
            }
            frame += 1;
            assert!(frame < 400);
        }
        assert!(flown > 3, "{flown}");

        // son dessin d'avant (ses planches manquent) : de même, sa copie violette avec lui
        let mut look = Look::new(wardrobe(false, false, false), HEIGHT);
        let mut c = built(&look);
        entered(&mut look, &mut c, 100);
        c.step(1.0, 100);
        let picture = tick(&mut look, &mut c, 106);
        assert_eq!(picture.drawing, Drawing::Cutout);
        let tilt = picture.tilt.expect("penchée");
        assert_eq!(Some(tilt), c.tilt());
        assert_ne!(picture.ghost, Vec2::ZERO, "sa copie violette");
        let hip = Vec2::new(CUTOUT_HIP.0 / 220.0, CUTOUT_HIP.1 / 420.0);
        assert_eq!(c.build().hip, hip);
        assert!((tilt.pivot - hip_on(&c)).length() <= 1.0);
    }

    #[test]
    fn seated_lying_lurking_or_in_an_intro_she_never_leans_and_lurking_nothing_changes() {
        // assise
        let (mut look, mut c, frame) = seated_to_rest();
        c.set_build(look.build());
        for f in frame..frame + 30 {
            let picture = tick(&mut look, &mut c, f);
            assert!(matches!(picture.drawing, Drawing::Perch(_)));
            assert_eq!((picture.tilt, c.tilt()), (None, None), "image {f}");
        }
        // guettant : sa pose penchée d'avant, telle quelle, sans élan
        let mut look = moving();
        let mut c = built(&look);
        let frame = to_a_side(&mut look, &mut c, Side::Left);
        for f in frame..frame + 40 {
            let picture = glide(&mut look, &mut c, f);
            assert_eq!(picture.tilt, None, "image {f}");
            if look.is_here() {
                let lean = picture.lean.expect("penchée");
                assert_eq!(lean.angle, stand::lean(Side::Left));
            }
        }
        // tombant du ciel (une intro) : droite
        let mut look = moving();
        let mut c = built(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Fall, 0));
        for f in 1..20 {
            let picture = tick(&mut look, &mut c, f);
            if look.is_performing() {
                assert_eq!(picture.tilt, None, "image {f}");
            }
        }
    }

    #[test]
    fn her_body_knows_the_silhouette_of_each_drawing_that_leans_and_only_those_lean() {
        // des planches de largeurs différentes : sa planche en l'air, bras écartés, la plus large
        let mut wardrobe = wardrobe(true, true, true);
        let (w, h) = (life::CELL_WIDTH, sheets::CELL_HEIGHT);
        wardrobe.moves = Moves {
            dangle: Some(block(w, h, (10, 20, 230, 370))),
            glitch: Some(block(w, h, (60, 30, 200, 370))),
            grin: Some(block(w, h, (100, 40, 180, 370))),
            walk: Some(full(w, h)),
            ..Moves::default()
        };
        let look = Look::new(wardrobe, HEIGHT);
        let build = look.build();
        let [Some(stand), Some(dangle), Some(rise), Some(grin)] = build.shapes else { panic!("{build:?}") };
        // son dessin debout : ses bandes mesurées, autour de sa hanche
        let sw = stand::CELL_WIDTH as f32;
        assert_eq!(build.hip, Vec2::new(stand::HIP.0 / sw, stand::HIP.1 / sheets::CELL_HEIGHT as f32));
        let (top, bottom) = (stand::TOP as f32, stand::BOTTOM as f32);
        assert_eq!((stand.top, stand.bottom), (top / h as f32, bottom / h as f32));
        // chaque bande : de la plus à gauche à la plus à droite des bandes mesurées de sa boucle
        // ([`stand::OUTLINE`], de `BAND` lignes depuis `TOP`) qui ont une ligne dans la sienne
        let rows = h as usize / BANDS;
        for (band, &shape) in stand.bands.iter().enumerate() {
            let (first, last) = ((band * rows) as u32, ((band + 1) * rows) as u32);
            let measured = stand::OUTLINE.iter().enumerate().filter(|&(index, _)| {
                let from = stand::TOP + index as u32 * stand::BAND;
                let to = (from + stand::BAND).min(stand::BOTTOM);
                from < last && to > first
            });
            let extent = measured.fold(None, |extent: Option<(u32, u32)>, (_, &(x0, x1))| {
                Some(extent.map_or((x0, x1 + 1), |(a, b)| (a.min(x0), b.max(x1 + 1))))
            });
            assert_eq!(shape, extent.map(|(x0, x1)| (x0 as f32 / sw, x1 as f32 / sw)), "bande {band}");
        }
        // chacune de ses planches de vie, la sienne, posée sur son image debout (`STAND_LEFT`)
        let left = life::STAND_LEFT as f32;
        for (shape, (x0, y0, x1)) in
            [(dangle, (10.0, 20.0, 230.0)), (rise, (60.0, 30.0, 200.0)), (grin, (100.0, 40.0, 180.0))]
        {
            let bands: Vec<(f32, f32)> = shape.bands.iter().flatten().copied().collect();
            assert!(bands.iter().all(|&(a, b)| a == (x0 - left) / sw && b == (x1 - left) / sw), "{shape:?}");
            assert_eq!((shape.top, shape.bottom), (y0 / h as f32, 370.0 / h as f32), "{shape:?}");
        }
        // seuls penchent : son dessin debout, sa planche en l'air, celle où elle se relève, son
        // sourire ; jamais son arrivée, son départ, sa marche, son sommeil debout, ni assise, allongée
        let cell = |strip| Drawing::Life(life::Cell { strip, index: 0 });
        let leaning = |strip| Look::leans(cell(strip));
        assert!([life::Strip::Dangle, life::Strip::Glitch, life::Strip::Grin].into_iter().all(leaning));
        let upright = [
            life::Strip::Arrive,
            life::Strip::Leave,
            life::Strip::Walk,
            life::Strip::Sleep,
            life::Strip::Wake,
        ];
        assert!(!upright.into_iter().any(leaning));
        assert!(Look::leans(Drawing::Stand(stand::Cell { strip: StandStrip::Stand, index: 7 })));
        assert!(Look::leans(Drawing::Cutout));
        assert!(!Look::leans(Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 })));
        // sans ses planches debout : son dessin d'avant, autour de sa hanche à lui
        let old = Look::new(self::wardrobe(false, false, true), HEIGHT).build();
        let hip = Vec2::new(CUTOUT_HIP.0 / 220.0, CUTOUT_HIP.1 / 420.0);
        assert_eq!(old.hip, hip);
        assert!(
            old.shapes[0].is_some_and(|shape| shape.bands.iter().flatten().all(|&band| band == (0.0, 1.0)))
        );
    }

    #[test]
    fn at_each_step_her_body_gets_her_silhouettes_from_her_look() {
        // un corps qui ne les a pas : son premier pas les lui donne
        let mut look = moving();
        let mut c = capri(&look);
        assert_ne!(c.build(), look.build());
        at(&mut look, &mut c, 0, false, false);
        assert_eq!(c.build(), look.build());
        // un autre `Look` (son dessin d'avant), le même corps : les siennes
        let mut old = Look::new(wardrobe(false, false, true), HEIGHT);
        at(&mut old, &mut c, 1, false, false);
        assert_eq!(c.build(), old.build());
        assert_ne!(old.build(), look.build());
        // données à la main entre deux pas : le pas suivant les redonne
        at(&mut look, &mut c, 2, false, false);
        c.set_build(crate::body::Build::default());
        at(&mut look, &mut c, 3, false, false);
        assert_eq!(c.build(), look.build());
    }

    #[test]
    fn walking_she_is_upright_from_her_first_step() {
        let mut look = moving();
        let mut c = built(&look);
        entered(&mut look, &mut c, 100);
        c.step(1.0, 100);
        tick(&mut look, &mut c, 107).tilt.expect("elle se balance");
        assert!(c.is_swaying());
        let feet = c.feet();
        assert!(look.walk(&mut c, 107, feet.x - 300.0));
        // son balancement cesse d'un coup, avec son dessin : droite en marchant
        for frame in 108..140 {
            let picture = tick(&mut look, &mut c, frame);
            assert!(look.is_walking(&c) && !c.is_swaying(), "image {frame}");
            assert_eq!((picture.tilt, c.heel()), (None, 0.0), "image {frame}");
        }
    }

    #[test]
    fn arriving_or_leaving_she_is_upright_and_hidden_in_flight_her_body_goes_the_same_way() {
        // deux fois la même : lancée vite vers le bord gauche ; l'une cachée juste avant d'y taper, puis
        // montrée de nouveau. Son arrivée et son départ, plus larges que ses autres dessins (toute leur
        // case) : ils ne changent rien à sa course
        let flung = || {
            let mut wardrobe = wardrobe(true, true, true);
            wardrobe.moves = every_move(true);
            let narrow = || block(life::CELL_WIDTH, sheets::CELL_HEIGHT, (80, 15, 160, 370));
            (wardrobe.moves.dangle, wardrobe.moves.glitch) = (Some(narrow()), Some(narrow()));
            wardrobe.life = Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT));
            let mut look = Look::new(wardrobe, HEIGHT);
            let mut c = built(&look);
            entered(&mut look, &mut c, 100);
            let cursor = c.position() + Vec2::new(60.0, 200.0);
            assert!(look.hold(&mut c, &grab_at(cursor, 9.0)));
            at(&mut look, &mut c, 101, false, false);
            c.drag_to(cursor + Vec2::new(-400.0, 0.0), 9.05);
            c.release(9.06);
            (look, c)
        };
        let ((mut look, mut c), (mut twin_look, mut twin)) = (flung(), flung());
        let (mut upright, mut back, mut after) = (0, 0, None::<f32>);
        let eased = crate::body::Tilting::standard().heel_step_most(1.0 / 24.0);
        for frame in 102..400u64 {
            // cachée en plein vol, puis montrée de nouveau pendant qu'elle s'efface : son départ se
            // rejoue à l'envers, et elle revient encore lancée
            if frame == 102 {
                look.vanish(&mut c, frame);
            }
            if frame == 112 {
                look.appear(&mut c, frame);
            }
            let picture = tick(&mut look, &mut c, frame);
            tick(&mut twin_look, &mut twin, frame);
            // son corps va exactement du même train, cachée ou non
            assert_eq!(c.position(), twin.position(), "image {frame}");
            assert_eq!(c.stance(), twin.stance(), "image {frame}");
            if look.is_gone() {
                continue;
            }
            let angle = picture.tilt.map_or(0.0, |tilt| tilt.angle);
            if let Some((life::Strip::Leave | life::Strip::Arrive, _)) = life_of(&picture) {
                // droite, et plus rien de son élan
                assert_eq!((picture.tilt, c.heel()), (None, 0.0), "image {frame}");
                upright += 1;
                after = Some(0.0);
            } else if let Some(last) = after {
                // revenue : son élan reprend de rien, en douceur
                assert!((angle - last).abs() <= eased + 1e-6, "image {frame} : {last} → {angle}");
                back += usize::from(angle != 0.0 && matches!(c.stance(), Stance::Thrown { .. }));
                after = Some(angle);
            }
        }
        assert!(upright > 10 && back > 3, "effacée puis revenue en vol : {upright}, {back}");
    }

    #[test]
    fn leaning_only_what_is_seen_of_her_catches_the_cursor_and_a_grab_keeps_the_held_point_under_it() {
        let mut look = dressed(true, true);
        let mut c = built(&look);
        entered(&mut look, &mut c, 100);
        // son élan, franchement penchée (comme en fin de vol), debout
        c.set_swaying(true);
        c.step(1.0, 106);
        look.update(&mut c, 106, false, false);
        let mut c2 = c.clone();
        c2.heel_for_tests(0.15);
        let picture = look.picture(&c2);
        let tilt = picture.tilt.expect("penchée");
        let rect = picture.rect;
        // un coin de son image droite, juste dedans : penchée, ce n'est plus elle (son masque est plein)
        for corner in [rect.min, Vec2::new(rect.max().x, rect.min.y)] {
            let p = corner + (rect.min + rect.size * 0.5 - corner) * (2.0 / rect.size.length());
            assert_eq!(look.is_over(&c2, p), rect.to_unit(tilt.upright(p)).is_some(), "{p:?}");
        }
        // le même coin penché : c'est elle
        let corner = tilt.turned(rect.min + Vec2::new(2.0, 2.0));
        assert!(look.is_over(&c2, corner));
        // prise là : redressée autour de ce point, qui reste sous le curseur
        let drawn = c2.pose().rect;
        let held = tilt.upright(corner) - drawn.min;
        assert!(look.hold(&mut c2, &grab_at(corner, 5.0)));
        let now = c2.position()
            + Vec2::new(held.x / drawn.size.x * c2.size().x, held.y / drawn.size.y * c2.size().y);
        assert!((now - corner).length() < 1e-2, "{now:?} : {corner:?}");
        assert_eq!(look.picture(&c2).tilt, None, "tenue, droite");
        // `visible` : son image penchée tout entière
        let seen = look.visible(&c);
        let picture = look.picture(&c);
        if let Some(tilt) = picture.tilt {
            assert_eq!(seen, tilt.bounds(picture.rect));
        }
    }

    #[test]
    fn at_rest_her_lean_changes_only_when_her_drawing_already_does() {
        // debout, éveillée : son balancement tient six images, jamais entre deux images, la boucle au repos
        let mut look = dressed(true, true);
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        let mut c = built(&look);
        entered(&mut look, &mut c, 100);
        c.step(1.0, 100);
        let mut last: Option<Picture> = None;
        for frame in 101..400u64 {
            let mut within = None;
            for _ in 0..5 {
                c.step(1.0 / 120.0, frame);
                look.update(&mut c, frame, false, false);
                let picture = look.picture(&c);
                assert!(within.is_none_or(|was| was == picture), "image {frame} : entre deux images");
                within = Some(picture);
                assert!(!c.follows_screen(), "image {frame} : pressée au repos");
            }
            let picture = within.expect("dessinée");
            if let Some(was) = last
                && picture.tilt != was.tilt
            {
                assert_eq!(look.changes().after(frame - 1), frame, "image {frame}");
                assert_eq!(c.tour() % 6, 0, "image {frame} : en phase avec son flottement");
            }
            last = Some(picture);
        }
        // endormie debout : droite tout de suite, son balancement cessé avec son dessin, sans rien
        // presser ; et rien ne change entre ses dessins
        assert!(look.doze(&mut c, 400));
        look.update(&mut c, 400, false, false);
        assert_eq!((look.picture(&c).tilt, c.heel(), c.follows_screen()), (None, 0.0, false));
        let mut last = look.picture(&c);
        for frame in 401..600u64 {
            let picture = tick(&mut look, &mut c, frame);
            assert_eq!(picture.tilt, None, "endormie, droite");
            assert!(!c.follows_screen());
            if picture != last {
                assert_eq!(look.changes().after(frame - 1), frame, "image {frame}");
            }
            last = picture;
        }
    }

    // --- son repos ---

    fn lie_masks() -> LieMasks {
        LieMasks { narrow: full(lie::NARROW, lie::CELL_HEIGHT), wide: full(lie::WIDE, lie::CELL_HEIGHT) }
    }

    fn nap_masks() -> NapMasks {
        NapMasks {
            sleep: full(life::CELL_WIDTH, sheets::CELL_HEIGHT),
            wake: full(life::CELL_WIDTH, sheets::CELL_HEIGHT),
        }
    }

    /// Assise sur `EDGE`, sa boucle en cours (à l'image rendue), ses planches de repos offertes
    /// (pas encore chargées), l'éclat de sa pose assise là, et la place pour s'allonger.
    fn seated_to_rest() -> (Look, Capri, u64) {
        let mut look = dressed(true, true);
        look.wardrobe.moves.perch_glitch = true;
        look.offer(Wants { lying: true, sleeping: true });
        look.set_room_to_lie(true);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        let frame = sheets::arriving().len() + 10;
        at(&mut look, &mut c, frame, false, false);
        assert!(look.is_sitting(&c));
        (look, c, frame)
    }

    /// Le point de son dessin qui est sur la ligne du bord, à l'écran.
    fn ledge_point(picture: &Picture) -> Vec2 {
        let uv = match picture.drawing {
            Drawing::Perch(cell) => cell.strip.seat_uv(),
            Drawing::Lie(cell) => cell.strip.seat_uv(),
            other => panic!("pas sur un bord : {other:?}"),
        };
        picture.rect.min + Vec2::new(picture.rect.size.x * uv.x, picture.rect.size.y * uv.y)
    }

    #[test]
    fn seated_she_lies_down_once_her_sheets_are_there_her_hip_where_it_was() {
        let (mut look, mut c, frame) = seated_to_rest();
        let sitting = look.picture(&c);
        // pas encore chargées : elle en a envie, et reste assise
        assert!(!look.lie_down(&mut c, frame));
        assert_eq!(look.wants(), Wants { lying: true, sleeping: false });
        assert!(matches!(at(&mut look, &mut c, frame + 1, false, false).drawing, Drawing::Perch(_)));
        // une envie qui n'est pas redite passe
        at(&mut look, &mut c, frame + WISH + 1, false, false);
        assert_eq!(look.wants(), Wants::default());
        // ce qui l'en empêche : pas la place, la musique, on se parle
        look.dress_lying(Some(lie_masks()));
        let start = frame + WISH + 2;
        at(&mut look, &mut c, start, false, false);
        look.set_room_to_lie(false);
        assert!(!look.lie_down(&mut c, start));
        look.set_room_to_lie(true);
        look.set_conversing(true);
        assert!(!look.lie_down(&mut c, start));
        look.set_conversing(false);
        at(&mut look, &mut c, start, false, true);
        assert!(!look.lie_down(&mut c, start), "la musique");
        at(&mut look, &mut c, start, false, false);
        // elle s'allonge : son éclat, en deux, puis sa boucle allongée, du dessin 0
        assert!(look.lie_down(&mut c, start));
        assert_eq!((look.rest(), look.gesture()), (Rest::Lying, Some(Gesture::LieGlitch)));
        for frame in start..start + Gesture::LieGlitch.frames() {
            let picture = at(&mut look, &mut c, frame, false, false);
            let Drawing::Lie(cell) = picture.drawing else { panic!("{picture:?}") };
            assert_eq!(cell, lie::Cell { strip: lie::Strip::LieGlitch, index: ((frame - start) / 2) as u32 });
            assert!((ledge_point(&picture) - EDGE).length() <= 1.0, "sur son bord : {picture:?}");
        }
        let lying = at(&mut look, &mut c, start + Gesture::LieGlitch.frames(), false, false);
        assert_eq!(lying.drawing, Drawing::Lie(lie::Cell { strip: lie::Strip::Lie, index: 0 }));
        assert_eq!(look.gesture(), None);
        // la ligne du bord de ses planches sur son bord, sa hanche là où elle était assise
        assert!((ledge_point(&lying) - EDGE).length() <= 1.0);
        let k = (stand::perch_scale(HEIGHT), lie::scale(HEIGHT));
        let seated_hip = sitting.rect.min.x + lie::PERCH_HIP * k.0;
        let lying_hip = lying.rect.min.x + lie::HIP * k.1;
        assert!((seated_hip - lying_hip).abs() <= 1.5, "{seated_hip} contre {lying_hip}");
        assert!(look.is_seated(&c) && look.wants().lying && look.is_resting());
        // ce qu'il lui faut sur un bord pour s'y asseoir ne change pas
        assert_eq!(look.stature(), seated_stature(HEIGHT));
        // elle se balance pas allongée, même sur la musique
        for frame in start + 40..start + 200 {
            at(&mut look, &mut c, frame, false, true);
            assert!(!look.is_grooving() && look.rest() == Rest::Lying);
        }
    }

    /// Allongée sur `EDGE`, sa boucle en cours, à l'image rendue.
    fn lying() -> (Look, Capri, u64) {
        let (mut look, mut c, frame) = seated_to_rest();
        look.dress_lying(Some(lie_masks()));
        assert!(look.lie_down(&mut c, frame));
        let frame = frame + Gesture::LieGlitch.frames();
        at(&mut look, &mut c, frame, false, false);
        assert_eq!(look.rest(), Rest::Lying);
        (look, c, frame)
    }

    #[test]
    fn lying_she_blinks_talks_falls_asleep_and_wakes_when_talked_to_or_clicked() {
        let (mut look, mut c, since) = lying();
        // ses clignements, aux tours de BLINKS
        for tour in 0..8 {
            let frame = since + tour * TOUR + u64::from(lie::BLINK_FROM) + 2;
            let Drawing::Lie(cell) = at(&mut look, &mut c, frame, false, false).drawing else { panic!() };
            assert_eq!(cell.strip == lie::Strip::LieBlink, blinks(tour), "tour {tour}");
        }
        // elle parle allongée : sa bouche allongée, dessin pour dessin
        let frame = since + 8 * TOUR + 10;
        let Drawing::Lie(cell) = at(&mut look, &mut c, frame, true, false).drawing else { panic!() };
        assert_eq!(cell, lie::Cell { strip: lie::Strip::LieTalk, index: 10 });
        // elle ne s'endort pas pendant qu'on se parle
        look.set_conversing(true);
        assert!(!look.doze(&mut c, frame));
        look.set_conversing(false);
        let frame = frame + 1;
        at(&mut look, &mut c, frame, false, false);
        assert!(look.doze(&mut c, frame));
        assert_eq!(look.rest(), Rest::Asleep { lying: true });
        // endormie : son sommeil, un dessin sur trois, tenu trois images ; sur son bord
        let mut drawings = Vec::new();
        for f in frame..frame + 60 {
            let picture = at(&mut look, &mut c, f, false, false);
            let Drawing::Lie(cell) = picture.drawing else { panic!() };
            assert_eq!(cell.strip, lie::Strip::LieSleep);
            assert!((ledge_point(&picture) - EDGE).length() <= 1.0);
            drawings.push(cell.index);
        }
        assert!(drawings.chunks(3).all(|held| held.iter().all(|&index| index == held[0])), "{drawings:?}");
        assert_eq!(drawings.iter().collect::<std::collections::HashSet<_>>().len(), 20);
        // on lui parle : elle se réveille, allongée, et parle
        let frame = frame + 60;
        let Drawing::Lie(cell) = at(&mut look, &mut c, frame, true, false).drawing else { panic!() };
        assert_eq!((look.rest(), cell.strip), (Rest::Lying, lie::Strip::LieTalk));
        // endormie de nouveau, un clic la réveille, sans geste ; le suivant, un éclat allongée
        let frame = frame + 1;
        at(&mut look, &mut c, frame, false, false);
        assert!(look.doze(&mut c, frame));
        look.take_attention();
        assert_eq!(look.poke(&mut c, frame), None);
        assert_eq!(look.rest(), Rest::Lying);
        assert!(look.take_attention(), "un clic compte");
        assert!(!look.take_attention(), "une seule fois");
        assert_eq!(look.poke(&mut c, frame), Some(Gesture::LieGlitch));
        let Drawing::Lie(cell) = at(&mut look, &mut c, frame + 1, false, false).drawing else { panic!() };
        assert_eq!(cell.strip, lie::Strip::LieGlitch);
        // Claude Code attend une réponse : endormie, elle se réveille
        let frame = frame + Gesture::LieGlitch.frames() + 1;
        at(&mut look, &mut c, frame, false, false);
        assert!(look.doze(&mut c, frame));
        assert!(look.stir(&mut c, frame));
        assert_eq!(look.rest(), Rest::Lying);
        assert!(!look.stir(&mut c, frame), "réveillée, rien");
    }

    #[test]
    fn she_sits_up_with_her_seated_glitch_or_at_once_and_when_room_or_sheets_go() {
        let (mut look, mut c, frame) = lying();
        assert!(look.sit_up(&mut c, frame));
        assert_eq!((look.rest(), look.gesture()), (Rest::Awake, Some(Gesture::PerchGlitch)));
        let picture = at(&mut look, &mut c, frame, false, false);
        assert_eq!(picture.drawing, Drawing::Perch(sheets::Cell { strip: Strip::PerchGlitch, index: 0 }));
        let end = frame + Gesture::PerchGlitch.frames();
        let picture = at(&mut look, &mut c, end, false, false);
        assert_eq!(picture.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 }));
        assert!(!look.sit_up(&mut c, end), "assise, rien");
        // sans l'éclat de sa pose assise : une coupe franche
        let (mut look, mut c, frame) = lying();
        look.wardrobe.moves.perch_glitch = false;
        assert!(look.sit_up(&mut c, frame));
        assert_eq!(look.gesture(), None);
        assert_eq!(
            at(&mut look, &mut c, frame, false, false).drawing,
            Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 })
        );
        // endormie, elle se rassoit aussi
        let (mut look, mut c, frame) = lying();
        assert!(look.doze(&mut c, frame));
        assert!(look.sit_up(&mut c, frame + 1));
        assert_eq!(look.rest(), Rest::Awake);
        // plus la place pour elle allongée : elle se rassoit d'elle-même, au pas suivant
        let (mut look, mut c, frame) = lying();
        look.set_room_to_lie(false);
        at(&mut look, &mut c, frame + 1, false, false);
        assert_eq!((look.rest(), look.gesture()), (Rest::Awake, Some(Gesture::PerchGlitch)));
        assert_eq!(look.take_unsettled(), Some((Unsettled::NoRoom, false)), "elle dit pourquoi");
        assert_eq!(look.take_unsettled(), None, "une seule fois");
        // ses planches reprises (ce que l'app ne fait pas tant qu'elle les veut) : de même
        let (mut look, mut c, frame) = lying();
        look.dress_lying(None);
        let picture = at(&mut look, &mut c, frame + 1, false, false);
        assert!(matches!(picture.drawing, Drawing::Perch(_)), "{picture:?}");
        assert_eq!(look.rest(), Rest::Awake);
        assert_eq!(look.take_unsettled(), Some((Unsettled::Undressed, false)));
    }

    #[test]
    fn her_edge_gone_under_her_she_fades_out_lying_then_floats() {
        let (mut look, mut c, frame) = lying();
        c.take_off();
        look.update(&mut c, frame, false, false);
        assert_eq!(look.rest(), Rest::Awake, "elle n'est plus allongée");
        assert_eq!(look.take_unsettled(), Some((Unsettled::LedgeGone, false)), "elle dit pourquoi");
        let leave = lie::leaving().len();
        for f in frame..frame + leave {
            let picture = at(&mut look, &mut c, f, false, false);
            let Drawing::Lie(cell) = picture.drawing else { panic!("image {f} : {picture:?}") };
            assert_eq!(cell, lie::Cell { strip: lie::Strip::LieLeave, index: ((f - frame) / 2) as u32 });
            assert!((ledge_point(&picture) - EDGE).length() <= 1.0, "là où elle était");
            assert!(look.wants().lying, "ses planches gardées le temps de s'effacer");
        }
        let after = at(&mut look, &mut c, frame + leave, false, false);
        assert!(matches!(after.drawing, Drawing::Stand(_)), "{after:?}");
        assert_eq!(look.wants(), Wants::default());
        assert!((c.feet() - EDGE).length() < 0.5);
    }

    #[test]
    fn grabbed_lying_or_asleep_she_stands_at_once_under_the_cursor() {
        for asleep in [false, true] {
            let (mut look, mut c, frame) = lying();
            if asleep {
                assert!(look.doze(&mut c, frame));
            }
            let shown = look.shown(&c);
            // son rectangle allongé : bien plus large que haut
            assert!(shown.size.x > 1.4 * shown.size.y, "{shown:?}");
            let cursor = shown.min + shown.size * 0.5;
            let grab = Grab { at: cursor, since: 0.0, trail: Vec::new() };
            assert!(look.hold(&mut c, &grab));
            let held = at(&mut look, &mut c, frame + 1, false, false);
            assert!(matches!(held.drawing, Drawing::Stand(_)), "{held:?}");
            assert_eq!(look.rest(), Rest::Awake);
            assert!(c.is_held());
            assert_eq!(look.take_unsettled(), None, "on s'occupe d'elle : pas un repos arrêté de lui-même");
        }
    }

    #[test]
    fn hidden_lying_she_fades_out_lying_and_shown_halfway_she_lies_again() {
        let (mut look, mut c, frame) = lying();
        look.vanish(&mut c, frame);
        assert_eq!(look.rest(), Rest::Awake);
        let leave = lie::leaving().len();
        for f in frame..frame + 10 {
            let Drawing::Lie(cell) = at(&mut look, &mut c, f, false, false).drawing else { panic!() };
            assert_eq!(cell.strip, lie::Strip::LieLeave);
            assert!(look.wants().lying);
        }
        // montrée au milieu : elle revient sur ses pas, allongée, et le reste
        look.appear(&mut c, frame + 10);
        let mut f = frame + 10;
        loop {
            let picture = at(&mut look, &mut c, f, false, false);
            let Drawing::Lie(cell) = picture.drawing else { panic!("image {f} : {picture:?}") };
            if look.is_here() {
                assert_eq!(cell, lie::Cell { strip: lie::Strip::Lie, index: 0 }, "puis sa boucle allongée");
                break;
            }
            assert_eq!(cell.strip, lie::Strip::LieLeave);
            assert!(look.wants().lying);
            f += 1;
            assert!(f < frame + 40);
        }
        assert_eq!(look.rest(), Rest::Lying);
        // cachée jusqu'au bout : partie ; montrée bien plus tard, elle apparaît assise
        look.vanish(&mut c, f + 2);
        at(&mut look, &mut c, f + 2 + leave, false, false);
        assert!(look.is_gone());
        assert_eq!(look.wants(), Wants::default());
        c.step(0.0, 5000);
        look.appear(&mut c, 5000);
        let shown = at(&mut look, &mut c, 5000, false, false);
        assert!(
            matches!(shown.drawing, Drawing::Perch(cell) if cell.strip == Strip::PerchArrive),
            "{shown:?}"
        );
        assert_eq!(look.rest(), Rest::Awake);
    }

    #[test]
    fn hidden_again_while_she_appears_lying_she_fades_out_lying_and_rests_no_more() {
        let (mut look, mut c, frame) = lying();
        assert_eq!(look.take_unsettled(), None);
        look.vanish(&mut c, frame);
        for f in frame..frame + 10 {
            at(&mut look, &mut c, f, false, false);
        }
        // montrée au milieu : elle revient sur ses pas, allongée…
        look.appear(&mut c, frame + 10);
        for f in frame + 10..frame + 14 {
            at(&mut look, &mut c, f, false, false);
        }
        assert!(!look.is_here() && !look.is_away(), "elle réapparaît encore");
        assert_eq!(look.rest(), Rest::Lying);
        // … et cachée de nouveau avant d'être revenue : elle s'efface allongée, et ne se repose plus
        look.vanish(&mut c, frame + 14);
        let leave = lie::leaving().len();
        let mut f = frame + 14;
        while !look.is_gone() {
            let picture = at(&mut look, &mut c, f, false, false);
            let Drawing::Lie(cell) = picture.drawing else { panic!("image {f} : {picture:?}") };
            assert_eq!(cell.strip, lie::Strip::LieLeave);
            assert_eq!(look.rest(), Rest::Awake, "image {f} : cachée, elle ne se repose plus");
            f += 1;
            assert!(f <= frame + 14 + leave, "image {f} : toujours pas partie");
        }
        assert_eq!(look.wants(), Wants::default(), "partie : ses planches peuvent être reprises");
        assert_eq!(look.take_unsettled(), None, "cachée : ce n'est pas son bord parti");
    }

    #[test]
    fn standing_she_dozes_without_floating_and_wakes_with_her_wake_sheet() {
        let mut look = dressed(true, true);
        look.wardrobe.moves = Moves {
            walk: Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
            grin: Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
            ..Moves::default()
        };
        look.offer(Wants { lying: true, sleeping: true });
        let mut c = capri(&look);
        at(&mut look, &mut c, 10, false, false);
        // pas encore chargées : elle en a envie, et reste éveillée
        assert!(!look.doze(&mut c, 10));
        assert_eq!(look.wants(), Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        assert!(look.doze(&mut c, 10));
        assert_eq!(look.rest(), Rest::Asleep { lying: false });
        let tour = c.tour();
        let rect = at(&mut look, &mut c, 11, false, false).rect;
        let mut drawings = Vec::new();
        for f in 14..14 + 128 {
            let picture = at(&mut look, &mut c, f, false, false);
            let Drawing::Life(cell) = picture.drawing else { panic!("{picture:?}") };
            assert_eq!(cell.strip, life::Strip::Sleep);
            assert_eq!(picture.rect, rect, "elle ne flotte pas en dormant");
            drawings.push(cell.index);
        }
        assert_eq!(c.tour(), tour, "son tour arrêté");
        assert!(drawings.chunks(4).all(|held| held.iter().all(|&index| index == held[0])));
        // endormie : ni sourire, ni marche
        assert!(!look.cheer(&mut c, 140));
        let to = c.feet().x - 200.0;
        assert!(!look.walk(&mut c, 140, to));
        // on lui parle : elle se réveille, sa planche de réveil, puis sa boucle, son tour repris
        let wake = life::waking().len();
        at(&mut look, &mut c, 140, true, false);
        assert_eq!(look.rest(), Rest::Waking);
        for f in 140..140 + wake {
            let Drawing::Life(cell) = at(&mut look, &mut c, f, false, false).drawing else { panic!() };
            assert_eq!(cell, life::Cell { strip: life::Strip::Wake, index: ((f - 140) / 2) as u32 });
        }
        let after = at(&mut look, &mut c, 140 + wake, false, false);
        assert!(matches!(after.drawing, Drawing::Stand(_)), "{after:?}");
        assert_eq!(look.rest(), Rest::Awake);
        at(&mut look, &mut c, 140 + wake + 30, false, false);
        assert!(c.tour() > tour, "son tour reprend");
        // endormie, un clic la réveille ; attrapée, elle est réveillée tout de suite
        assert!(look.doze(&mut c, 300));
        assert_eq!(look.poke(&mut c, 301), None);
        assert_eq!(look.rest(), Rest::Waking);
        at(&mut look, &mut c, 400, false, false);
        assert!(look.doze(&mut c, 400));
        c.grab(c.position() + Vec2::new(20.0, 20.0), 0.0);
        let held = at(&mut look, &mut c, 401, false, false);
        assert_eq!(look.rest(), Rest::Awake);
        assert!(matches!(held.drawing, Drawing::Stand(_)), "{held:?}");
    }

    #[test]
    fn without_her_rest_sheets_she_never_rests() {
        let (mut look, mut c, frame) = seated_to_rest();
        look.offer(Wants::default());
        look.dress_lying(Some(lie_masks()));
        assert!(!look.lie_down(&mut c, frame));
        assert_eq!(look.wants(), Wants::default());
        // sa pose assise absente : elle ne peut pas s'allonger, même offerte
        let mut look = dressed(true, false);
        look.offer(Wants { lying: true, sleeping: true });
        assert_eq!(look.offered(), Wants { lying: false, sleeping: true });
        assert!(look.lying_stature().is_none());
        // sa pose debout absente : pas de sommeil debout
        let mut look = dressed(false, true);
        look.offer(Wants { lying: true, sleeping: true });
        assert_eq!(look.offered(), Wants { lying: true, sleeping: false });
        let mut c = capri(&look);
        at(&mut look, &mut c, 1, false, false);
        assert!(!look.doze(&mut c, 1));
        assert_eq!(look.wants(), Wants::default());
    }

    /// Combien de fois son dessin change en `frames` images, à partir de l'image `from` (ce que la
    /// boucle redessine, son bandeau à part).
    fn changes(look: &mut Look, c: &mut Capri, from: u64, frames: u64, talking: bool) -> usize {
        let mut last = None;
        let mut changes = 0;
        for frame in from..from + frames {
            let picture = at(look, c, frame, talking, false);
            if last.is_some_and(|last| last != picture) {
                changes += 1;
            }
            last = Some(picture);
        }
        changes
    }

    /// La boucle au repos, simulée pendant `seconds` à partir de l'image `from` : à chaque réveil
    /// (un [`crate::pace::REST`] après le précédent, et, avec `aligned`, au début de chaque image où son
    /// dessin peut changer : [`crate::pace::rest_wake`]), en retard de 0 à 1,5 ms comme un vrai
    /// minuteur, elle avance et son dessin est relevé ; un dessin nouveau paraît au rafraîchissement
    /// suivant d'un écran à 120 Hz (décalé de 3 ms). Rend combien de rafraîchissements chaque dessin
    /// est resté à l'écran, et le nombre de réveils.
    fn on_screen(look: &mut Look, c: &mut Capri, from: u64, seconds: f64, aligned: bool) -> (Vec<u64>, u64) {
        use std::time::Duration;

        let refresh = 1_000_000_000u128 / 120;
        let phase = 3_000_000u128;
        let start = crate::anim::frame_start(from);
        let end = start + Duration::from_secs_f64(seconds);
        let (mut t, mut wakes, mut last, mut shown) = (start, 0u64, None, Vec::new());
        while t < end {
            wakes += 1;
            let frame = crate::anim::frame_at(t);
            c.step(0.0, frame);
            look.update(c, frame, false, false);
            let picture = look.picture(c);
            if last.is_some_and(|last| last != picture) {
                // le premier rafraîchissement à partir de cet instant
                shown.push((t.as_nanos() - phase).div_ceil(refresh) as u64);
            }
            last = Some(picture);
            let next =
                if aligned { crate::pace::rest_wake(t, look.changes()) } else { t + crate::pace::REST };
            t = next + Duration::from_micros(wakes * 7919 % 1500);
        }
        (shown.windows(2).map(|pair| pair[1] - pair[0]).collect(), wakes)
    }

    #[test]
    fn at_rest_each_drawing_stays_on_screen_the_same_time_and_asleep_she_wakes_no_more_than_needed() {
        let all = |held: &[u64], refreshes: u64| !held.is_empty() && held.iter().all(|&n| n == refreshes);
        // debout, éveillée : chaque dessin cinq rafraîchissements (41,7 ms), avec un dessin par image
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        at(&mut look, &mut c, 0, false, false);
        let (held, wakes) = on_screen(&mut look, &mut c, 0, 4.0, true);
        assert!(all(&held, 5), "{held:?}");
        // les images 1 à 95 : 95 dessins nouveaux, 94 durées
        assert_eq!(held.len(), 4 * 24 - 2);
        // trois réveils par image : deux de repos, un au début de l'image (72 par seconde)
        assert!((285..=290).contains(&wakes), "{wakes}");
        // sans ce réveil, un pas de repos voit chaque début d'image en retard de 0 à 16,7 ms :
        // ses dessins restaient 4 ou 6 rafraîchissements, 33 ou 50 ms
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        at(&mut look, &mut c, 0, false, false);
        let (held, _) = on_screen(&mut look, &mut c, 0, 4.0, false);
        assert!(held.contains(&4) && held.contains(&6), "{held:?}");

        // assise, éveillée
        let (mut look, mut c) = (dressed(true, true), capri(&dressed(true, true)));
        land(&mut look, &mut c, 0);
        let since = sheets::arriving().len() + 2;
        at(&mut look, &mut c, since, false, false);
        let (held, _) = on_screen(&mut look, &mut c, since, 4.0, true);
        assert!(all(&held, 5), "assise : {held:?}");

        // elle guette : sa boucle penchée, de même
        for side in Side::ALL {
            let mut look = dressed(true, true);
            let mut c = capri(&look);
            let mut frame = to_a_side(&mut look, &mut c, side);
            while !look.is_here() || c.is_gliding() {
                frame += 1;
                glide(&mut look, &mut c, frame);
                assert!(frame < 400, "{side:?}");
            }
            assert!(look.picture(&c).lean.is_some(), "{side:?}");
            let (held, _) = on_screen(&mut look, &mut c, frame + 1, 4.0, true);
            assert!(all(&held, 5), "guettant {side:?} : {held:?}");
        }

        // allongée, endormie : chaque dessin de son sommeil quinze rafraîchissements (125 ms), et
        // la boucle ne se réveille au début d'une image que pour eux : 60 pas de repos et 8 dessins
        // par seconde, au plus
        let (mut look, mut c, frame) = lying();
        assert!(look.doze(&mut c, frame));
        at(&mut look, &mut c, frame + 1, false, false);
        assert_eq!(look.changes(), Changes { since: frame, every: 3 });
        let (held, wakes) = on_screen(&mut look, &mut c, frame + 1, 4.0, true);
        assert!(all(&held, 15), "endormie allongée : {held:?}");
        assert!(wakes <= 4 * (60 + 8), "endormie allongée : {wakes} réveils");
        // debout, endormie : vingt rafraîchissements (166,7 ms), 6 dessins par seconde
        let mut look = dressed(true, true);
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        let mut c = capri(&look);
        at(&mut look, &mut c, 10, false, false);
        assert!(look.doze(&mut c, 10));
        at(&mut look, &mut c, 11, false, false);
        assert_eq!(look.changes(), Changes { since: 10, every: 4 });
        let (held, wakes) = on_screen(&mut look, &mut c, 11, 4.0, true);
        assert!(all(&held, 20), "endormie debout : {held:?}");
        assert!(wakes <= 4 * (60 + 6), "endormie debout : {wakes} réveils");
        // réveillée, de nouveau à chaque image
        assert!(look.rouse(&mut c, 200));
        assert_eq!(look.changes(), Changes::EVERY_FRAME);
    }

    #[test]
    fn asleep_she_is_redrawn_less_often_than_awake() {
        // allongée : éveillée, 24 dessins par seconde, chacun de sa boucle (12 quand elle n'en montrait
        // qu'un sur deux) ; endormie, 8, comme avant
        let (mut look, mut c, frame) = lying();
        let awake = changes(&mut look, &mut c, frame, 240, false);
        assert!(look.doze(&mut c, frame + 240));
        let asleep = changes(&mut look, &mut c, frame + 240, 240, false);
        assert_eq!((awake, asleep), (239, 79));
        // debout : éveillée, sa boucle (24 par seconde) et son flottement ; endormie, 6 dessins par
        // seconde, sans flotter, comme avant
        let mut look = dressed(true, true);
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        let mut c = capri(&look);
        let awake = changes(&mut look, &mut c, 0, 240, false);
        assert!(look.doze(&mut c, 240));
        let asleep = changes(&mut look, &mut c, 240, 240, false);
        assert_eq!((awake, asleep), (239, 59));
    }

    #[test]
    fn lying_she_never_falls_asleep_to_music() {
        let (mut look, mut c, frame) = lying();
        at(&mut look, &mut c, frame + 1, false, true);
        assert!(look.hears_music());
        assert!(!look.doze(&mut c, frame + 1), "la musique la tient éveillée");
        assert_eq!(look.rest(), Rest::Lying);
        assert!(!look.is_grooving(), "allongée, elle ne se balance pas");
        at(&mut look, &mut c, frame + 2, false, false);
        assert!(look.doze(&mut c, frame + 2));
        assert_eq!(look.rest(), Rest::Asleep { lying: true });
    }

    #[test]
    fn shown_again_lying_without_room_she_appears_lying_then_sits_up_from_the_start() {
        let (mut look, mut c, frame) = lying();
        look.vanish(&mut c, frame);
        for f in frame..frame + 10 {
            at(&mut look, &mut c, f, false, false);
        }
        // montrée au milieu de son départ allongée, et la place partie entre-temps
        look.appear(&mut c, frame + 10);
        look.set_room_to_lie(false);
        let mut f = frame + 10;
        loop {
            let picture = at(&mut look, &mut c, f, false, false);
            if look.is_here() {
                // elle ne se rassoit qu'une fois là : l'éclat de sa pose assise, de son début
                let glitch = sheets::Cell { strip: Strip::PerchGlitch, index: 0 };
                assert_eq!(picture.drawing, Drawing::Perch(glitch), "image {f}");
                break;
            }
            let Drawing::Lie(cell) = picture.drawing else { panic!("image {f} : {picture:?}") };
            assert_eq!(cell.strip, lie::Strip::LieLeave, "elle réapparaît allongée");
            f += 1;
            assert!(f < frame + 40);
        }
        // puis sa boucle assise, de son dessin 0 : pas de saut au milieu d'un tour
        let picture = at(&mut look, &mut c, f + Gesture::PerchGlitch.frames(), false, false);
        assert_eq!(picture.drawing, Drawing::Perch(sheets::Cell { strip: Strip::Perch, index: 0 }));
        assert_eq!(look.rest(), Rest::Awake);
    }

    #[test]
    fn lying_she_needs_room_to_her_left_on_her_edge() {
        let stature = lying_stature(HEIGHT);
        let seated = seated_stature(HEIGHT);
        let k = lie::scale(HEIGHT);
        // surtout à gauche du point posé : sa tête et ses cheveux
        assert!(stature.reach.left > 3.0 * seated.reach.left, "{stature:?}");
        assert!(stature.reach.right < seated.reach.right);
        assert!((stature.reach.up - 140.0 * k).abs() < 1e-3 && stature.reach.up < seated.reach.up);
        // ce qui repose sur le bord : de son épaule au point posé
        assert!((stature.rest.0 - (lie::SEAT_X - lie::SHOULDER as f32) * k).abs() < 1e-3);
        assert!((stature.rest.1 - FOOT * HEIGHT).abs() < 1e-3);
        assert_eq!(stature.height, HEIGHT);
    }

    /// À chacun de ces passages, au repos, combien de pas pressés (la boucle suit l'écran) et de
    /// redessins (son dessin change) en quelques secondes, à 120 pas par seconde comme sur un écran à
    /// 120 Hz : elle finit d'apparaître, se met à marcher, s'endort debout, finit de se réveiller, finit
    /// une intro (tombée du ciel). Rien ici ne dépend de son élan : le même code d'essai tourne sur le
    /// dépôt d'avant le lot 12.
    fn cadence_at_changes() -> [(u32, u32); 5] {
        // `seconds` secondes depuis l'image `from`, le passage fait au premier pas
        fn run(
            look: &mut Look,
            c: &mut Capri,
            from: u64,
            seconds: u64,
            change: impl FnOnce(&mut Look, &mut Capri, u64),
        ) -> (u64, (u32, u32)) {
            let mut change = Some(change);
            let (mut pressed, mut redraws, mut last) = (0, 0, look.picture(c));
            let mut frame = from;
            for step in 0..seconds * 120 {
                frame = from + step / 5;
                c.step(1.0 / 120.0, frame);
                if let Some(change) = change.take() {
                    change(look, c, frame);
                }
                look.update(c, frame, false, false);
                let picture = look.picture(c);
                pressed += u32::from(c.follows_screen());
                redraws += u32::from(picture != last);
                last = picture;
            }
            (frame + 1, (pressed, redraws))
        }
        let mut look = moving();
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        let mut c = capri(&look);
        c.step(0.0, 0);
        let (frame, appearing) = run(&mut look, &mut c, 0, 5, |look, c, frame| look.enter(c, frame));
        let (frame, walking) = run(&mut look, &mut c, frame, 5, |look, c, frame| {
            let feet = c.feet();
            assert!(look.walk(c, frame, feet.x - 200.0));
        });
        // elle s'endort à un dessin de son flottement où elle n'est pas droite (le deuxième), et se
        // réveille au même : son tour s'arrête pendant qu'elle dort
        let mut frame = frame;
        while c.tour() % 60 / 6 != 1 {
            c.step(1.0 / 24.0, frame);
            look.update(&mut c, frame, false, false);
            frame += 1;
        }
        let (frame, dozing) = run(&mut look, &mut c, frame, 5, |look, c, frame| assert!(look.doze(c, frame)));
        let (frame, waking) =
            run(&mut look, &mut c, frame, 5, |look, c, frame| assert!(look.rouse(c, frame)));
        let (_, entering) = run(&mut look, &mut c, frame, 8, |look, c, frame| {
            assert!(look.perform(c, Act::Fall, frame));
        });
        [appearing, walking, dozing, waking, entering]
    }

    /// Son balancement est du dessin : il ne presse jamais la boucle et ne redessine rien de plus. À
    /// chacun de ces passages, autant de pas pressés et de redessins qu'avant le lot 12 (mesurés le 1er
    /// décembre 2026 sur une copie de `6bad975`, par ce même code d'essai).
    #[test]
    fn at_each_change_at_rest_as_many_pressed_steps_and_redraws_as_before_her_lean() {
        let before = [(0, 106), (168, 255), (0, 30), (0, 107), (151, 299)];
        assert_eq!(cadence_at_changes(), before, "apparue, en marche, endormie, réveillée, après une intro");
    }

    // --- on la caresse (le lot 15) ---

    /// Assise sur `EDGE` avec ses gestes, sa boucle en cours à l'image rendue.
    fn seated_with_moves() -> (Look, Capri, u64) {
        let mut look = moving();
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        let frame = sheets::arriving().len() + 10;
        at(&mut look, &mut c, frame, false, false);
        assert!(look.is_sitting(&c));
        (look, c, frame)
    }

    /// Ses yeux fermés, dessin par dessin, de l'image `from` : ceux de `sheet` sur son bord ; puis sa
    /// boucle (`loop_strip`) reprend au dessin qui suit son clignement.
    fn eyes_shut_then_her_loop<C: Copy + PartialEq + std::fmt::Debug>(
        look: &mut Look,
        c: &mut Capri,
        from: u64,
        sheet: &crate::anim::Sheet<C>,
        cell: impl Fn(Drawing) -> Option<C>,
        after: Drawing,
        after_next: Drawing,
    ) {
        let gesture = look.gesture().expect("ses yeux fermés");
        assert!(gesture.shuts_her_eyes());
        assert_eq!(gesture.frames(), sheet.len());
        for frame in from..from + gesture.frames() {
            let picture = at(look, c, frame, false, false);
            assert_eq!(cell(picture.drawing), Some(sheet.at(frame - from)), "image {frame}");
            assert!((ledge_point(&picture) - EDGE).length() <= 1.0, "sur son bord : {picture:?}");
            assert_eq!(look.gesture(), Some(gesture));
            // jamais deux gestes à la fois
            assert_eq!(look.poke(c, frame), None);
            assert!(!look.jolt(c, frame) && !look.fidget(c, frame) && !look.cheer(c, frame));
        }
        let end = from + gesture.frames();
        assert_eq!(at(look, c, end, false, false).drawing, after);
        assert_eq!(look.gesture(), None);
        assert_eq!(at(look, c, end + 1, false, false).drawing, after_next);
    }

    /// Caressée assise ou allongée à l'image `frame` : ses yeux se fermeront à l'image où sa boucle passe
    /// par le début de son clignement ; d'ici là, sa boucle continue, et la dernière image avant est son
    /// dessin 27. Rend l'image où ils commencent.
    fn until_her_eyes_close(look: &mut Look, c: &mut Capri, frame: u64, gesture: Gesture) -> u64 {
        let (due, start) = look.eyes_shut_due().expect("ses yeux fermés à venir");
        assert_eq!(due, gesture);
        assert!(start >= frame && start < frame + 2 * TOUR, "{frame} → {start}");
        assert_eq!(look.take_reacted(), None, "pas encore");
        for f in frame..start {
            let picture = at(look, c, f, false, false);
            assert_eq!(look.gesture(), None, "image {f}");
            let index = match picture.drawing {
                Drawing::Perch(cell) if cell.strip == Strip::Perch => cell.index,
                Drawing::Lie(cell) if cell.strip == lie::Strip::Lie => cell.index,
                Drawing::Perch(cell) => cell.index + sheets::BLINK_FROM,
                Drawing::Lie(cell) => cell.index + lie::BLINK_FROM,
                other => panic!("image {f} : {other:?}"),
            };
            if f + 1 == start {
                assert_eq!(index, sheets::BLINK_FROM - 1, "juste avant, son dessin 27");
            }
        }
        at(look, c, start, false, false);
        assert_eq!(look.gesture(), Some(gesture));
        assert_eq!(look.take_reacted(), Some(gesture), "le journal le dit quand ils se ferment");
        start
    }

    #[test]
    fn caressed_standing_she_grins_seated_and_lying_she_closes_her_eyes_then_her_loop_goes_on() {
        // debout : son sourire, comme un clic ; son tour arrêté, puis repris là où il était
        let mut look = moving();
        let mut c = capri(&look);
        let before = entered(&mut look, &mut c, 100);
        let tour = c.tour();
        look.take_attention();
        assert_eq!(look.caress(&mut c, 100), Some(Gesture::Grin));
        assert_eq!(look.take_reacted(), Some(Gesture::Grin));
        assert!(look.take_attention(), "une caresse compte comme un clic pour sa vie");
        for frame in 100..100 + Gesture::Grin.frames() {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(life_of(&picture), Some((life::Strip::Grin, ((frame - 100) % 48) as u32 / 3)));
        }
        let after = at(&mut look, &mut c, 196, false, false);
        assert!(matches!(after.drawing, Drawing::Stand(_)) && after.rect == before.rect);
        assert_eq!(c.tour(), tour, "son tour repris là où il était");

        // assise : au prochain passage de sa boucle par son dessin 28, son clignement, jusqu'au plus
        // fermé, tenu une seconde, puis rouvert ; sa boucle reprend au dessin 36
        let (mut look, mut c, frame) = seated_with_moves();
        look.take_attention();
        assert_eq!(look.caress(&mut c, frame), Some(Gesture::PerchEyesShut));
        assert!(look.take_attention(), "comptée dès la caresse");
        let start = until_her_eyes_close(&mut look, &mut c, frame, Gesture::PerchEyesShut);
        let perch = |drawing| match drawing {
            Drawing::Perch(cell) => Some(cell),
            _ => None,
        };
        let resumed = |index| Drawing::Perch(sheets::Cell { strip: Strip::Perch, index });
        let sheet = sheets::shutting(EYES_SHUT);
        let (after, next) = (resumed(sheets::AFTER_BLINK), resumed(sheets::AFTER_BLINK + 1));
        // son tour (celui de son corps, son flottement et sa boucle debout) continue pendant ce temps :
        // ses yeux fermés, un geste sur son bord, ne l'arrêtent pas (assise, il ne se voit pas)
        let body = c.tour();
        eyes_shut_then_her_loop(&mut look, &mut c, start, &sheet, perch, after, next);
        let end = start + Gesture::PerchEyesShut.frames();
        assert_eq!(c.tour(), body + (end + 1 - start), "son tour a continué");
        // le plus fermé de ses dessins tenu une seconde, d'un seul tenant
        let held: Vec<u64> = (0..sheet.len())
            .filter(|&f| sheet.at(f) == sheets::Cell { strip: Strip::PerchBlink, index: sheets::CLOSEST })
            .collect();
        assert_eq!(held.len(), EYES_SHUT as usize);
        assert!(held.windows(2).all(|pair| pair[1] == pair[0] + 1));
        // sa boucle, figée le temps de la tenue, reprend dans le même tour : son dessin 0 un tour après
        let turned = end + u64::from(sheets::Strip::Perch.count() - sheets::AFTER_BLINK);
        assert_eq!(at(&mut look, &mut c, turned, false, false).drawing, resumed(0));
        assert!(c.perched().is_some());

        // allongée : de même, avec son clignement allongé
        let (mut look, mut c, frame) = lying();
        assert_eq!(look.caress(&mut c, frame), Some(Gesture::LieEyesShut));
        let start = until_her_eyes_close(&mut look, &mut c, frame, Gesture::LieEyesShut);
        let lain = |drawing| match drawing {
            Drawing::Lie(cell) => Some(cell),
            _ => None,
        };
        let resumed = |index| Drawing::Lie(lie::Cell { strip: lie::Strip::Lie, index });
        let sheet = lie::shutting(EYES_SHUT);
        let (after, next) = (resumed(sheets::AFTER_BLINK), resumed(sheets::AFTER_BLINK + 1));
        eyes_shut_then_her_loop(&mut look, &mut c, start, &sheet, lain, after, next);
        assert_eq!(look.rest(), Rest::Lying);
    }

    #[test]
    fn caressed_during_her_ordinary_blink_she_finishes_it_and_closes_her_eyes_on_the_next_tour() {
        // assise, au milieu de son clignement ordinaire (un tour où elle cligne) : il continue tel quel
        // (jamais rouvert une image), et ses yeux se ferment au tour suivant
        let (mut look, mut c, frame) = seated_with_moves();
        let Seat::Sitting { since } = look.seat else { panic!("assise") };
        let blinking = (0..8u64).find(|&tour| blinks(tour) && !blinks_glitchy(tour)).unwrap();
        let mid = since + blinking * TOUR + u64::from(sheets::BLINK_FROM) + 3;
        assert!(mid > frame);
        at(&mut look, &mut c, mid, false, false);
        assert_eq!(look.caress(&mut c, mid), Some(Gesture::PerchEyesShut));
        let (_, start) = look.eyes_shut_due().unwrap();
        assert_eq!(start, since + (blinking + 1) * TOUR + u64::from(sheets::BLINK_FROM));
        for f in mid..mid + 5 {
            let picture = at(&mut look, &mut c, f, false, false);
            let blink = (f - since - blinking * TOUR) as u32 - sheets::BLINK_FROM;
            assert_eq!(
                picture.drawing,
                Drawing::Perch(sheets::Cell { strip: Strip::PerchBlink, index: blink })
            );
        }
        until_her_eyes_close(&mut look, &mut c, mid + 5, Gesture::PerchEyesShut);
        // allongée, de même
        let (mut look, mut c, frame) = lying();
        let Repose::Lying { since } = look.repose else { panic!("allongée") };
        let mid = since + blinking * TOUR + u64::from(lie::BLINK_FROM) + 2;
        assert!(mid > frame);
        at(&mut look, &mut c, mid, false, false);
        assert_eq!(look.caress(&mut c, mid), Some(Gesture::LieEyesShut));
        let (_, start) = look.eyes_shut_due().unwrap();
        assert_eq!(start, since + (blinking + 1) * TOUR + u64::from(lie::BLINK_FROM));
    }

    #[test]
    fn her_closed_eyes_to_come_are_given_up_for_anything_else_but_still_count() {
        // ce qui les annule : lui parler, on se parle, une prise, un autre geste, la musique, la cacher,
        // s'allonger ; puis rien ne se ferme, et le journal ne dit rien ; la caresse a compté
        type Event = fn(&mut Look, &mut Capri, u64);
        let cases: [(&str, Event); 7] = [
            ("elle parle", |look, c, f| {
                at(look, c, f, true, false);
            }),
            ("on se parle", |look, _, _| look.set_conversing(true)),
            ("une prise", |look, c, f| {
                hold(look, c, f);
            }),
            ("un clic", |look, c, f| assert_eq!(look.poke(c, f), Some(Gesture::PerchGlitch))),
            ("la musique", |look, c, f| {
                at(look, c, f, false, true);
            }),
            ("cachée", |look, c, f| look.vanish(c, f)),
            ("elle s'allonge", |look, c, f| {
                look.dress_lying(Some(lie_masks()));
                assert!(look.lie_down(c, f));
            }),
        ];
        for (what, event) in cases {
            let (mut look, mut c, frame) = seated_to_rest();
            look.wardrobe.moves = every_move(true);
            look.take_attention();
            assert_eq!(look.caress(&mut c, frame), Some(Gesture::PerchEyesShut), "{what}");
            assert!(look.take_attention(), "{what}");
            let (_, start) = look.eyes_shut_due().unwrap();
            event(&mut look, &mut c, frame + 1);
            for f in frame + 2..start + 40 {
                at(&mut look, &mut c, f, false, false);
                assert!(look.gesture() != Some(Gesture::PerchEyesShut), "{what}, image {f}");
            }
            assert_eq!((look.eyes_shut_due(), look.take_reacted()), (None, None), "{what}");
            // et pas avant vingt secondes de nouveau
            look.set_conversing(false);
            assert_eq!(look.caress(&mut c, start + 40), None, "{what}");
        }
        // allongée, elle se rassoit : de même
        let (mut look, mut c, frame) = lying();
        assert_eq!(look.caress(&mut c, frame), Some(Gesture::LieEyesShut));
        let (_, start) = look.eyes_shut_due().unwrap();
        assert!(look.sit_up(&mut c, frame + 1));
        for f in frame + 2..start + 40 {
            at(&mut look, &mut c, f, false, false);
            assert!(look.gesture() != Some(Gesture::LieEyesShut), "image {f}");
        }
        assert_eq!(look.eyes_shut_due(), None);
    }

    #[test]
    fn after_her_closed_eyes_her_tours_go_on_and_her_ordinary_blinks_keep_their_tours() {
        // caressée au deuxième tour de sa boucle : ses yeux se ferment à ce tour, et ses clignements
        // ordinaires suivent ensuite les tours de `BLINKS` comme si de rien n'était (sa boucle n'a été
        // que figée le temps de la tenue)
        let (mut look, mut c, _) = seated_with_moves();
        let Seat::Sitting { since } = look.seat else { panic!("assise") };
        let (tour, late) = (1, since + TOUR + 10);
        at(&mut look, &mut c, late, false, false);
        assert_eq!(look.caress(&mut c, late), Some(Gesture::PerchEyesShut));
        let start = until_her_eyes_close(&mut look, &mut c, late, Gesture::PerchEyesShut);
        let end = start + Gesture::PerchEyesShut.frames();
        let held = u64::from(EYES_SHUT) - 1;
        for next in tour + 1..tour + 5 {
            let blink = since + held + next * TOUR + u64::from(sheets::BLINK_FROM) + 3;
            let picture = at(&mut look, &mut c, blink.max(end), false, false);
            let blinking = matches!(picture.drawing, Drawing::Perch(cell) if cell.strip != Strip::Perch);
            assert_eq!(blinking, blinks(next), "tour {next}");
        }
    }

    #[test]
    fn caressed_late_in_her_tour_with_music_starting_she_takes_it_only_at_the_start_of_a_tour() {
        // assise, caressée tard dans son tour (son dessin 40), et la musique qui commence aussitôt : sa
        // boucle de musique ne commence jamais ailleurs qu'à son dessin 0
        let (mut look, mut c, _) = seated_with_moves();
        let Seat::Sitting { since } = look.seat else { panic!("assise") };
        let late = since + 2 * TOUR + 40;
        at(&mut look, &mut c, late, false, false);
        look.caress(&mut c, late);
        let mut first = None;
        for f in late + 1..late + 4 * TOUR {
            let picture = at(&mut look, &mut c, f, false, true);
            if let Drawing::Perch(cell) = picture.drawing
                && cell.strip == Strip::PerchMusic
                && first.is_none()
            {
                first = Some(cell.index);
            }
        }
        assert_eq!(first, Some(0), "sa boucle de musique commence à son dessin 0");
    }

    #[test]
    fn music_starting_while_her_eyes_are_shut_is_taken_only_at_the_start_of_a_tour() {
        let (mut look, mut c, frame) = seated_with_moves();
        assert_eq!(look.caress(&mut c, frame), Some(Gesture::PerchEyesShut));
        let start = until_her_eyes_close(&mut look, &mut c, frame, Gesture::PerchEyesShut);
        let end = start + Gesture::PerchEyesShut.frames();
        // la musique commence pendant qu'elle a les yeux fermés
        for f in start + 1..end {
            let picture = at(&mut look, &mut c, f, false, true);
            assert!(matches!(picture.drawing, Drawing::Perch(cell) if cell.strip == Strip::PerchBlink));
        }
        // rouverts : sa boucle, sans la musique, jusqu'au début de son tour suivant
        let still = |index| Drawing::Perch(sheets::Cell { strip: Strip::Perch, index });
        assert_eq!(at(&mut look, &mut c, end, false, true).drawing, still(sheets::AFTER_BLINK));
        let next = end + u64::from(sheets::Strip::Perch.count() - sheets::AFTER_BLINK);
        for f in end + 1..next {
            let picture = at(&mut look, &mut c, f, false, true);
            assert!(
                matches!(picture.drawing, Drawing::Perch(cell) if cell.strip == Strip::Perch),
                "image {f}"
            );
        }
        let music = at(&mut look, &mut c, next, false, true);
        assert_eq!(music.drawing, Drawing::Perch(sheets::Cell { strip: Strip::PerchMusic, index: 0 }));
    }

    #[test]
    fn a_caress_never_wakes_her_and_counts_for_her_life_like_a_click() {
        // allongée, endormie : rien ne se joue, elle dort encore ; un clic, lui, la réveille
        let (mut look, mut c, frame) = lying();
        assert!(look.doze(&mut c, frame));
        at(&mut look, &mut c, frame + 10, false, false);
        look.take_attention();
        assert_eq!(look.caress(&mut c, frame + 10), None);
        assert!(look.take_attention());
        let asleep = at(&mut look, &mut c, frame + 11, false, false);
        assert_eq!(look.rest(), Rest::Asleep { lying: true });
        assert!(matches!(asleep.drawing, Drawing::Lie(cell) if cell.strip == lie::Strip::LieSleep));
        assert_eq!(look.gesture(), None);
        assert_eq!(look.poke(&mut c, frame + 12), None);
        assert_eq!(look.rest(), Rest::Lying, "un clic la réveille");

        // debout, endormie : de même
        let mut look = moving();
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(nap_masks()));
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.doze(&mut c, 100));
        at(&mut look, &mut c, 110, false, false);
        let tour = c.tour();
        assert_eq!(look.caress(&mut c, 110), None);
        for frame in 111..140 {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert!(matches!(picture.drawing, Drawing::Life(cell) if cell.strip == life::Strip::Sleep));
        }
        assert_eq!((look.rest(), c.tour()), (Rest::Asleep { lying: false }, tour), "elle dort encore");
        // sa caresse refusée endormie ne compte pas dans son attente : réveillée, une caresse la fait
        // sourire tout de suite
        assert!(look.rouse(&mut c, 140));
        at(&mut look, &mut c, 140 + life::waking().len(), false, false);
        assert_eq!(look.rest(), Rest::Awake);
        assert_eq!(look.caress(&mut c, 140 + life::waking().len()), Some(Gesture::Grin));
    }

    #[test]
    fn a_caress_plays_only_when_she_is_free_and_at_most_once_in_twenty_seconds() {
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        // on se parle (elle parle, on lui parle, le champ de saisie), son bonjour attend : rien, et ce
        // n'est pas compté dans son attente ; c'est une attention quand même
        at(&mut look, &mut c, 101, true, false);
        assert_eq!(look.caress(&mut c, 101), None);
        at(&mut look, &mut c, 102, false, false);
        look.set_conversing(true);
        assert_eq!(look.caress(&mut c, 102), None);
        look.set_conversing(false);
        look.set_greeting_due(true);
        look.take_attention();
        assert_eq!(look.caress(&mut c, 102), None);
        assert!(look.take_attention());
        look.set_greeting_due(false);
        // pendant un autre geste : rien
        assert_eq!(look.poke(&mut c, 103), Some(Gesture::Grin));
        assert_eq!(look.caress(&mut c, 104), None);
        at(&mut look, &mut c, 103 + Gesture::Grin.frames(), false, false);
        assert_eq!(look.gesture(), None);
        // libre : elle sourit ; puis plus rien pendant vingt secondes, même libre
        let first = 200;
        at(&mut look, &mut c, first, false, false);
        assert_eq!(look.caress(&mut c, first), Some(Gesture::Grin));
        at(&mut look, &mut c, first + Gesture::Grin.frames(), false, false);
        for frame in [first + Gesture::Grin.frames(), first + CARESS_EVERY - 1] {
            at(&mut look, &mut c, frame, false, false);
            assert_eq!(look.caress(&mut c, frame), None, "image {frame}");
            assert_eq!(look.gesture(), None);
        }
        at(&mut look, &mut c, first + CARESS_EVERY, false, false);
        assert_eq!(look.caress(&mut c, first + CARESS_EVERY), Some(Gesture::Grin));
        // un clic, Claude Code qui finit son tour : ils n'y comptent pas
        let later = first + CARESS_EVERY + 200;
        at(&mut look, &mut c, later, false, false);
        assert_eq!(look.poke(&mut c, later), Some(Gesture::Grin));

        // tenue : rien
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        hold(&mut look, &mut c, 101);
        assert_eq!(look.caress(&mut c, 101), None);
        // en marche : rien
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        let to = c.feet().x - 300.0;
        assert!(look.walk(&mut c, 100, to));
        at(&mut look, &mut c, 101, false, false);
        assert_eq!(look.caress(&mut c, 101), None);
        // cachée, en train de s'effacer, en chemin, en train d'apparaître : rien
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        look.vanish(&mut c, 100);
        assert_eq!(look.caress(&mut c, 101), None);
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        assert_eq!(look.caress(&mut c, 101), None);
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.enter(&mut c, 0);
        at(&mut look, &mut c, 5, false, false);
        assert_eq!(look.caress(&mut c, 5), None);
        // pendant une intro qu'elle joue : rien
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        assert!(look.perform(&mut c, Act::Fall, 0));
        at(&mut look, &mut c, 3, false, false);
        assert_eq!(look.caress(&mut c, 3), None);
        // guettant : rien (elle n'y a pas de geste ; sa timidité y décide)
        let mut look = moving();
        let mut c = capri(&look);
        let frame = to_a_side(&mut look, &mut c, Side::Right);
        let mut frame = frame;
        while c.is_gliding() || !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        assert_eq!(look.caress(&mut c, frame), None);
        assert_eq!(look.gesture(), None);

        // assise sur la musique, elle se balance déjà les yeux fermés : rien ; la musique finie, oui
        let (mut look, mut c, frame) = seated_with_moves();
        at(&mut look, &mut c, frame, false, true);
        assert_eq!(look.caress(&mut c, frame), None, "la musique, pas encore prise");
        let groove = frame + TOUR;
        at(&mut look, &mut c, groove, false, true);
        assert!(look.is_grooving());
        assert_eq!(look.caress(&mut c, groove), None);
        // la musique finie, elle la quitte au tour suivant de sa boucle : alors seulement
        at(&mut look, &mut c, groove + 1, false, false);
        assert_eq!(look.caress(&mut c, groove + 1), None, "elle se balance encore");
        let after = groove + TOUR;
        at(&mut look, &mut c, after, false, false);
        assert!(!look.is_grooving());
        assert_eq!(look.caress(&mut c, after), Some(Gesture::PerchEyesShut));
        // sans ses planches assises (debout sur le bord) : elle sourit
        let mut wardrobe = wardrobe(true, false, true);
        wardrobe.moves = every_move(true);
        let mut look = Look::new(wardrobe, HEIGHT);
        let mut c = capri(&look);
        land(&mut look, &mut c, 0);
        at(&mut look, &mut c, 100, false, false);
        assert_eq!(look.caress(&mut c, 100), Some(Gesture::Grin));
        // sans sa planche de sourire, debout : rien
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert_eq!(look.caress(&mut c, 100), None);
    }

    #[test]
    fn a_grab_or_talking_cuts_her_closed_eyes_and_the_loop_goes_on_from_after_her_blink() {
        // on lui parle pendant qu'elle a les yeux fermés : sa boucle parlante, au dessin 36
        let (mut look, mut c, frame) = seated_with_moves();
        assert_eq!(look.caress(&mut c, frame), Some(Gesture::PerchEyesShut));
        let start = until_her_eyes_close(&mut look, &mut c, frame, Gesture::PerchEyesShut);
        at(&mut look, &mut c, start + 10, false, false);
        let talk = at(&mut look, &mut c, start + 11, true, false);
        assert_eq!(look.gesture(), None);
        let index = sheets::AFTER_BLINK;
        assert_eq!(talk.drawing, Drawing::Perch(sheets::Cell { strip: Strip::PerchTalk, index }));
        // une prise : debout tout de suite, elle pend
        let (mut look, mut c, frame) = seated_with_moves();
        assert_eq!(look.caress(&mut c, frame), Some(Gesture::PerchEyesShut));
        let start = until_her_eyes_close(&mut look, &mut c, frame, Gesture::PerchEyesShut);
        at(&mut look, &mut c, start + 5, false, false);
        hold(&mut look, &mut c, start + 6);
        assert_eq!(look.gesture(), None);
        assert!(look.is_dangling(&c) && !look.is_seated(&c));
        // allongée, de même : on lui parle, sa parole allongée au dessin 36
        let (mut look, mut c, frame) = lying();
        assert_eq!(look.caress(&mut c, frame), Some(Gesture::LieEyesShut));
        let start = until_her_eyes_close(&mut look, &mut c, frame, Gesture::LieEyesShut);
        at(&mut look, &mut c, start + 12, false, false);
        let talk = at(&mut look, &mut c, start + 13, true, false);
        assert_eq!(talk.drawing, Drawing::Lie(lie::Cell { strip: lie::Strip::LieTalk, index }));
        assert_eq!((look.gesture(), look.rest()), (None, Rest::Lying));
    }

    /// Le point de son dessin `picture` à (`u`, `v`) de sa case, à l'écran (penché s'il penche).
    fn on_drawing(picture: &Picture, u: f32, v: f32) -> Vec2 {
        let p = picture.rect.min + Vec2::new(picture.rect.size.x * u, picture.rect.size.y * v);
        match (picture.lean, picture.tilt) {
            (Some(lean), _) => lean.turned(p),
            (None, Some(tilt)) => tilt.turned(p),
            (None, None) => p,
        }
    }

    /// Son balancement n'est pas un mouvement du curseur : un curseur immobile sur ses cheveux garde
    /// la même place pour une caresse à chaque dessin de son tour, si fort qu'elle se balance.
    #[test]
    fn her_sway_under_a_still_cursor_is_not_a_stroke() {
        let mut look = moving();
        let mut c = capri(&look);
        let standing = entered(&mut look, &mut c, 100);
        let line = stand::EYES.0.1 as f32 / sheets::CELL_HEIGHT as f32;
        let cursor = on_drawing(&standing, 0.5, line * 0.5);
        let mut angles = std::collections::BTreeSet::new();
        for frame in 100..100 + 2 * TOUR {
            tick(&mut look, &mut c, frame);
            let picture = look.picture(&c);
            angles.insert(picture.tilt.map_or(0, |tilt| (tilt.angle.to_degrees() * 100.0).round() as i32));
            match look.hair_spot(&c, cursor) {
                crate::caress::Spot::Near { x, band } => {
                    assert_eq!(x, cursor.x, "image {frame}");
                    // ses cheveux, eux, passent sous lui : leur étendue suit son inclinaison
                    let (a, b) = band.expect("à la hauteur de ses cheveux");
                    assert!(a < cursor.x && cursor.x < b, "image {frame} : {a} {b}");
                }
                other => panic!("image {frame} : {other:?}"),
            }
        }
        assert!(angles.len() > 2, "elle ne se balance pas : {angles:?}");
    }

    #[test]
    fn her_hair_is_what_shows_of_her_above_her_eyes_and_follows_her_drawing() {
        // debout : au-dessus de ses yeux, oui ; ses yeux, son visage, son corps, non ; à côté, non
        let mut look = moving();
        let mut c = capri(&look);
        let standing = entered(&mut look, &mut c, 100);
        let line = stand::EYES.0.1 as f32 / sheets::CELL_HEIGHT as f32;
        assert!(look.on_hair(&c, on_drawing(&standing, 0.5, line * 0.5)));
        assert!(look.on_hair(&c, on_drawing(&standing, 0.5, line - 0.005)));
        assert!(!look.on_hair(&c, on_drawing(&standing, 0.5, line + 0.005)));
        assert!(!look.on_hair(&c, on_drawing(&standing, 0.5, 0.7)));
        assert!(!look.on_hair(&c, standing.rect.min - Vec2::new(20.0, 20.0)));
        // lancée, penchée par son élan (sa boucle debout, sans sa planche en l'air) : la zone suit son
        // dessin penché
        let mut look = dressed(true, true);
        let mut c = built(&look);
        entered(&mut look, &mut c, 100);
        let cursor = c.position() + Vec2::new(60.0, 200.0);
        assert!(look.hold(&mut c, &grab_at(cursor, 0.0)));
        c.drag_to(cursor + Vec2::new(-15.0, 0.0), 0.01);
        c.release(0.01);
        tick(&mut look, &mut c, 101);
        // son élan rejoint, comme un instant plus tard
        c.settle_tilt();
        let flying = look.picture(&c);
        assert!(carried(&c) && matches!(flying.drawing, Drawing::Stand(_)), "{flying:?}");
        let tilt = flying.tilt.expect("penchée en vol");
        assert!(tilt.angle.abs() > 2f32.to_radians(), "{tilt:?}");
        let mut differ = 0;
        for i in 0..20 {
            for j in 0..20 {
                let p = flying.rect.min
                    + Vec2::new(flying.rect.size.x * i as f32 / 20.0, flying.rect.size.y * j as f32 / 40.0);
                let expected = look.is_over(&c, p)
                    && flying.rect.to_unit(tilt.upright(p)).is_some_and(|uv| uv.y < line)
                    && matches!(flying.drawing, Drawing::Stand(_));
                assert_eq!(look.on_hair(&c, p), expected, "{p:?}");
                differ += usize::from(flying.rect.to_unit(p).is_some_and(|uv| uv.y < line) != expected);
            }
        }
        assert!(differ > 0, "penchée, sa zone n'est pas celle de son dessin droit");
        // lancée, son image étirée : où le curseur est pour une caresse suit la même ligne de ses yeux
        for u in [0.2, 0.5, 0.8] {
            let (above, below) = (on_drawing(&flying, u, line - 0.01), on_drawing(&flying, u, line + 0.01));
            assert!(matches!(look.hair_spot(&c, above), crate::caress::Spot::Near { .. }), "{u}");
            assert_eq!(look.hair_spot(&c, below), crate::caress::Spot::Below, "{u}");
        }
        // de part et d'autre de sa hanche, juste au-dessus et juste au-dessous de la ligne de ses yeux
        // penchée (à l'écran, elle monte d'un côté et descend de l'autre de plus que cet écart)
        for u in [0.05, 0.95] {
            let (above, below) = (on_drawing(&flying, u, line - 0.01), on_drawing(&flying, u, line + 0.01));
            assert!(look.on_hair(&c, above) && !look.on_hair(&c, below), "{u} : {above:?} {below:?}");
        }

        // assise : au-dessus de ses yeux, sur elle (son masque), oui
        let (look, c, _) = seated_with_moves();
        let seated = look.picture(&c);
        let line = sheets::EYES.0.1 as f32 / sheets::CELL_HEIGHT as f32;
        // son masque d'essai : plein de (10, 40) à (150, 370) dans sa case de 196 × 384
        let (u, top) = (80.0 / sheets::NARROW as f32, 45.0 / sheets::CELL_HEIGHT as f32);
        assert!(look.on_hair(&c, on_drawing(&seated, u, top)));
        assert!(look.on_hair(&c, on_drawing(&seated, u, line - 0.005)));
        assert!(!look.on_hair(&c, on_drawing(&seated, u, line + 0.005)));
        assert!(
            !look.on_hair(&c, on_drawing(&seated, 180.0 / sheets::NARROW as f32, top)),
            "hors de son masque"
        );
        // allongée : de même, au-dessus de ses yeux allongée
        let (look, c, _) = lying();
        let lain = look.picture(&c);
        let line = lie::EYES.0.1 as f32 / lie::CELL_HEIGHT as f32;
        assert!(look.on_hair(&c, on_drawing(&lain, 0.3, line * 0.5)));
        assert!(!look.on_hair(&c, on_drawing(&lain, 0.3, line + 0.01)));
        // à droite de sa hanche, ses jambes : jamais, même au-dessus de la ligne de ses yeux
        let hip = lie::HIP / lie::NARROW as f32;
        assert!(look.on_hair(&c, on_drawing(&lain, hip - 0.01, line * 0.5)));
        assert!(!look.on_hair(&c, on_drawing(&lain, hip + 0.01, line * 0.5)));

        // guettant : seulement ce qui se voit d'elle, redressé
        let mut look = moving();
        let mut c = capri(&look);
        let mut frame = to_a_side(&mut look, &mut c, Side::Right);
        while c.is_gliding() || !look.is_here() {
            frame += 1;
            glide(&mut look, &mut c, frame);
        }
        let lurking = look.picture(&c);
        let lean = lurking.lean.expect("penchée");
        let line = stand::EYES.0.1 as f32 / sheets::CELL_HEIGHT as f32;
        let hair = on_drawing(&lurking, 0.5, line * 0.4);
        assert_eq!(look.on_hair(&c, hair), lean.shows(hair) && look.is_over(&c, hair));
        assert!(look.on_hair(&c, hair), "sa tête dépasse : {hair:?}");
        assert!(!look.on_hair(&c, on_drawing(&lurking, 0.5, line + 0.05)));

        // son dessin d'avant, ses planches de vie, et quand elle n'est pas là : jamais
        let mut look = dressed(false, false);
        let mut c = capri(&look);
        let cutout = entered(&mut look, &mut c, 100);
        assert!(!look.on_hair(&c, on_drawing(&cutout, 0.5, 0.1)));
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert_eq!(look.poke(&mut c, 100), Some(Gesture::Grin));
        let grin = at(&mut look, &mut c, 101, false, false);
        assert!(!look.on_hair(&c, on_drawing(&grin, 0.5, 0.15)));
        let mut look = moving();
        let mut c = capri(&look);
        c.step(0.0, 0);
        look.enter(&mut c, 0);
        let appearing = at(&mut look, &mut c, 5, false, false);
        assert!(!look.on_hair(&c, on_drawing(&appearing, 0.5, 0.15)));
        // en train de se refaire là où elle va, dans un glitch, sur son dessin debout figé : on peut
        // l'attraper, mais elle n'est pas encore là
        let mut look = moving();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        let mut frame = 100;
        while !look.is_between() {
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        look.arrive(&mut c, frame);
        let coming = at(&mut look, &mut c, frame + 1, false, false);
        assert!(matches!(coming.drawing, Drawing::Stand(_)) && coming.glitch.is_some(), "{coming:?}");
        let hair = on_drawing(&coming, 0.5, 0.15);
        assert!(look.is_over(&c, hair) && !look.is_here());
        assert!(!look.on_hair(&c, hair));
    }

    // ---- le lot 7 : ses deux côtés

    /// Ses masques de son côté tourné : le miroir de ceux de [`wardrobe`] (des blocs, pour voir lequel
    /// attrape).
    fn turned_perch_masks() -> PerchMasks {
        PerchMasks {
            narrow: block(sheets::NARROW, sheets::CELL_HEIGHT, (46, 40, 186, 370)),
            wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
        }
    }

    /// Avec toutes ses planches, ses planches tournées là et chargées : debout, assise et allongée ; elle
    /// se tourne aussi debout (`STANDS_TURNED` à `true`).
    fn two_sided() -> Look {
        let mut look = dressed(true, true);
        look.set_stands_turned(true);
        look.offer(Wants { lying: true, sleeping: false });
        look.offer_turned(Turns { stand: true, perch: true, lie: true });
        // debout tournée : la moitié droite de sa case seulement
        look.dress_stand_turned(Some(block(stand::CELL_WIDTH, sheets::CELL_HEIGHT, (58, 0, 116, 384))));
        look.dress_perch(Aspect::Turned, Some(turned_perch_masks()));
        look.dress_lying_on(Aspect::Ordinary, Some(lie_masks()));
        look.dress_lying_on(Aspect::Turned, Some(lie_masks()));
        look
    }

    /// Le bord d'une fenêtre dans la moitié droite de l'écran (3 024 px), son point posé en x = 2 400.
    const RIGHT_SPOT: Spot = Spot { window: 9, along: 400.0, left: 2000.0, width: 900.0 };
    const RIGHT_EDGE: Vec2 = Vec2::new(2400.0, 1200.0);

    /// Lâchée près de ce bord : elle s'y pose.
    fn land_at(look: &mut Look, c: &mut Capri, frame: u64, spot: Spot, edge: Vec2) {
        c.step(0.0, frame);
        c.land(Perch { spot, feet: edge });
        look.update(c, frame, false, false);
    }

    /// Le point de sa case posé sur le bord, à l'écran, dans `picture` (assise).
    fn seat_of(picture: &Picture) -> Vec2 {
        let Drawing::Perch(cell) = picture.drawing else { panic!("{picture:?}") };
        let (w, h) = cell.strip.cell();
        let (x, y) = cell.strip.seat_on(picture.aspect);
        picture.rect.min
            + Vec2::new(x as f32 * picture.rect.size.x / w as f32, y as f32 * picture.rect.size.y / h as f32)
    }

    #[test]
    fn she_takes_the_side_facing_the_inside_of_her_screen_with_a_dead_band_in_the_middle() {
        let screen = Rect::new(Vec2::new(100.0, 0.0), Vec2::new(2000.0, 1000.0));
        for had in Aspect::ALL {
            assert_eq!(inward(150.0, screen, had), Aspect::Ordinary);
            assert_eq!(inward(999.0, screen, had), Aspect::Ordinary, "à gauche de la bande");
            assert_eq!(inward(1201.0, screen, had), Aspect::Turned, "à droite de la bande");
            assert_eq!(inward(2050.0, screen, had), Aspect::Turned);
            // la bande : 10 % de la largeur autour du milieu (1 100), elle garde le sien
            for x in [1000.0, 1100.0, 1200.0] {
                assert_eq!(inward(x, screen, had), had, "{x}");
            }
            // vers le curseur : à sa droite, tournée ; à sa gauche, ordinaire
            assert_eq!(facing(900.0, 700.0, had), Aspect::Turned);
            assert_eq!(facing(500.0, 700.0, had), Aspect::Ordinary);
            assert_eq!(facing(700.0, 700.0, had), had);
        }
        assert_eq!(SIDE_BAND, 0.1);
    }

    /// Posée sur un bord à droite de l'écran, elle s'y assoit tournée, son dessin sur son bord ; sa
    /// fenêtre traînée de l'autre côté de l'écran, elle garde son côté ; à gauche, l'ordinaire.
    #[test]
    fn she_sits_turned_on_the_right_and_keeps_her_side_while_her_window_moves() {
        let mut look = two_sided();
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land_at(&mut look, &mut c, 5, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Turned);
        assert_eq!(look.take_side_change(), Some(SideChange { aspect: Aspect::Turned, why: SideWhy::Place }));
        // son arrivée, puis sa boucle, de son côté tourné, sur son bord des deux côtés
        for frame in 5..5 + sheets::arriving().len() + 80 {
            let picture = at(&mut look, &mut c, frame, false, false);
            assert_eq!(picture.aspect, Aspect::Turned, "image {frame}");
            let seat = seat_of(&picture);
            assert!((seat - RIGHT_EDGE).x.abs() <= 1.0 && (seat - RIGHT_EDGE).y.abs() <= 1.0, "{picture:?}");
        }
        // son point posé tourné : le miroir de l'ordinaire dans sa case
        assert_eq!(Strip::Perch.seat_on(Aspect::Turned), (196 - 76, 266));
        assert_eq!(Strip::PerchArrive.seat_on(Aspect::Turned), (288 - 76 - 46, 266));
        // sa fenêtre traînée jusqu'à gauche : elle n'y change pas de côté
        c.ride(Perch { spot: SPOT, feet: Vec2::new(300.0, 1200.0) });
        for frame in 200..260 {
            let picture = at(&mut look, &mut c, frame, true, frame > 230);
            assert_eq!(picture.aspect, Aspect::Turned, "image {frame}");
            assert!(picture.mouth.is_none());
        }
        assert_eq!(look.take_side_change(), None);
        // tenue puis lâchée à gauche : l'ordinaire
        c.grab(Vec2::new(320.0, 1100.0), 0.0);
        at(&mut look, &mut c, 300, false, false);
        c.drag_to(Vec2::new(500.0, 900.0), 0.1);
        at(&mut look, &mut c, 301, false, false);
        c.release(0.5);
        let dropped = at(&mut look, &mut c, 302, false, false);
        assert_eq!((look.aspect(), dropped.aspect), (Aspect::Ordinary, Aspect::Ordinary));
    }

    /// Le côté qu'elle voudrait pas encore prêt : elle prend sa place de celui qu'elle a, sans
    /// attendre, et n'en change pas quand il arrive ; à sa place suivante, si.
    #[test]
    fn without_the_sheets_of_a_side_ready_she_takes_her_place_on_the_side_she_has() {
        let mut look = dressed(true, true);
        look.offer_turned(Turns { stand: true, perch: true, lie: false });
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        // ses planches assises tournées voulues dès qu'elle est tenue au-dessus de la moitié droite
        c.grab(Vec2::new(1050.0, 900.0), 0.0);
        c.drag_to(Vec2::new(2450.0, 900.0), 0.1);
        at(&mut look, &mut c, 1, false, false);
        assert_eq!(look.side_wants().perch, [true, true], "son côté, et celui vers lequel elle va");
        c.release(0.5);
        at(&mut look, &mut c, 2, false, false);
        land_at(&mut look, &mut c, 3, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Ordinary, "pas prêtes : son côté");
        let picture = at(&mut look, &mut c, 4, false, false);
        assert_eq!(picture.aspect, Aspect::Ordinary);
        let seat = seat_of(&picture);
        assert!((seat - RIGHT_EDGE).x.abs() <= 1.0);
        // elles arrivent : elle reste de son côté à sa place
        look.dress_perch(Aspect::Turned, Some(turned_perch_masks()));
        for frame in 5..100 {
            assert_eq!(at(&mut look, &mut c, frame, false, false).aspect, Aspect::Ordinary);
        }
        // au repos, un seul côté de sa pose assise voulu
        assert_eq!(look.side_wants().perch, [true, false]);
        // sa place suivante : tournée
        c.take_off();
        at(&mut look, &mut c, 100, false, false);
        land_at(&mut look, &mut c, 140, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Turned);
        assert_eq!(look.side_wants().perch, [false, true], "au repos, son seul côté");
        // ses planches tournées qui manquent : elle ne se tourne jamais assise
        let mut look = dressed(true, true);
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land_at(&mut look, &mut c, 1, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Ordinary);
        assert_eq!(
            look.side_wants(),
            SideWants { stand: [true, false], perch: [true, false], lie: [false; 2] }
        );
    }

    /// Debout et tournée, elle se met à parler : son côté ordinaire, avec sa bouche, jusqu'à sa
    /// prochaine place ; jamais de bouche sur son dessin tourné. Assise tournée, elle parle tournée.
    #[test]
    fn standing_turned_she_turns_back_to_talk_and_never_shows_a_mouth_turned() {
        let mut look = two_sided();
        let mut c = capri(&look);
        c.set_at(Vec2::new(2500.0, 1500.0));
        look.enter(&mut c, 0);
        assert_eq!(look.aspect(), Aspect::Turned);
        for frame in 0..60 {
            let picture = at(&mut look, &mut c, frame, false, false);
            if matches!(picture.drawing, Drawing::Stand(_)) {
                assert_eq!(picture.aspect, Aspect::Turned);
            }
        }
        let talking = at(&mut look, &mut c, 60, true, false);
        assert_eq!((talking.aspect, look.aspect()), (Aspect::Ordinary, Aspect::Ordinary));
        assert!(talking.mouth.is_some());
        assert_eq!(
            look.take_side_change(),
            Some(SideChange { aspect: Aspect::Ordinary, why: SideWhy::Talk })
        );
        // fini de parler, elle reste de son côté ordinaire, là
        for frame in 61..200 {
            assert_eq!(at(&mut look, &mut c, frame, false, false).aspect, Aspect::Ordinary);
        }
        // assise tournée, elle parle de son côté tourné (sa planche de parole tournée)
        land_at(&mut look, &mut c, 200, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Turned);
        let seated = at(&mut look, &mut c, 300, true, false);
        assert_eq!(seated.aspect, Aspect::Turned);
        assert!(matches!(seated.drawing, Drawing::Perch(cell) if cell.strip == Strip::PerchTalk));
    }

    /// Guettant, toujours son côté ordinaire, à droite de l'écran comme à gauche.
    #[test]
    fn lurking_she_is_always_on_her_ordinary_side() {
        for side in Side::ALL {
            let mut look = two_sided();
            let mut c = capri(&look);
            c.set_at(Vec2::new(2600.0, 1500.0));
            look.enter(&mut c, 0);
            assert_eq!(look.aspect(), Aspect::Turned);
            let frame = to_a_side(&mut look, &mut c, side);
            assert_eq!(look.aspect(), Aspect::Ordinary);
            for frame in frame..frame + 60 {
                let picture = glide(&mut look, &mut c, frame);
                assert_eq!(picture.aspect, Aspect::Ordinary, "{side:?}, image {frame}");
            }
        }
    }

    /// Venue près du curseur pour Claude Code, elle se tourne vers lui : à sa droite tournée, à sa
    /// gauche ordinaire, de quelque côté de l'écran qu'elle soit.
    #[test]
    fn coming_near_the_cursor_she_faces_it() {
        for (feet, cursor, expected) in [
            (Vec2::new(900.0, 1500.0), 700.0, Aspect::Turned),
            (Vec2::new(2300.0, 1500.0), 2500.0, Aspect::Ordinary),
            (Vec2::new(2300.0, 1500.0), 2100.0, Aspect::Turned),
        ] {
            let mut look = two_sided();
            let mut c = capri(&look);
            entered(&mut look, &mut c, 100);
            assert!(look.travel(&mut c, 100, Way::Glitch));
            let mut frame = 100;
            while !look.is_between() {
                frame += 1;
                at(&mut look, &mut c, frame, false, false);
            }
            c.set_at(feet);
            look.look_toward(cursor);
            look.arrive(&mut c, frame);
            assert_eq!(look.aspect(), expected, "{feet:?}, {cursor}");
            let picture = at(&mut look, &mut c, frame + 1, false, false);
            assert_eq!(picture.aspect, expected);
            // le glitch de son arrivée, calculé sur son dessin de ce côté
            assert!(picture.glitch.is_some());
        }
    }

    /// Ce qui l'attrape, ses cheveux, ce qu'elle occupe et ce qu'il lui faut sur un bord suivent son
    /// côté : le miroir de son côté ordinaire.
    #[test]
    fn her_masks_her_hair_what_she_covers_and_her_needs_follow_her_side() {
        let mut look = two_sided();
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land_at(&mut look, &mut c, 1, RIGHT_SPOT, RIGHT_EDGE);
        let picture = at(&mut look, &mut c, 100, false, false);
        assert_eq!(picture.aspect, Aspect::Turned);
        let point =
            |u: f32, v: f32| picture.rect.min + Vec2::new(u * picture.rect.size.x, v * picture.rect.size.y);
        // le masque tourné : plein de 46 à 186 (sur 196), vide de 0 à 46
        assert!(look.is_over(&c, point(150.0 / 196.0, 0.5)));
        assert!(!look.is_over(&c, point(20.0 / 196.0, 0.5)));
        // ses cheveux : le miroir de leur boîte ordinaire
        let ((x0, y0), (x1, y1)) = sheets::HAIR;
        let mid = (x0 + x1) as f32 / 2.0;
        let on = point((196.0 - mid) / 196.0, (y0 + y1) as f32 / 2.0 / 384.0);
        assert!(look.on_hair(&c, on));
        assert!(
            matches!(look.hair_spot(&c, on), crate::caress::Spot::Near { band: Some((a, b)), .. } if a < on.x && on.x < b)
        );
        // ce qu'elle occupe : de son côté (sa largeur tournée mesurée, son point posé tourné)
        let shown = look.shown(&c);
        let k = stand::perch_scale(HEIGHT);
        let (span, seat) = (sheets::TURNED_SPAN, 196 - sheets::SEAT_X);
        assert!((shown.min.x - (RIGHT_EDGE.x - (seat - span.0) as f32 * k)).abs() < 1e-3, "{shown:?}");
        assert!((shown.size.x - (span.1 - span.0) as f32 * k).abs() < 1e-3);
        // ce qu'il lui faut sur son bord : tournée, ses besoins de gauche et de droite échangés
        let (ordinary, turned) = (seated_stature(HEIGHT), seated_stature_on(HEIGHT, Aspect::Turned));
        assert_eq!(look.stature(), turned);
        assert!((turned.reach.left - ordinary.reach.right).abs() < 1e-3);
        assert!((turned.reach.right - 71.0 * k).abs() < 1e-3 && ordinary.reach.left < turned.reach.right);
        assert_eq!((turned.rest.0, turned.rest.1), (ordinary.rest.1, ordinary.rest.0));
        assert_eq!((turned.reach.up, turned.reach.down), (ordinary.reach.up, ordinary.reach.down));
        // ailleurs que sur son bord : celle du côté qu'elle y prendrait
        let screen = c.bounds();
        assert_eq!(look.stature_at(200.0, screen), ordinary);
        assert_eq!(look.stature_at(2800.0, screen), turned);
        // sans ses planches tournées, comme avant
        assert_eq!(dressed(true, true).stature_at(2800.0, screen), ordinary);
        assert_eq!(dressed(true, true).stature(), ordinary);
    }

    /// Allongée, elle garde le côté qu'elle avait assise, sa hanche sur son point posé, et il lui faut
    /// la place de l'autre côté de lui ; ses yeux se ferment sur son dessin le plus fermé de ce côté.
    #[test]
    fn lying_she_keeps_her_seated_side_and_needs_room_on_the_other_side() {
        let mut look = two_sided();
        look.set_room_to_lie(true);
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land_at(&mut look, &mut c, 1, RIGHT_SPOT, RIGHT_EDGE);
        at(&mut look, &mut c, 100, false, false);
        let (ordinary, turned) = (lying_stature(HEIGHT), lying_stature_on(HEIGHT, Aspect::Turned));
        assert_eq!(look.lying_stature(), Some(turned));
        assert!(turned.reach.right > turned.reach.left && ordinary.reach.left > ordinary.reach.right);
        assert!((turned.reach.right - ordinary.reach.left).abs() < 1e-3);
        assert!(look.lie_down(&mut c, 100));
        let lain = at(&mut look, &mut c, 100 + Gesture::LieGlitch.frames() + 5, false, false);
        assert!(matches!(lain.drawing, Drawing::Lie(_)) && lain.aspect == Aspect::Turned, "{lain:?}");
        // sa hanche (son point posé tourné) sur le point posé
        let Drawing::Lie(cell) = lain.drawing else { unreachable!() };
        let (x, _) = cell.strip.seat_on(Aspect::Turned);
        let k = lie::scale(HEIGHT);
        assert!((lain.rect.min.x + x * k - RIGHT_EDGE.x).abs() <= 1.0, "{lain:?}");
        assert_eq!(look.side_wants().lie, [false, true]);
        // ses cheveux : à droite de sa hanche tournée (le miroir de ceux de son côté ordinaire) ; à
        // gauche, au-dessus de ses yeux, ses jambes
        let w = lain.rect.size.x / lie::NARROW as f32;
        let y = lain.rect.min.y + (lie::EYES.0.1 as f32 - 6.0) * lain.rect.size.y / lie::CELL_HEIGHT as f32;
        let hair = Vec2::new(lain.rect.min.x + (lie::NARROW as f32 - 100.0) * w, y);
        let legs = Vec2::new(lain.rect.min.x + 30.0 * w, y);
        assert!(look.on_hair(&c, hair), "ses cheveux, tournée");
        assert!(!look.on_hair(&c, legs), "à gauche de sa hanche tournée : pas ses cheveux");
        // caressée : son clignement tenu à son dessin le plus fermé tourné
        let since = 100 + Gesture::LieGlitch.frames() + 10;
        at(&mut look, &mut c, since, false, false);
        assert_eq!(look.caress(&mut c, since), Some(Gesture::LieEyesShut));
        let mut held = Vec::new();
        for frame in since..since + 3 * TOUR {
            let picture = at(&mut look, &mut c, frame, false, false);
            if let Drawing::Lie(cell) = picture.drawing
                && cell.strip == lie::Strip::LieBlink
                && look.gesture() == Some(Gesture::LieEyesShut)
            {
                held.push(cell.index);
            }
        }
        let most = held.iter().map(|&i| held.iter().filter(|&&j| j == i).count()).max().unwrap_or(0);
        assert!(most >= EYES_SHUT as usize, "{held:?}");
        assert!(held.iter().filter(|&&i| i == lie::TURNED_CLOSEST).count() >= EYES_SHUT as usize, "{held:?}");
        // de son côté ordinaire, sans ses planches allongées tournées : elle ne s'allonge pas tournée
        let mut look = two_sided();
        look.offer_turned(Turns { stand: true, perch: true, lie: false });
        look.set_room_to_lie(true);
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land_at(&mut look, &mut c, 1, RIGHT_SPOT, RIGHT_EDGE);
        at(&mut look, &mut c, 100, false, false);
        assert_eq!(look.aspect(), Aspect::Turned);
        assert!(!look.lie_down(&mut c, 100) && look.lying_stature().is_none());
        assert_eq!(look.side_wants().lie, [false, false]);
    }

    /// Le glitch d'un trajet garde le côté du dessin qu'il fige ; ses silhouettes, pour son élan,
    /// suivent son côté debout.
    #[test]
    fn the_glitch_of_a_trip_and_her_silhouette_follow_her_side() {
        let mut look = two_sided();
        let mut c = capri(&look);
        c.set_at(Vec2::new(2500.0, 1500.0));
        look.enter(&mut c, 0);
        for frame in 0..40 {
            at(&mut look, &mut c, frame, false, false);
        }
        assert_eq!(look.aspect(), Aspect::Turned);
        assert_eq!(look.build(), look.builds[1]);
        assert_eq!(c.build(), look.builds[1], "son corps a ses silhouettes tournées");
        let (ordinary, turned) = (look.builds[0], look.builds[1]);
        assert!((turned.hip.x - (1.0 - ordinary.hip.x)).abs() < 1e-6 && turned.hip.y == ordinary.hip.y);
        assert_ne!(turned.shapes[0], ordinary.shapes[0]);
        assert_eq!(turned.shapes[1..], ordinary.shapes[1..], "ses planches de vie n'ont qu'un côté");
        assert!(look.travel(&mut c, 40, Way::Glitch));
        let mut frame = 40;
        while !look.is_between() {
            frame += 1;
            let picture = at(&mut look, &mut c, frame, false, false);
            if picture.glitch.is_some() {
                assert_eq!(picture.aspect, Aspect::Turned, "image {frame}");
            }
        }
        // là-bas, à gauche : son côté ordinaire, et ses silhouettes ordinaires
        c.set_at(Vec2::new(400.0, 1500.0));
        look.arrive(&mut c, frame);
        let picture = at(&mut look, &mut c, frame + 1, false, false);
        assert_eq!(picture.aspect, Aspect::Ordinary);
        assert_eq!(c.build(), ordinary);
    }

    /// Tournée sans ses planches tournées debout (absentes, ou pas encore chargées) : debout, son dessin
    /// ordinaire ; jamais un dessin d'un côté dont les planches ne sont pas là.
    #[test]
    fn a_pose_without_its_turned_sheets_is_drawn_on_her_ordinary_side() {
        let mut look = dressed(true, true);
        look.offer_turned(Turns { stand: true, perch: true, lie: false });
        look.dress_perch(Aspect::Turned, Some(turned_perch_masks()));
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land_at(&mut look, &mut c, 1, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Turned);
        // prise : debout, ses planches debout tournées pas là
        c.grab(Vec2::new(2400.0, 1100.0), 0.0);
        let held = at(&mut look, &mut c, 100, false, false);
        assert_eq!(held.aspect, Aspect::Ordinary);
        // arrivées pendant qu'on la tient : elle ne bascule pas (sa place les prendra)
        look.offer_turned(Turns { stand: true, perch: true, lie: false });
        look.dress_stand_turned(Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)));
        assert_eq!(at(&mut look, &mut c, 101, false, false).aspect, Aspect::Ordinary, "pas de bascule");
        assert!(!look.is_over(&c, Vec2::new(-10.0, -10.0)));
        // son côté ordinaire de sa pose assise lâché (elle n'en voulait plus) : elle ne s'y montre pas
        look.dress_perch(Aspect::Ordinary, None);
        assert_eq!(look.sides_dressed().perch, [false, true]);
        assert_eq!(look.perch_side(), Some(Aspect::Turned));
    }

    // ---- le lot 7, après relecture

    /// Défaut 1 : le jeu assis de son côté échoue à se (re)charger ; elle s'assoit de l'autre, jamais
    /// debout sur ses bords, et tant que son côté n'est pas chargé, celui qui l'est reste voulu.
    #[test]
    fn a_seated_set_that_fails_or_hangs_never_leaves_her_standing_on_her_ledges() {
        let mut look = two_sided();
        let mut c = capri(&look);
        at(&mut look, &mut c, 0, false, false);
        land_at(&mut look, &mut c, 1, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Turned);
        // tournée au repos : sa pose assise ordinaire, plus voulue, lâchée par l'app
        assert_eq!(look.side_wants().perch, [false, true]);
        look.dress_perch(Aspect::Ordinary, None);
        // lâchée debout à gauche : son côté ordinaire n'est pas chargé (son chargement traîne, ou ne
        // finira jamais) : le côté chargé reste voulu, jamais lâché
        c.take_off();
        at(&mut look, &mut c, 100, false, false);
        let held = c.position() + Vec2::new(50.0, 100.0);
        c.grab(held, 0.0);
        at(&mut look, &mut c, 101, false, false);
        c.drag_to(held - Vec2::new(1900.0, 0.0), 0.1);
        at(&mut look, &mut c, 102, false, false);
        c.release(0.6);
        at(&mut look, &mut c, 103, false, false);
        assert_eq!(look.aspect(), Aspect::Ordinary);
        assert_eq!(look.side_wants().perch, [true, true], "le sien, et celui qui est chargé");
        // posée à gauche : de son côté tourné, chargé, en attendant
        land_at(&mut look, &mut c, 104, SPOT, EDGE);
        let sat = at(&mut look, &mut c, 140, false, false);
        assert!(matches!(sat.drawing, Drawing::Perch(_)) && sat.aspect == Aspect::Turned, "{sat:?}");
        // son côté ordinaire échoue : il n'existe plus pour elle ; elle s'assoit tournée, partout
        look.lose_perch(Aspect::Ordinary);
        assert!(look.has_perch());
        assert_eq!(look.side_wants().perch, [false, true]);
        c.take_off();
        at(&mut look, &mut c, 200, false, false);
        land_at(&mut look, &mut c, 201, SPOT, EDGE);
        let sat = at(&mut look, &mut c, 240, false, false);
        assert!(matches!(sat.drawing, Drawing::Perch(_)) && sat.aspect == Aspect::Turned, "{sat:?}");
        assert_eq!(look.stature_at(EDGE.x, c.bounds()), seated_stature_on(HEIGHT, Aspect::Turned));
        // les deux échouent : plus de pose assise, comme sans ses planches
        look.lose_perch(Aspect::Turned);
        assert!(!look.has_perch());
        assert_eq!(look.side_wants().perch, [false, false]);
    }

    /// Défaut 2 : cachée en chemin, elle ne veut plus d'avance le côté de sa destination.
    #[test]
    fn hidden_on_her_way_she_no_longer_wants_the_side_of_where_she_was_going() {
        let mut look = two_sided();
        let mut c = capri(&look);
        entered(&mut look, &mut c, 100);
        assert_eq!(look.aspect(), Aspect::Ordinary);
        assert!(look.travel(&mut c, 100, Way::Glitch));
        look.head_for(2600.0, c.bounds());
        assert_eq!(look.side_wants().perch, [true, true], "en chemin : là-bas d'avance");
        look.vanish(&mut c, 101);
        assert_eq!(look.side_wants().perch, [true, false], "cachée : le sien seulement");
        for frame in 102..200 {
            at(&mut look, &mut c, frame, false, false);
            assert_eq!(look.side_wants().perch, [true, false], "image {frame}");
        }
    }

    /// Défaut 3 : tournée debout, lancée, sa planche en l'air (de vie, un seul côté) penche autour de
    /// sa hanche ordinaire : son corps a ses silhouettes ordinaires.
    #[test]
    fn turned_her_life_drawings_lean_around_her_ordinary_hip() {
        let mut wardrobe = wardrobe(true, true, true);
        wardrobe.moves.dangle = Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT));
        let mut look = Look::new(wardrobe, HEIGHT);
        look.set_stands_turned(true);
        look.offer_turned(Turns { stand: true, perch: false, lie: false });
        look.dress_stand_turned(Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)));
        let mut c = capri(&look);
        c.set_at(Vec2::new(2500.0, 1500.0));
        look.enter(&mut c, 0);
        let stood = at(&mut look, &mut c, 60, false, false);
        assert_eq!((look.aspect(), stood.aspect), (Aspect::Turned, Aspect::Turned));
        assert_eq!(c.build(), look.builds[1]);
        // prise, lancée : sa planche en l'air, autour de sa hanche ordinaire
        c.grab(Vec2::new(2500.0, 1300.0), 1.0);
        at(&mut look, &mut c, 61, false, false);
        c.drag_to(Vec2::new(2000.0, 1250.0), 1.05);
        c.release(1.06);
        c.step(1.0 / 24.0, 62);
        look.update(&mut c, 62, false, false);
        let flying = look.picture(&c);
        assert!(
            matches!(flying.drawing, Drawing::Life(cell) if cell.strip == life::Strip::Dangle),
            "{flying:?}"
        );
        assert_eq!(c.build(), look.builds[0], "ses silhouettes ordinaires");
        assert_eq!(look.build(), look.builds[0]);
        assert_ne!(look.builds[0].hip, look.builds[1].hip);
    }

    /// Décision A : debout, elle ne se tourne pas (`STANDS_TURNED`, `false`) : debout toujours de son
    /// côté ordinaire, ses planches debout tournées jamais voulues, aucune bascule pour parler, venue
    /// près du curseur de son côté ordinaire ; assise, elle se tourne vers l'intérieur de l'écran.
    #[test]
    fn standing_she_does_not_turn_unless_told_to() {
        const { assert!(!STANDS_TURNED) };
        let mut look = two_sided();
        look.set_stands_turned(STANDS_TURNED);
        assert!(!look.stands_turned());
        assert_eq!(look.side_wants().stand, [true, false], "jamais chargées");
        let mut c = capri(&look);
        c.set_at(Vec2::new(2500.0, 1500.0));
        look.enter(&mut c, 0);
        for frame in 0..80 {
            let picture = at(&mut look, &mut c, frame, frame > 60, false);
            assert_eq!(picture.aspect, Aspect::Ordinary, "image {frame}");
        }
        assert_eq!(look.aspect(), Aspect::Ordinary);
        assert_eq!(look.take_side_change(), None, "aucune bascule pour parler");
        // assise à droite : tournée ; prise : debout de son côté ordinaire, sans bascule en parlant
        land_at(&mut look, &mut c, 100, RIGHT_SPOT, RIGHT_EDGE);
        assert_eq!(look.aspect(), Aspect::Turned);
        let sat = at(&mut look, &mut c, 200, true, false);
        assert_eq!(sat.aspect, Aspect::Turned);
        c.grab(Vec2::new(2400.0, 1100.0), 0.0);
        let held = at(&mut look, &mut c, 201, true, false);
        assert_eq!(held.aspect, Aspect::Ordinary);
        let _ = look.take_side_change();
        // lâchée debout : son côté ordinaire
        c.release(0.5);
        at(&mut look, &mut c, 202, false, false);
        assert_eq!(look.aspect(), Aspect::Ordinary);
        // venue près du curseur, à sa droite : de son côté ordinaire
        assert!(look.travel(&mut c, 300, Way::Glitch));
        let mut frame = 300;
        while !look.is_between() {
            frame += 1;
            at(&mut look, &mut c, frame, false, false);
        }
        c.set_at(Vec2::new(900.0, 1500.0));
        look.look_toward(700.0);
        look.arrive(&mut c, frame);
        assert_eq!(look.aspect(), Aspect::Ordinary);
    }

    /// Décision C : sur un bord, ce qu'il lui faut est celui du côté qu'elle y prendra : à gauche de
    /// l'écran, son côté ordinaire (69 pixels de planche à gauche de son point posé), à droite son côté
    /// tourné ; la bande morte va au côté qu'elle a.
    #[test]
    fn on_a_ledge_she_needs_the_room_of_the_side_she_will_take_there() {
        let mut look = two_sided();
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let (ordinary, turned) = (seated_stature(HEIGHT), seated_stature_on(HEIGHT, Aspect::Turned));
        assert_eq!(look.stature_at(10.0, screen), ordinary);
        assert_eq!(look.stature_at(3014.0, screen), turned);
        let k = stand::perch_scale(HEIGHT);
        assert!(
            (ordinary.reach.left - 69.0 * k).abs() < 1e-3 && (turned.reach.right - 71.0 * k).abs() < 1e-3
        );
        // ses parts de l'écran : la bande morte à son côté
        let regions = look.seated_regions(screen);
        assert_eq!(regions.len(), 2);
        assert_eq!((regions[0].0, regions[1].0), (ordinary, turned));
        assert!(regions[0].2 >= 1512.0 + 151.2 - 1e-3 && regions[1].1 > regions[0].2, "{regions:?}");
        look.aspect = Aspect::Turned;
        let regions = look.seated_regions(screen);
        assert!(regions[1].1 <= 1512.0 - 151.2 + 1e-3 && regions[0].2 < regions[1].1, "{regions:?}");
        // sans son côté tourné assis : une seule part, tout l'écran
        assert_eq!(dressed(true, true).seated_regions(screen).len(), 1);
        // un bord tout contre le bord gauche de l'écran : elle s'y assoit à 69 pixels de planche de lui,
        // pas à 117 (ce qu'il faudrait à son côté tourné)
        let seen =
            [crate::perch::Seen { id: 3, rect: Rect::new(Vec2::new(0.0, 900.0), Vec2::new(1200.0, 800.0)) }];
        let benches = crate::roam::benches_by_side(&seen, screen, &look.seated_regions(screen));
        let first = benches.iter().map(|bench| bench.lo).fold(f32::MAX, f32::min);
        assert!((first - ordinary.reach.left).abs() < 2.0, "{benches:?}");
        // de même tout contre le bord droit, de son côté tourné
        let seen = [crate::perch::Seen {
            id: 4,
            rect: Rect::new(Vec2::new(1824.0, 900.0), Vec2::new(1200.0, 800.0)),
        }];
        let benches = crate::roam::benches_by_side(&seen, screen, &look.seated_regions(screen));
        let last = benches.iter().map(|bench| bench.hi).fold(f32::MIN, f32::max);
        assert!((3024.0 - last - turned.reach.right).abs() < 2.0, "{benches:?}");
    }
}
