//! Cœur de Capri : tout ce qui ne dépend ni du système, ni du GPU.
//!
//! Unités : pixels physiques de la fenêtre overlay, origine en haut à gauche, y vers le bas.
//! Temps : la base est l'image d'animation à 24 i/s ; chaque dessin est tenu un nombre entier
//! d'images, sans interpolation, comme en anime : une image pour ses boucles de 60 dessins (24
//! dessins par seconde, `sheets::LOOP_HOLD`), « en deux » (12 par seconde) pour la plupart du reste.
//!
//! [`form`] décrit un formulaire de réglages (rubriques, lignes, événements) sans rien savoir de
//! l'écran : le modèle des réglages le produit, la fenêtre de `capri-platform` l'affiche.
//! [`sound`] décrit de même comment dire une phrase (voix, hauteur, débit, traitements du son)
//! sans rien savoir du système : `capri-chat` la compose, la voix de `capri-platform` l'applique.
//! [`perch`] décide où elle se pose sur les fenêtres des autres apps, d'après leurs seuls
//! rectangles, que la liste des fenêtres de `capri-platform` lui décrit. [`sheets`] décrit les
//! planches de ses poses assise et debout (cases, dessins, où passe le bord de la fenêtre), et
//! [`look`] dit lequel montrer à chaque image, où, et ce qui l'attrape. [`music`] décide,
//! d'après l'état que les lecteurs connus ont annoncé, si de la musique joue. [`roam`] décide
//! quand elle change d'elle-même de place, et où elle va : un bord, sinon derrière le côté d'une
//! fenêtre, où elle guette, sinon debout en bas de l'écran, d'après une horloge passée en
//! paramètre et un hasard à graine. [`summon`] dit où elle se tient quand Claude Code attend
//! l'utilisateur (à côté du curseur) et combien de temps ; [`roam`] l'y emmène et l'y retient.
//! [`intro`] tient la liste de ses intros du lancement et les tire au sort ; pour une intro en
//! images, quelle image montrer à chaque image, où (tout l'écran), quand elle est finie et ce qui
//! la coupe (`capri-app` décode ses images une à une) ; pour une intro qu'elle joue elle-même
//! ([`intro::act`]), ce que font son corps et son dessin, que [`look`] joue.
//! [`bubble`] décrit la bulle où l'on répond à Claude Code, dit où elle se pose et quand un clic y
//! compte.
//! [`caress`] reconnaît une caresse (le curseur en va-et-vient sur ses cheveux, sans bouton) ;
//! [`look`] dit où sont ses cheveux et ce qu'elle en fait.
//! [`pace`] dit quand la boucle se réveille : ses dessins restent à 24 i/s, mais sa position suit
//! le curseur ou sa fenêtre à la cadence de l'écran.
//! [`scale`] dit sa taille, choisie par l'utilisateur : une échelle rapportée à sa hauteur debout,
//! que tous ses dessins partagent.
//! [`login`] dit le texte de son inscription à l'ouverture de session (un agent de lancement de
//! macOS) et reconnaît la nôtre : `capri-platform` l'écrit et la retire.
//! [`journal`] décide quand son journal passe au fichier suivant et rogne une ligne trop longue :
//! deux fichiers au plus, chacun borné ; `capri-app` les écrit.
//! [`bundle`] dit ce qu'une mise à jour remplace dans son app, lit son `Info.plist` et nomme ce
//! qu'elle fabrique à côté ; [`codesign`] lit ce que disent `codesign` et `security`, et choisit
//! avec quoi signer la nouvelle app, comme l'installée : `capri-platform` les appelle.
//! [`images`] lit la liste des images (`tools/images.list`) : d'où chacune vient, à quelle
//! révision, sa taille et son empreinte, et laquelle l'app lit.
//! [`setup`] dit, pour l'installeur de Windows, où va chaque fichier de l'installation, sa marque,
//! les noms de ce qu'il fabrique à côté et la reconnaissance d'un reste.

pub mod anim;
pub mod banner;
pub mod body;
pub mod bubble;
pub mod bundle;
pub mod caress;
pub mod codesign;
pub mod form;
pub mod geom;
pub mod images;
pub mod input;
pub mod intro;
pub mod journal;
pub mod login;
pub mod look;
pub mod mask;
pub mod music;
pub mod pace;
pub mod perch;
pub mod roam;
pub mod scale;
pub mod setup;
pub mod sheets;
pub mod sound;
pub mod speech;
pub mod summon;

pub use anim::{FRAME_RATE, Sheet, frame_at};
pub use banner::{Banner, BannerPose, place_banner, place_input};
pub use body::{Capri, Pose, Stance};
pub use geom::{Rect, Vec2};
pub use input::{Button, Press, interpret_press};
pub use mask::AlphaMask;
pub use scale::Scale;
pub use speech::{Speech, SpeechView};
