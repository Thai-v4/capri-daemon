# Capri

> **Capri est une compagne de bureau** : un petit personnage animé qui flotte sur ton écran, s'assoit
> sur le bord de tes fenêtres, vit sa vie, et réagit à ce que fait [Claude Code](https://code.claude.com)
> pendant que tu travailles. Elle s'inspire de Capri, la construct de *Cyberpunk: Edgerunners*
> saison 2. **Projet de fan, non officiel et non commercial** : voir [Crédits et droits](#crédits-et-droits).

## À quoi ça sert

Capri ne fait pas ton travail à ta place : elle le rend plus vivant, et un peu plus lisible.

- **Elle te tient compagnie.** Elle flotte sur ton bureau, tu peux l'attraper, la lancer ou la
  caresser ; elle s'assoit sur tes fenêtres, s'allonge, s'endort, se téléporte dans un glitch, et
  ne prend jamais le focus de l'app dans laquelle tu travailles.
- **Elle te dit ce que fait Claude Code.** Quand une session Claude Code travaille, un petit bandeau
  apparaît au-dessus d'elle (« Claude lit main.rs », « Claude a fini »), passe au rouge quand
  Claude attend quelque chose de toi, et elle vient près de ton curseur quand une question reste
  sans réponse. Tu peux ainsi laisser Claude travailler dans une autre fenêtre, sans la quitter
  des yeux. Sur macOS, si tu l'actives, tu peux aussi [lui répondre depuis
  Capri](#répondre-à-claude-depuis-capri).
- **Tu peux lui parler** (macOS) : au clavier ou au micro, avec le modèle de ton choix (en local
  avec Ollama ou LM Studio, ou chez un fournisseur avec ta propre clé d'API), et elle peut te
  répondre à voix haute.
- **Elle respecte ta vie privée.** Aucune télémétrie. Rien ne part sur le réseau sans geste de ta
  part, à une seule exception : elle regarde une fois par jour s'il existe une nouvelle version
  (case décochable). Le bandeau ne montre jamais le texte de tes prompts, de tes fichiers ni la
  sortie de tes commandes. Elle ne lit les questions de Claude, ou une commande au-delà d'un
  résumé d'une ligne, que si tu actives « Répondre à Claude depuis Capri », éteint par défaut.

Elle est écrite en Rust, 100 % native, pour **macOS** (cible principale, Apple Silicon) et
**Windows**. Sous Windows, ce qui marche aujourd'hui est détaillé dans
[Installer sous Windows](#installer-sous-windows) : elle y a surtout été testée dans la CI, jamais
sur un vrai PC.

## L'installer

Les images de Capri ne sont pas à ce projet et **ne sont pas dans le dépôt** : chacun les
télécharge pour soi, depuis leurs dépôts d'origine, avec une vérification de leur empreinte
(voir [Crédits et droits](#crédits-et-droits)).

**Windows** : télécharge `capri-setup-windows-x86_64.exe` sur la
[page des versions](https://github.com/Thai-v4/capri-daemon/releases/latest) et lance-le. Il
installe Capri pour toi seul, sans droits d'administrateur, télécharge les images, et ajoute
« Capri » au menu Démarrer. Le même installeur sert à la mettre à jour, la réparer ou la
désinstaller. Les programmes ne sont pas signés : Windows affichera sans doute un avertissement
(SmartScreen). Lis d'abord [Installer sous Windows](#installer-sous-windows), qui dit ce qu'on
attend de toi et ce qui n'a pas encore été vu sur un vrai PC.

**macOS** : il n'y a pas d'app toute faite à télécharger (elle contiendrait les images, qui ne se
distribuent pas) ; tu la fabriques sur ta machine, avec [Rust](https://rustup.rs) :

```bash
xcode-select --install          # si ce n'est pas déjà fait
./tools/fetch-assets.sh         # télécharge et vérifie les images
./tools/install-macos.sh        # fabrique, signe et installe /Applications/Capri.app
open /Applications/Capri.app
```

Le détail (signature, micro, ouverture de session) est dans
[Installer et lancer](#installer-et-lancer).

**La mettre à jour.** Capri regarde d'elle-même, une fois par jour, s'il existe une version plus
récente, et te le dit ; elle n'installe jamais rien sans que tu le demandes
([Savoir qu'une version existe](#savoir-quune-version-existe)). Sur macOS, la ligne « Installer la
version … » de son menu la met à jour, puis « Redémarrer pour passer à la … » ; quand une version
change ce que contient l'app, il faut relancer `./tools/install-macos.sh`
([Installer une version, sur un geste](#installer-une-version-sur-un-geste)). Sous Windows, relance
l'installeur.

**La brancher à Claude Code**, pour le bandeau : « Brancher Claude Code » dans son menu, ou
`./target/release/capri hook install` depuis un terminal ([Jalon 2](#jalon-2--elle-te-dit-ce-que-fait-claude-code)).

La suite de ce document est la documentation détaillée, jalon par jalon : ce qu'elle fait, comment
elle est construite, ce qui a été vérifié et ce qui ne l'a pas été, et comment développer et publier
une version.

## Jalon 1 : ce qu'elle fait

- Elle flotte en bas à droite de l'écran, animée façon anime : la boucle dessinée par l'artiste du
  projet [Capri](https://github.com/lachydotmcg/capri-desktop) (voir
  [plus bas](#ses-dessins--debout-assise-et-sur-ta-musique)), montrée en entier (ses 60 dessins,
  24 par seconde), et un flottement en poses clés. Sans ces planches, son dessin d'avant : un trait qui
  « bout » à chaque dessin, une copie violette mal repérée.
- La souris traverse la fenêtre partout, sauf sur elle, au pixel près.
- **Attrape-la** au clic gauche pour la déplacer. **Lâche-la** doucement et elle reste là ;
  **lance-la** et elle file, ralentit et rebondit sur les bords de l'écran. Depuis « Lui donner
  vie », un clic bref (relâché vite et sans la bouger) ne l'attrape plus : il la fait sourire.
- **Clic droit sur elle** (ou Ctrl + clic sur macOS), ou son icône dans la barre des menus
  (macOS) ou la zone de notification (Windows) : la cacher ou quitter.
- **⌃⌥C** (Ctrl+Alt+C) la cache ou la fait revenir, depuis n'importe quelle app.
- Sur macOS : elle est sur tous les bureaux, au-dessus des apps en plein écran, sans icône dans
  le Dock, et la toucher ne prend jamais le clavier à l'app en cours.

## Jalon 2 : elle te dit ce que fait Claude Code

Un bandeau apparaît au-dessus d'elle quand une session [Claude Code](https://code.claude.com)
travaille : « Claude lit main.rs », « Claude lance : Run the test suite », puis « Claude a fini ».
Il passe au **rouge** quand Claude attend quelque chose de toi (une permission, une réponse), et se
tait dès qu'il n'y a plus rien à dire.

```bash
cargo build --release                      # construit capri et capri-hook
./target/release/capri hook install        # branche Claude Code (--dry-run pour simuler)
./target/release/capri hook status         # où en sont le branchement, le miroir et le style
./target/release/capri hook uninstall      # le débranche
```

`capri hook install` rebranche sur le binaire d'où il est lancé, à la place de l'ancien
branchement. `capri hook install --if-plugged` fait de même, mais seulement si Capri est déjà
branchée (sinon il n'écrit rien) : c'est ce que lance `tools/install-macos.sh` pour que le hook
suive l'app installée.

Le menu de Capri propose la même bascule (« Brancher / Débrancher Claude Code »), et sa fenêtre
de réglages aussi (rubrique « Claude Code »). Les sessions déjà ouvertes prennent le changement en
compte toutes seules ; `/hooks` dans Claude Code liste les entrées `capri-hook`.

- **Aucun modèle n'est appelé, aucune clé n'est nécessaire** : tout vient des
  [hooks](https://code.claude.com/docs/en/hooks) de Claude Code, quel que soit ton abonnement.
- **Rien ne sort de ta machine** : le hook parle à Capri par une socket locale réservée à ton
  utilisateur. Il ne transmet ni tes prompts, ni le contenu de tes fichiers, ni la sortie de tes
  commandes, ni les questions de Claude : seulement le nom de l'outil et un résumé d'une ligne, 200
  caractères au plus (le nom d'un fichier, la description d'une commande ou, si Claude n'en a pas
  donné, son début ; ce qu'il cherche, l'adresse qu'il lit). Deux exceptions, éteintes tant que tu
  ne les actives pas : le miroir, qui transmet la ligne que Claude écrit pour Capri, et rien d'autre de sa réponse
  ([plus bas](#capri-dans-claude-code)) ; et [répondre depuis Capri](#répondre-à-claude-depuis-capri),
  qui transmet la commande ou la question entière, pour te la montrer.
- **Ton `settings.json` est respecté** : Capri ajoute ses propres groupes après les hooks
  existants, sans en modifier aucun, après une sauvegarde datée à côté du fichier. Elle refuse
  d'y toucher si elle ne sait pas le réécrire à l'identique, et le débranchement le rend tel
  qu'il était, à l'octet près.
- **Claude Code n'est jamais gêné** : les hooks sont asynchrones, `capri-hook` répond en quelques
  millisecondes, et si Capri est fermée (ou le binaire absent) il ne se passe rien. Un seul est
  attendu, celui qui sert à répondre depuis Capri, et la demande s'affiche dans Claude en même
  temps.

Limites connues, qui viennent de ce que Claude Code signale ou non :

- après une **interruption** (Échap), Claude Code n'envoie aucun événement : le bandeau garde son
  dernier texte jusqu'au prochain prompt, ou se tait au bout de deux minutes sans nouvelles
  (dix si une commande était en cours) ;
- une **permission accordée** n'est pas signalée : « Claude attend ton accord » reste affiché
  jusqu'à la fin de l'outil en question ;
- dans un dossier que tu n'as pas encore approuvé, Claude Code retient tous les hooks.

### Répondre à Claude depuis Capri

**Éteint par défaut**, sur macOS seulement : « Réglages… », rubrique « Claude Code », « Répondre à
Claude depuis Capri ». Écrit, essayé puis gardé le 26 décembre 2026.

Quand Claude te demande une autorisation ou te pose une question, une bulle s'ouvre près de Capri :

- **une autorisation** : le projet, l'outil, la commande entière et tout ce que l'outil recevra
  d'autre, puis « Refuser » et « Autoriser » ;
- **une question** : ses choix, à cliquer ; à plusieurs réponses, ou à plusieurs questions, tu
  coches puis « Envoyer ». Pour répondre avec tes mots, « Répondre dans la session » ramène l'app
  où elle tourne ;
- **plusieurs demandes** : une à la fois, la plus ancienne d'abord, avec le nombre qui attend.

**Un refus arrête Claude**, qui attend la suite, exactement comme « No » dans le terminal.

La demande **reste aussi dans Claude** : tu réponds où tu veux, la première réponse l'emporte, et la
bulle se ferme quand tu as répondu là-bas. Capri fermée, cachée ou sans réponse : rien ne change dans
Claude.

**Ce qui est lu, seulement si tu l'actives.** Pour l'afficher, Capri lit ce qu'elle ne lit jamais
sinon : la commande entière (ou tout ce que l'outil recevra), les questions et leurs choix, et le
dossier du projet. Tout reste sur ton Mac ; rien n'est gardé une fois répondu, ni écrit dans son journal (qui dit seulement « une
demande autorisée depuis Capri »), ni envoyé à son cerveau ou à sa voix.

**Un clic ici peut lancer une commande sur ton Mac.** Donc :

- rien n'est accepté sans un clic volontaire : la bulle ne se pose jamais sous la souris ni tout
  près, et ses boutons ne répondent qu'après une seconde passée sous tes yeux. Cette seconde est
  recomptée, et la commande à relire, à chaque nouvelle demande, chaque fois qu'elle bouge, et quand
  l'écran se rallume ou se déverrouille. Un clic fait avant ne compte pas, même si ton Mac ramait et
  ne le traite qu'après ;
- la commande n'est jamais coupée. Trop longue, il faut la faire défiler jusqu'au bout avant de
  pouvoir autoriser ;
- deux commandes différentes ne se ressemblent jamais. Chaque espace est un point pâle, une ligne que
  la bulle a dû couper commence par « ↪ », et les retours à la ligne, les caractères invisibles ou qui
  changent le sens de lecture sont montrés en orange. Un caractère qui pourrait passer pour un autre
  (un « а » cyrillique, un tiret demi-cadratin, un guillemet courbe) porte son numéro. Seuls quatre
  signes de typographie s'en passent, à leur place ordinaire, en orange et soulignés : « ’ » entre deux
  lettres, « — » entre deux espaces, « … » et « → ». Pour l'outil PowerShell, qui lit certains d'entre
  eux comme des guillemets ou des tirets, tous gardent leur numéro ;
- la réponse vaut pour cette demande seulement. Pas de « Toujours autoriser » ;
- ce que tes règles ou d'autres hooks bloquent n'arrive jamais jusqu'à elle ;
- au moindre doute, la demande est laissée à Claude.

**Au clavier** : la bulle ne prend jamais le clavier d'elle-même. ⌃⌥R le lui donne, Tab va d'un
bouton à l'autre, Espace appuie, Échap referme (la demande reste dans Claude). Entrée ne fait rien.
Pour VoiceOver, un caractère trompeur est dit avec son numéro, chaque bouton a un nom, un choix s'annonce coché ou non, et « Autoriser » éteint tant
que tout n'est pas lu (vérifié auprès de l'accessibilité du système ; pas encore essayé avec
VoiceOver lui-même).

Ce qui reste dans Claude, sans bulle : les demandes d'un **sous-agent** (Claude ne les affiche pas
tant qu'un hook attend : la bulle les ferait disparaître au lieu de les doubler), l'accord sur un
plan, une question dont un choix a un aperçu ou autre chose que la bulle ne montre pas, et ce qui est
trop long pour s'y lire en entier (plus de 2 000 lignes de la bulle pour une commande ou un fichier, 60
pour une question ou un choix, 256 Kio en tout, ou plus que la hauteur de l'écran). Si la bulle ne peut pas
démarrer (une autre Capri est déjà ouverte), les réglages le disent.

**Qui peut répondre ?** Le canal est une socket réservée à ton utilisateur : un autre compte du Mac n'y
a pas accès. Chaque côté regarde aussi quel programme est en face, `capri` ou le `capri-hook` rangé à
côté d'elle. Cela évite les erreurs et les imitations simples, **mais n'arrête pas un programme
malveillant déjà lancé sous ton compte** : il peut se faire passer pour Capri et répondre à ta place.
Il pourrait de toute façon lancer la commande lui-même ou modifier tes réglages Claude Code. De même,
une app à qui tu as donné l'Accessibilité peut cliquer à ta place, ici comme partout.

Limites connues :

- Capri apprend que Claude attend, et que tu y as répondu, par un petit fichier que Claude Code tient
  pour chaque session (`~/.claude/sessions/`) et qu'il ne documente pas : s'il change de forme, la
  bulle ne s'ouvrira plus, et tu répondras dans Claude ;
- deux demandes affichées à la fois dans la même session : si tu réponds à l'une dans Claude, sa
  bulle peut rester jusqu'à la suivante ; y cliquer ne fait alors rien ;
- dans une question et ses choix, qui sont des phrases, deux lettres qui se ressemblent (un « а »
  cyrillique, un « a » latin) ne sont pas signalées ; dans une commande, si ;
- un écran débranché et un second écran n'ont pas été essayés. L'écran verrouillé et la veille du Mac
  l'ont été à la main le 26 décembre 2026 : cliquer dès le retour n'a rien autorisé ;
- « Voir la session » ramène l'app, pas l'onglet précis.

Pour la regarder en images sans l'ouvrir (binaire de débogage) : `capri answers shots <dossier>`.

## Jalon 3 : elle s'assoit sur tes fenêtres

**Lâche-la doucement**, debout, les pieds près du haut d'une fenêtre (à moins de 45 points au-dessus
ou en dessous de son bord) : elle apparaît sur le bord et **s'y assoit** : le bord passe sous ses
cuisses, ses jambes pendent devant la fenêtre, sa main s'y tient (voir
[ses dessins](#ses-dessins--debout-assise-et-sur-ta-musique)). Sans ses planches assises, elle s'y
tient debout, comme avant : elle s'écrase un instant sur ses pieds, rebondit, puis reste immobile.
**Lance-la** : là où elle s'arrête, c'est la même règle. Posée, elle **suit la fenêtre** quand tu la déplaces ou la
redimensionnes, à la même place le long du bord (tirée par un seul côté, la fenêtre ne l'emmène pas :
le bord sous ses pieds n'a pas bougé), sans quitter le bord ni l'écran, à chaque rafraîchissement de
l'écran (120 fois par seconde sur un écran ProMotion, 60 sur la plupart des autres ; de même quand
on la tient ou qu'elle vole). Ses dessins, eux, restent des poses tenues à 24 images par seconde :
seule sa position suit l'écran. Elle **s'efface du bord**, là où elle était (en une seconde), puis
**se remet à flotter**, debout, avec un petit étirement, quand :

- sa fenêtre n'est plus à l'écran (fermée, réduite dans le Dock, app masquée, autre bureau) ;
- une autre fenêtre passe devant le morceau de bord où elle est assise ;
- le bord sort de l'écran, ou ne lui laisse plus la place (plein écran) ;
- tu décoches « S'asseoir sur les fenêtres ».

**Attrape-la** : elle se lève tout de suite, sans s'effacer, tenue par le même endroit d'elle (ses
cheveux, ses pieds…) ; avec sa planche « tenue en l'air » (voir « Elle bouge et réagit »), elle
pend par une mèche de ses cheveux, placée sous le curseur. Debout, elle reprend sa place à l'écran : si le bord est trop près du haut
de l'écran pour qu'elle y tienne debout, elle réapparaît un peu plus bas, devant la fenêtre.

Ne comptent que les fenêtres d'app ordinaires (ni menus, ni Dock, ni panneaux flottants), à
l'écran, opaques, d'au moins 90 × 45 points, sur son écran (celui qui porte la barre des menus), et
pas les siennes ; et seulement les parties visibles de leurs bords : une fenêtre devant cache le
bord de celle de derrière.

**Ce qu'elle lit, et ce qu'elle ne lit jamais.** Aucune permission : ni Accessibilité, ni
Enregistrement de l'écran. Sur macOS, elle lit la liste des fenêtres de CoreGraphics
(`CGWindowListCopyWindowInfo`), et de chaque fenêtre seulement son numéro, son rectangle, sa couche,
son opacité, et si elle est à Capri. **Jamais le titre d'une fenêtre ni le nom d'une app** : ni lus,
ni gardés, ni écrits dans le journal, qui ne dit que des nombres. Elle ne garde que des numéros de
fenêtre, des rectangles et leur ordre, le temps de décider.

**Ce que ça coûte.** La liste n'est lue que quand elle sert : une fois quand elle s'arrête ; posée,
4 fois par seconde quand rien ne bouge ; à chaque rafraîchissement de l'écran pendant que sa fenêtre
bouge ou qu'un bouton de la souris est enfoncé, et encore une demi-seconde après ; et, depuis
qu'elle vit sa vie, une fois chaque fois qu'elle choisit où aller (toutes les quelques minutes).
Jamais quand elle est cachée, tenue ou en vol, ni quand c'est désactivé. Au repos, la boucle de
l'app se réveille
60 fois par seconde, comme avant ; pressée, c'est l'écran qui la réveille (sur macOS 14 et suivants,
un `CADisplayLink`, en pause le reste du temps). Elle ne se redessine que quand sa pose ou sa
position change. Mesuré le 11 novembre 2026 sur un MacBook Pro M5 Pro (écran à 120 Hz), processeur
de tout le processus, version optimisée, par la répétition `CAPRI_PERCH_REHEARSAL` (plus bas) :

| moment | processeur (% d'un cœur) | lectures par seconde | images par seconde |
| ------ | ------------------------ | -------------------- | ------------------ |
| elle flotte | 2,3 à 2,7 | 0 | 12 |
| posée, rien ne bouge | 2,1 à 2,7 | 4 à 5 | 12 |
| posée, un bouton de la souris enfoncé, la fenêtre immobile | 5,2 à 5,3 | 120 | 12 |
| posée, sa fenêtre déplacée | 12,4 à 14,3 | 115 à 119 | 100 à 108 |
| *avant ce réglage*, sa fenêtre déplacée | 4,7 (une mesure) | 24 | 24 |

Ces mesures datent d'avant ses planches (son dessin d'avant). Avec elles, flottante au repos :
2,3 % d'un cœur (0,35 s de processeur en 15 s, version optimisée, mesuré le 11 novembre 2026 ;
2,3 % aussi avec son dessin d'avant, mesuré de même). Posée, et pendant qu'on déplace sa fenêtre,
pas remesuré avec ses planches : elle dessinait alors 12 dessins par seconde au repos, une seule
case (deux quand elle parle debout), sans trait qui bout ni copie violette. Depuis le 30 novembre
2026, ses boucles montrent leurs 60 dessins, 24 par seconde : flottante au repos, environ 5 %
d'un cœur contre 2,6 % juste avant (mesuré le 30 novembre 2026, écran allumé, deux passages de
chaque : 4,8 et 5,3 % après, 2,3 et 2,9 % avant).

Posée au repos, elle ne coûte donc rien de plus que flottante. Pendant un déplacement, chaque image
coûte : c'est le prix de 100 positions par seconde au lieu de 24, et seulement le temps du
déplacement (une demi-seconde après son arrêt, elle revient au repos). Une lecture de la liste prend
0,16 ms au repos ; pendant qu'une fenêtre bouge, elle prend 3,5 ms (médiane), mais seulement
0,15 ms de processeur : le reste est l'attente de la réponse du serveur de fenêtres.

**Son retard sur la fenêtre.** Elle n'est pas collée à sa fenêtre : elle la suit avec environ une
image de retard. CoreGraphics donne la position d'une fenêtre après coup : déplacée par programme,
la liste la montre 6,4 à 6,9 ms plus tard (médiane ; une fois sur vingt seulement tout de suite).
La position qu'elle dessine a environ 7 ms quand l'image part (8 ms pour 90 % des images), puis
l'écran la montre au rafraîchissement suivant (jusqu'à 8,3 ms de plus, que rien ne mesure ici).
Pour une fenêtre qui file jusqu'à 785 points par seconde, l'écart entre elle et la fenêtre est de
4 points en médiane, de moins de 7 points neuf fois sur dix (avant ce réglage : 12 points en
médiane, jusqu'à 29 neuf fois sur dix, et elle avançait par sauts). Lire la position plus tard
n'y changerait rien : elle est déjà lue juste avant de dessiner (0,3 ms entre la lecture et l'image
envoyée) ; le retard est dans CoreGraphics et dans l'écran. Ces chiffres viennent d'une fenêtre
déplacée par programme : une fenêtre tirée à la main n'a pas été mesurée.

**Le désactiver** : décoche « S'asseoir sur les fenêtres » dans son menu (clic droit sur elle, ou son
icône dans la barre des menus). C'est retenu d'un lancement à l'autre (`perch.json`, dans son
dossier) ; activé par défaut.

**Sa taille.** Plus petite, elle se pose sur bien plus de fenêtres (il lui faut, assise, la place
de sa tête au-dessus d'un bord). Dans son menu (clic droit sur elle, ou son icône ; macOS et Windows),
« Taille : 100 % » ouvre « Plus grande », « Plus petite » et « Taille d'origine » : par crans de
10 %, de **40 %** (120 points de haut) à **140 %** (420 points). Plus finement, d'un geste sur
elle : la molette, ou deux doigts sur le pavé tactile, **avec ⌥ tenue** sur macOS (**Ctrl** sous
Windows), par crans de 2 %. Sans la touche, faire défiler sur elle ne fait rien, comme avant, et la
page sous elle ne peut pas la changer de taille : la fenêtre ne reçoit la molette que quand le
curseur est sur elle, et l'élan qui suit un geste sur le pavé tactile ne compte pas. Pas pendant
qu'on la tient.

- elle change tout de suite : ses pieds restent au même endroit, elle reste entière à l'écran, son
  bandeau et sa bulle se replacent ; posée, elle reste sur son bord si la place au-dessus lui
  suffit, sinon elle repart flotter ;
- c'est retenu d'un lancement à l'autre, dans `size.json` de son dossier (`{ "scale": 0.8 }`, rien
  d'autre), au plus tard une demi-seconde après le dernier cran de molette ; un fichier illisible
  donne la taille d'origine, avec une ligne dans le journal, et n'est pas réécrit tant qu'on ne
  change pas sa taille ;
- **agrandie, elle est floue** : sa silhouette debout fait 347 pixels de haut dans ses planches.
  Sur un écran Retina, elle est déjà agrandie 1,73 fois à la taille d'origine (1,44 fois assise),
  2,42 fois à 140 % (2,02 fois assise) : ses bords sont un peu doux à 100 %, nettement à 140 %. La
  borne haute (140 %) avait été choisie pour son dessin d'avant (220 × 420 pixels, agrandi 2 fois
  à 140 %) ; elle n'a pas changé. Réduite, elle reste nette ; très réduite, son trait fin peut
  scintiller (les planches n'ont qu'une seule résolution, sans mipmaps) ;
- la taille est une échelle rapportée à sa hauteur debout (`capri_core::scale`), pas des
  dimensions : 100 % = 300 points pour sa silhouette debout, des cheveux à la pointe du pied (pas
  pour la case de la planche, qui a de la marge), et sa pose assise est à la même échelle.

Limites connues :

- assise, il lui faut au-dessus du bord la place de sa tête (171 points à la taille d'origine, 68 à
  la plus petite, 239 à la plus grande), en dessous celle de ses jambes (82 points à la taille
  d'origine), et un morceau de bord visible d'environ 48 points de part et d'autre de ses pieds
  pour sa main et son genou. Une
  fenêtre agrandie, ou dont le haut est près de la barre des menus, ne peut pas la porter. Sans ses
  planches assises, debout, il lui faut toute sa hauteur (300 points à la taille d'origine) ;
- elle vit sur l'écran qui porte la barre des menus : les fenêtres d'un autre écran ne comptent pas,
  et elle repart quand sa fenêtre quitte son écran ;
- une fenêtre fermée, réduite ou passée devant elle au clavier se remarque au plus tard un quart de
  seconde après ; une fenêtre déplacée à la souris, elle la suit à chaque rafraîchissement de
  l'écran, avec environ une image de retard (voir plus haut) ; une fenêtre déplacée sans la souris
  (un raccourci, un gestionnaire de fenêtres), elle ne la voit partir qu'à sa lecture suivante, un
  quart de seconde au plus, puis la suit de même ;
- sur macOS avant la version 14, pas de `CADisplayLink` de vue : un minuteur réglé sur la fréquence
  de l'écran le remplace (non essayé) ;
- une fenêtre que le système dit opaque mais qui est transparente par endroits compte comme pleine ;
- Windows : écrit et compilé, jamais exécuté (voir plus bas). La fréquence de l'écran y vient de
  winit (`EnumDisplaySettingsExW`), les pas pressés d'un minuteur à cette fréquence (winit prend un
  minuteur à haute résolution), et la présentation (`Fifo`) se cale sur l'écran ; Linux : elle
  flotte comme avant.

### Ses dessins : debout, assise, et sur ta musique

Debout comme assise, elle a les dessins de l'artiste du projet
[Capri](https://github.com/lachydotmcg/capri-desktop) (voir `CREDITS.md`, usage non commercial
seulement), que `tools/fetch-assets.sh` télécharge dans `assets/capri/stand/` et
`assets/capri/perch/`. Ses boucles montrent leurs 60 dessins, un par image : 24 par seconde (12 jusqu'au 30 novembre 2026,
où un dessin sur deux seulement était montré). Ses arrivées, ses départs et ses éclats restent
tenus « en deux ». Rien n'est tiré au
hasard : à la même image, le même dessin.

- **Debout** : sa boucle (2,5 s), et le flottement que le programme lui ajoute (la boucle de
  l'artiste ne flotte pas), dont le tour dure aussi 2,5 s : elle est au plus bas quand ses cheveux
  retombent. Elle cligne des yeux quatre fois toutes les 20 s, toujours aux mêmes tours (espacées de
  5 s, 2,5 s, 5 s puis 7,5 s). **Tenue ou lancée** : la même boucle, écrasée à l'impact et étirée
  dans le sens de sa course, comme avant ; depuis le douzième lot, lancée, elle penche aussi
  dans le sens de son vol, et en flottant elle se balance un peu (voir « Elle bouge avec son
  élan »).
- **Elle parle** : sa bouche, une des cinq formes de l'artiste, change 12 fois par seconde,
  posée sur son visage. « Parler », c'est : si sa réponse se dit à voix haute, tant que sa voix
  parle (pas avant le premier son, ni après le dernier, même si sa bulle reste) ; sinon, tant que
  sa bulle montre ses mots (pas « … » quand elle réfléchit). La ligne que Claude écrit pour elle
  (le miroir) compte de même. Assise, c'est la boucle parlante de l'artiste, la même que sa boucle
  assise, dessin pour dessin.
- **Assise** : elle apparaît sur le bord à partir d'un trait (1,2 s), puis sa boucle, où elle cligne
  aux mêmes tours que debout. Le bord passe sur sa ligne d'assise (sous ses cuisses) : ses jambes
  pendent devant la fenêtre, sa main tient le bord. Elle s'efface jusqu'à un trait (1 s) quand elle
  repart d'elle-même ; attrapée, elle est debout tout de suite. Les deux poses sont à la même
  échelle : un pixel de ses planches debout vaut 1,20 pixel de ses planches assises
  (`STAND_OVER_PERCH`, choisi le 12 novembre 2026 ; le rapport du projet Capri est 1,11, voir plus
  bas ce qu'en montrent les images).
- **Sur ta musique**, assise : quand Spotify ou Musique annonce une lecture, elle se balance, les
  yeux fermés, une main dans les cheveux ; elle s'arrête dès qu'il annonce une pause ou un arrêt.
  Elle entre dans la musique et en sort au début d'un tour de sa boucle (jusqu'à 2,5 s plus tard), là où les deux
  dessins se ressemblent le plus. Parler passe avant : elle se met à parler tout de suite, et ne
  reprend la musique qu'au tour suivant. **Debout, la musique ne change rien** : il n'y a pas de
  dessin pour cela.
- **Sans ses planches** (manquantes, illisibles, ou refusées par la carte graphique) : son dessin
  d'avant (`capri-cutout.png`), comme avant, avec son trait qui bout et sa copie violette ; sans
  planches assises, elle se tient debout sur les fenêtres ; et sans planches debout mais avec les
  assises, son dessin d'avant debout, assise avec ses planches. Le journal le dit en une ligne.

**Sur ta musique : les annonces de Spotify et de Musique, et seulement elles.** Ces deux lecteurs
annoncent leur état à tout le système (une notification distribuée, à chaque lecture, pause, arrêt
ou changement de morceau). Sur macOS, Capri s'y abonne (`capri_platform::music`, décidé par
`capri_core::music`) et n'en lit **qu'une clé**, l'état du lecteur (`Player State` : `Playing`,
`Paused` ou `Stopped` ; toute autre valeur vaut « ne joue pas »). L'annonce transporte aussi le
titre, l'artiste et l'album : ils ne sont jamais lus, gardés, écrits dans le journal, affichés ni
envoyés à son cerveau. Aucune permission, aucune API privée, rien sur le réseau, et elle ne pilote
jamais le lecteur. Le journal n'en dit que « se balance » ou « ne se balance plus », jamais le
lecteur.

Pourquoi pas « un son sort-il ? », comme avant : Spotify garde sa sortie audio ouverte même en
pause (mesuré : en marche 45 minutes d'affilée, musique coupée), elle se balançait donc sur une
musique arrêtée ; et macOS n'offre aucun moyen public et sans permission de savoir si un son est
réellement audible.

**Ses limites.** Seuls **Spotify et Musique** comptent : un navigateur, une vidéo, un jeu, un
autre lecteur ne la font pas se balancer. **Une musique déjà en cours** quand Capri démarre (ou
quand on recoche la case) ne compte qu'à la prochaine annonce du lecteur : pause puis lecture, ou
morceau suivant. Un lecteur qu'on quitte ou qui plante sans annoncer qu'il s'arrête : tant qu'un
lecteur est cru en lecture, elle demande au système toutes les 5 s s'il tourne encore (par son
identifiant, jamais une liste des apps ; 0,2 à 1 ms, mesuré), et l'oublie sinon.

L'abonnement existe **tant que c'est permis**, dès le lancement, qu'elle soit assise ou non : une
annonce ne coûte rien, et elle sait déjà ce qui joue quand elle s'assoit. Elle ne se balance
qu'assise (avec ses planches) et visible. Aucun thread à elle : les annonces arrivent par la boucle
du thread principal, même si l'app n'est jamais active (elle s'y abonne avec la livraison
immédiate). **Le désactiver** : décoche « Se balancer sur la musique » dans son menu (clic droit
sur elle, ou son icône) : elle se désabonne et oublie. C'est retenu d'un lancement à l'autre
(`music.json`, dans son dossier, rien d'autre que `{ "enabled": false }`) ; permis par défaut.
Windows et Linux : elle ne sait pas si de la musique joue, et ne se balance pas ; la case est
grisée.

**Ce que ça pèse.** Les planches sont lues au lancement (44 ms en version optimisée), remises en
grilles (81 Mo), puis lâchées une fois confiées à la carte graphique. Seuls les dessins montrés y
vont (un sur deux pour les boucles et le clignement) : 47 Mo de textures. Sur un Mac à puce Apple,
elles comptent dans la mémoire de l'app (son « empreinte », celle du Moniteur d'activité) : mesuré
par `footprint`, 253 Mo avec ses planches contre 200 Mo avec son dessin d'avant seulement. Ses deux
planches de vie (elle apparaît, elle s'efface) y ajoutent 9,6 Mo de textures, et les sept planches
de ses gestes 29,2 Mo (85,9 Mo de textures en tout, d'après son journal). Depuis le 30 novembre
2026, ses boucles y vont en entier : 122,2 Mo de textures au repos, et une empreinte de 303,9 Mo
quatre secondes après le lancement, contre 280,0 juste avant (mesuré par `footprint`).

**Les deux poses à la même échelle : ce qu'on en sait.** Les deux dessins n'ont pas les mêmes
proportions, et leurs mesures ne s'accordent pas : du cou à l'entrejambe, il faudrait 1,08 ; pour
que sa tête (du haut des cheveux au menton : 107 pixels debout, environ 153 assise) ait la même
taille, environ 1,4, mais assise ses cheveux sont plus hérissés et sa tête penchée, son visage vu
de trois quarts ; ses jambes, assise, sont dessinées bien plus longues. 1,11 est le rapport du
projet Capri. À l'œil, à 1,11, elle paraît un peu plus grande assise que debout, la tête surtout ;
à 1,20, les têtes se rapprochent. **1,20 a été choisi le 12 novembre 2026**, après l'avoir vue en
mouvement à 1,11 et regardé les deux comparaisons rendues : assise, elle est dessinée un peu plus
petite. L'image `cote-a-cote-a-1-11.png`, rendue par les essais de `portraits.rs`, garde la
comparaison avec 1,11.

## Lui donner vie : elle apparaît, elle s'efface

Demandé le 23 novembre 2026, avant l'installeur, en cinq lots (voir la feuille de route). Le
premier lui donne une apparition et un départ dessinés :

- **au lancement**, elle se matérialise : un trait, des éclats, puis elle, en 14 dessins tenus
  deux images chacun (1,2 s), avant sa boucle debout ;
- **masquée** (⌃⌥C, ou son menu), elle s'efface en 12 dessins (1 s), et sa fenêtre ne se cache
  qu'ensuite ; **montrée**, elle se rematérialise au même endroit ;
- montrée pendant qu'elle s'efface, ou masquée pendant qu'elle apparaît, l'animation repart à
  l'envers depuis le dessin où elle en est ;
- **assise sur une fenêtre**, elle s'efface de son bord et y réapparaît, par les dessins de sa
  pose assise ; au nouvel endroit si sa fenêtre a bougé pendant ce temps, debout si elle s'est
  fermée ;
- attrapée pendant qu'elle apparaît, elle est debout tout de suite ; pendant qu'elle s'efface,
  les clics passent à la fenêtre du dessous ;
- pendant ces animations elle ne flotte pas, et ce qui attend son tour au-dessus de sa tête (la
  ligne de Claude Code, un message de l'app) attend encore ;
- « Quitter » reste immédiat.

**Deux dessins différents.** Ces deux planches (`arrive`, `leave`) montrent un dessin plus ancien
d'elle, de face, un bras tendu, sans jupe ; sa boucle debout la montre de trois quarts, une main
sur la hanche. Le passage de l'un à l'autre est une **coupe franche**, comme dans le projet
d'origine : ses pieds et sa hauteur sont alignés (mesurés sur les images : la même ligne de
pieds, 2 px d'écart en haut des cheveux, la même échelle), pas sa pose. Si cette coupe gêne à
l'écran, une autre voie reste à écrire : un effet calculé à partir de son nouveau dessin.

**D'où viennent ces planches** : du projet Capri, qui ne nomme pas leur auteur (voir
`CREDITS.md`). `tools/fetch-assets.sh` les range dans `assets/capri/life/`. Sans elles, tout se
passe comme avant : elle apparaît et disparaît d'un coup.

**L'app installée les emporte**, donc ce qu'elle contient change : son numéro de format passe de
1 à 2 (puis à 3 avec ses planches retournées), et la version suivante, la 0.3.0, publiée le 7
décembre 2026, ne s'installe pas depuis le menu d'une Capri 0.2.0 publiée. Il faut
`tools/install-macos.sh`, et la ligne de son menu le dit.

Écrit et testé sans écran le 23 novembre 2026, images fixes rendues et regardées ; regardé par l'utilisateur le soir même, la Capri du dépôt lancée avec ses vrais réglages : vu et jugé bon dans l'ensemble, pas point par point
(la liste est dans « État de validation »).

### Son intro au démarrage, puis son bonjour

Les lots 2, 6 et 8. Au lancement, avant de prendre sa place, elle joue une suite en deux temps :

1. **« de tout près »**, toujours : 22 images en plein écran, du projet Capri (« Up close »). Elle
   surgit, regarde autour d'elle, colle son visage à la vitre avec un grand sourire, puis repart.
   1,8 s, avec un **effet de glitch** ;
2. **une entrée, tirée au sort**, jamais deux lancements de suite la même :

| Entrée | Ce qu'on voit | Durée |
|---|---|---|
| Elle tombe du ciel | elle entre par le haut de l'écran en pendant, tombe de plus en plus vite jusqu'à sa place, puis se relève | 2,1 s |
| Elle arrive en marchant | elle entre par le bord droit et marche jusqu'à sa place ; si c'est trop loin, elle se matérialise d'abord moins loin, entière dans l'écran | 1 à 4 s de marche |
| Elle se rassemble | les premiers dessins de son apparition, découpés en bandes étirées d'un bord à l'autre de l'écran, se resserrent en elle | 1,2 s |
| Elle se matérialise | simplement, à sa place | 1,2 s |

Les trois premières entrées sont écrites par nous, avec ses propres dessins. Une entrée dont il
manque une planche n'est pas tirée ; sans les images du film, l'entrée se joue seule.

**Le glitch de « de tout près »** est calculé à l'affichage, sur les vrais dessins de l'artiste :
aucune image générée, aucune image de plus. Des bandes horizontales décalées de côté (des
déchirures), des doubles violet et vert derrière elle (les couleurs mesurées sur les doubles de sa
propre apparition), des bandes manquantes par instants, et un tremblement bref de toute l'image.
Fort sur les premiers dessins et sur les derniers, encore net au milieu avec une ou deux
rafales, et léger quand elle colle son visage à la vitre : là, surtout ses doubles colorés, une
déchirure fine de temps en temps, jamais une bande manquante. Il change à chaque lancement,
et **une seule constante en règle la force** (`capri_core::intro::glitch::STRENGTH`).

- **le film remplit l'écran**, calé en bas, les côtés coupés s'ils dépassent ; tes clics passent
  au travers, et rien ne prend le focus ;
- **pendant l'entrée**, tu peux l'attraper : elle pend à ton curseur, sans saut, même prise alors
  qu'elle est encore en partie hors de l'écran, et l'intro s'arrête là. Lâchée encore dehors,
  elle revient d'elle-même dans l'écran ;
- **ensuite** elle dit une courte phrase de bonjour dans sa bulle, sa bouche qui bouge, et sa
  voix si elle est activée. Dix phrases écrites pour elle, tirées au sort ; aucune ne vient de la
  série, aucun modèle n'est appelé, et la phrase n'entre pas dans votre conversation. Si quoi que
  ce soit a coupé la suite, elle ne le dit pas ;
- **ce qui coupe** : ⌃⌥C arrête net, et elle est masquée ; ⌃⌥P ou ⌃⌥D arrêtent, et elle est à sa
  place tout de suite, sans entrée ni bonjour ; changer sa taille pendant l'entrée aussi ;
  « Quitter » reste immédiat ;
- **son menu** : la case **« Intro au démarrage »**, cochée par défaut (décochée : ni film, ni
  entrée tirée au sort, ni bonjour, elle se matérialise simplement), et **« Voir une intro »**,
  qui rejoue tout de suite le film puis l'entrée suivante de la liste, dans l'ordre, sans
  bonjour. Refusée pendant qu'on se parle, qu'on la tient ou qu'elle est en chemin ;
- **ce qu'elle retient** : dans `intro.json` (son dossier), la case et le nom de la dernière
  entrée jouée, rien d'autre ; jamais écrit pendant un essai. Un fichier illisible n'est pas
  réécrit au lancement ;
- **tant que son bonjour attend**, elle ne sourit pas pour Claude Code et n'a pas d'éclat
  d'elle-même.

**Ce que ça pèse.** Les 22 images du film pèseraient 182 Mo si elles étaient toutes chargées.
Elles sont décodées une à une pendant qu'elles défilent, sur un thread à part, et peintes sur une
seule toile de la carte graphique, que le glitch découpe en 39 calques au plus. Mesuré par
`footprint` le 24 novembre 2026 : +29 Mo au plus haut. L'intro finie, la toile est rendue tout
de suite, même si plus rien ne se dessine (fenêtre masquée, écran verrouillé), et le thread a
disparu ; il reste +3,9 Mo dans la réserve de l'allocateur après la première fois, qui ne
grandissent pas quand on la rejoue. Les entrées ne chargent rien de plus.

**Ce qui a été retiré.** Une intro de plus, « le coucou », jouait neuf gros plans de mochiiwuff
(elle attrapait l'écran et faisait coucou), dans un autre style de dessin. L'utilisateur l'a vue
à l'écran le 24 novembre 2026 : elle ne lui plaît pas du tout, et elle a été retirée, avec ses
images dans l'app et le décodeur WebP qui ne servait qu'à elle.

Écrit et testé sans écran, du 23 au 24 novembre 2026. « De tout près », sans glitch, et les
entrées ont été vues par l'utilisateur, dans l'ensemble. Le glitch et la suite en deux temps ont été vus par
l'utilisateur le 24 novembre 2026, la Capri du dépôt lancée deux fois avec ses vrais réglages (son
journal : « de tout près » jouée en entier, puis « se matérialise », puis « arrive en marchant ») :
« le glitch me paraît très bien ». Le reste de la liste de « État de validation » n'a pas été
confirmé point par point.

### Elle vit sa vie : elle va s'asseoir seule sur tes fenêtres

Le troisième lot. Tu n'as plus à la déposer : elle choisit seule où aller.

- **Ce qu'elle fait** : après un moment, elle choisit un morceau visible du bord haut d'une de
  tes fenêtres, s'efface là où elle est et apparaît assise dessus (depuis le onzième lot, une fois sur deux
  dans un glitch : voir plus bas). Quelques minutes plus tard,
  elle va ailleurs. La fenêtre où elle vit ne se cache pas pendant le trajet ;
- **elle préfère être assise** : d'un bord à un autre, on ne voit que ses dessins assis, de son
  nouveau dessin. Elle ne se tient debout, en bas de l'écran, que si elle part debout et
  qu'aucun bord ne convient (depuis le neuvième lot, elle va alors plutôt guetter de derrière le
  côté d'une fenêtre, s'il y en a un : voir plus bas) ;
- **elle varie** : le bord est tiré au sort, les plus larges ayant plus de chances, jamais deux
  fois de suite le même quand un autre existe, de préférence sur une autre fenêtre que la sienne,
  et loin du curseur de ta souris. Les durées aussi sont tirées au sort : assise, 3 à 8 minutes ;
  son premier départ, 20 à 40 secondes après son lancement. Debout, elle cherche un bord toutes
  les 30 secondes à 2 minutes, sans bouger tant qu'il n'y en a pas, et ne change de place debout
  que toutes les 3 à 8 minutes ;
- **elle te respecte** : elle ne part pas pendant que tu la tiens ou qu'elle vole, que tu lui
  parles, qu'elle te répond, que le champ de saisie est ouvert, qu'elle se balance sur ta
  musique, ni quand ton curseur est sur elle. Si tu lui parles pendant qu'elle s'efface pour
  partir, elle revient sur ses pas. Posée ou lâchée à la main, elle y reste 5 minutes ; de même
  si tu changes sa taille ou décoches « S'asseoir sur les fenêtres » et que cela la fait
  descendre de son bord. La masquer puis la montrer ne raccourcit jamais cette attente ;
- **si sa fenêtre disparaît**, elle repart d'elle-même 5 à 20 secondes plus tard. Si le bord où
  elle allait n'existe plus quand elle arrive, elle apparaît debout ;
- **son menu** (clic droit sur elle, ou son icône) : la case **« Vivre sa vie »**, cochée par
  défaut et retenue d'un lancement à l'autre (`roam.json`, dans son dossier) : décochée, elle
  reste où tu la mets, comme avant. Et **« Changer de place »**, qui la fait partir tout de
  suite, case cochée ou non : vers un autre bord, ou, s'il n'y en a pas d'autre, debout en bas de
  l'écran. Si elle ne le peut pas, elle te dit pourquoi (« Pas pendant qu'on se parle », « Pas
  maintenant, j'écoute ta musique », et « Je ne vois pas d'autre place où aller » seulement
  quand même le bas de l'écran est impossible). Sans « S'asseoir sur les fenêtres », elle ne
  change de place que debout.

**Ce qu'elle regarde de tes fenêtres** ne change pas : des numéros et des rectangles, jamais un
titre ni le nom d'une app, aucune permission. La liste est lue une fois de plus par décision,
quand elle choisit où aller (0,16 ms en médiane sur ce Mac, mesuré le 23 novembre 2026 avec 15
fenêtres) : toutes les quelques minutes assise, toutes les 30 secondes à 2 minutes au pire,
quand elle est debout et cherche un bord. Jamais quand elle est masquée, ni quand « S'asseoir sur
les fenêtres » est décochée. Elle ne déplace qu'elle-même : jamais une fenêtre,
jamais le focus. Son journal n'en dit que ce qu'elle décide et des nombres (« elle change de
place : 4 bords possibles, elle va s'asseoir sur l'un d'eux »).

**Le hasard** vient d'une graine prise à l'horloge au lancement, qui n'est écrite nulle part.
Aucun réveil de sa boucle ni thread de plus : à chaque pas, elle compare une heure.

**Limites connues** : le curseur n'est pas regardé de nouveau à l'arrivée (s'il a bougé pendant
la seconde où elle s'efface, il peut se trouver sur elle) ; ses propres panneaux ne cachent pas
les bords (sa fenêtre de réglages ouverte, elle peut aller s'asseoir sur un bord caché derrière,
et y être dessinée par-dessus) ; debout en bas de l'écran, elle peut se trouver sur le Dock aux
petites tailles, comme à son lancement ; plusieurs écrans ne sont pas gérés
(elle ne vit que sur l'écran principal) ; Windows a le même comportement, jamais exécuté sur un
vrai PC ; sous Linux, elle ne change de place que debout.

Écrit et testé sans écran le 23 novembre 2026 ; regardé par l'utilisateur le soir même, la Capri du dépôt lancée avec ses vrais réglages : vu et jugé bon dans l'ensemble, pas point par point
(son journal : six changements de place d'elle-même en vingt minutes, assise quand un bord
existait, debout sinon ; la liste est dans « État de validation »).

### Elle bouge et réagit

Le quatrième lot : sept planches de plus pour des gestes et de la variété.

- **tenue, elle pend** : attrapée ou traînée, elle pend par une mèche de ses cheveux, au lieu de
  garder sa boucle debout étirée. Elle ne saute pas quand tu la prends : son corps reste où il
  est, puis sa mèche rejoint ton curseur à mesure que tu la déplaces, même près d'un bord de
  l'écran. Lancée, elle reste ainsi en vol ;
- **lâchée, elle se relève** : quand elle s'arrête debout, un glitch, une fois, puis sa boucle.
  Lâchée sur un bord, elle s'y assoit comme avant ;
- **un clic bref la fait sourire** : un appui relâché en moins de 0,3 s et sans la bouger de plus
  de 4 points n'est plus une prise. Debout, elle sourit (deux tours, 4 s) ; assise, un éclat de
  glitch. Un appui plus long ou un déplacement la prend comme avant, et le clic droit ouvre
  toujours son menu ;
- **elle sourit quand Claude Code finit son tour** : la session principale seulement (pas les
  sous-agents ni les coéquipiers ; une session lancée avec `--agent` compte), debout et libre,
  une fois par minute au plus ; rien quand elle est assise. La même règle sert au miroir ;
- **elle marche** : quand elle change de place debout, en bas de l'écran, vers la gauche et pour
  un trajet de 10 s au plus, elle y va en marchant au lieu de s'effacer. Seulement vers la
  gauche : c'est le côté où le dessin regarde, et il n'est pas retourné en miroir (seules les
  planches que son artiste a faites pour cela le sont : voir « Elle se tourne des deux
  côtés »). Arrivée ou
  arrêtée par un bord, elle se repose comme après toute arrivée ; changer sa taille l'arrête ;
- **elle varie** : assise et libre, un éclat de glitch toutes les 1 à 4 minutes (tiré avec la
  graine de sa vie, jamais pendant qu'on se parle ni pendant la musique) ; et un clignement sur
  quatre, debout comme assise, est une variante à glitch (toutes les 20 s environ) ;
- **les priorités** : te laisser la prendre passe avant tout ; puis ce qu'on se dit (un geste en
  cours s'arrête net) ; puis ses gestes ; puis sa boucle. Jamais deux gestes à la fois.

**Deux dessins, toujours.** Marcher, pendre, se relever et sourire viennent de son ancien dessin
(de face), comme son apparition ; l'éclat assise et les clignements à glitch sont de son nouveau
dessin. Chaque passage de l'un à l'autre est une coupe franche.

**Ce qu'on sait de sa marche** (mesuré sur les images) : c'est une marche sur place, le pied posé
ne recule pas dans le dessin. Ses pieds glissent donc un peu quand elle avance, quelle que soit
la vitesse ; celle retenue est d'un pas par pied posé, soit 0,24 fois sa hauteur par seconde.

**Chaque planche est facultative** : sans celle où elle pend, elle est tenue comme avant ; sans
sa marche, elle s'efface et réapparaît ; sans les autres, rien ne se joue. `CREDITS.md` dit d'où
elles viennent.

**Ce que ça pèse** : +29,2 Mo de textures (85,9 Mo en tout, contre 56,7), d'après son journal ;
l'empreinte de l'app n'a pas été remesurée.

Écrit et testé sans écran le 23 novembre 2026, images fixes rendues ; **pas encore regardé en
mouvement** : la liste est dans « État de validation ».

### Elle se repose

Le cinquième lot : quand tu la laisses tranquille, elle s'allonge, puis s'endort.

- **elle s'allonge** : assise sur un bord et tranquille depuis 6 à 12 minutes (ni clic, ni prise,
  ni conversation, ni musique), elle s'allonge le long de ce bord, sa hanche là où elle était
  assise, s'il y a la place : il lui faut plus de largeur, vers la gauche. Allongée, elle cligne,
  parle si tu lui parles, et un clic lui donne un éclat de glitch ;
- **elle s'endort** après 3 à 6 minutes de plus. Debout (quand elle n'a aucun bord), elle
  s'endort dans ses cheveux après 10 à 20 minutes, et ne flotte plus ;
- **elle se réveille** dès que tu t'occupes d'elle : un clic, une prise, lui parler au clavier ou
  au micro ; et quand Claude Code attend ta réponse (une demande de permission, une question,
  une notification qui t'attend). Réveillée, elle reste allongée, éveillée ;
- **elle se rassoit** d'elle-même après 10 à 20 minutes allongée éveillée ou 20 à 40 minutes de
  sommeil, et jamais plus d'une heure allongée d'affilée ; elle reste alors assise une attente
  ordinaire (3 à 8 minutes), puis sa vie reprend ;
- **sa vie en tient compte** : tant qu'elle se repose, elle ne change pas de place d'elle-même ;
  « Changer de place » la réveille et la fait partir. Si son bord s'en va sous elle, ou si la
  place vient à manquer, elle ne reste pas allongée dans le vide ;
- **la musique** l'empêche de s'allonger et de s'endormir allongée, mais ne la réveille pas :
  si elle commence pendant qu'elle est allongée, elle reste allongée, sans se balancer. Debout,
  la musique ne change rien, comme toujours : elle peut s'y endormir ;
- **elle ne commence à se reposer que si « Vivre sa vie » est cochée.**

**Ses planches de repos ne sont chargées que quand elle s'en sert.** Les trois boucles de sa pose
allongée pèsent lourd pour une pose qu'elle ne prend qu'une petite partie du temps. Au lancement,
seuls leurs en-têtes sont vérifiés ; quand elle veut s'allonger, un thread les lit et les
prépare (48 ms), et elle ne s'allonge que quand elles sont prêtes ; elles sont rendues une
minute après qu'elle s'est relevée. Mesuré le 24 novembre 2026, en version optimisée :

| Moment | Textures | Mémoire de l'app |
|---|---|---|
| Au repos | 85,9 Mo, inchangé | inchangée |
| Allongée | 126,8 Mo (+40,9) | +49,5 Mo |
| Relevée, planches rendues | 85,9 Mo | +0,8 Mo |
| Endormie debout | 97,0 Mo (+11,1) | +16,5 Mo |
| Réveillée, planches rendues | 85,9 Mo | +0,1 Mo |

Depuis le 30 novembre 2026, ses boucles en entier : 122,2 Mo au repos, 186,9 Mo allongée (+64,7),
tout rendu ensuite. Pendant le chargement, la mémoire de l'app monte d'environ 96 Mo, et il en
reste environ 22 Mo une fois ses planches rendues, comme avant.

**Endormie, elle coûte moins qu'éveillée** : son dessin change 8 fois par seconde allongée et 6
fois debout, contre 24 éveillée.

**Deux dessins, encore** : sa pose allongée est de son nouveau dessin, par son artiste ; son
sommeil et son réveil debout sont de l'ancien. Elle s'allonge toujours vers la gauche (les
planches tournées de l'autre côté sont pour un autre lot). Sans ses planches allongées, elle ne
s'allonge jamais ; sans celles du sommeil debout, elle ne s'endort pas debout ; rien d'autre ne
change.

Écrit et testé sans écran le 24 novembre 2026, images fixes rendues et regardées ; **pas encore
regardé en mouvement** : la liste est dans « État de validation ».

### Elle guette de derrière une fenêtre

Le neuvième lot, demandé le 24 novembre 2026. Quand le haut de tes fenêtres est trop près du
haut de l'écran, elle n'a aucun bord où s'asseoir (à 80 % de sa taille, il lui faut environ 137
points au-dessus du bord). Au lieu d'aller se tenir debout en bas de l'écran, elle va guetter
de derrière le côté d'une fenêtre.

- **Ce qu'on voit** : elle est à moitié cachée derrière la fenêtre, penchée dehors de 22°,
  coupée net au bord. À droite d'une fenêtre, sa tête, ses cheveux et un mince bord de son
  corps dépassent ; à gauche, en plus, son épaule, son bras et un bout de jupe, le long du
  bord ;
- **ses vrais dessins** : sa boucle debout, ses clignements et sa bouche quand elle parle.
  Rien n'est dessiné de plus : l'inclinaison et la coupe sont calculées à l'affichage, les
  images ne sont pas modifiées, et c'est le même dessin des deux côtés, jamais retourné ;
- **elle sort de derrière la fenêtre** en glissant, en 0,6 s, et s'y retire de même avant de
  partir ;
- **s'asseoir reste son premier choix** : elle ne guette que si aucun bord ne convient, et dès
  qu'un bord se libère elle va s'y asseoir (elle regarde toutes les 30 à 120 s). Sans bord,
  elle change de côté après 3 à 8 minutes ;
- **elle suit sa fenêtre** quand tu la déplaces. Recouverte, fermée ou sortie de l'écran : elle
  se retrouve debout, entière, et repart vite ;
- **les clics** : seul ce qui se voit d'elle les attrape ; sa partie cachée laisse passer le
  clic vers la fenêtre. La prendre la redresse sous ton curseur, sans saut ;
- **ce qu'elle n'y fait pas** : ni geste (un clic bref n'y fait rien), ni repos. Ses gestes
  viennent de son ancien dessin, qui ne s'aligne pas sur cette pose. Seul le glitch d'une
  erreur de Claude Code s'y joue, depuis le quatorzième lot : il est calculé sur son dessin
  du moment ;
- **les cases** : il faut « S'asseoir sur les fenêtres » et « Vivre sa vie » cochées ; elle n'y
  va jamais parce qu'on la lâche sur un côté.

Limites connues : « Vivre sa vie » décochée pendant qu'elle glisse la fait apparaître entière
d'un coup ; pendant un dessin de son clignement à glitch, un bout de ses yeux passe sous le
bord (3 px de planche) ; prise près d'un bord de l'écran, son image redressée peut en dépasser
tant qu'on la tient ; sous Windows, rien n'a été exécuté, seulement compilé.

Écrit et testé sans écran le 24 novembre 2026, images fixes rendues et regardées ; vu par
l'utilisateur le soir même, la Capri du dépôt lancée avec ses vrais réglages : « tout est bon »
(la pose, la glissade, un clic à côté d'elle qui va à la fenêtre), dans l'ensemble, pas point
par point. Son journal : derrière le côté gauche puis le droit sur demande, assise dès qu'un
bord existait, debout en bas de l'écran quand il n'y avait ni bord ni côté. La liste est dans
« État de validation ».

**Essayé et écarté : des dessins générés.** Trois essais pour ajouter à sa boucle
debout un coucou de la main par un générateur d'images : le premier changeait son corps d'un
dessin à l'autre, les deux suivants gardaient son corps au pixel près mais donnaient une main qui
clignote, puis un bras trop pauvre. Aucun ne se mêlait à ses dessins sans qu'on le voie ; rien
n'en est gardé dans le dépôt. Deux essais de plus le 24 novembre 2026, pour une pose où elle
s'accroche au côté d'une fenêtre : le premier lui donnait un visage humain ; le second, avec
son vrai dessin en référence, s'en approchait beaucoup, mais la pose n'était pas naturelle.
Écartés aussi : elle guette avec ses vrais dessins.

### Tous ses dessins : 24 par seconde

Le dixième lot, demandé le 29 novembre 2026 : elle manquait de fluidité. La cause était dans le
code, pas dans ses dessins : son artiste a dessiné 60 dessins par boucle, et Capri n'en montrait
qu'un sur deux, chacun tenu deux images.

- **Ce qui change** : debout, assise, quand elle parle, sur la musique, allongée et quand elle
  guette, elle montre chaque dessin, un par image : 24 par seconde au lieu de 12. Rien n'est
  inventé ni interpolé ;
- **ce qui ne change pas** : un tour de boucle dure toujours 2,5 s, donc ses clignements et son
  rythme sont les mêmes ; son sommeil garde sa cadence lente ; ses arrivées, ses départs et ses
  éclats restent à 12 dessins par seconde (15 dans le projet d'origine) ;
- **régulière à l'écran** : la boucle se réveille à l'instant où son dessin change, pour que
  chacun dure le même temps (5 rafraîchissements d'un écran à 120 Hz). Mesuré dans la vraie app :
  228 dessins sur 238 durent 41,7 ms à 2 ms près, et aucun ne s'en écarte de plus de 4 ms ; sans
  ce calage, 204 sur 238, avec des écarts de 25 à 58 ms ;
- **ce que ça coûte** : 36 Mo de textures de plus au repos (122,2 Mo contre 85,9), environ 24 Mo
  de plus dans la mémoire de l'app, et un processeur deux fois plus sollicité quand elle ne fait
  rien : environ 5 % d'un cœur contre 2,6 % (mesuré le 30 novembre 2026, écran allumé).

Écrit et testé sans écran le 30 novembre 2026, relu à part puis corrigé (une copie inutile de
35 Mo au lancement, 45 Mo gardés après s'être allongée, la cadence irrégulière) ; **pas encore
regardé en mouvement** : la liste est dans « État de validation ».

### Elle guette depuis les bords de l'écran, et elle est timide

Le treizième lot, choisi le 30 novembre 2026 parmi les idées du projet qui a inspiré Capri
(mochiiwuff/capri-desktop : des idées seulement, aucune ligne de son code). Avec une app en plein
écran devant, il n'y a ni bord où s'asseoir ni côté de fenêtre où guetter : en quatre jours
d'usage, elle était allée debout en bas de l'écran 20 fois sur 31.

- **Depuis un bord de l'écran** : elle sort du bord gauche ou droit, à moitié cachée, penchée vers
  l'intérieur, en glissant. C'est la pose du lot 9 : au bord gauche on voit sa tête ; au bord
  droit, sa tête, son épaule et son bras. Elle reste dans la part libre de l'écran : jamais sous
  la barre des menus ni l'encoche, jamais dans le Dock ;
- **l'ordre de ses préférences** : un bord où s'asseoir, puis le côté d'une fenêtre, puis un bord
  de l'écran. Dès qu'elle n'a aucun bord où s'asseoir, **debout reste tiré au sort**, environ une
  fois sur quatre : c'est debout qu'elle s'endort ;
- **elle est timide** : ta souris posée à côté d'elle un quart de seconde pendant qu'elle guette
  la fait se retirer, puis ressortir ailleurs. Une souris qui passe vite ne lui fait rien ;
- **tu peux toujours l'attraper** : si ton curseur est déjà sur elle, elle reste ; tu peux la
  prendre pendant qu'elle se retire ; après deux dérobades de suite, elle se laisse approcher
  pendant trois minutes ;
- **jamais timide quand elle a quelque chose à dire** : pendant qu'on se parle, ou qu'un message
  ou l'activité de Claude Code est au-dessus de sa tête ;
- **les cases** : « Vivre sa vie » cochée ; « S'asseoir sur les fenêtres » ne concerne que les
  fenêtres, elle guette encore aux bords de l'écran quand elle est décochée.

Simulé sur un écran de 1512 × 982 points avec une seule fenêtre en plein écran, à 80 % de sa
taille, sur 50 vies de quatre heures : 38 % de ses départs vers chaque bord de l'écran, 24 %
debout, et elle s'endort debout dans chacune (3 à 5 fois).

**Sa timidité se règle** (le dix-septième lot, demandé le 12 décembre 2026) : « Réglages… », puis
la rubrique « Timidité », sur macOS. Trois niveaux :

- **Aucune** : elle guette toujours, mais ta souris qui approche ne la fait jamais se retirer ;
- **Normale**, par défaut : ce qui est décrit plus haut, deux dérobades de suite, puis trois
  minutes où elle se laisse approcher ;
- **Farouche** : trois dérobades de suite, puis une minute seulement.

À tous les niveaux, elle n'est jamais timide quand elle a quelque chose à dire, et tu peux
toujours l'attraper. Le niveau vaut tout de suite, sans la relancer, et il est gardé dans
`shyness.json` de son dossier : un redémarrage et une mise à jour le gardent. Sous Windows, où
la fenêtre de réglages n'existe pas encore, le fichier est lu au lancement, mais rien ne l'écrit :
elle y est « Normale ».

Limites connues : prise à un bord de l'écran, elle se redresse sous le curseur et son image
dépasse de l'écran tant qu'on la tient ; « Vivre sa vie » décochée pendant qu'elle y guette la
ramène d'un coup dans l'écran ; avec le Dock sur un côté, elle sort du bord intérieur du Dock ;
elle marche plus rarement ; un espace plein écran natif et plusieurs écrans n'ont pas été
essayés ; sous Windows et Linux, rien n'a été exécuté.

Écrit et testé sans écran le 30 novembre 2026, relu à part puis corrigé, images fixes rendues et
regardées ; **pas encore regardé en mouvement** : la liste est dans « État de validation ».

### Elle se téléporte dans un glitch

Le onzième lot, demandé le 29 novembre 2026. Quand elle changeait de place debout, elle
s'effaçait et apparaissait avec deux planches de son ancien dessin, de face : on voyait un autre
dessin d'elle le temps du trajet.

- **Ce qu'on voit** : son dessin du moment se déchire en bandes décalées, avec ses doubles
  violet et vert, part en lambeaux, puis plus rien ; et l'inverse là où elle arrive. Une
  demi-seconde à chaque bout ;
- **calculé à l'affichage**, comme le glitch de l'intro : aucune image générée ni modifiée. Le
  glitch de l'intro, lui, n'a pas changé d'un pixel ;
- **debout** à un bout du trajet ou aux deux : toujours le glitch. Son ancien dessin ne se
  montre plus quand elle change de place ;
- **d'un bord à un autre, assise** : une fois sur deux le glitch, une fois sur deux les dessins
  de départ et d'arrivée de son artiste ;
- **si on lui parle pendant qu'elle se défait**, elle se refait sur place, le glitch à l'envers,
  et sa boucle reprend au dessin où elle s'était figée ;
- **ce qui ne change pas** : son rythme, sa marche, sa glissade quand elle guette, la masquer et
  la montrer (⌃⌥C), qui gardent leurs dessins, son apparition au lancement et l'intro.

Ses haltes gardent leur durée, mais ses départs ne tombent plus exactement aux mêmes instants
qu'avant : un trajet dure une demi-seconde à chaque bout au lieu d'une seconde.

Écrit et testé sans écran le 30 novembre 2026, relu à part puis corrigé (un saut de dessin
assise quand on la ramenait, une attente de la carte graphique à chaque fin de trajet), images
fixes rendues et regardées ; **pas encore regardé en mouvement** : la liste est dans « État de
validation ».

### Elle vient te chercher, et elle encaisse les erreurs de Claude Code

Le quatorzième lot, demandé le 30 novembre 2026 (deux idées de mochiiwuff/capri-desktop,
réécrites). Il ne se voit qu'avec Claude Code branché sur elle (« Réglages… », rubrique « Claude
Code »).

**Elle vient te chercher.** Quand Claude Code attend ta réponse (une permission, une question,
un plan à valider, ou il t'attend depuis un moment) :

- **elle vient se tenir debout à côté du curseur, jamais dessous**, par son trajet ordinaire,
  dans un glitch : à sa droite d'abord, à sa gauche près du bord droit de l'écran, entière dans
  la part libre de l'écran ;
- **seulement si l'attente dure** : elle ne part que si Claude Code attend encore deux secondes
  après t'avoir appelé. Une permission accordée tout de suite ne la dérange pas ;
- **elle y reste tant qu'il attend**, cinq minutes au plus depuis sa première réponse, sans être
  timide ; ensuite elle reprend sa vie, après une attente ordinaire ;
- **un sous-agent qui travaille en arrière-plan, ou un autre outil lancé en même temps que la
  question, ne met plus fin à l'attente** : seule la réponse à la question (ou la fin du tour)
  la finit. Corrigé le 9 décembre 2026 : avant, le premier outil d'un sous-agent lui faisait
  reprendre sa vie, la question encore à l'écran. Vu le soir même dans la vraie app, par son
  journal : trente commandes d'un sous-agent pendant une question, et l'attente a tenu ;
- **elle suit le curseur** (le seizième lot) : si le curseur reste loin d'elle trois secondes
  d'affilée pendant qu'il attend, elle le rejoint, par le même trajet dans un glitch. Cela ne
  rallonge pas les cinq minutes ;
- **pas de va-et-vient** : déjà près du curseur, elle ne bouge pas ; jamais deux arrivées près
  du curseur à moins de dix secondes, même si les demandes s'enchaînent ou que plusieurs
  sessions attendent ;
- **si tu la caches ou l'envoies ailleurs (« Changer de place ») pendant qu'il attend**, elle
  n'insiste pas : elle ne revient pas et ne te suit pas tant que cette attente dure, cinq
  minutes au plus ;
- **si tu la prends et la poses ailleurs à la souris**, elle recommence à te suivre : elle
  reste au moins dix secondes là où tu l'as posée, puis te rejoint dès que le curseur est loin
  d'elle depuis trois secondes. Si l'attente finit avant, elle reste là ses cinq minutes,
  comme toujours quand on la pose à la main ;
- **elle ne vient pas** cachée, tenue ou lancée, pendant qu'on se parle (micro, sa parole,
  champ de saisie), pendant une intro, avec « Vivre sa vie » décochée, ni quand le curseur est
  sur un autre écran. Endormie, elle se réveille tout de suite, comme avant, et vient si
  l'attente dure ;
- **appelée pendant qu'elle change de place**, elle vient une fois arrivée ;
- la musique ne la retient pas : elle quitte son bord pour venir.

**Elle encaisse.** Quand une commande de Claude Code échoue dans ta session principale :

- **un gros glitch passe sur son dessin du moment**, une demi-seconde : debout, assise,
  allongée ou en train de guetter. Calculé à l'affichage, comme les autres ; rien ne s'arrête
  dessous, et elle ne disparaît jamais ;
- **au plus un toutes les dix secondes** ;
- **rien** quand c'est toi qui interromps la commande, quand elle échoue dans un sous-agent,
  quand elle est endormie (cela ne la réveille pas), cachée, tenue, en chemin, ou pendant qu'on
  se parle.

Pour venir et pour encaisser, elle ne lit rien de plus de l'événement : ni la question posée, ni
l'erreur, ni la commande. Son journal dit seulement ce qu'elle décide (« une commande a échoué : elle
encaisse », « Claude Code attend : elle vient près du curseur », « Claude Code attend encore :
elle rejoint le curseur »), et chaque réponse une fois par attente au plus, sauf quand elle
vient : une même attente envoie plusieurs appels (la question, la demande de permission, puis
les rappels de Claude Code, quelques secondes ou une minute plus tard).

Limites connues :

- une permission accordée : Claude Code ne le signale pas, elle reste donc jusqu'à la fin de la
  commande, cinq minutes au plus ;
- une permission laissée sans réponse par Échap : elle reste cinq minutes ;
- une commande qui sort en erreur sans que ce soit grave (une recherche sans résultat, par
  exemple) compte comme une erreur ;
- un second écran n'a jamais été essayé pour de vrai ;
- des coéquipiers lancés comme des sessions à part comptent comme ta session principale ;
- quand elle guette, une bande décalée par le glitch peut sortir un instant de la part d'elle
  cachée derrière la fenêtre.

Écrit et testé sans écran le 30 novembre 2026, relu à part puis corrigé (un appel perdu s'il
arrivait pendant un de ses trajets ; un aller-retour en dix secondes quand l'attente finissait
pendant qu'elle venait ; et le délai de deux secondes, ajouté alors), images fixes du glitch rendues et regardées, et les deux réactions
passées une fois dans la vraie app avec de faux événements ; **ni regardé en mouvement, ni
essayé dans une vraie session de Claude Code** : la liste est dans « État de validation ».
Regardé le 9 décembre 2026 dans une vraie session, avec des questions et des commandes ratées
exprès : le glitch « bien dosé », sa venue près du curseur « telle quelle » ; pas essayé avec
une demande de permission.

Le seizième lot, elle suit le curseur, demandé le même jour : écrit et testé sans écran le 9
décembre 2026. Avant lui, une seconde venue dans la minute était refusée, et elle restait loin
du curseur le reste de l'attente ; la minute est remplacée par les dix secondes entre deux
arrivées, pour une venue comme pour le suivre. **Regardé le soir même**, la Capri du dépôt
lancée avec les vrais réglages : elle a rejoint le curseur 2 fois sur 2, puis 5 fois sur 5,
une arrivée toutes les dix secondes environ, et son rythme (trois secondes, dix secondes) a
été jugé « bien comme ça ». Posée ailleurs à la souris, elle restait là jusqu'à la réponse :
vu, et refusé ; elle recommence maintenant à suivre (écrit et testé sans écran le même soir,
puis **regardé et validé** : posée ailleurs, elle a rejoint le curseur dix secondes après).
Un premier essai, où elle n'a suivi qu'une fois puis
plus rien pendant 45 secondes, n'est pas expliqué : rien de Claude Code n'avait mis fin à
l'attente ; elle avait peut-être été prise à la souris, ce qui l'écartait alors. Depuis, son
journal détaillé (`RUST_LOG=debug`) dit où en est sa venue chaque fois que cela change
(« près du curseur : … »), sans jamais une position du curseur.

### Elle bouge avec son élan

Le douzième lot, demandé le 29 novembre 2026. Aucun nouveau dessin : tout est calculé à
l'affichage, sur ses dessins du moment.

- **Lancée, elle penche dans le sens de son vol** : sa tête du côté où elle va, de plus en plus
  avec sa vitesse, 10° au plus. Elle se redresse à mesure qu'elle ralentit, et elle est droite
  quand elle s'arrête. À un rebond, elle bascule de l'autre côté en douceur, jamais d'un coup ;
- **en flottant, elle se balance** : 0,8° au plus de chaque côté, en dix poses tenues, au rythme
  de son flottement (penchée d'un côté en descendant, de l'autre en remontant). Ce sont des
  poses, pas un glissement : son balancement commence et cesse d'un coup, quand son dessin
  change ;
- **tout penche ensemble** : sa boucle, son clignement, sa bouche, et son dessin d'avant avec
  sa copie violette ; elle tourne autour de sa hanche ;
- **près d'un bord de l'écran, elle penche moins** : penchée, aucune partie d'elle ne sort plus
  de l'écran que droite. En vol, elle s'y prépare un peu avant d'y arriver ;
- **sa course ne change pas** : elle vole et rebondit exactement comme avant ;
- **les clics** : seul ce qui se voit d'elle les attrape, penchée ou non. La prendre la
  redresse autour du point que tu tiens, sans saut ;
- **elle reste droite** tenue, assise, allongée, endormie, en marche, en apparaissant et en
  s'effaçant ; quand elle guette, sa pose ne change pas ;
- **au repos, pas un réveil ni un dessin de plus** qu'avant : son balancement ne change qu'aux
  instants où son dessin change déjà.

Trois constantes règlent le tout (`body::TILT_PER_SPEED`, `TILT_MOST`, `SWAY_DEGREES`) ; à
zéro, elle est exactement comme avant.

Limites connues : lancée fort vers un bord proche, elle penche peu (elle se redresse d'avance) ;
une marche commencée juste après un vol coupe net ce qui restait de son élan.

Écrit et testé sans écran le 1er décembre 2026, relu à part puis corrigé (penchée près d'un
bord, elle sortait de l'écran un peu plus qu'avant ; son départ pouvait être dessiné penché ;
son balancement réveillait la boucle une demi-seconde à chaque fois qu'elle s'endormait ou se
réveillait ; puis, trouvé en écrivant le lot suivant, son inclinaison sautait encore d'environ
un degré en une image contre un bord : en vol, c'est maintenant son élan lui-même qui se
redresse à l'approche d'un bord), images fixes rendues et regardées ; **pas encore regardé en
mouvement** : la liste est dans « État de validation ».

### La caresser

Le quinzième lot, demandé le 30 novembre 2026 (une idée de mochiiwuff/capri-desktop,
réécrite). Aucune image nouvelle.

- **Le geste** : passe la souris en va-et-vient sur ses cheveux, sans cliquer. Deux allers et
  retours suffisent, lents ou rapides (jusqu'à une seconde par passage) ; tu peux déborder de
  ses cheveux sur les côtés et au-dessus, pas sous ses yeux ;
- **debout, elle sourit** ;
- **assise ou allongée, elle ferme les yeux un moment** : les dessins de son clignement, le
  plus fermé tenu une seconde. Sans saut : elle attend le moment de sa boucle où son
  clignement commence, deux secondes et demie au plus après ta caresse ;
- **une fois toutes les vingt secondes au plus**, pour que cela reste un plaisir ;
- **ce qui ne la caresse pas** : traverser ses cheveux, s'y arrêter, trembler, lire une ligne
  de texte derrière elle, secouer la souris pour la retrouver, ou un glissé commencé dans une
  autre app ;
- **un clic ou une prise** pendant le geste se fait comme d'habitude, et l'annule ;
- **endormie, une caresse ne la réveille pas.** Rien non plus quand elle guette, tenue,
  cachée, pendant qu'on se parle, ni assise sur la musique ;
- **aucune permission** : seulement la position du curseur qu'elle lit déjà. Son journal dit
  « caressée : elle sourit » ou « caressée : elle ferme les yeux », jamais où était le curseur.

Les seuils du geste sont des constantes (`capri_core::caress` : `SWEEPS`, `TURN`, `TRAVEL`,
`MARGIN`, `WITHIN`).

Écrit et testé sans écran le 1er décembre 2026, relu à part puis corrigé (une caresse qui
débordait un peu de ses cheveux n'était presque jamais reconnue ; un glissé commencé dans une
autre app comptait ; ses yeux se fermaient par un saut de tout son dessin), images fixes
rendues et regardées ; **jamais essayé avec une vraie souris ni un trackpad** : la liste est
dans « État de validation ».

### Elle se tourne des deux côtés

Le septième lot, demandé le 29 novembre 2026, décidé le 2 décembre.

Son dessin n'est pas symétrique (une jambe noire, une rouge), donc un simple miroir « n'est
pas elle ». Son artiste a dessiné son côté gauche à part : 17 planches, rangées déjà
retournées pour être affichées en miroir. C'est **le seul miroir que Capri s'autorise** ;
jamais celui d'une planche ordinaire.

- **Assise et allongée, elle se tourne vers l'intérieur de l'écran** : dans la moitié gauche,
  elle regarde à droite, comme avant ; dans la moitié droite, elle regarde à gauche. Au
  milieu (10 % de l'écran), elle garde le côté qu'elle avait ;
- **elle choisit son côté en prenant une place** (fin d'un trajet, pose sur un bord, quand tu
  la lâches) et n'en change plus tant qu'elle y reste, même si tu traînes sa fenêtre à
  l'autre bout de l'écran. Il n'existe pas de dessin où elle pivote : elle ne bascule jamais
  au milieu de sa boucle ;
- **allongée, elle garde le côté qu'elle avait assise** : tournée, sa tête est à l'autre
  bout, et il lui faut la place de ce côté-là ;
- **tout suit son côté** : sa bouche, la musique, ses clignements, ses éclats, son arrivée et
  son départ, ce qui l'attrape, la zone de ses cheveux quand tu la caresses ;
- **debout, elle ne se tourne pas** pour l'instant : il n'existe pas de bouche debout de ce
  côté, et revenir à l'autre pour parler ferait sauter presque tout son dessin d'un coup.
  C'est une constante (`look::STANDS_TURNED`) ;
- **quand elle guette, rien ne change.**

Mémoire : ses deux côtés ne restent jamais chargés ensemble. Le côté dont elle a besoin se
charge à part (un dixième de seconde mesuré hors de l'app, un quart de seconde estimé dans
l'app, le temps d'un trajet), et l'autre est rendu une minute après. Au
repos, elle pèse autant qu'avant sur la carte graphique (122,2 Mo de textures, mesuré) ; le
temps de cette minute, 197,1 Mo.

Sans ces 17 planches, ou si un jeu manque, elle ne se tourne simplement pas dans cette pose.

**Pour la voir se tourner, il faut réinstaller** par `tools/install-macos.sh` après
`tools/fetch-assets.sh` : l'app emporte 17 images de plus (66 au lieu de 49), et une mise à
jour par son menu ne les apporterait pas. C'est pourquoi le numéro de ce que contient l'app
(`tools/macos/bundle-format`) passe à 3.

Écrit et testé sans écran le 2 décembre 2026, relu à part puis corrigé (un rechargement raté
de ses planches assises la laissait debout sur ses bords ; cachée pendant un trajet, ses deux
côtés restaient chargés ; elle ne s'asseyait plus près du bord gauche de l'écran), images
fixes rendues et regardées ; **pas encore regardé en mouvement** : la liste est dans « État
de validation ».

### Son rythme : ce qu'elle fait d'elle-même, et quand

Tout ce qui suit, elle le fait sans qu'on le lui demande. Les durées sont tirées au sort entre
deux bornes, avec une graine prise à l'horloge au lancement. Ce sont des constantes du code, pas
des réglages : leur nom est donné pour les retrouver (`capri_core::roam`, sauf mention).

**Au lancement**

| Quand | Ce qu'elle fait | Case de son menu |
|---|---|---|
| tout de suite | son intro : « de tout près », puis une entrée tirée au sort, puis un bonjour | « Intro au démarrage » |
| 20 à 40 s après (`FIRST`) | son premier changement de place | « Vivre sa vie » |
| 60 s après, puis une fois par jour (`update::schedule::GRACE`, `EVERY`) | elle regarde si une version existe | « Chercher les mises à jour » |
| tout de suite | elle lance Ollama, s'il est son cerveau sur cette machine et que rien n'y répond | « Se lancer à l'ouverture de session » |

**Changer de place** (case « Vivre sa vie »)

| Où elle est | Ce qu'elle fait | Constante |
|---|---|---|
| assise sur un bord | elle va sur un autre bord après 3 à 8 minutes | `SEATED` |
| debout en bas de l'écran | elle cherche un bord où s'asseoir toutes les 30 s à 2 minutes ; sans bord, elle ne change de place (vers une place où guetter, ou debout ailleurs) qu'après 3 à 8 minutes | `STANDING`, `SEATED` |
| en train de guetter | elle regarde toutes les 30 s à 2 minutes si un bord s'est libéré, et va s'y asseoir ; sinon elle change de place après 3 à 8 minutes | `LURKING`, `LURK_STAY` |
| en train de guetter, ta souris posée à côté d'elle | elle se retire après un quart de seconde et ressort ailleurs ; deux fois de suite au plus, puis elle se laisse approcher 3 minutes | `STARTLE`, `DODGES`, `TAME` |
| posée ou lâchée par toi, ou descendue par un de tes gestes (sa taille, une case décochée) | elle y reste 5 minutes | `BY_HAND` |
| son bord ou son côté parti sans geste (fenêtre fermée, recouverte, déplacée) | elle se choisit une autre place en 5 à 20 s | `LOST` |
| aucune place possible | elle réessaie 30 s plus tard | `NOWHERE` |
| tu viens de t'occuper d'elle | elle attend encore au moins 10 s | `PATIENCE` |

Elle ne part pas tant qu'on la tient ou qu'elle vole, qu'on lui parle, qu'elle parle, que le
champ de saisie est ouvert, qu'elle se balance sur la musique, que le curseur est sur elle,
qu'elle est cachée ou qu'elle se repose. « Changer de place », dans son menu, la fait partir
tout de suite.

Où elle va : sur un bord tiré au sort (les plus larges ont plus de chances, jamais le même deux
fois de suite quand un autre existe, de préférence sur une autre fenêtre, loin du curseur) ;
sans bord, derrière le côté d'une fenêtre, sinon à un bord de l'écran, et environ une fois sur
quatre debout en bas de l'écran.
Comment : elle se téléporte, dans un glitch dès qu'elle est debout à un bout du trajet, une fois
sur deux d'un bord à un autre ; debout, pour un trajet court vers la gauche (10 s
de marche au plus, `WALK_LONGEST`), elle y va en marchant ; vers un côté, elle sort de derrière
la fenêtre en 0,6 s (`body::GLIDE`).

**Ses petits mouvements**

| Ce qu'elle fait | Quand | Constante |
|---|---|---|
| un tour de sa boucle | toutes les 2,5 s | `look::TOUR` |
| debout, elle se balance en flottant | à chaque tour, dix poses, 0,8° au plus | `body::SWAY_DEGREES` |
| elle cligne des yeux | quatre fois en 20 s, espacées de 5 s, 2,5 s, 5 s puis 7,5 s, toujours dans cet ordre | `look::BLINKS` |
| son clignement à glitch | le dernier des quatre, une fois toutes les 20 s | `look::GLITCHY_BLINK` |
| assise, un éclat de glitch | 1 à 4 minutes après le précédent | `FIDGET` |
| elle sourit quand Claude Code finit son tour | une fois par minute au plus, jamais pendant qu'on se parle | `look::CHEER_EVERY` |
| caressée, elle sourit (debout) ou ferme les yeux (assise, allongée) | une fois toutes les vingt secondes au plus, jamais endormie | `look::CARESS_EVERY` |
| un gros glitch quand une commande de Claude Code échoue | une fois toutes les dix secondes au plus, jamais endormie | `look::JOLT_EVERY` |
| elle vient à côté du curseur quand Claude Code attend ta réponse | si l'attente dure deux secondes ; elle reste cinq minutes au plus | `summon::WAITS_AT_LEAST`, `WAIT_LONGEST` |
| elle suit le curseur pendant cette attente | le curseur loin d'elle trois secondes d'affilée ; jamais deux arrivées à moins de dix secondes | `summon::FOLLOW_AFTER`, `FOLLOW_EVERY` |
| assise, elle se balance | tant qu'un lecteur connu (Spotify, Musique) annonce qu'il joue | « Se balancer sur la musique » |

**Son repos** (case « Vivre sa vie » ; tranquille veut dire : ni clic, ni prise, ni conversation, et, assise, pas de musique)

| Où elle en est | Ce qu'elle fait | Constante |
|---|---|---|
| assise et tranquille | elle s'allonge après 6 à 12 minutes | `LIE_AFTER` |
| allongée et tranquille | elle s'endort après 3 à 6 minutes | `DOZE_AFTER` |
| allongée, éveillée | elle se rassoit après 10 à 20 minutes | `UP_AWAKE` |
| endormie, allongée ou debout | elle se réveille après 20 à 40 minutes | `UP_ASLEEP` |
| debout, immobile et tranquille | elle s'endort debout après 10 à 20 minutes | `STAND_DOZE_AFTER` |
| allongée d'affilée | jamais plus d'une heure | `LIE_LONGEST` |

Un clic, une prise, lui parler, ou Claude Code qui attend ta réponse la réveillent (et, si son
attente dure, elle vient alors près du curseur). Une caresse ne la réveille pas. Elle ne se
repose pas quand elle guette.

## Jalon 4 : lui parler

**⌃⌥P** (Ctrl+Alt+P), ou « Parler à Capri » dans son menu, ouvre un champ de saisie sous ses
pieds. Entrée envoie, Échap ou un clic ailleurs referme, et le clavier revient tout seul à la
fenêtre où tu étais. Elle répond dans une bulle au-dessus d'elle, qui se remplit mot après mot et
tourne ses pages au rythme de la lecture. Le champ de saisie n'existe encore que sur macOS.

### Lui donner un cerveau

Sans réglage, elle n'a **pas de cerveau** : elle répète ce qu'on lui dit, et rien ne part sur le
réseau. Pour qu'elle réponde vraiment, donne-lui un modèle. Sur macOS, tout ce qui suit se règle
aussi sans terminal, dans sa [fenêtre de réglages](#ses-réglages-sans-terminal) ; les commandes
restent, et les deux disent et font la même chose.

**Sur ta machine**, servi par [Ollama](https://ollama.com) ou [LM Studio](https://lmstudio.ai) :
ni compte, ni clé, et la conversation ne quitte pas ta machine (sauf avec un modèle « cloud »
d'Ollama : voir plus bas).

```bash
brew install ollama
ollama serve                              # ou, pour qu'il démarre tout seul : brew services start ollama
ollama pull <modèle>                      # à choisir sur ollama.com/library, selon ta mémoire
./target/release/capri chat use ollama    # prend le modèle installé (--model <nom> s'il y en a plusieurs)
./target/release/capri chat use lmstudio  # ou LM Studio, son serveur local démarré
./target/release/capri chat test          # lui parler depuis le terminal
./target/release/capri chat status        # quel cerveau elle utilise, où part ce qu'on lui dit, et s'il répond
./target/release/capri chat off           # lui retirer son cerveau
```

Sur macOS, Capri peut aussi lancer Ollama elle-même quand il ne tourne pas : coche « Se lancer à
l'ouverture de session » dans son menu ([plus bas](#se-lancer-à-louverture-de-session)).

**Chez un fournisseur, sur Internet** : [OpenRouter](https://openrouter.ai),
[DeepSeek](https://platform.deepseek.com), [ProxyAPI](https://proxyapi.ru),
[Ollama en ligne](https://docs.ollama.com/cloud) (les serveurs d'Ollama, joints directement, avec
une clé créée sur <https://ollama.com/settings/keys>), ou tout autre serveur qui parle le format
« chat completions » d'OpenAI. Il faut un compte chez lui et sa clé d'API, et
**ce que tu dis à Capri part alors chez lui**, avec sa personnalité, à chaque message :
`capri chat use` le rappelle.

```bash
./target/release/capri chat key openrouter                # colle la clé : elle ne s'affiche pas
pbpaste | ./target/release/capri chat key openrouter      # ou depuis le presse-papiers (macOS)
./target/release/capri chat models openrouter <mot>       # chercher le nom d'un modèle
./target/release/capri chat use openrouter --model <nom>  # le nom est obligatoire chez un fournisseur
./target/release/capri chat test
./target/release/capri chat key openrouter --forget       # retirer la clé du trousseau
```

**L'API d'Anthropic** (Claude comme cerveau) : elle n'est pas compatible OpenAI, Capri parle son
format à elle (en-tête `x-api-key`, version `2026-10-21`, corps et flux propres). Il faut une
**clé d'API**, créée dans la [Console d'Anthropic](https://platform.claude.com), facturée à
l'usage par Anthropic : Capri ne se sert jamais de ton abonnement Claude, ni de Claude Code, ni
d'un jeton de connexion, ni des variables `ANTHROPIC_API_KEY` ou `ANTHROPIC_AUTH_TOKEN`. La clé
se donne et se range comme les autres :

```bash
./target/release/capri chat key anthropic                 # rangée pour api.anthropic.com:443
./target/release/capri chat models anthropic <mot>        # les modèles que ta clé peut utiliser
./target/release/capri chat use anthropic --model <nom>   # aucun nom n'est écrit dans Capri
./target/release/capri chat test
```

Une clé est donnée **pour une adresse** : celle de `--url` (`capri chat key custom --url
https://…`), sinon celle du cerveau choisi s'il est de ce fournisseur, sinon son adresse habituelle.
La commande dit toujours pour laquelle elle la range, et un serveur personnalisé sans adresse
choisie demande `--url`.

| fournisseur  | adresse par défaut             | clé                                         |
| ------------ | ------------------------------ | ------------------------------------------- |
| `ollama`     | `http://localhost:11434/v1`    | aucune                                      |
| `lmstudio`   | `http://localhost:1234/v1`     | facultative (si tu en exiges une dans LM Studio) |
| `openrouter` | `https://openrouter.ai/api/v1` | obligatoire                                 |
| `deepseek`   | `https://api.deepseek.com`     | obligatoire                                 |
| `proxyapi`   | `https://api.proxyapi.ru/v1`   | obligatoire                                 |
| `ollama-cloud` | `https://ollama.com/v1`      | obligatoire                                 |
| `anthropic`  | `https://api.anthropic.com/v1` | obligatoire (une clé d'API, pas l'abonnement) |
| `custom`     | à donner avec `--url`          | facultative                                 |

`--url` remplace l'adresse de n'importe lequel, par exemple `--url http://192.168.1.20:11434/v1`
pour un Ollama qui tourne ailleurs chez toi. La clé ne suit pas : celle de l'adresse habituelle
n'est jamais envoyée à une autre. Les adresses viennent de la documentation de chaque
fournisseur, relue le 10 novembre 2026 (le 11 pour Anthropic).

Le choix vaut dès ta phrase suivante, sans relancer Capri. Dans son menu, « La faire taire » coupe
sa réponse (le modèle cesse d'écrire) et « Nouvelle conversation » lui fait oublier ce qui s'est
dit ; elle garde en mémoire les 24 dernières prises de parole, et rien n'est écrit sur le disque.

Sa personnalité tient en quelques lignes, qui sont les nôtres et pas une citation de la série.
Pour la changer, écris la tienne dans `persona.md`, dans le dossier de ses réglages (sur macOS,
`~/Library/Application Support/Capri/`) : `capri chat status` en donne le chemin.

Ce que Capri garantit :

- **seules sa personnalité et la conversation partent vers le modèle** : jamais ce que fait
  Claude Code, ni rien d'autre de ta machine ;
- **elle ne parle qu'à l'adresse choisie** : aucun proxy, même si l'environnement en déclare un,
  aucune redirection suivie, et aucun en-tête qui la présente au fournisseur (seul part celui de
  la bibliothèque HTTP, `User-Agent: ureq/<version>`, qui ne nomme pas Capri) ;
- **en clair (`http://`), seulement vers cette machine ou un réseau privé** donné par son adresse
  IP. Toute autre adresse en `http://` est refusée ;
- **en `https://`, le TLS du système** (Security.framework sur macOS, SChannel sur Windows) et les
  certificats auxquels il fait confiance : un certificat refusé arrête tout, avant le moindre mot ;
- **la clé ne vit que dans le trousseau du système** (le trousseau de session sur macOS, le
  Gestionnaire d'identification sur Windows) : jamais dans `chat.json` ni ailleurs sur le disque,
  jamais dans le journal, jamais à l'écran, jamais en argument d'une commande.
  `capri chat status` dit si elle est là, sans la montrer ;
- **une clé est liée à l'adresse pour laquelle elle a été donnée** : son nom dans le trousseau
  dit le fournisseur et l'adresse, hôte et port (`openrouter@openrouter.ai:443`), elle n'est lue
  que pour cette adresse, et `capri-net` refuse de la mettre dans une requête vers une autre.
  Choisir une autre adresse (`--url`, un autre port, `localhost` au lieu de `127.0.0.1`) ne
  l'emporte jamais : il faut en donner une pour celle-là ;
- **une clé ne part jamais en clair** : seulement en `https://`, ou vers cette machine même,
  jamais en `http://` sur le réseau, même privé. Un fournisseur qui n'en prend pas (l'Ollama de ta
  machine) n'en reçoit jamais ;
- si un fournisseur répète la clé dans un message d'erreur, elle y est masquée ; une clé refusée
  se dit dans sa bulle, avec la commande pour la remettre ;
- **tout est borné** : le temps de connexion, le silence du serveur (deux minutes), la longueur
  d'une réponse.

Ce qu'il faut savoir :

- **sur macOS, un élément du trousseau appartient à l'app qui l'a rangé**. Une autre app doit
  en demander l'accès, et macOS te pose la question : c'est ce qui devrait arriver quand
  `Capri.app` lit une clé rangée depuis le terminal, ou après une reconstruction. Réponds
  « Toujours autoriser ». Cette demande n'a pas encore été vue à la main ;
- une clé par fournisseur et par adresse : deux serveurs personnalisés, ou deux ports de la même
  machine, ont chacun la leur ;
- une clé rangée par une version précédente de Capri (sous le nom du fournisseur seul, sans
  adresse) n'est **jamais envoyée** : `capri chat status` la signale. Redonne-la
  (`capri chat key <fournisseur>`), ce qui retire l'ancienne ; `--forget` la retire aussi ;
- taper la clé au terminal passe, sur macOS, par `readpassphrase(3)` du système : un Ctrl+C rend
  l'écho du terminal avant d'arrêter la commande. Sur Windows, ce que laisse un Ctrl+C n'a pas
  été vérifié ;
- « La faire taire » ferme la connexion, mais un fournisseur peut compter la réponse entière quand
  même : OpenRouter le précise pour une partie des fournisseurs qu'il sert ;
- sous Linux, ni `https://` ni trousseau (il y faudrait OpenSSL et un autre trousseau) : seulement
  un modèle sur la machine ou le réseau privé ;
- **un modèle « cloud » d'Ollama ne reste pas sur ta machine**, même demandé à l'Ollama local :
  sa documentation les nomme `…:cloud` ou `…-cloud`, et l'Ollama connecté (`ollama signin`) les
  relaie vers ses serveurs. Capri reconnaît ces noms et le dit (`capri chat use`, `capri chat
  status`) au lieu de promettre que rien ne sort ; un modèle « cloud » nommé autrement ne serait pas
  reconnu ;
- Ollama décharge le modèle après quelques minutes sans rien lui demander : la réponse suivante
  met alors quelques secondes à commencer ;
- avec un modèle « à réflexion », la bulle reste sur « … » pendant qu'il réfléchit : il n'y a pas
  encore de réglage pour l'en empêcher ;
- si tu la fais taire avant son premier mot, la connexion n'est fermée qu'au premier signe du
  serveur ;
- un modèle écrit volontiers du Markdown : les signes sont retirés à l'affichage, les mots restent ;
- **avec Anthropic** : chaque message demande au plus 16 000 jetons de réponse (`max_tokens`,
  obligatoire chez lui : la réflexion du modèle compte dedans), sous le plafond de chacun des
  modèles d'après sa documentation (64 000 au moins) ; seuls les jetons produits sont facturés.
  Capri n'envoie ni `temperature`, ni réglage de la réflexion : les modèles récents réfléchissent
  d'eux-mêmes, sans rien en montrer, et la bulle reste sur « … » pendant ce temps. Si le modèle
  décline une demande, elle le dit (« Le modèle d'Anthropic a décliné cette demande. Essaie de la
  dire autrement. ») ; ce qu'il avait déjà écrit reste affiché, mais n'entre pas dans la
  conversation. Pas de repli vers un autre modèle : Anthropic ne le propose que pour certains
  modèles. Une réponse arrivée au plafond est gardée telle quelle, comme chez les autres.

### Sa voix

Capri peut dire ses réponses à voix haute, avec une voix du système : rien n'est téléchargé, et
rien n'est envoyé nulle part. Chaque phrase est dite dès qu'elle est complète, pendant que le
modèle écrit la suite.

```bash
./target/release/capri voice on           # ou « Activer sa voix » dans son menu
./target/release/capri voice test         # l'écouter depuis le terminal
./target/release/capri voice list         # les voix françaises installées
./target/release/capri voice use <nom>    # en choisir une (auto : la meilleure installée)
./target/release/capri voice off
```

- « La faire taire », ou une nouvelle phrase, coupe sa voix en même temps que sa réponse ; la
  cacher (⌃⌥C) la met en pause ;
- les émojis ne sont pas lus, et une panne (modèle injoignable) reste écrite dans sa bulle ;
- par défaut, elle prend la meilleure voix française de femme installée. Un Mac n'est livré
  qu'avec des voix de base, assez synthétiques : de meilleures se téléchargent dans Réglages
  Système > Accessibilité > Lire et énoncer > Voix système (libellés de macOS 27) ;
- ce n'est **pas** la voix de la série, et ça ne le sera pas : pas de clonage de la voix d'une
  comédienne ;
- macOS seulement pour l'instant. La bulle et la voix avancent chacune à son rythme, et sa
  bouche ne bouge pas.

#### Ses effets de voix

Capri est une construct, une conscience numérique : plutôt que d'imiter une voix, on le fait
entendre par le son. Un **effet** est un traitement appliqué à sa voix **après** la synthèse, sur
ta machine, avec les unités d'effet du système (réverbération, délai, distorsion, égaliseur
d'AVFAudio). Ce n'est ni une autre voix, ni une voix téléchargée, ni un modèle : la même voix du
système, passée dans une chaîne de traitements, en mémoire. Rien n'est enregistré ni envoyé.

```bash
./target/release/capri voice effect construct   # natural (aucun), construct, radio, hologram
./target/release/capri voice intensity 2        # 1 légère, 2 moyenne, 3 forte
./target/release/capri voice pitch -1           # sa hauteur, de -2 (plus grave) à 2 (plus aiguë)
./target/release/capri voice rate 1             # son débit, de -2 (lent) à 2 (rapide)
./target/release/capri voice status             # tout ce qui précède, en clair
./target/release/capri voice test               # l'écouter, effet compris
```

Ou, sans terminal, dans la rubrique « Voix » de sa fenêtre de réglages : quatre listes, et
« Écouter ». Les deux écrivent le même `voice.json`, avec les mêmes noms et les mêmes règles.
Choisi dans la fenêtre, le changement vaut dès sa phrase suivante, même au milieu d'une réponse ;
en ligne de commande, dès sa réponse suivante.

| effet | ce qui le compose | ce qu'on devrait entendre |
| ----- | ----------------- | ------------------------- |
| **Naturelle** (par défaut) | rien | la voix du système, exactement comme avant les effets |
| **Construct** | un peu de son « décimé » (moins de bits, moins d'échantillons), une bosse de présence vers 2,8 kHz, une petite salle | un léger grain électronique et un peu d'espace, la voix restant nette |
| **Liaison radio** | une légère saturation, une bande étroite (environ 400 Hz à 3,4 kHz en intensité moyenne, plus étroite si elle monte), une bosse vers 1,7 kHz | une voix serrée et un peu saturée, comme dans un casque de liaison ; un peu moins forte que les autres |
| **Hologramme** | du son décimé, des aigus relevés, des échos très rapprochés (22 ms) et réinjectés, une réverbération de plaque | plus marqué : un timbre métallique, en peigne, du grain et une réverbération brillante |

L'**intensité** (légère, moyenne, forte) dose ce qui est mélangé au son d'origine (×0,6, ×1, ×1,5)
et, pour la radio, resserre la bande. Elle n'agit pas sur « Naturelle ». La **hauteur** et le
**débit** ont cinq crans chacun, normaux par défaut ; ils valent avec ou sans effet. Les valeurs
viennent de mesures sur les voix de ce Mac (sans les écouter : fréquence fondamentale et durée
d'une même phrase) : le système monte la hauteur fidèlement mais la descend moins qu'annoncé sur
les voix de base (« plus grave » la baisse d'environ 12 %, « plus aiguë » la monte de 14 %), et
son débit n'est pas linéaire (« lent » : environ ×0,8, « rapide » : environ ×1,25). Une voix
téléchargée peut y répondre autrement.

Les préréglages sont les nôtres. L'idée d'effets de lecture vient de CapriChooms/CapriCore
(GPL-3.0) : ni son code ni ses valeurs ne sont repris.

Ce que Capri garantit :

- **« Naturelle » sonne comme avant** : la phrase suit exactement le même chemin qu'avant les
  effets. À la hauteur et au débit normaux, rien d'autre que la voix n'est demandé au système
  (même une valeur égale à la normale change le rendu de certaines voix : mesuré) ;
- **une panne des effets ne la rend jamais muette** : si la chaîne ne peut pas être montée, si le
  son de la voix est dans un format inattendu, si le moteur audio ne démarre pas ou s'arrête (un
  casque qu'on branche, par exemple), si le son ne sort pas ou si le système ne rend rien, ce qui
  n'a pas été joué jusqu'au bout est redit sans effet, avec une ligne dans le journal. Les effets
  sont retentés à sa réponse suivante ;
- tout ce que fait sa voix marche aussi avec effets : les phrases s'enchaînent dans l'ordre pendant
  que la réponse arrive, « La faire taire » coupe net (la queue de réverbération comprise), la
  cacher met en pause et la montrer reprend, et la ligne de Claude Code attend qu'elle ait fini ;
- le moteur audio ne tourne que pendant qu'elle parle, plus une seconde et demie pour la queue
  d'une réverbération.

Limites :

- **ces effets n'ont été écoutés que dans l'ensemble** : composés et mesurés sans être écoutés,
  ils l'ont été le 11 novembre 2026 depuis `Capri.app` (« cela fonctionne bien »), sans retour
  préréglage par préréglage (voir plus bas ce qu'il reste à vérifier à l'oreille) ;
- avec un effet, une phrase est d'abord rendue en mémoire, puis jouée : le début peut arriver une
  fraction de seconde plus tard que sans effet. Le passage de la voix mono au moteur stéréo baisse
  chaque canal d'environ 1,4 dB par rapport au son rendu (mesuré hors ligne) ; comparé au chemin
  direct, le niveau n'a pas été mesuré ;
- si le moteur s'arrête au milieu d'une phrase, cette phrase est redite depuis son début, sans
  effet ;
- Rust ne sait pas attraper une exception Objective-C, que lève AVFAudio sur un format ou un
  branchement invalide : chaque condition documentée est vérifiée avant l'appel, mais un
  changement de sortie audio à l'instant exact où le lecteur démarre reste un risque (non
  observé) ;
- macOS seulement, comme sa voix.

### Lui parler au micro

Deux façons de lui parler avec **⌃⌥D** (Ctrl+Alt+D, comme « dicter »). Ce que tu as dit lui est
envoyé comme si tu l'avais tapé, et une bulle bleue montre ce qu'elle comprend pendant que tu
parles.

- **un appui bref** (relâché en moins d'un tiers de seconde), puis tu parles : le micro reste ouvert, et c'est
  elle qui comprend que tu as fini et l'envoie. Tu peux aussi finir toi-même, en appuyant une
  seconde fois : elle envoie tout de suite ce qu'elle a compris ;
- **maintenir** la touche, parler, relâcher : comme avant, c'est le relâchement qui termine.

Le menu (« Lui parler au micro ») fait comme l'appui bref : un clic pour commencer, un second pour
finir tout de suite.

```bash
./tools/install-macos.sh                  # fabrique Capri.app et l'installe dans /Applications
open /Applications/Capri.app              # quitte d'abord une Capri déjà lancée
./target/release/capri ear status         # si elle peut t'écouter, et sinon pourquoi
```

(`./tools/bundle-macos.sh` seul fabrique `target/Capri.app` sans l'installer : voir
[Installer et lancer](#installer-et-lancer).)

- **le son ne quitte pas ta machine** : la transcription est faite par la reconnaissance vocale
  de macOS, exigée sur l'appareil. Si le système ne sait pas transcrire le français sans passer
  par ses serveurs, Capri refuse d'écouter plutôt que d'envoyer ta voix ;
- **le micro ne s'ouvre que sur un geste de ta part** (le raccourci ou le menu), **et il se
  referme toujours tout seul** (le témoin orange de macOS le montre), et rien n'est enregistré.
  Il se ferme : quand tu relâches la touche maintenue ; quand tu appuies une seconde fois ; en
  écoute libre, quand elle comprend que tu as fini (**1,5 s** sans nouveau texte après des mots
  compris) ou qu'il n'y a rien à entendre (**7 s** sans un seul mot : rien n'est envoyé) ; et, dans
  tous les cas, au bout de **55 secondes** au plus (Apple limite une reconnaissance à une minute).
  Elle n'écoute jamais en permanence, n'a pas de mot d'éveil, et ne rouvre jamais le micro d'elle-même,
  pas même après avoir répondu : il faut un nouveau geste ;
- **elle ne mesure pas le son** pour détecter la fin : elle regarde quand le texte compris a cessé
  de changer. Si tu fais de longues pauses en parlant, elle peut t'envoyer avant la fin de ta
  phrase : maintiens alors la touche, qui ne coupe jamais sur un silence. Ce que tu dis n'est
  jamais écrit dans le journal ;
- **il faut la lancer depuis `Capri.app`** : macOS n'accorde le micro et la reconnaissance vocale
  qu'à une app qui dit pourquoi elle les veut. À la première écoute, il te pose les deux
  questions ; réponds, puis recommence. Lancée nue (`cargo run`), Capri garde tout le reste et dit
  simplement qu'elle ne peut pas t'écouter ;
- macOS rattache ses permissions à la signature de l'app. Signée « ad hoc » (sans identité de
  signature dans ton trousseau), elle en change à chaque reconstruction, et il les redemande
  après chacune ; signée avec une identité « Developer ID Application », ce qu'il en retient ne
  change plus (voir « Sa signature », dans l'installation) ;
- quand tu commences à parler, elle se tait. Le micro met un instant à s'ouvrir : laisse passer
  une demi-seconde avant ton premier mot ;
- les délais (appui bref, silence, attente d'un premier mot, durée maximale) sont des constantes
  de `capri_chat::dictation`, pas des réglages. macOS seulement.

### Capri dans Claude Code

Pour qui a un abonnement Claude : **Capri ne lance jamais Claude Code et ne se sert jamais de ton
abonnement** (Anthropic n'autorise pas une app tierce à le faire ; pour lui donner Claude comme
cerveau, il faut une clé d'API : voir [plus haut](#lui-donner-un-cerveau)). C'est l'inverse : tu
parles à Claude Code dans tes propres sessions, comme d'habitude ; il y prend la personnalité de
Capri (un [style de sortie](https://code.claude.com/docs/en/output-styles)) et finit chaque
réponse par une ligne pour elle ; Capri, sur ton bureau, la dit dans sa bulle, et à voix haute si
sa voix est activée (le **miroir**).

```bash
./target/release/capri hook install          # le bandeau, s'il n'est pas déjà branché
./target/release/capri hook style install    # le style, dans ~/.claude/output-styles/capri.md
./target/release/capri hook mirror on        # le miroir, désactivé par défaut
./target/release/capri hook status           # où en sont les trois
```

Puis, **dans Claude Code** : `/output-style Capri` (ou `/config`, puis *Output style*). Tout cela
se fait aussi sans terminal, dans la rubrique « Claude Code » de sa fenêtre de réglages.

**Le style.** Ses consignes sont les nôtres, pas une citation de la série : Claude Code reste un
outil de travail (`keep-coding-instructions: true` garde ses consignes de développement), tutoie,
parle comme Capri, et termine chaque réponse par une ligne seule qui commence par `[Capri]`, une
ou deux phrases courtes en français, faites pour être dites, sans nom de fichier, commande ni
résultat. Pourquoi `[Capri]` : un mot entre crochets en tête de ligne est simple à écrire pour un
modèle et n'ouvre jamais par hasard une ligne de prose, de liste ou de titre ; « Capri : »
pourrait commencer n'importe quelle phrase d'une session qui travaille justement sur Capri.

- Capri n'écrit le style que si tu le demandes, dans le dossier de Claude Code (celui de
  `CLAUDE_CONFIG_DIR` si tu l'as définie), d'un seul coup. Elle ne touche jamais à un fichier
  `capri.md` qui n'est pas le sien (le sien porte une ligne `# capri-managed` dans son en-tête ;
  retire-la pour garder le fichier à toi). `capri hook style uninstall` ne retire que le sien.
- **Capri ne l'active pas**, et ne touche pas à ton `settings.json` pour cela : c'est toi qui le
  choisis. D'après la documentation de Claude Code, ce choix vaut pour le projet où tu le fais
  (il est rangé dans son `.claude/settings.local.json`), `/output-style default` revient au style
  habituel, et une session ouverte avant l'installation ne voit le style qu'une fois relancée.
  Pour l'avoir dans tous tes projets, c'est `"outputStyle": "Capri"` dans ton
  `~/.claude/settings.json`, à écrire toi-même.
- Un style est une consigne, pas une garantie (la documentation le dit) : si Claude oublie sa
  ligne, Capri ne dit rien. Ses consignes partent avec chaque requête (le cache des prompts en
  réduit le coût). `keep-coding-instructions` n'agit qu'avec le prompt système complet de Claude
  Code ; selon la documentation, `CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT=0` l'impose.

**Le miroir** est désactivé par défaut. Activé, à la fin de chaque réponse de Claude Code (dans la
session principale, pas dans un sous-agent), le hook cherche la dernière ligne qui commence par
`[Capri]` (hors des blocs de code) et ne transmet qu'elle, bornée à 240 caractères, par le même
canal local que le bandeau. Avec [répondre depuis Capri](#répondre-à-claude-depuis-capri), éteint
lui aussi, c'est la seule exception à « le hook ne transmet rien de ce
qu'écrit Claude », et elle est étroite :

- activé par toi seulement (`capri hook mirror on`, ou la case de la fenêtre) ; désactivé, le hook
  ne lit même pas la réponse de Claude, et ce qu'il envoie est exactement ce qu'il envoyait avant ;
- une seule ligne, aucune autre partie de la réponse ; rien n'est gardé, ni envoyé ailleurs, ni
  écrit dans le journal (sa longueur seulement) ; elle n'entre pas dans la conversation que Capri
  envoie à son propre cerveau ;
- **ce qu'on ne peut pas garantir** : cette ligne est écrite par Claude, qui pourrait y citer un
  nom de fichier ou un bout de résultat malgré les consignes du style. Elle peut être lue à voix
  haute.

Capri la dit comme une réponse : dans sa bulle, à voix haute si sa voix est activée, et « La
faire taire » la coupe. Ce que tu lui dis (au clavier ou au micro) et ce qu'elle te répond passent
avant : une ligne arrivée pendant qu'elle parle attend qu'elle ait fini. Seule la plus récente
attend, deux minutes au plus, et elle est oubliée si tu envoies un nouveau prompt dans la même
session, si tu la fais taire, ou si tu désactives le miroir. Cachée, elle ne la dit pas. Sans
ligne, le bandeau « Claude a fini » ne change pas.

## Ses réglages, sans terminal

Sur macOS, **« Réglages… »** dans son menu (icône de la barre des menus, ou clic droit sur elle)
ouvre la fenêtre « Réglages de Capri ». Elle prend le clavier, et le rend à la fenêtre où tu
étais quand tu la fermes (bouton rouge, ⌘W ou Échap) ; Capri continue de flotter pendant ce
temps.

Elle se présente comme Réglages Système : à gauche, une barre latérale avec son portrait (son
visage, recadré dans un de ses dessins debout), le titre de la fenêtre, et ses trois rubriques
(Cerveau, Voix, Claude Code), chacune avec son icône et, quand il y a de quoi, une pastille d'état
(un cerveau choisi, sa voix activée, Claude Code branché : vert ; à reprendre : orange ; illisible :
rouge) ; à droite, la rubrique choisie, en cartes arrondies : le libellé de chaque ligne à gauche,
son contrôle à droite. Ce qui dit où on en est s'affiche avec une pastille de couleur (vert, orange,
rouge, gris pendant une opération) ; les explications, en petit et en gris ; les cases à cocher
sont des interrupteurs. La rubrique choisie et le bouton principal d'une carte (« Enregistrer la
clé », « Utiliser ce cerveau », « Brancher », « Installer le style Capri ») sont de son violet,
celui de ses doubles quand elle se matérialise. Claire ou sombre comme le système. Les réglages et
les textes sont les mêmes qu'avant cette présentation, rien d'autre ne change (un seul mot : « la
raison est affichée dans cette rubrique », et non plus « dans cet onglet »). Écrite et rendue en
images le 9 décembre 2026, passée par la répétition de la vraie fenêtre, relue à part puis
corrigée ; regardée et validée le 10 décembre 2026, dans l'ensemble, pas point par point. Avec un
interrupteur, c'est lui qu'on clique : son titre ne le bascule pas. La rouvrir ramène la même fenêtre devant. ⌘V, ⌘C, ⌘X, ⌘A et ⌘Z marchent dans ses champs
(et désormais dans le champ où on lui parle). ⌘Q et ⌘H, dans cette fenêtre comme dans le champ où
on lui parle (⌃⌥P), ne ferment que celui-ci, comme ⌘W ou Échap : Capri ne se quitte que par
« Quitter » dans son menu. Ce qu'elle dit dans sa bulle, et ce que dit la fenêtre, ne renvoie
jamais à une commande de terminal : la bulle dit d'ouvrir « Réglages… » dans son menu, la fenêtre
dit quoi faire sur place (seules les commandes `capri chat` et `capri voice` gardent les leurs).

**Cerveau**

- le **fournisseur**, dans une liste (« Aucun » : elle répète ce qu'on lui dit), et son
  **adresse**, préremplie, modifiable (Entrée la valide) ;
- dès qu'un fournisseur est choisi dans la liste, avant qu'il devienne son cerveau, la phrase qui
  dit **où part ce que tu lui dis** (la même que `capri chat use`), en orange quand c'est sur
  Internet ;
- la **clé** : la fenêtre dit s'il y en a une pour l'adresse affichée (« Une clé est rangée pour
  openrouter.ai:443 », « Aucune clé pour cette adresse »), sans jamais la montrer. Colle-la dans
  le champ (rien ne s'affiche), puis « Enregistrer la clé » (ou Entrée) : elle va dans le
  trousseau, pour cette adresse seulement, et le champ se vide, avec ce que ⌘Z pourrait y
  remettre. « Retirer la clé » l'en retire. La clé reste dans ton presse-papiers, d'où tu l'as
  collée : Capri n'y touche pas. Mêmes règles qu'en ligne de commande : jamais en clair, jamais
  vers une autre adresse ;
- le **modèle** : la liste vient du serveur. Celle d'un serveur de ta machine est demandée
  d'elle-même ; ailleurs, seulement quand tu appuies sur « Demander la liste » (et jamais sans la
  clé qu'il exige). Chez un fournisseur qui en propose des centaines, un champ de recherche, et
  30 résultats au plus ;
- **Essayer** lui dit « Présente-toi en une phrase. » avec ce qui est affiché, et montre sa
  réponse, ou la panne, dans les mêmes mots que `capri chat test` mais avec le conseil de la
  fenêtre (« remets-la ci-dessus ») au lieu d'une commande ;
- **Utiliser ce cerveau** l'écrit dans `chat.json` : elle s'en sert dès ta phrase suivante.

**Voix** : la voix activée ou non, le choix parmi les voix françaises installées (avec leur
qualité ; « Automatique » : la meilleure), l'effet (chacun avec ce qu'on devrait entendre), son
intensité (éteinte pour « Naturelle »), la hauteur et le débit, une note qui dit ce que sont les
effets et ce qu'ils ne sont pas, et « Écouter », qui fait entendre ce qui est choisi. Mêmes
réglages que `capri voice` (`voice.json`) ; un changement vaut dès sa phrase suivante.

**Claude Code** : où en est le branchement du hook (dans quel `settings.json`, combien
d'événements, un binaire `capri-hook` introuvable, `disableAllHooks`), avec « Brancher » et
« Débrancher », qui font exactement ce que font `capri hook install` et `capri hook uninstall`
(sauvegarde datée, réécriture à l'octet près ou refus) ; [répondre depuis
Capri](#répondre-à-claude-depuis-capri), éteint par défaut, avec ce qui est lu ; le style de sortie, avec « Installer le
style Capri » et « Retirer », et ce qu'il faut taper dans Claude Code pour le choisir ; la case du
miroir, avec ce qu'elle fait, dit avant qu'on la coche, et ce qui manque encore pour qu'une ligne
arrive (le hook pas branché, le style pas installé). Le menu et la fenêtre restent d'accord.

La fenêtre relit les fichiers et le trousseau chaque fois qu'elle s'ouvre : un changement fait
en ligne de commande s'y voit à la réouverture.

Pour la regarder sans l'ouvrir (binaire de débogage) : `capri settings shots <dossier>` construit
la vraie fenêtre sans la montrer, la nourrit de faux réglages (aucun de tes fichiers, ni trousseau,
ni réseau) et écrit une image PNG par rubrique et par état, en clair et en sombre. Le dossier doit
être hors du dépôt : ces images montrent son portrait, et un dossier du dépôt est refusé sans rien
écrire. Ce rendu ne
montre ni le matériau translucide de la barre latérale (un aplat), ni l'ombre de la fenêtre, ni
les couleurs d'une fenêtre active (ses boutons principaux et ses interrupteurs y sont gris) :
cela se regarde à l'écran.

Ce qui reste en ligne de commande : `capri ear status`, `capri chat status` (qui interroge aussi
le serveur), et sa personnalité (`persona.md`). Sous Windows, il n'y a pas encore de fenêtre de
réglages : « Réglages… » le dit, et tout passe par `capri chat`, `capri voice` et `capri hook`.

## Se lancer à l'ouverture de session

Sur macOS, **« Se lancer à l'ouverture de session »** dans son menu (icône de la barre des menus,
ou clic droit sur elle), décochée par défaut. Cochée, deux choses :

- **Capri se lance toute seule** quand tu ouvres ta session, sans passer au premier plan ;
- **à chaque lancement** (à l'ouverture de session ou à la main), si son cerveau est **Ollama sur
  cette machine** (`http://localhost:11434/v1`, ou une autre adresse de la machine) et que rien n'y
  répond, **elle lance Ollama**, et le dit : « J'ai lancé Ollama, mon cerveau est prêt ». Si
  quelque chose y répond déjà, elle ne fait rien et ne dit rien. Cocher la case regarde aussi tout
  de suite.

Décochée, elle ne lance jamais rien. Elle dit dans son bandeau ce qu'elle vient de faire : « Je me
lancerai à l'ouverture de ta session, et Ollama avec moi » (ou sans Ollama, si ce n'est pas son
cerveau ici), « Je ne me lancerai plus à l'ouverture de ta session ».

**Comment elle s'inscrit.** Par un agent de lancement de ton utilisateur,
`~/Library/LaunchAgents/local.capri-daemon.capri.login.plist`, qui ne fait qu'une chose :
`/usr/bin/open -g -a <ton Capri.app>`, c'est-à-dire ouvrir l'app comme un double-clic (ses
permissions, le micro par exemple, restent celles de l'app). La case dit si ce fichier est là,
rien d'autre ne le retient. Il est écrit d'un seul coup et signé d'un commentaire `capri-managed` :
Capri n'écrase ni ne retire jamais un fichier qui ne porte pas cette signature, ni un lien, et ne
touche à aucun autre fichier du dossier. Décocher retire ce fichier, et rien d'autre (elle ne
demande rien à `launchctl` : la tâche déjà chargée dans ta session y reste jusqu'à ce que tu la
fermes, sans plus jamais rien lancer). Si tu déplaces `Capri.app`, l'inscription se répare au
lancement suivant, case cochée, depuis la nouvelle place ; une seconde copie de l'app ne la prend
pas tant que la première existe (décoche puis recoche depuis celle que tu veux).

Pourquoi un agent de lancement plutôt que `SMAppService`, l'API de macOS 13 pour les éléments
d'ouverture : d'après son en-tête (`SMAppService.h`), l'app doit être signée, et l'inscription doit
être refaite quand l'exécutable change. Capri est signée « ad hoc » par défaut et reconstruite
souvent : un fichier lié à un chemin survit aux reconstructions, et se vérifie sans écran.

**Pour les essais : `CAPRI_CONFIG_DIR`.** Lancée avec cette variable (qui remplace le dossier de
ses réglages, et y met aussi son journal), Capri ne lit ni n'écrit rien dans le vrai
`~/Library/LaunchAgents` : son dossier d'agents est `<CAPRI_CONFIG_DIR>/LaunchAgents`, que
`launchd` ne lit jamais. La case dit ce qu'il contient : vide (le cas d'un dossier d'essai neuf),
elle est décochée, et Capri ne cherche pas à lancer Ollama. Les règles ne changent pas (le fichier
écrit d'un seul coup, jamais par-dessus un fichier qui n'est pas le sien, un lien ou un dossier).
Une Capri lancée avec d'autres réglages que les tiens n'a rien à faire dans ton vrai dossier : son
agent lancerait l'app sans la variable, donc avec tes vrais réglages, et prendrait la place du
tien. Sans `CAPRI_CONFIG_DIR`, rien ne change. Les répétitions de la vraie app (version de
débogage : `CAPRI_SETTINGS_REHEARSAL`, `CAPRI_PERCH_REHEARSAL`, `CAPRI_MUSIC_REHEARSAL`, et l'essai
ignoré `musique_sans_titre` qui la lance) posent cette variable, avec un trousseau
(`CAPRI_KEYCHAIN_SERVICE`), un canal (`CAPRI_SOCKET`) et un dossier de Claude Code
(`CLAUDE_CONFIG_DIR`) d'essai.

**Seulement depuis `Capri.app`** (`tools/install-macos.sh`, ou `tools/bundle-macos.sh` pour celle
de `target/`) : lancée par `cargo run` ou
`target/release/capri`, cocher la case refuse (« Pour m'inscrire, lance-moi depuis Capri.app ») :
le binaire seul n'aurait pas les permissions de l'app. Le lancement d'Ollama, lui, vaut aussi
pour le binaire, case cochée.

**Comment elle trouve et lance Ollama.** À des emplacements fixes, jamais par le `PATH` (celui
qu'une tâche de `launchd` reçoit, `/usr/bin:/bin:/usr/sbin:/sbin`, ne contient pas celui de
Homebrew) : `/Applications/Ollama.app` puis `~/Applications/Ollama.app` (seulement pour l'adresse
par défaut, `localhost` ou `127.0.0.1` au port 11434 : l'app ne prend pas sa configuration de qui
la lance), puis `/opt/homebrew/bin/ollama` (Homebrew), `/usr/local/bin/ollama` (Homebrew sur Intel,
ou le lien que pose l'app), et le programme contenu dans l'app. Le programme est lancé avec
`serve` et `OLLAMA_HOST` réglé sur l'hôte et le port de ton adresse (`localhost` devient
`127.0.0.1`, l'adresse par défaut d'Ollama d'après [sa documentation](https://docs.ollama.com/faq)) :
il n'écoute que sur cette machine. Pour savoir si quelque chose répond, elle ouvre une connexion à
l'adresse et la referme aussitôt, sans rien envoyer, une fois par seconde. Elle laisse **6 s** à un
Ollama qui serait déjà en train de démarrer (par `brew services`, à l'ouverture de session), puis
le lance **une seule fois**, et attend au plus **30 s** qu'il réponde. Tout cela sur un thread à
part : elle apparaît sans attendre.

**Elle ne l'arrête jamais** : un Ollama lancé par elle continue de tourner quand tu la quittes
(un autre outil peut s'en servir). Il est détaché d'elle : un Ctrl+C dans le terminal qui l'a
lancée ne l'atteint pas non plus.

Ce qu'elle dit quand ça ne va pas, sans jamais renvoyer à une commande : « Ollama ne répond pas, et
je ne le trouve pas sur ce Mac » (installe-le), « Je n'ai pas pu lancer Ollama, détails dans le
journal », « J'ai lancé Ollama, mais il ne répond pas encore », « Un fichier qui n'est pas à moi
porte déjà ce nom, je n'y touche pas ».

Ses limites :

- **elle ne lance qu'Ollama** : ni LM Studio (son serveur se démarre dans LM Studio), ni un
  Ollama d'une autre machine, ni une adresse en `https://`, ni rien d'autre. Elle ne lance jamais
  Claude Code ;
- **sous Windows et ailleurs, la case est grisée** : rien n'y est écrit. Il y faudrait une entrée
  dans `HKCU\…\Run` ou le dossier « Démarrage », et de quoi lancer `ollama.exe` : pas encore écrit ;
- si tu désactives Capri dans Réglages Système (Général → Ouverture, « Autoriser en
  arrière-plan »), le fichier reste et la case reste cochée : elle ne le sait pas ;
- avec `brew services start ollama` (qui le lance à chaque ouverture de session et le relance s'il
  s'arrête), Capri n'a rien à faire, et attend 6 s avant de rien lancer. Si Ollama mettait plus
  longtemps à démarrer, les deux lanceraient chacun le leur : un seul obtient le port, et celui de
  `brew services` réessaierait sans cesse tant que celui de Capri le tient. C'est déduit de leurs
  réglages, pas observé ;
- macOS peut afficher une notification « Éléments d'arrière-plan ajoutés » quand la case est
  cochée : pas encore vu.

## Son journal

Quand ça ne va pas, elle le dit dans son bandeau, avec souvent « détails dans le journal ».
Lancée comme app (double-clic, ouverture de session), elle n'a pas de terminal où les écrire :
**son journal s'écrit aussi dans un fichier**, en plus de la sortie d'erreur (qui ne change pas
pour qui la lance d'un terminal).

- **Où** : sur macOS, `~/Library/Logs/Capri/capri.log` (le dossier des journaux de ton
  utilisateur) ; ailleurs, un sous-dossier `logs` du dossier de ses réglages :
  `%LOCALAPPDATA%\Capri\logs\capri.log` sous Windows, `~/.config/capri/logs/capri.log` (ou
  `$XDG_CONFIG_HOME/capri/logs/capri.log`) sous Linux. Avec `CAPRI_CONFIG_DIR`, toujours
  `<CAPRI_CONFIG_DIR>/logs/capri.log`, sur tous les systèmes.
- **Le montrer** : « Montrer le journal » dans son menu (icône de la barre des menus, ou clic droit
  sur elle) montre le fichier dans le Finder. S'il n'existe pas (le journal n'a pas pu s'écrire),
  elle le dit dans son bandeau. Sous Windows et ailleurs, la ligne est grisée.
- **Ce qu'il contient** : les mêmes lignes que la sortie d'erreur, sans couleurs : la date et
  l'heure en temps universel (le `Z` final : une heure de moins que l'heure de Paris en hiver),
  le niveau, l'origine et le message. Une ligne à chaque lancement dit la version et où est le
  fichier.
- **Son niveau** : celui de `RUST_LOG`, `info` par défaut (quelques dizaines de lignes par
  lancement). Pour plus de détails, lance-la d'un terminal : `RUST_LOG=debug cargo run --release`,
  ou `RUST_LOG=debug /Applications/Capri.app/Contents/MacOS/capri`, ou
  `open --env RUST_LOG=debug /Applications/Capri.app` (option `--env` d'après `man open` ; pas
  essayé). Quitte d'abord une Capri déjà lancée. Au niveau `debug`, l'activité de Claude Code y
  entre aussi, mais sous une forme faite pour le journal : la sorte d'événement, le nom de
  l'outil, les catégories de Claude Code (`permission_prompt`, `rate_limit`), les durées, la
  longueur des textes, et une étiquette par session pour les distinguer (`#38b29a05`). Jamais ce
  qu'écrit Claude ou ce qui vient d'une commande (le résumé d'un outil, son erreur, le message
  d'une notification, la ligne du miroir), ni le dossier de travail, le modèle ou l'identifiant
  de session. Un nom d'outil y figure tel quel : celui d'un outil MCP nomme son serveur.
- **Borné** : deux fichiers au plus, `capri.log` et le précédent, `capri.old.log`, d'au plus 1 Mio
  chacun ; quand le courant est plein, il devient le précédent, au lancement comme en cours de
  route, même si une ligne se répète en boucle.
- **À toi seul** : sur macOS (et sous Linux), le dossier est créé lisible par toi seul, le fichier
  aussi (`0700`, `0600` ; un fichier déjà là est resserré) ; sous Windows, ce sont les droits de
  ton dossier `AppData` qui le protègent. Elle n'écrit jamais à travers un lien symbolique ni
  par-dessus autre chose qu'un fichier ordinaire.
- **Ce qu'il garde d'un arrêt** : une erreur qui l'arrête (ses images introuvables, la carte
  graphique refusée…), au niveau `ERROR` (« arrêt : … », avec ses causes), avant qu'elle ne
  quitte avec le code 1 ; une panique, au niveau `ERROR` aussi, mais seulement **son emplacement
  et le nom du fil** (« panique (src/…rs:12:5, fil « main ») »), jamais son message, qui ne va
  que sur la sortie d'erreur ; une erreur de la carte graphique que wgpu n'a pas prise, son texte
  (ce que disent wgpu et le pilote, et nos étiquettes), puis l'arrêt. Il ne garde pas le message
  d'une panique, ni un arrêt brutal (le système qui la tue). Avec `RUST_LOG=off`, l'erreur qui
  l'arrête va sur la sortie d'erreur seulement (`Error: …`), comme avant. Essayé sur macOS le 9
  décembre 2026 (un dossier d'images vide, `RUST_LOG=info` puis `off` : la ligne dans le fichier,
  puis sur la sortie d'erreur seulement ; le code 1 les deux fois) ; la panique et l'erreur de
  wgpu par des essais sans écran seulement.
- **Jamais une panne** : dossier impossible à créer, disque plein, fichier retiré ou remplacé
  pendant qu'elle tourne : elle cesse d'écrire le fichier, le dit une fois sur la sortie
  d'erreur, et continue comme avant.
- **Rien n'en part** : elle ne le relit jamais, ne l'envoie nulle part, et n'y écrit pas ce qui ne
  doit jamais être écrit (ce que tu lui dis au micro ou par écrit, ses réponses, la ligne du
  miroir, une clé, le titre d'une fenêtre ou le nom d'une app, quoi que ce soit d'une annonce de
  musique, ce qui passe sur le réseau). Ses commandes de terminal (`capri hook …`,
  `capri chat …`, `capri voice …`) n'écrivent pas de fichier, et le hook de Claude Code n'écrit
  rien nulle part.

## Savoir qu'une version existe

Comme Droppy, Capri regarde d'elle-même s'il existe une version
plus récente qu'elle, et te le dit. **D'elle-même, elle ne télécharge ni n'installe rien** : c'est
un geste de ta part (voir « Installer une version, sur un geste », plus bas).

- **La case** « Chercher les mises à jour », dans son menu (icône de la barre des menus, ou clic
  droit sur elle), **cochée par défaut**. Décochée, elle ne regarde plus, et oublie ce qu'elle
  avait trouvé (`update.json`, dans le dossier de ses réglages : `{ "enabled": false }`). Un
  fichier illisible vaut « décochée » : dans le doute, rien ne part.
- **Quand** : une minute après son lancement (elle est déjà à l'écran : c'est un thread à part qui
  attend), puis une fois par jour tant qu'elle tourne. Le temps où ta machine dort ne compte pas :
  jamais plus d'une par jour. Après un échec (pas de réseau…), 15 minutes plus tard, puis le
  double à chaque échec, jamais plus d'un jour. Chaque lancement en refait une, une minute après.
- **Ce qu'elle dit** : si une version plus récente existe, une fois, au-dessus de sa tête : « Une
  nouvelle version de moi est sortie : la 0.2.0 », mais à son tour (après ce que tu lui dis, ce
  qu'elle te répond, et la ligne de Claude Code, et seulement visible, une fois qu'elle a fini
  d'apparaître) ; puis une ligne apparaît
  sous la case, dans ses deux menus : sur macOS, « Installer la version 0.2.0 » (voir plus bas) ;
  ailleurs, ou si elle ne s'installe pas depuis l'app, « Version 0.2.0 disponible », qui dit
  pourquoi : elle change ce que contient l'app (ses images : il faudra la réinstaller par
  `tools/install-macos.sh`), elle n'est pas publiée pour ton système, ou son manifeste est d'un
  format qu'elle ne lit pas encore. La même version, retrouvée le lendemain, n'est pas redite ;
  relancée, elle la redit une fois.
- **Sur demande, dans un terminal** : `capri update check` dit la version installée, la dernière
  publiée, et le verdict (sans tenir compte de la case : c'est toi qui le demandes).

**Ce qui part sur le réseau**, la seule exception à « rien n'est envoyé sans geste de ta part » :

- **une lecture d'un seul fichier**, `latest.json`, le manifeste de la dernière version publiée :
  `https://github.com/Thai-v4/capri-daemon/releases/latest/download/latest.json`. GitHub y répond
  par deux redirections (vers la version, puis vers une adresse signée qui sert le fichier) ;
- **rien sur toi ni sur ta machine** : la requête ne porte que sa ligne et l'en-tête `Host`. Pas de
  `User-Agent` (ureq en enverrait un de lui-même : il est retiré), pas d'`Accept`, pas de cookie,
  pas de clé (l'entrée réseau qui lit ce fichier n'en prend aucune), pas de corps. Ce qui ne se
  cache pas : **GitHub voit ton adresse IP**, l'heure, et que ce fichier a été lu, comme pour
  n'importe quelle connexion ; ton réseau voit le nom des hôtes joints ;
- **deux hôtes seulement**, `github.com` et `release-assets.githubusercontent.com` (le domaine que
  la [documentation de GitHub](https://docs.github.com/en/actions/reference/runners/self-hosted-runners)
  donne pour « downloading release assets »), en `https`, au port 443, sans identifiants, trois
  redirections au plus, suivies une à une par Capri elle-même ; une adresse hors de cette règle
  est refusée **avant** de s'y connecter. Pas de proxy, même déclaré par l'environnement ; 64 Kio
  au plus ; 10 s pour se connecter, 30 s par échange ;
- rien n'en est envoyé à son cerveau, et rien d'autre ne devient permis : télécharger et installer
  restent un geste, et l'adresse d'un fichier d'une version est calculée par l'app, jamais lue
  dans le manifeste.

Une règle plus étroite est écrite dans le code pour des images à télécharger un jour : un seul
hôte, `raw.githubusercontent.com`, et **aucune redirection suivie**. **Rien ne l'appelle
aujourd'hui** : l'app ne télécharge aucune image, et aucun essai n'a contacté cet hôte.

**Son journal** n'en dit que la conclusion : « mises à jour : à jour (installée 0.1.0, dernière
publiée 0.1.0) », « mises à jour : version 0.2.0 disponible », « mises à jour : vérification
impossible (délai dépassé), nouvel essai dans 15 min ». Au niveau `debug`, l'hôte de chaque
redirection, et ce qu'écrit ureq, qui n'y montre que l'hôte (le chemin et l'en-tête `Location` y
sont masqués). Jamais une adresse signée.

**Les essais ne sortent jamais de la machine.** Avec `CAPRI_CONFIG_DIR`, ou pendant une répétition
de la vraie app (`CAPRI_SETTINGS_REHEARSAL`, `CAPRI_PERCH_REHEARSAL`, `CAPRI_MUSIC_REHEARSAL`), elle
ne regarde nulle part, ni d'elle-même ni par `capri update check`. En version de débogage
seulement, `CAPRI_UPDATE_URL=http://127.0.0.1:<port>/…` lui fait lire un faux serveur de cette
machine (trois secondes après son lancement) ; toute autre adresse est refusée, et jamais
remplacée par GitHub :

```bash
CAPRI_ASSETS=/chemin/vers/assets cargo test -p capri-app --test mises_a_jour -- --ignored
```

lance la vraie app avec ses quatre lieux d'essai contre un faux serveur qui redirige comme GitHub,
et vérifie qu'elle trouve la version, la dit à son tour, et que ni sa sortie d'erreur ni son
fichier de journal (au niveau `trace`) ne contiennent l'adresse signée.

Le chemin réel jusqu'à GitHub (qu'aucun essai ne contacte) a été essayé le 23 novembre 2026,
avec l'accord de l'utilisateur : `capri update check` de l'app installée, en 0.1.0, a lu le
manifeste de la 0.2.0 publiée, par les vraies redirections. Le même jour, la veille de l'app
elle-même : lancée depuis `/Applications`, son journal dit « version 0.2.0 disponible » une
minute après son lancement, puis, une minute après sa mise à jour, « à jour (installée 0.2.0,
dernière publiée 0.2.0) » ; la ligne glissée sous la case a servi à l'installer (voir plus bas).
Pas encore vérifié : **ce qui se voit**, point par point (la phrase au-dessus de sa tête, la
ligne dans les deux menus, la case décochée puis recochée : rapporté dans l'ensemble
seulement) ; **sous Windows**, rien n'a tourné ailleurs que dans la CI. Ailleurs (Linux), pas de
`https` : elle ne regarde pas.

## Installer une version, sur un geste

Sur macOS seulement, et **seulement quand tu le demandes**. La ligne « Installer la version … »
de son menu, choisie :

1. **elle télécharge** les trois fichiers de la version pour macOS (`capri`, `capri-hook`,
   `Info.plist`, exactement ceux-là ; jamais d'images : celles de ton app restent les tiennes), par
   la même règle que le manifeste (les deux hôtes de GitHub, ses redirections suivies une à une,
   rien sur toi ni sur ta machine, ni proxy, ni clé), chacun **vérifié pendant sa lecture** : la
   taille exacte et l'empreinte SHA-256 que dit le manifeste, sinon il est retiré et rien n'est
   installé. 10 s pour se connecter, 30 s de silence au plus, 15 min par fichier ;
2. **elle refait son app à côté de l'installée**, dans un dossier caché du même dossier
   (`.Capri.app.capri-update-<numéro>`, réservé à toi) : les fichiers reçus à leur place,
   l'`Info.plist` reçu vérifié (notre identifiant, la bonne version), et les ressources de ton app
   (ses images, son icône, ses crédits) recopiées telles quelles, après avoir vérifié que sa
   signature tient encore ;
3. **elle la signe comme ton app** : « ad hoc » si la tienne l'est ; avec la même identité de ton
   trousseau sinon (seuls les noms des identités de signature sont lus, et seulement dans ce cas ;
   macOS peut te demander d'autoriser `codesign` à se servir de la clé). Si cette identité n'y est
   plus, « ad hoc », et elle te dit que macOS te redemandera le micro ; s'il y en a plusieurs du
   même nom, elle ne choisit pas et n'installe rien. Toujours sans horodatage par un serveur, et
   jamais de notarisation : rien n'est envoyé chez Apple ;
4. la ligne devient **« Redémarrer pour passer à la … »**. Choisie, Capri lance le programme de fin
   de la nouvelle app (`capri update finish`), qui dit qu'il prend le relais, puis elle se quitte
   comme par « Quitter ». Le programme de fin attend qu'elle soit sortie (sans jamais signaler
   aucun processus : il sait qu'elle est sortie quand le tube qu'elle tenait se ferme ; 30 s au
   plus, sinon il ne touche à rien), met la nouvelle app à la place de l'ancienne comme
   `tools/install-macos.sh` (l'ancienne mise de côté, la nouvelle renommée, sa signature vérifiée,
   l'ancienne retirée, ou remise en place au moindre échec ; jamais par-dessus autre chose qu'une
   Capri, jamais à travers un lien, jamais `sudo`), puis la relance par `open`. Si l'ancienne ne
   peut pas être remise (sa place est prise, ou le renommage échoue), rien n'est mis par-dessus :
   elle reste de côté, cachée à côté de l'app (`.Capri.app.capri-update-<numéro>-previous`), rien
   n'est relancé, et le journal le dit.

Chaque étape se dit au-dessus de sa tête, à son tour. Un refus aussi, en une phrase : pas lancée
depuis une `Capri.app`, dossier de l'app où elle ne peut pas écrire, version qui change ce que
contient l'app (là, et seulement là, elle te renvoie à `tools/install-macos.sh`), téléchargement
impossible, fichier abîmé, signature impossible. **Quitter Capri, ou décocher « Chercher les mises à
jour », pendant l'installation l'arrête, et il ne reste rien** à côté de ton app ; une app prête
mais pas redémarrée est retirée de même. Au lancement, les restes d'une mise à jour interrompue
(une coupure de courant…) sont retirés s'ils sont à elle sans doute possible, et laissés sinon,
avec une ligne dans son journal. Une installation mise de côté n'est retirée que si l'app en place
se vérifie (`codesign --verify --strict`) : sinon elle est peut-être la seule bonne, et elle reste.
Du dossier de l'app, qu'il faut lister pour les trouver, seuls ses propres noms sont gardés : ceux
de tes autres apps ne sont ni gardés ni écrits. Son journal ne dit que les étapes et la
conclusion, jamais une adresse signée ni le nom d'une identité ; le programme de fin y écrit
aussi, une fois l'ancienne sortie.

Puisque l'app est refaite avec les ressources de la tienne, elle ne contient que ce que tu avais
déjà, et **ne se distribue toujours pas**. Le `capri-hook` de l'app garde sa place : le hook de
Claude Code n'a pas à suivre ; pendant les quelques millisecondes du remplacement, il ne le
trouverait pas.

**Pour le répéter sans rien publier**, en version de débogage :

```bash
cargo test -p capri-app --test mise_a_jour_installee -- --ignored --test-threads=1
```

fabrique une petite `Capri.app` d'essai dans un dossier temporaire (le vrai `capri` de débogage,
de fausses ressources), signée « ad hoc » par le vrai `codesign`, et lance depuis elle
`capri update rehearse` contre un faux serveur de cette machine qui redirige comme GitHub : tout
le déroulé, jusqu'à la mise en place par le programme de fin et sa vérification ; puis un fichier
abîmé, qui n'installe rien. Ni `/Applications`, ni `~/Library`, ni `~/.claude`, ni le trousseau ne
sont touchés.

Pour le répéter **avec une identité de signature**, à part et à la main : la même commande, avec
`CAPRI_SIGN_IDENTITY=<son nom ou son empreinte>` devant. La petite app d'essai est alors signée par
elle, et la nouvelle doit l'être aussi : Capri retrouve seule l'identité dans le trousseau
(`security find-identity`, dont elle ne lit que les noms et les empreintes), et l'essai vérifie que
son nom n'est écrit nulle part, ni dans la sortie ni dans le journal. macOS peut alors afficher
une fenêtre du trousseau qui demande d'autoriser `codesign` à se servir de la clé. Essayé le 23
novembre 2026 avec l'identité « Developer ID Application » de l'utilisateur : la nouvelle app
signée par la même identité, mise en place et vérifiée (et la fenêtre du trousseau est apparue une
fois).

**Essayé pour de bon le 23 novembre 2026**, par l'utilisateur, sur son Mac, de la 0.1.0 installée
dans `/Applications` (signée par son identité « Developer ID Application ») à la 0.2.0 publiée sur
GitHub. Son journal le raconte : l'installation demandée par la ligne du menu ; les trois fichiers
reçus de GitHub, chacun à la taille du manifeste et son empreinte vérifiée, en une seconde ; l'app
refaite à côté, « signée par la même identité que l'app installée » ; douze secondes plus tard,
le redémarrage demandé, et dans la même seconde le programme de fin qui prend le relais,
l'ancienne sortie, le dossier caché verrouillé, l'installation précédente mise de côté, la
nouvelle à sa place et sa signature vérifiée, la relance par `open`, et « Capri 0.2.0 lancée ».
Regardé ensuite : `/Applications/Capri.app` est en 0.2.0, `codesign --verify --strict` passe, elle
est signée par une identité et sans horodatage, et rien n'est resté à côté d'elle. D'après
l'utilisateur : aucune fenêtre du trousseau, elle est revenue toute seule, et macOS n'a pas
redemandé le micro (le journal ne dit pas si le micro a été ouvert depuis : une écoute réussie
n'y écrit rien).

Pas encore vérifié : **ce qui se voit**, étape par étape (les phrases à leur tour, la ligne du
menu pendant l'installation : rapporté dans l'ensemble seulement) ; **un échec en vrai** (réseau
coupé pendant le téléchargement, relais manqué, mise en place qui échoue : essayés contre un
faux serveur et un faux système seulement) ; **une app « ad hoc » mise à jour pour de bon**, et une identité qui n'est
plus dans le trousseau ; **sous Windows**, la ligne n'y est qu'une information, essayée seulement
dans la CI. Pendant un essai, le programme de fin saute toujours la relance : `open` ne lui
passerait pas ses lieux d'essai, et pourrait réveiller ta Capri, du même identifiant.

## Installer sous Windows

Cette page est pour toi si tu veux essayer Capri sur un PC Windows sans rien compiler. Les
développeurs trouveront la voie par le code plus bas, dans « Installer et lancer ».

**Où on en est, honnêtement.** L'installeur (`capri-setup`) est joint aux versions publiées, sur la
page des versions (depuis la 0.3.1). Il n'a jamais tourné sur un vrai PC : il a
seulement passé ses essais sur le Windows de la CI de GitHub, qui est un Windows Server, pas un
Windows de tous les jours. Capri elle-même n'y a jamais été lancée non plus. Tu serais l'une des
premières personnes à l'essayer : ce qui suit dit ce qu'on attend, et ce qu'on aimerait que tu
regardes.

**Avant tout**

- Windows 10 ou 11, 64 bits.
- Regarde **Smart App Control** : Sécurité Windows, puis « Contrôle des applications et du
  navigateur » (le libellé exact n'est pas vérifié). S'il est **activé**, Windows bloquera Capri
  sans recours, parce que ses programmes ne sont pas signés (ni certificat ni clé, exprès). Nous
  ne te demandons pas de le désactiver : dis-nous seulement s'il était activé, et arrête-toi là.

**Télécharger.** Sur la page de la dernière version,
<https://github.com/Thai-v4/capri-daemon/releases/latest>, le fichier
`capri-setup-windows-x86_64.exe` (1,3 Mo). Ignore les autres fichiers de la page : ce sont ceux
que l'installeur télécharge lui-même, ou ceux de macOS.

**Le lancer.** Double-clique dessus. Comme il n'est pas signé, Windows affichera sans doute
« Windows a protégé votre ordinateur » (SmartScreen). Les libellés exacts en français ne sont pas
vérifiés ; la forme probable : « Informations complémentaires », puis « Exécuter quand même ». Ton
navigateur peut aussi râler au téléchargement même (garde le fichier). **Windows ne doit pas te
demander les droits d'administrateur** : si une fenêtre te le demande (le bouclier jaune et bleu),
arrête-toi, ne valide pas, et dis-le-nous.

**Ce qu'il fait.** Une fenêtre de console s'ouvre, en français, avec des choix numérotés : tu tapes
le numéro, puis Entrée. « Installer » :

- il lit sur GitHub quelle est la dernière version, puis télécharge environ 26 Mo : les deux
  programmes (`capri.exe` et `capri-hook.exe`) depuis GitHub, et 66 images depuis
  `raw.githubusercontent.com`, chacune vérifiée par sa taille et son empreinte. Les images ne sont
  pas à ce projet (voir [CREDITS.md](CREDITS.md)) : c'est pourquoi tu les reçois de leurs dépôts
  d'origine, pas de nous. **GitHub voit ton adresse IP**, et ce que tu lui demandes ; rien d'autre
  n'est envoyé ;
- il installe dans `%LOCALAPPDATA%\Programs\Capri` (donc **sans droits d'administrateur**, pour
  toi seul) et ajoute « Capri » au menu Démarrer ;
- il te propose de lancer Capri à la fin, et garde sa fenêtre ouverte jusqu'à ce que tu appuies sur
  Entrée.

**Mettre à jour, réparer, désinstaller.** Relance le même installeur (un récent, téléchargé de la
page des versions) : il reconnaît l'installation et propose « Mettre à jour ou réparer »,
« Désinstaller » ou « Quitter ». **Quitte d'abord Capri par son menu** (clic droit sur elle, ou son
icône dans la zone de notification, puis « Quitter ») : tant qu'elle tourne, il refuse de toucher
à ses fichiers. Il ne revient jamais à une version plus ancienne que la tienne. « Désinstaller »
retire le dossier et le raccourci, et **garde tes réglages, son journal et tes clés** (celles du
Gestionnaire d'identification de Windows, si tu en as rangé) : ils sont là si tu la réinstalles.
Capri ne s'installe, ne se met à jour et ne se retire que quand tu lances cet installeur.

**Ce qui marche, et ce qui ne marche pas encore, sous Windows.** Tout ce qui suit est écrit et
testé sans Windows, ou dans la CI, mais jamais vu sur un vrai PC.

- Prévu : elle flotte sur un fond transparent, on l'attrape et on la lance, et les clics passent à
  côté d'elle ; son icône dans la zone de notification et son menu (clic droit sur elle) ; Ctrl+Alt+C
  la cache ou la ramène ; elle s'assoit sur tes fenêtres, vit sa vie, joue son intro au lancement,
  change de taille (menu « Plus grande », « Plus petite », ou Ctrl + molette sur elle) ; le
  bandeau qui dit ce que fait Claude Code (« Brancher Claude Code » dans son menu) ; elle regarde
  une fois par jour s'il existe une version plus récente (case décochable), mais ne s'installe
  jamais seule sous Windows : pour une mise à jour, relance l'installeur.
- Pas encore écrit : **lui parler** (« Parler à Capri » et « Lui parler au micro » te disent
  qu'elle ne sait pas encore t'écouter), **sa voix**, **sa fenêtre de réglages** (« Réglages… » te
  dit qu'il n'y en a pas encore), **se balancer sur la musique** et **se lancer à l'ouverture de
  session** (cases grisées), et « Montrer le journal » (grisé : voir plus bas pour le trouver). Le
  chat avec un modèle n'existe sous Windows que par la ligne de commande, jamais lancé là : cette
  page ne te le demande pas.

**Ce qu'on aimerait que tu vérifies**, dans l'ordre, en nous disant pour chaque point oui, non, ou
« pas pu voir » :

1. **Smart App Control** : était-il activé ? Capri a-t-elle été bloquée ?
2. **L'avertissement de SmartScreen** : est-ce bien « Windows a protégé votre ordinateur », et
   quels sont les libellés exacts des boutons ?
3. **Aucune demande d'élévation** : Windows ne t'a demandé aucun mot de passe ni confirmation
   d'administrateur, ni pour l'installeur, ni pour Capri.
4. **La console est lisible**, accents compris (pas de « Ã© » ni de carrés) ; l'installation va
   jusqu'au bout (les images viennent d'un serveur que notre code n'a jamais contacté pour de
   vrai : s'il refuse, l'installeur le dit et n'installe rien).
5. **Capri apparaît sur un fond transparent**, et **aucune console noire ne reste** derrière elle
   (lancée par le menu Démarrer, une console peut apparaître une seconde : c'est connu).
6. **Les clics passent à côté d'elle**, et on peut l'attraper et la lâcher.
7. **L'icône** dans la zone de notification (parfois cachée derrière la flèche « ^ ») et son menu.
8. **Le menu Démarrer** : « Capri » y est, et la lance.
9. **Relancer l'installeur pendant que Capri tourne** : il doit refuser, et te dire de la quitter.
10. **« Mettre à jour ou réparer » une fois Capri quittée** : il doit finir sans erreur, et
    proposer de la relancer.
11. **« Désinstaller »** : le dossier et le raccourci disparaissent, tes réglages restent.

**Si quelque chose ne va pas.** Appuie sur Win+R, colle `%LOCALAPPDATA%\Capri\logs`, puis Entrée :
le dossier de ses journaux s'ouvre. Envoie-nous `capri.log`, `capri.old.log` (s'il existe) et
`setup.log`, avec une capture d'écran de ce que tu voyais. Ce qu'ils contiennent : des étapes, des
dates en heure universelle et des nombres ; jamais ce qu'on dit à Capri, ni une clé, ni le titre
d'une de tes fenêtres. Mais **`capri.log` écrit des chemins**, à commencer par la place de son
propre fichier à la première ligne, et ils portent ton nom d'utilisateur Windows (par exemple
`C:\Users\<ton nom>\AppData\Local\Capri\logs`) : remplace-le avant de l'envoyer si cela te gêne.
`setup.log`, lui, n'écrit aucun chemin de ton compte (des étapes, des hôtes, des chemins relatifs
à l'installation, des nombres, des codes d'erreur du système).

## Installer et lancer

Il faut [Rust](https://rustup.rs) 1.90 ou plus récent (`rustup update`).

**macOS**

```bash
xcode-select --install        # si ce n'est pas déjà fait
./tools/fetch-assets.sh       # télécharge et vérifie les images
cargo run --release
```

La liste des images (noms, tailles, empreintes, dépôts et révisions) est dans
`tools/images.list` ; les scripts `fetch-assets` la recopient, et des essais gardent les trois
d'accord.

**macOS : une app installée, qui ne dépend plus du dépôt**

Pour lui parler au micro et la lancer à l'ouverture de session, il lui faut d'être une app
(`Capri.app`). Une fois les images téléchargées :

```bash
./tools/install-macos.sh               # dans /Applications ; ou : ./tools/install-macos.sh ~/Applications
open /Applications/Capri.app
```

Le script, dans l'ordre (rien de tout cela ne demande `sudo`) :

1. il **refuse si Capri tourne** depuis `target/Capri.app` de ce dépôt ou depuis la destination :
   quitte-la par « Quitter » dans son menu, il ne la quitte jamais lui-même ;
2. il fabrique l'app par `tools/bundle-macos.sh` ;
3. il la copie dans la destination d'un seul coup (une copie complète sous un nom caché, sa
   signature vérifiée, puis un renommage) : un échec ne laisse jamais une demi-app, et une
   installation précédente est remplacée (jamais une autre app qui porterait le même nom) ;
4. **le hook de Claude Code** : s'il était branché, il suit la nouvelle app
   (`capri hook install --if-plugged` de l'app installée, avec la sauvegarde habituelle de
   `settings.json`) ; s'il ne l'était pas, rien n'est branché. `--no-hook` saute cette étape ;
5. il retire `target/Capri.app`, pour qu'il ne reste qu'une Capri.app sur la machine ;
6. il ne lance pas l'app, et ne touche pas à l'ouverture de session : si la case « Se lancer à
   l'ouverture de session » était cochée, l'app répare elle-même son inscription au lancement
   suivant, depuis sa nouvelle place. **Lance-la donc une fois avant ta prochaine ouverture de
   session** : d'ici là, l'inscription mène encore à l'ancienne app, qui n'existe plus.

Ce que l'app emporte : les deux programmes (`capri`, `capri-hook`), les images que lit le code
(`capri-cutout.png`, les planches de `perch/`, de `stand/`, de `laydown/` et de `life/`, et les
22 images de `intro/` ; pas les autres images que télécharge `fetch-assets.sh`, qui ne servent
pas) dans `Contents/Resources/assets/`, et
`CREDITS.md`, qui porte les mentions que leurs licences exigent. `bundle-macos.sh` prend les
images dans `assets/`, ou dans le dossier que désigne `CAPRI_ASSETS` (celui qui contient
`capri/`), et s'arrête s'il en manque une, en disant de lancer `tools/fetch-assets.sh` : il ne
télécharge rien.

**Son icône** (`Contents/Resources/Capri.icns`, nommée par `CFBundleIconFile` dans l'`Info.plist`)
est fabriquée au même moment, sur ta machine, à partir de `capri-face.png` du même dossier
d'images : des réductions de 16 à 256 pixels par `sips`, assemblées par `iconutil`, deux outils du
système. L'image ne mesure que 256 pixels, elle n'est jamais agrandie : l'icône n'a pas de tailles
512 et 1024. Sans `capri-face.png`, l'app est fabriquée quand même, avec une ligne qui le dit, et
garde l'icône générique. Après une réinstallation, le Finder peut montrer l'ancienne icône :
`install-macos.sh` change la date de l'app installée pour qu'il la relise (pas vérifié sur ton
Finder : à regarder).

**Sa signature** est faite au même moment, sur ta machine, en dernier : elle scelle les deux
programmes, les images et l'icône. macOS rattache les permissions de l'app (le micro, la
reconnaissance vocale) à cette signature :

- **sans identité de signature** dans ton trousseau, elle est « ad hoc » : elle ne vaut que pour
  cette machine, et ce que macOS retient de l'app est l'empreinte de son contenu, qui change à
  chaque fabrication. Il redemande donc le micro et la reconnaissance vocale à la première
  écoute après chaque installation ;
- **avec une identité « Developer ID Application »** (le certificat d'un compte développeur
  Apple, rangé dans ton trousseau avec sa clé), `bundle-macos.sh` la prend de lui-même s'il n'y
  en a qu'une de valide. Ce que macOS retient de l'app (`codesign -d -r-` le montre) est alors
  son identifiant et ton équipe, qui ne changent pas d'une fabrication à l'autre. Il redemande
  ses permissions une fois, au passage d'une signature à l'autre ; ensuite, d'après
  l'utilisateur, il n'a pas redemandé le micro après la mise à jour vers la 0.2.0, signée par la
  même identité (le 23 novembre 2026 ; rapporté, pas mesuré) ;
- **`CAPRI_SIGN_IDENTITY`** choisit : un nom ou une empreinte que `codesign` connaît
  (indispensable s'il y a plusieurs identités « Developer ID Application » : le script s'arrête
  plutôt que de choisir), ou `-` pour rester « ad hoc ». `install-macos.sh` la transmet.

Du trousseau, le script ne lit que les noms des identités de signature (`security find-identity
-v -p codesigning`) ; c'est `codesign` qui se sert de la clé, et macOS peut te demander de l'y
autoriser (« Toujours autoriser », pour qu'il ne le redemande pas à chaque signature). Si la
signature échoue, l'app à moitié faite est retirée et rien n'est installé. **Signer n'envoie rien** : pas
d'horodatage par le serveur d'Apple (`--timestamp=none`), et **jamais de notarisation**, qui
téléverserait l'app, avec ses images, chez Apple ; un essai vérifie que chaque signature du
script refuse l'horodatage et qu'aucun des deux scripts ne nomme un outil de notarisation. Une
identité de signature ne change donc rien à « cette app ne se distribue pas », et son nom n'est
écrit nulle part dans ce dépôt. Une identité a une date de fin : le script ne prend que celles
que `security` dit valides, et revient à « ad hoc », en le disant, quand il n'y en a plus (pas
essayé avec une identité expirée).

- **Elle lit d'abord ses propres images** ; celles du dépôt seulement si l'app n'avait pas
  `capri-cutout.png` (l'ordre est dans `assets.rs`, essayé sans écran). `CAPRI_ASSETS` passe
  toujours avant : c'est le moyen d'essayer d'autres images, en la lançant depuis un terminal
  (`CAPRI_ASSETS=/mon/dossier /Applications/Capri.app/Contents/MacOS/capri`), ou par l'option
  `--env` de `open` (`open --env CAPRI_ASSETS=/mon/dossier /Applications/Capri.app`, d'après
  `man open` ; pas essayé). Quitte d'abord une Capri déjà lancée.
- **Ne remplace pas une image dans l'app** : la signature scelle les ressources, et une image
  changée la casse (`codesign --verify` le dit : « a sealed resource is missing or invalid »).
- **macOS redemande le micro et la reconnaissance vocale** à la première écoute après chaque
  installation tant que l'app est signée « ad hoc » (voir « Sa signature », ci-dessus).
- **Cette app ne se distribue pas** : ni partagée, ni publiée, ni téléversée. Les images ne sont
  pas à ce projet (voir [CREDITS.md](CREDITS.md)) et chacun les télécharge pour soi ; son icône,
  tirée de l'une d'elles, en fait partie. La CI ne fabrique pas cette app et ne téléverse que les
  deux programmes, qui ne contiennent aucune image.
- Pas de notarisation (elle enverrait l'app et ses images chez Apple). Une nouvelle version
  s'installe depuis son menu (voir « Installer une version, sur un geste »), sauf si elle change
  ce que contient l'app : alors, relance `./tools/install-macos.sh`.

**Windows** (avec les outils de compilation C++ de Visual Studio, demandés par rustup ; pour
installer sans compiler, voir [Installer sous Windows](#installer-sous-windows))

```powershell
powershell -ExecutionPolicy Bypass -File tools\fetch-assets.ps1
cargo run --release
```

Aucune permission système n'est nécessaire. Pour plus de détails dans le terminal (et dans son
journal, voir « Son journal ») : `RUST_LOG=debug cargo run --release` ; pour comprendre ce que
fait le hook :
`CAPRI_HOOK_DEBUG=1` (il écrit alors une ligne sur sa sortie d'erreur).

Lancée par un double-clic ou un raccourci (écrit le 9 décembre 2026, **jamais exécuté sur un vrai
PC**) :

- **la console** : `capri.exe` reste un programme console, parce qu'il est aussi une ligne de
  commande (`capri chat …`, dont la saisie d'une clé sans écho) : lancé d'un terminal, il en
  partage la console, et le terminal attend sa fin. Lancé par l'Explorateur, Windows lui ouvre
  une console à lui : l'app à fenêtre la quitte aussitôt si elle n'est qu'à elle
  (`capri_platform::console`, `GetConsoleProcessList` puis `FreeConsole` ; ses poignées standard
  de console sont remplacées par `NULL` et laissées ouvertes, exprès). Le prix : une fenêtre
  de console apparaît un instant au lancement. Une ligne de son journal dit ce qu'elle a fait
  (« console : elle n'était qu'à elle, elle l'a quittée », « … partagée avec un autre programme,
  elle la garde »). Le sous-système fenêtre, sans cet instant, a été écarté : un shell n'attendrait
  plus la commande, et le shell et `capri chat key` liraient le même clavier. Plus tard, un
  manifeste (`consoleAllocationPolicy`, Windows 11 24H2 et suivants) pourrait effacer cet
  instant : pas fait. **Limite, et contrainte pour le futur installeur** : elle ne compte les
  programmes de sa console qu'au lancement. Lancée par un programme console qui la partage sans
  attendre sa fin (`start /b`, `Start-Process -NoNewWindow`, un lanceur console sans option),
  elle la garde ; ce programme fini, fermer la console l'arrête encore. Un lanceur doit donc la
  lancer avec `DETACHED_PROCESS` (aucune console, aucune fenêtre : elle n'a rien à quitter), ou
  à défaut `CREATE_NEW_CONSOLE` (une console à elle seule, qu'elle quitte, avec le même instant
  de console qu'au double-clic) ;
- **le runtime C** : lié dans les deux programmes (`.cargo/config.toml`, `+crt-static` pour
  `x86_64-pc-windows-msvc` seulement) : ni `VCRUNTIME140.dll` ni le paquet « Visual C++
  Redistributable » ne sont nécessaires. La CI et la publication le vérifient sur leur runner
  Windows (`tools/windows/no-vcruntime.ps1`, `DUMPBIN /DEPENDENTS` des outils de Visual Studio) ;
- **un arrêt** est écrit dans son journal (`%LOCALAPPDATA%\Capri\logs\capri.log`), au niveau
  `ERROR` : une erreur qui l'arrête, avec ses causes ; une panique, son emplacement et son fil
  seulement ; une erreur de la carte graphique non prise par wgpu, son texte (voir « Son
  journal »). Sans console, la sortie d'erreur ne mène nulle part : le fichier est ce qui reste.

À regarder sur un vrai PC : la console qui apparaît puis se ferme d'elle-même au double-clic
(sous Windows 11, le terminal par défaut peut être Windows Terminal : son onglet se ferme-t-il,
ou reste-t-il ouvert sur « processus terminé » ?), alors que ses anciennes poignées de console
restent ouvertes ; d'un terminal, `capri` garde sa console et
`capri chat status` y écrit ; fermer la console d'un `capri` lancé d'un terminal l'arrête ; un
`dumpbin /dependents capri.exe` sans `VCRUNTIME140.dll` ; ses images retirées, la ligne `ERROR`
dans le fichier ; sur une carte graphique qui refuse la transparence, une ligne `ERROR` de la
carte graphique ou d'une panique dans le fichier ; et `capri-hook.exe`, appelé par Claude Code à
chaque événement : une console clignote-t-elle ? Lancé par un Claude Code ouvert dans un terminal,
il en partage la console ; lancé autrement (une extension d'éditeur, une app), sa documentation ne
dit pas si la fenêtre est cachée. Il n'a pas été changé.

### L'installeur de Windows (`capri-setup`)

Écrit le 10 décembre 2026 ; relu à part puis corrigé le 11 décembre 2026 (le contrat de `World`
tenu ; corrigés : un Ctrl+C pendant l'étape du hook qui tuait `capri.exe hook …`, « la marque en
dernier » qu'aucun essai ne protégeait hors de Windows, les refus passagers de Windows, des lignes
tapées d'avance, une panique sans trace, un dossier laissé vide sans sa marque) ; la série
complète passe sur ce Mac ; **passé dans la CI le 11 décembre 2026, sur les trois systèmes**
(commit `398658e`), dont son runner Windows, qui est un Windows Server, pas un Windows Famille.
Y ont passé sous Windows : dans `capri-platform`, renommer sans jamais remplacer, le verrou
d'instance pris une fois et rendu, le gestionnaire de Ctrl+C qui ne fait que lever le drapeau ;
dans `capri-setup`, une jonction retirée sans toucher à ce qu'elle désigne, la marque retirée en
dernier, un dossier qui ne part pas garde sa marque, un programme en cours d'utilisation qui fait
attendre puis refuser, un refus passager retenté, le déroulé complet par les vrais exécutants de
Windows (installer, réparer, désinstaller), le vrai programme de bout en bout, un second
installeur refusé pendant que le premier attend, et le manifeste `asInvoker` présent dans le
programme et dans son programme d'essais ; et, dans les étapes de la CI, aucun des trois
programmes n'importe le runtime C de Visual C++, et le `capri-setup.exe` optimisé porte son
manifeste. Tailles affichées par la CI (version optimisée, Windows) : `capri.exe` 13 717 504
octets, `capri-hook.exe` 569 344, `capri-setup.exe` 1 325 056. Au premier passage (`4fcba71`),
tout le code Windows de l'installeur a passé sauf un essai ; **trois défauts d'essais ont été
corrigés en route, aucun dans l'installeur** : sous Windows, l'essai « un dossier qui ne part pas
garde sa marque » ouvrait le dossier sans aucun partage, ce qui empêchait même de le lire (il
partage maintenant la lecture et l'écriture, pas la suppression) ; hors de Windows, le verrou
d'instance de repli (un fichier verrouillé) était lâché sans être rendu, et un programme lancé au
même instant par un autre fil en gardait une copie jusqu'à son `exec` (rendu explicitement par
`File::unlock` ; mesuré sur un Mac : 11 échecs sur 60 passages sans la correction, aucun sur 60
avec) ; les essais écrivaient leurs réponses sur l'entrée d'un installeur refusé d'emblée, déjà
sorti (« tube rompu », vu sur Ubuntu : l'écriture n'est plus exigée). **Jamais exécuté sur un
vrai PC** ; `ERROR_ACCESS_DENIED` au verrou (un installeur lancé élevé) n'a pas d'essai. Sa
publication est écrite le 11 décembre 2026 (voir « Publier une version ») et a servi pour la
première fois à la 0.3.1, publiée le même jour : chaque version le joint depuis. La page pour qui
l'essaie, sans être développeur, est « Installer sous Windows ».

- **une console en français** : il dit ses étapes, pose ses questions par des choix numérotés
  (« Installer », « Mettre à jour ou réparer », « Désinstaller », « Quitter », puis « Lancer Capri
  maintenant ? »), montre ce qu'il a reçu (le compteur n'avance qu'à la fin de chaque fichier, et
  il le dit) et conclut. Lancé par un double-clic, il attend Entrée avant de laisser sa fenêtre se
  fermer ;
- **il exécute, il ne décide rien** : tout ce qui se décide est dans le cœur
  (`capri_chat::update::setup`) ; il installe dans `%LOCALAPPDATA%\Programs\Capri`, ajoute
  `Capri` au menu Démarrer, garde Claude Code branché après une mise à jour
  (`capri.exe hook install --if-plugged`), le débranche avant de désinstaller ;
- **renommer sans jamais remplacer**, **un seul installeur à la fois** (un mutex nommé du
  système), **Ctrl+C** qui ne fait que demander l'arrêt (le dossier de préparation est alors
  retiré), un dossier retiré **sans suivre un lien ni une jonction, sa marque en dernier** ;
- **son journal** : `%LOCALAPPDATA%\Capri\logs\setup.log`, à côté de `capri.log`, borné, des
  étapes, des hôtes et des nombres seulement ;
- **ses répétitions** (version de débogage seulement) : un faux serveur de cette machine
  (`CAPRI_SETUP_URL`), des dossiers d'essai (`CAPRI_SETUP_PROGRAMS`, `CAPRI_SETUP_START_MENU`) et
  `CAPRI_CONFIG_DIR`, tous ensemble ; le programme installé n'y est jamais lancé (un programme
  témoin l'est à sa place). `cargo test -p capri-setup` les fait tourner, sur les trois systèmes ;
  ailleurs que sous Windows, avec des exécutants de repli qui ne sont pas le produit.

- **un Ctrl+C ne tue pas le hook** : `capri.exe hook …` est lancé sans être attaché à sa console
  (`CREATE_NO_WINDOW`), pour qu'une désinstallation ne laisse pas Claude Code branché sur un
  programme retiré ;
- **un refus passager** de Windows au renommage ou au retrait (un antivirus qui ouvre le
  programme tout juste téléchargé) est retenté, deux secondes au plus ;
- **ce qui est tapé d'avance** dans la console (une Entrée pendant un téléchargement) est jeté
  avant chaque question et avant l'attente de fermeture ; aucune question n'a de réponse par
  défaut (« Désinstaller » se tape) ;
- **une panique** : son emplacement et son fil dans `setup.log` (jamais son message), une phrase à
  l'écran, et l'attente d'Entrée au double-clic ;
- **« Installer Detection »** : le réglage de Windows qui peut demander une élévation pour un
  programme d'installation est activé par défaut sur l'édition Famille seulement, et Microsoft ne
  documente plus à quels programmes il s'applique ; un cas public (un programme Rust 64 bits sans
  manifeste nommé `…-setup.exe`, refusé par l'erreur 740, réparé par un manifeste `asInvoker` ; la
  cause « nom du fichier » y est une hypothèse de son auteur) l'a fait trancher : `capri-setup.exe`
  embarque un manifeste `asInvoker` (`crates/capri-setup/build.rs`, par l'éditeur de liens, sans
  changer son nom). Sans lui, un administrateur aurait tout lancé élevé, Capri comprise ; un
  utilisateur ordinaire aurait dû donner les identifiants d'un autre compte, et Capri se serait
  installée dans les dossiers de ce compte-là. Un essai et une étape de la CI vérifient que le
  programme construit le porte (passés dans la CI le 11 décembre 2026). **Reste à voir sur un
  vrai PC** : que Windows
  Famille ne demande plus rien.

À regarder sur un vrai PC : tout. La liste pour qui l'essaie est dans « Installer sous Windows » ;
en plus, pour qui lit le code : Ctrl+C pendant une question et pendant un téléchargement, une
mise à jour pendant que Capri tourne.

## Publier une version

Une version est un tag `vMAJEUR.MINEUR.CORRECTIF` (chiffres seulement) égal à `version` de
`Cargo.toml` ; le workflow `.github/workflows/release.yml` échoue sinon. Pour la publier : monter
`version` dans `Cargo.toml` et le commiter, poser le tag (`git tag v0.2.0`), puis le pousser
(`git push origin v0.2.0`).

Le workflow construit les deux programmes sur macOS (arm64) et sous Windows (x86_64), puis un job
séparé, le seul à pouvoir écrire dans le dépôt, crée la version GitHub avec sept fichiers :
`capri-macos-arm64`, `capri-hook-macos-arm64`, `capri-windows-x86_64.exe`,
`capri-hook-windows-x86_64.exe`, `Info.plist` (celui de `tools/macos/`, `@VERSION@` remplacé),
`latest.json` et, depuis le 11 décembre 2026, l'installeur de Windows,
`capri-setup-windows-x86_64.exe` (non signé, comme les programmes ; le workflow le construit avec
`--locked` et vérifie, comme la CI, qu'il n'importe pas le runtime C de Visual C++ et porte son
manifeste `asInvoker`). Le manifeste `latest.json`, que l'app lira à
`https://github.com/<propriétaire>/<dépôt>/releases/latest/download/latest.json` (format, version,
numéro de bundle, et pour chaque fichier son nom, sa taille et son empreinte SHA-256), **ne nomme
pas l'installeur** : aucune app installée ne le télécharge ni n'en est gênée. Il est fabriqué par
`tools/release-manifest.sh`, qui ne lit que les cinq fichiers qu'il décrit (le même manifeste,
octet pour octet, avec ou sans l'installeur dans le dossier : essayé avec de faux fichiers), et le
workflow refuse un manifeste qui le nommerait. La version est créée en brouillon puis publiée, et le
brouillon est retiré si quelque chose échoue en route ; un tag qui n'est pas en chiffres seulement
(`v1.0.0-rc1`) est refusé, jamais publié comme préversion.

Il ne publie **jamais** `Capri.app`, ni images, ni icône, et ne signe rien (aucun certificat ni
aucune clé n'y entre) : les images ne se distribuent pas.

Pour tout essayer sans rien publier : lancer le workflow à la main (« Run workflow » sur
l'onglet Actions, ou `gh workflow run release.yml`). C'est une répétition : tout est construit et
le manifeste fabriqué, mais aucune version n'est créée ; les sept fichiers sont déposés comme
artefact du workflow et le manifeste est recopié dans le résumé du job. Répété ainsi le 8
décembre 2026, après le passage des actions à leurs versions pour Node 24 (`checkout@v7`,
`upload-artifact@v7`, `download-artifact@v8`) : vert, les fichiers déposés, les étapes qui
publient sautées, aucune version créée. C'était avec six fichiers. **Répété à sept fichiers,
l'installeur compris, le 11 décembre 2026**, sur la branche de l'installeur (commit `d13c70b`) :
vert ; les sept fichiers déposés ; `latest.json` décrit les cinq mêmes qu'avant, tailles et
empreintes contrôlées à part sur les fichiers déposés, et ne nomme pas l'installeur ;
`capri-setup-windows-x86_64.exe` pèse 1 325 056 octets et porte son manifeste `asInvoker` ; les
étapes qui publient sautées, aucune version ni aucun tag créé. La 0.3.1, le même jour, est la
première publiée à sept fichiers.

**Avant le tag, la CI doit être verte sur le commit du numéro**, et elle compile avec la dernière
version stable de Rust, pas avec celle de la machine où le code a été écrit. Le 7 décembre 2026,
son étape Clippy échouait sur les trois systèmes pour une boucle d'un essai que Rust 1.100.1
relève et que la 1.99.1 laissait passer ; corrigée, puis le numéro, puis le tag.

**Versions publiées** : la 0.2.0 le 23 novembre 2026 (format 1 de l'app) ; la 0.3.0 le 7
décembre 2026 (format 3 : elle vit sa vie, voir la feuille de route). Pour la 0.3.0, contrôlé à
part le jour même : six fichiers joints et rien d'autre, chacun à la taille et à l'empreinte de
son manifeste, l'`Info.plist` à son numéro ; et ce manifeste lu par le code de l'app, sans
réseau : depuis une Capri 0.2.0 de format 3 (fabriquée du dépôt après le 2 décembre), la 0.3.0
s'installe par le menu ; depuis la 0.2.0 publiée, ou une app de format 2, non, et la ligne du
menu renvoie à `tools/install-macos.sh`. Cette mise à jour a été faite pour de bon par le menu
le 8 décembre 2026, depuis une Capri installée de ce format, signée par une identité : sa veille
a trouvé la 0.3.0 une minute après son lancement, les trois fichiers ont été reçus et vérifiés
en une seconde, l'app refaite et signée par la même identité, puis mise en place et relancée au
redémarrage (d'après son journal) ; ensuite l'app installée est en 0.3.0, sa signature se
vérifie, ses images y sont, rien n'est resté à côté. Ce qui se voit est rapporté dans
l'ensemble (« ça a bien fonctionné »), pas étape par étape. Depuis, toujours au format 3 (elles
s'installent donc par le menu depuis une 0.3.0 ou plus récente) : la 0.3.1 le 11 décembre 2026 (l'installeur
de Windows), la 0.3.2 le 13 décembre (sa timidité réglable) et la 0.4.0 le 26 décembre (répondre à
Claude Code depuis une bulle, éteint par défaut).

## Organisation

```
crates/
  capri-core/      logique pure : animation, mouvement, lancer, hit-test, bandeau, parole, la
                   description d'un formulaire de réglages, et celle de comment dire une phrase
                   (sound.rs : voix, hauteur, débit, traitements du son, leurs bornes), et où se
                   poser sur les fenêtres (perch.rs : repères, bords visibles, accroche, suivi,
                   départ, cadence de lecture), et quand la boucle se réveille (pace.rs : 60 Hz
                   au repos, la fréquence de l'écran quand elle suit quelque chose), et sa taille
                   (scale.rs : une échelle rapportée à sa hauteur debout, ses bornes, ses crans),
                   ses planches (sheets.rs, sheets/stand.rs : cases, boucles montrées en entier, ligne
                   d'assise, grilles des dessins montrés), et son dessin (look.rs :
                   quelle case montrer, où, ce qui l'attrape, ce qu'il lui faut sur un bord),
                   et si de la musique joue (music.rs : l'état annoncé par les lecteurs), et le
                   texte de son inscription à l'ouverture de session (login.rs : l'agent de
                   lancement, la reconnaissance du nôtre, sa réparation), et quand son journal
                   passe au fichier suivant (journal.rs : la borne, la ligne trop longue) (testée)
  capri-claude/    logique pure : hooks de Claude Code, protocole, sessions, settings.json, style
                   de sortie « Capri », miroir, dossiers de Capri et de Claude Code, place du
                   fichier du journal (testée)
  capri-chat/      logique pure : conversation, fournisseurs et format « chat completions », flux
                   de réponse, règles d'adresse et de clé, réglages du cerveau, personnalité,
                   phrases à dire, dictée, les effets de voix (voice.rs : préréglages,
                   intensité, hauteur, débit, voice.json), lancer Ollama au lancement (startup.rs :
                   faut-il, où le chercher, le délai, ce qu'elle en dit), et le modèle de la fenêtre de
                   réglages (settings/ : rubriques « Cerveau », « Voix » et « Claude Code »)
                   (testée)
                   Et savoir qu'une version existe (update/ : version, lecture stricte du
                   manifeste, verdict, règle des redirections, quand regarder, ce qu'elle en dit)
  capri-net/       le seul crate qui parle au réseau : envoyer la conversation (en https par le TLS
                   du système), lire la réponse au fil de l'eau (testé contre un faux serveur local),
                   et frapper à une adresse de cette machine seulement (knock : Ollama tourne-t-il ?)
                   Et lire le manifeste des versions (update.rs : une entrée à part, sans clé, qui
                   suit elle-même les redirections que la règle permet ; testée contre un faux
                   serveur local)
  capri-render/    rendu wgpu : Metal sur macOS, DirectX 12 + DirectComposition sur Windows ;
                   ses images confiées une fois, une case de grille par dessin ; Offscreen, le
                   même rendu dans une image en mémoire, pour les essais
    sprite.wgsl    le shader : une part de l'image, boil et copie violette
    banner.rs      le texte du bandeau et de la bulle, tracé avec les polices du système
  capri-platform/  la fenêtre « Overlay » : première des deux couches qui parlent au système
    macos.rs         AppKit via objc2 : un NSPanel non activant, sans fenêtre winit, et le
                     CADisplayLink qui réveille la boucle au rythme de l'écran quand il le faut
    macos/input.rs   le champ de saisie : un des deux panneaux qui prennent le clavier, sur demande
    settings_window.rs la fenêtre de réglages, qui affiche un formulaire de capri-core ;
                     macos/settings_window.rs : un NSPanel à barre latérale et cartes
                     (refus ailleurs)
    macos/edit_keys.rs ⌘X, ⌘C, ⌘V, ⌘A, ⌘Z dans les champs d'une app sans menu Édition
    voice.rs         sa voix ; macos/voice.rs : la synthèse vocale du système, chemin direct et
                     chemin traité dans une seule file, et le repli ;
                     macos/voice_stage.rs : la chaîne d'effets (AVAudioEngine)
    ear.rs           son oreille ; macos/ear.rs : le micro et la reconnaissance sur l'appareil
    desk.rs          la liste des fenêtres des autres apps, sans permission ; macos/desk.rs
                     (CoreGraphics), windows/desk.rs (Win32 et DWM, jamais exécuté) ; en version
                     de débogage, macos/test_window.rs (la fenêtre d'essai qu'on déplace)
    music.rs         les annonces de Spotify et de Musique, dont seul l'état est lu ;
                     macos/music.rs (NSDistributedNotificationCenter ; refus ailleurs)
    keychain.rs      le trousseau des clés d'API ; macos/keychain.rs, windows/keychain.rs
    login.rs         son agent de lancement : écrit, lu, retiré, dans un dossier passé en
                     paramètre (refus ailleurs que sur macOS)
    launch.rs        lancer Ollama : un programme détaché, par son chemin absolu, ou une app par
                     open ; montrer un fichier dans le Finder par open -R (refus ailleurs que
                     sur macOS)
    terminal.rs      taper une clé sans qu'elle s'affiche
    winit_overlay.rs fenêtre winit, pour Windows et les autres systèmes
    windows.rs       Win32 via windows-sys
    other.rs         repli (Linux : affichage seul)
  capri-ipc/       le canal local : seconde couche système, minuscule
    unix.rs          socket Unix dans un dossier réservé à l'utilisateur
    windows.rs       tube nommé au nom aléatoire
  capri-hook/      le binaire appelé par les hooks de Claude Code (et qui relit le réglage du
                   miroir)
  capri-setup/     l'installeur de Windows : une console (front.rs), ses exécutants (world.rs ;
                   tree.rs, retirer un dossier sans suivre un lien), son journal (journal.rs),
                   d'où il part (setting.rs) ; le cœur qui décide est dans capri-chat
  capri-app/       l'application : boucle, souris, menus, raccourci, images, bandeau, bulle,
                   voix, écoute, clés, la fenêtre de réglages (settings_view.rs : le modèle, la
                   fenêtre, et ses effets ; settings_look.rs : son portrait et sa couleur ; en
                   version de débogage, settings_shots.rs : `capri settings shots`, la fenêtre
                   rendue en images sans la montrer), le style de sortie (style_setup.rs), et les commandes
                   `capri hook` (branchement, miroir, style), `capri chat`, `capri voice`,
                   `capri ear` ; en version de débogage, `capri voice rehearse`
                   (voice_rehearsal.rs : la vraie voix exercée sans bruit, lancée par
                   tests/voix_en_silence.rs) ; s'asseoir sur les fenêtres (perch_view.rs, et
                   perch_setup.rs pour perch.json), et en version de débogage `capri perch
                   rehearse` (perch_rehearsal.rs : la vraie liste des fenêtres, sans rien
                   afficher, lancée par tests/fenetres_du_bureau.rs) et `CAPRI_PERCH_REHEARSAL`
                   (perch_rehearsal/follow.rs : le suivi d'une fenêtre d'essai, mesuré) ; sa
                   taille (size_setup.rs pour size.json) ; ses dessins (assets.rs : lecture
                   tolérante des planches ; figure.rs : confiées à la carte graphique, masques de
                   clic, ce que look.rs décide traduit pour le rendu ; portraits.rs : des images
                   rendues pour les regarder, essais ignorés) ; sa musique (music_view.rs :
                   l'abonnement aux annonces, le lecteur disparu ; music_setup.rs pour
                   music.json ; en version de débogage `capri music rehearse` et
                   `CAPRI_MUSIC_REHEARSAL`, music_rehearsal.rs, lancés par
                   tests/musique_sans_titre.rs) ; l'ouverture de session (login_setup.rs : la case,
                   l'état lu dans le système, la réparation ; ollama_view.rs : Ollama veillé et
                   lancé sur un thread à part) ; son journal (journal.rs : la sortie d'erreur et
                   le fichier, borné, réservé, sans les traces de ureq, et « Montrer le
                   journal » ; tests/journal_des_commandes.rs : ses commandes n'en écrivent pas)
                   Et les versions (update_setup.rs : la case, update.json, où regarder,
                   `capri update check` ; update_view.rs : la veille sur un thread à part ;
                   tests/mises_a_jour.rs : la commande et la vraie app contre un faux serveur ;
                   install_view.rs : la ligne du menu qui installe, puis redémarre ;
                   update_install.rs : la préparation sur un thread à part, le dossier caché,
                   les restes ; update_finish.rs : `capri update finish`, le programme de fin,
                   et `capri update rehearse` ; tests/mise_a_jour_installee.rs : la répétition
                   de bout en bout)
tools/             récupération vérifiée des images, fabrication de Capri.app avec ses images
                   (bundle-macos.sh) et son installation dans /Applications (install-macos.sh)
```

Règle : tout ce qui peut être testé sans écran va dans `capri-core`, `capri-claude` ou
`capri-chat`.

## État de validation

Vérifié automatiquement :

- formatage, `clippy -D warnings` et 1 058 tests sur **macOS Apple Silicon** (le 7 décembre 2026 ;
  1 057 en version optimisée, un essai de la répétition de la musique n'existant qu'en version de
  débogage ; plus 42 qui ne
  tournent qu'à la main : ils écrivent des images ou dessinent sur la vraie carte graphique,
  lisent un vrai `settings.json`, touchent au vrai trousseau, créent de vraies voix et un vrai
  moteur audio, sans bruit, lisent la vraie liste des fenêtres, guettent une annonce d'essai
  d'un lecteur, en ligne de commande et dans la vraie app, ou répètent la recherche d'une version
  puis son installation contre un faux serveur de cette machine, en signant pour de vrai une
  petite app d'essai) : animation, lancer et rebonds, hit-test, clics, bandeau, parole en pages, bulle
  sur plusieurs lignes, conversation, **validation du shader** par le compilateur de wgpu, lecture
  des exemples de hooks de la documentation de Claude Code, suivi des sessions, aller-retour sur
  `settings.json`, socket (droits, connexions simultanées), et le binaire `capri-hook` lancé pour
  de vrai (sortie standard vide, code 0, durée bornée) ;
- le chat, sans sortir de la machine : le format des fournisseurs et le flux de réponse coupé à
  tous les endroits possibles, les adresses acceptées et refusées, le nettoyage du Markdown (ce
  qui est montré n'est jamais repris), et le client réseau contre un faux serveur local (requête
  envoyée, arrêt en cours de réponse, refus, redirection jamais suivie, serveur muet, réponse
  coupée ou sans fin) ;
- la clé, sans sortir de la machine : la règle « jamais en clair » adresse par adresse, son
  masquage dans un message (entière ou en morceaux), l'en-tête `Authorization: Bearer` tel que le
  voit un faux serveur local (présent une seule fois, jamais dans le corps, absent sans clé ou
  pour Ollama), aucun contact sans la clé exigée, les refus 401 et 403, et `https://` qui ne
  retombe jamais en clair face à un serveur qui répond en clair ; les commandes `capri chat` avec
  un trousseau en mémoire (la clé n'apparaît ni dans une sortie, ni dans une erreur, ni dans un
  fichier) ;
- la clé liée à son adresse : le nom de son compte (casse de l'hôte, port par défaut, IPv6, deux
  ports d'un même hôte), et, face à deux faux serveurs locaux qui ne diffèrent que par le port,
  une clé donnée pour l'un n'apparaît dans aucune requête vers l'autre (`use`, `models`, `test`,
  `status`, la conversation de l'app) ; `--url` sur un fournisseur nommé n'emporte pas la clé de
  son adresse habituelle ; une clé d'une version précédente, sans adresse, n'est jamais envoyée ;
- la voix, pour ce qui se teste sans haut-parleur : le découpage en phrases quel que soit le
  rythme d'arrivée du texte, ce qui se prononce ou non, et le choix de la voix ;
- les effets de voix, pour ce qui se teste sans haut-parleur : la description neutre (chaque
  réglage ramené dans les bornes d'Apple, ce qui n'est pas un nombre rendu neutre, traitements et
  bandes en nombre limité) ; les échantillons du système remis en canaux séparés (entiers ou
  flottants, entrelacés ou non, plus de deux canaux ramenés à un) ; les préréglages (« Naturelle »
  sans aucun traitement, les autres dans leurs bornes, plus d'effet à mesure que l'intensité
  monte, aucun identique à un autre) ; `voice.json` (un fichier d'avant les effets donne la voix
  d'avant, un nom inconnu ou un cran hors bornes ne casse rien) ; la rubrique « Voix » et
  `capri voice` (mêmes noms, même fichier, chaque choix garde les autres, « Écouter » fait entendre
  ce qui est choisi) ; un changement fait dans la fenêtre pris en compte dès la phrase suivante ;
- l'écoute, pour ce qui se teste sans micro : le déroulé d'une prise de parole (texte provisoire,
  dernier mot attendu puis abandonné, silence, abandon), et sur une horloge factice le geste bref
  contre le geste maintenu, la fin de phrase après un silence, l'attente d'un premier mot, la
  durée maximale pour les deux gestes ;
- la fenêtre de réglages, sans fenêtre : son modèle seul (la destination dite dès qu'un
  fournisseur est choisi dans la liste, le champ secret jamais rempli, la clé ni dans le
  formulaire ni dans un effet affichable, liée à l'adresse affichée, jamais rangée pour une
  adresse jointe en clair ; aucun contact sans la clé exigée ; la liste demandée d'elle-même
  seulement à un serveur de cette machine ; des centaines de modèles cherchés et bornés à 30 ;
  un modèle « cloud » d'Ollama signalé ; les résultats périmés ignorés ; la voix), puis le modèle
  avec ce qui exécute ses effets, un trousseau en mémoire et un faux serveur local : une clé
  donnée dans la fenêtre est rangée pour l'adresse affichée et dans aucun fichier, ne part que
  vers elle, le cerveau choisi est celui que lit `capri chat`, l'essai dit les pannes de
  `capri chat test`, et la voix activée est celle que lit `capri voice` ;
- le fournisseur Ollama en ligne, et la phrase qui ne promet plus qu'un modèle « cloud » de
  l'Ollama local reste sur la machine ;
- l'API d'Anthropic, **contre un faux serveur local seulement** (aucun appel à Anthropic, avec ou
  sans clé) : la requête (`POST /v1/messages`, `x-api-key` une seule fois et jamais dans le corps,
  pas d'`Authorization`, `anthropic-version: 2026-10-21`, `system` à la racine, `max_tokens`, ni
  `temperature` ni `thinking`), la conversation toujours valable (rôles fusionnés, pas de réponse
  en tête ni en dernier, sans rien changer de ce qui part vers les autres fournisseurs) ; le flux
  (texte des blocs `text` seulement ; réflexion, `ping` et événements inconnus ignorés ; un `error`
  en plein flux expliqué et masqué ; un refus dit par sa phrase ; une réponse au plafond gardée,
  ou « n'a rien répondu » si la réflexion a tout pris) ; les refus 401 (le moindre morceau de la
  clé masqué), 403, 404, 429, 529 ; la liste des modèles page par page, avec sa clé ; sa clé ne part
  ni vers une autre adresse ni à un autre fournisseur ; `capri chat key`, `use`, `test`, `models`,
  la bulle et la fenêtre (rien demandé d'elle-même à `api.anthropic.com`) ;
- Capri dans Claude Code, sans Claude Code : le style (son en-tête, `keep-coding-instructions:
  true`, sa signature reconnue dans l'en-tête seulement ; installé, mis à jour, retiré, jamais
  par-dessus un fichier qui n'est pas le nôtre, un dossier ou un lien) ; l'extraction de la ligne
  `[Capri]` (la dernière, hors des blocs de code, pas un lien `[Capri](…)`, bornée en caractères
  et en octets sur une frontière de caractère, dans une réponse de plusieurs Mio) ; le hook lancé
  pour de vrai, miroir désactivé (ligne identique à celle d'avant le miroir), activé (seule la
  ligne marquée de la session principale part ; ni `SubagentStop`, ni un `Stop` de sous-agent),
  réglage cassé, trop gros, dossier ou tube nommé à sa place, entrée jamais fermée : toujours
  muet, code 0, borné ; le protocole lu par une copie de l'ancien, et l'inverse ; la phrase dite
  sans entrer dans la conversation envoyée à son cerveau (faux serveur local), la plus récente
  seulement, oubliée quand sa session repart ; l'onglet « Claude Code » de la fenêtre, modèle
  seul puis avec ses effets (le même `settings.json` que `capri hook`, rendu à l'octet près, la
  même sauvegarde, le même fichier du miroir) ;
- s'asseoir sur les fenêtres, sans écran : le passage du repère des fenêtres à celui de l'overlay
  (AppKit depuis le bas, CoreGraphics depuis le haut, un écran au-dessus de l'écran principal, les
  pixels de Windows) ; le tri (à elle, pas ordinaire, peu opaque, ce qui n'est pas un nombre, trop
  petite, sur un autre écran) ; les bords visibles (cachés par une fenêtre devant, pas par une
  fenêtre derrière, ni par une qui le touche par en dessous ; coupés au bord de l'écran) ;
  l'accroche (au-dessus et en dessous du bord, trop loin, le bord le plus proche, un morceau caché
  ou trop court, ses pieds rentrés loin des coins et dans l'écran, la place de ses pieds dans son
  image) ; le suivi (immobile, déplacée, tirée par la gauche, rétrécie par la droite, changée des
  deux côtés, à moitié hors de l'écran) ; le départ (fenêtre disparue,
  bord recouvert sous ses pieds ou à moitié, plein écran, trop haute, sortie par le bas ou sur un
  autre écran, une place qui n'est pas un nombre) ; la cadence de lecture (4 fois par seconde au
  repos, à chaque rafraîchissement de l'écran pendant que sa fenêtre bouge ou qu'un bouton est
  enfoncé, et une demi-seconde après, sans lire deux fois dans la même image ni sauter celle qui
  suit un réveil en retard) et celle de la boucle (la fréquence de l'écran crue seulement dans des
  bornes sensées, un minuteur qui ne dérive pas et ne repousse jamais un réveil) ; sa pose (l'écrasement
  et le rebond tenus 3 et 2 images, ses pieds immobiles, puis plus aucun flottement ; l'étirement
  au départ ; attrapée, elle quitte le bord) ; `perch.json` (activé sans fichier, retenu, un
  fichier étrange signalé) ;
- sa taille, sans écran : l'échelle toujours dans ses bornes et au centième (ce qui n'est pas un
  nombre donne la taille d'origine), les crans du menu alignés sur les dizaines et arrêtés aux
  bornes, ceux de la molette proportionnels et jamais nuls, la même densité pour un autre dessin
  que pour le dessin debout (2 pixels d'écran par pixel du dessin à 140 % sur un écran Retina) ;
  ses pieds qui restent en place et elle entière à l'écran quand elle change de taille ; posée,
  elle reste si la place suffit, repart sinon, et se pose plus petite là où elle ne tenait pas ;
  `size.json` (la taille d'origine sans fichier, retenue, un nombre hors bornes ramené dedans, un
  fichier étrange signalé) ;
- ses dessins, sans écran : debout, sa boucle montrée dessin par dessin et ses clignements aux tours choisis,
  toujours les mêmes ; son flottement au plus bas quand ses cheveux le sont ; sa bouche seulement
  quand elle parle, au même endroit qu'elle, tenue ou lancée aussi ; posée, l'arrivée puis sa
  boucle, sa ligne d'assise sur le bord à moins d'un pixel, et qui suit sa fenêtre ; le départ là
  où elle était, sans étirement avant la fin, puis l'étirement ; attrapée, debout tout de suite,
  tenue par le même endroit d'elle ; parler avant la musique, la musique prise et quittée au début
  d'un tour, une image sautée sans la perdre ; chaque masque de clic selon la pose dessinée ; ce
  qu'il lui faut sur un bord assise (moins de place au-dessus, un morceau de bord plus long, de la
  place pour ses jambes) ; sans planches, ou avec une seule des deux poses, son dessin d'avant comme
  avant ; les vraies planches mesurées (sa largeur assise, ses masques) ; seuls les dessins montrés
  serrés dans les grilles confiées à la carte graphique, chacun intact ; « parler » d'après sa
  bulle ;
- la musique, sans son ni lecteur : seules les trois valeurs exactes de l'état comptent, toute
  autre (ou aucune) vaut « ne joue pas » ; une lecture compte tout de suite, une pause l'arrête
  tout de suite, un changement de morceau la laisse jouer ; abonnée dès le lancement, assise ou
  non, elle ne se balance qu'assise et visible ; décochée, désabonnée et l'état oublié, recochée,
  elle ne sait rien de la musique en cours ; jamais abonnée quand c'est interdit, un seul essai
  quand le système ne sait pas ; un lecteur cru en lecture vérifié une fois toutes les 5 s, oublié
  s'il a disparu, plus aucune vérification sans lecture ; `music.json` (permis sans fichier,
  retenu, un fichier étrange signalé) ;
- se lancer à l'ouverture de session, sans toucher au vrai `~/Library/LaunchAgents` (des dossiers
  d'essai) ni à un vrai Ollama : le texte de l'agent (l'app par `open -g -a`, `RunAtLoad`, session
  graphique seulement, rien qui la relance, aucun autre programme), un chemin étrange écrit et relu,
  seul le chemin absolu d'une app inscrit (jamais un binaire nu), le nôtre reconnu par sa signature
  et rien d'autre (sans elle, ailleurs qu'en tête, en binaire, trop gros, un dossier, un lien) ;
  inscrit, relu, mis à jour, retiré sans rien laisser ni toucher à ses voisins, lisible par tous et
  modifiable par l'utilisateur seul ; l'app déplacée réparée au lancement suivant, une seconde copie
  qui ne prend pas l'inscription, rien de réécrit hors d'une app ; sans `CAPRI_CONFIG_DIR`, le
  même dossier qu'avant, et avec, `<CAPRI_CONFIG_DIR>/LaunchAgents` à sa place (jamais ailleurs
  que sur macOS) : vide, la case décochée, rien de créé, Ollama pas veillé ; notre agent inscrit
  là, la case cochée, puis décochée ; Ollama veillé seulement case
  cochée, cerveau Ollama, sur cette machine et en `http` (ni LM Studio, ni le réseau privé, ni
  Internet) ; `OLLAMA_HOST` (`localhost` devenu `127.0.0.1`, IPv6 entre crochets) ; les emplacements,
  tous absolus, l'app seulement pour l'adresse par défaut ; un Ollama déjà là laissé tranquille et
  sans un mot, un Ollama qui démarre attendu 6 s, lancé une seule fois, puis 30 s pour répondre,
  sur une horloge factice ; introuvable, lancement raté ou muet dits sans commande ; la vraie
  façon de frapper contre de faux serveurs locaux (rien d'envoyé, `localhost` sans résolution,
  refusée avant toute connexion ailleurs que sur cette machine ou en `https`) ; un programme
  inoffensif (`/bin/sh`) lancé détaché avec ses arguments et son environnement ;
- son journal en fichier, sans toucher au vrai `~/Library/Logs` (des dossiers d'essai) : sa place
  sur chaque système, et sous `CAPRI_CONFIG_DIR` sur tous (jamais le vrai dossier) ; une ligne
  écrite s'y retrouve avec sa date, son niveau et son origine, sans couleurs même demandées, comme
  sur la sortie d'erreur ; le même filtre aux deux endroits, et jamais les traces de ureq, même au
  niveau `trace` ; la rotation au lancement et en cours de route, les deux fichiers toujours sous
  leur borne (une ligne trop longue rognée sans couper un caractère, la même ligne en boucle
  jusqu'à quatre fois ce que tiennent les deux fichiers à la vraie borne) ; un dossier impossible
  à créer ou fermé, un lien à la place du fichier, de son dossier ou du précédent, un dossier à la
  place du fichier, le fichier retiré ou remplacé en cours de route, une rotation qui échoue :
  rien n'est écrit au bout d'un lien, rien ne plante, la panne est dite une fois, la sortie
  d'erreur continue ; le dossier en `0700` et le fichier en `0600`, avant et après une rotation,
  et resserré s'il était plus ouvert ; ses commandes de terminal, lancées pour de vrai, n'écrivent
  aucun fichier ; « Montrer le journal » ne montre qu'un fichier ordinaire, et sinon dit pourquoi
  (sans Finder : aucun ne s'ouvre pendant les essais, seuls les refus de `open -R` sont exercés) ;
  l'activité de Claude Code n'y entre que sous sa forme pour le journal : un événement de chaque
  sorte, un faux secret dans chacun de ses champs, n'en laisse sortir aucun, et les noms, les
  catégories, les durées, les longueurs et les étiquettes des identifiants y sont tels qu'attendus ;
- savoir qu'une version existe, sans sortir de la machine (le 23 novembre 2026) : la version et
  son ordre (écriture canonique seulement), le manifeste du contrat lu en entier, ses champs
  inconnus ignorés à tous les niveaux, un format plus récent lu pour sa seule version, et une
  quarantaine de manifestes refusés (noms, empreintes, tailles, doublons, trop gros, pas de
  l'UTF-8) ; le verdict (à jour, installable, contenu d'un autre format, pas pour ce système,
  format inconnu) ; la règle des redirections (celles de GitHub suivies, une vingtaine d'adresses
  refusées : protocole, hôte, sous-domaine, port, identifiants, IPv6, caractères ; une règle en
  clair hors de la boucle locale refusée) et une adresse signée jamais montrée ; l'emploi du
  temps (une par jour, de plus en plus tard après un échec, jamais moins de 15 min) ; contre un
  faux serveur local, la vraie lecture : deux redirections suivies, la requête réduite à sa ligne
  et `Host`, des redirections refusées avant toute connexion, plus de trois sauts, une réponse
  trop grosse (annoncée ou non), un serveur muet, un 404, un `https` qui ne retombe pas en clair ;
  la veille à l'horloge factice ; `capri update check` lancée pour de vrai (rien de lu depuis un
  dossier d'essai, le faux serveur lu en version de débogage, sans jamais écrire l'adresse
  signée) ; aucune répétition ni aucun essai qui lance `capri` ne peut joindre GitHub ; le format
  du contenu de l'app lié à la liste `IMAGES` de `tools/bundle-macos.sh` ;
- installer une version, sur un geste, sans sortir de la machine (le 23 novembre 2026) : la
  SHA-256 (ses constantes recalculées de leur définition, les exemples de FIPS 180-2, onze
  longueurs autour du remplissage comparées à `shasum`, par morceaux quelconques) ; le plan
  (exactement nos trois fichiers, chacun à sa place) et l'`Info.plist` reçu (identifiant,
  version, programme ; un lecteur strict, une quinzaine de plists refusés) ; le déroulé en machine
  à états (le geste, les étapes, l'app prête, le redémarrage, le relais manqué, chaque refus et sa
  phrase, courte et sans commande sauf le renvoi au script d'installation) ; la signature lue dans
  `codesign` et `security` (« ad hoc », une identité, aucune, plusieurs ; jamais un nom ni une
  empreinte dans un `Debug`) ; contre un faux serveur local, le téléchargement (deux redirections,
  la requête réduite à sa ligne et `Host`, une taille annoncée ou réelle fausse, une empreinte
  fausse, une redirection hors de la règle, un 404, un serveur muet, un arrêt demandé : le fichier
  refusé retiré chaque fois) ; le vrai `codesign` en « ad hoc » (signée, vérifiée, décrite ; une
  ressource changée après coup, et la vérification échoue) ; le relais par un tube (le faux
  programme de fin n'apprend la fermeture qu'au lâcher du dernier bout : aucun bout ne lui est
  passé ; une mauvaise réponse n'est pas un relais) ; la préparation avec un faux système (l'app
  refaite à côté avec les ressources de l'installée, sans son `_CodeSignature`, signée comme elle,
  le trousseau pas lu pour une app « ad hoc » ; chaque refus, dossier non inscriptible compris, ne
  laisse rien) ; les restes au lancement (retirés seulement s'ils sont à nous et libres ; une
  installation mise de côté, seulement si l'app en place se vérifie) ; la mise en place par le
  programme de fin avec un faux système (la nouvelle à sa place ; l'ancienne remise quand la
  nouvelle est refusée à sa place ou ne s'y vérifie plus ; l'ancienne laissée de côté, et gardée
  au lancement suivant, quand la nouvelle ne peut pas en être retirée ; une app qui n'est pas une
  Capri, pas touchée) ;
  l'arrêt de la préparation pendant un téléchargement, qui ne laisse rien ; `capri update finish`
  lancé hors d'une mise à jour, refusé sans journal ;
- son apparition et son départ (le 23 novembre 2026) : la suite des dessins tenus en deux, la
  coupe vers sa boucle, le flottement arrêté puis repris sans saut, le retour sur ses pas quand
  on la montre pendant qu'elle s'efface, assise comme debout, la fenêtre qui glisse ou se ferme
  pendant ce temps, les huit garde-robes (avec et sans chaque famille de planches), l'alignement
  de ses pieds et de sa hauteur mesuré sur les vraies images quand elles sont là, et le masque
  de clic pris de son arrivée seulement. Une relecture indépendante y a trouvé deux défauts (un
  tour figé après s'être posée pendant qu'elle s'effaçait ; un saut vers l'ancien bord), tous
  deux reproduits par un essai, puis corrigés ; 3000 enchaînements de gestes tirés au hasard, par
  un essai hors du dépôt, ne la laissent jamais coincée invisible ni à moitié effacée. Les essais
  qui lancent la vraie app avec ses lieux d'essai (mises à jour, musique, liste des fenêtres)
  passent avec ce nouveau lancement ;
- sa vie (le 23 novembre 2026) : le tirage à graine (la même graine donne la même vie), le choix
  d'un bord (ailleurs, jamais le même deux fois de suite, jamais sous le curseur), ce qui la
  retient (tenue, en vol, on se parle, la musique, le curseur sur elle, cachée), le trajet sans
  que la fenêtre se cache, la destination disparue, le retour sur ses pas quand on lui parle
  pendant qu'elle part, et un essai de gestes tirés au hasard (`gestes_au_hasard` : 100 graines,
  cinq garde-robes, 4000 pas chacune, dans l'ordre où la boucle les traite) qui vérifie qu'elle
  n'est jamais coincée invisible ni à moitié effacée, que « cachée » et son état sont toujours
  d'accord, que son tour n'est jamais figé, que son dessin assis est toujours sur son bord, et
  qu'elle ne part jamais pendant une retenue. Une relecture indépendante n'y a trouvé aucun état
  coincé, mais sept défauts de comportement ou d'essais, tous reproduits puis corrigés avec leur
  essai (entre autres : un geste de l'utilisateur compté comme un bord perdu, des sauts trop
  fréquents debout quand aucun bord n'existe, le champ de saisie laissé à l'ancienne place) ;
- son intro et son bonjour (le 23 novembre 2026) : le déroulé (chaque dessin tenu deux images,
  une image en retard, la première jamais prête, ce qui la coupe), le cadrage pour toute forme
  d'écran (elle couvre tout l'écran, en pixels entiers), les images absentes, incomplètes, de
  mauvaise taille ou illisibles au milieu, le thread qui s'arrête toujours, le bonjour dit une
  seule fois et oublié si on lui parle, la fait taire ou la cache, y compris pendant l'intro, et
  la règle unique des répétitions (une variable posée, même vide : ni intro, ni vie, ni regard
  vers GitHub). Sur la vraie carte graphique, par des essais à lancer à la main : une toile
  repeinte sur place puis rendue, sans que les copies s'accumulent quand rien ne s'affiche, et
  l'intro jouée en entier hors écran (22 images en 1,85 s). Une relecture indépendante n'y a
  trouvé aucun défaut grave, mais quatre mineurs, corrigés. **Aucun essai ne passe par le
  branchement de l'intro dans la boucle de l'app** : tous ceux qui lancent Capri la coupent ;
- ses gestes (le 23 novembre 2026) : clic ou prise (délai, déplacement, lancer : un lancer garde
  exactement la vitesse d'avant, quelle que soit la pause), tenue par sa mèche sans saut ni
  temps mort, bords de l'écran compris, se relever, sourire, l'éclat assise, la marche (jamais à
  reculons, toujours finie, arrêtée par un bord ou une nouvelle taille), la fin de tour de la
  session principale de Claude Code, chaque planche facultative à part (256 combinaisons), et
  l'essai de gestes au hasard étendu (900 vies). Une relecture indépendante y a trouvé sept
  points, dont trois régressions de la prise à la souris, tous reproduits puis corrigés ;
- ses intros tirées au sort (le 23 et le 24 novembre 2026) : le tirage (jamais la dernière quand
  une autre est possible, seulement celles que ses images permettent), la feuille d'exposition
  de chaque intro en images, la chute, l'entrée en marchant (à sa vitesse, sans saut, toujours
  matérialisée entière dans l'écran) et les bandes qui se rassemblent, chaque coupure (masquée,
  on lui parle, attrapée, sa taille change), « Voir une intro » et ses refus, le bonjour (oublié
  quand il le faut, jamais après « Voir une intro »), `intro.json` (retenu, jamais réécrit
  illisible), et l'essai de gestes au hasard, où une vie commence par n'importe quelle intro
  (900 vies). Sur la vraie carte graphique, à la main : les deux intros en images jouées en
  entier, deux fois chacune. Une relecture indépendante n'y a trouvé aucun état coincé, mais sept
  points, dont un saut de toute sa hauteur quand on l'attrapait en pleine chute, tous corrigés ;
- son repos (le 24 novembre 2026) : s'allonger seulement tranquille, avec la place et ses
  planches prêtes, s'endormir, chaque moyen de la réveiller (un clic, une prise, lui parler,
  Claude Code qui attend une réponse), se rasseoir d'elle-même et jamais plus d'une heure
  allongée, son bord ou sa place qui s'en vont sous elle (dits comme tels au journal, pas comme
  un réveil), le chargement à la demande (des planches qui arrivent tard, jamais, ou en échec ;
  jamais reprises pendant qu'elle s'en sert), et l'essai de gestes au hasard étendu aux longs
  moments de calme. Sur la vraie carte graphique, à la main : sa mémoire mesurée au repos,
  allongée, puis rendue. Une relecture indépendante n'y a trouvé aucun défaut grave ; elle a
  comparé 360 vies simulées avec le commit précédent, identiques sans ses planches de repos, et
  relevé une lacune d'essai et cinq points mineurs, corrigés ;
- la suite de son lancement et son glitch (le 24 novembre 2026) : le film puis une entrée tirée
  (jamais la dernière quand une autre est possible, un ancien nom dans `intro.json` valant
  « aucune »), ce que la suite fait d'elle après le film (la matérialiser, lui faire jouer son
  entrée, la cacher : du code pur, appelé par l'app et par l'essai de gestes au hasard), le
  bonjour seulement si rien n'a coupé ; le glitch déterministe, borné, nul à force nulle (la
  toile est alors dessinée exactement comme avant), plus fort au début et à la fin, et jamais de
  bande manquante sur son visage. Sur la vraie carte graphique, à la main : la teinte du shader,
  et le film joué en entier avec son glitch, sa mémoire rendue. Une relecture indépendante n'y a
  trouvé aucun défaut réel (sans teinte, le rendu est identique octet pour octet à celui
  d'avant) ; elle a relevé qu'aucun essai ne protégeait le branchement dans la boucle, et qu'un
  essai qui vérifie que rien d'une annonce de musique n'entre dans le journal ne lisait qu'un
  de ses deux fichiers : corrigés ;
- deux essais anciens de `capri-net` échouaient parfois sur une machine chargée (des délais trop
  courts pour le TLS du système : un faux serveur qui n'attendait le client qu'une demi-seconde,
  un appel borné à une seconde) : corrigés le 23 novembre 2026, ils passent 25 et 20 fois de
  suite ;
- `clippy -D warnings` en compilation croisée pour **Windows x64** et **Linux x64** (le code
  compile, il n'est pas exécuté).

**Vérifié sur ce Mac, sans écran ni bruit** (le 11 novembre 2026, à la main) :

- le rendu sur la vraie carte graphique (`cargo test -p capri-render gpu_tests -- --ignored`) :
  une case de grille dessinée seule, sans rien prendre à ses voisines, même agrandie ;
- de vraies images de chaque pose, rendues par le même code que l'app sur un faux bureau
  (`CAPRI_PORTRAITS_DIR=… cargo test --release -p capri-app portraits -- --ignored`), et
  regardées : debout, clignant, ses cinq bouches (de près, et quatre fois agrandie : elles
  couvrent celle de sa boucle, rien ne dépasse), tenue et lancée (étirée), assise sur le bord d'un
  rectangle clair (le bord passe sous ses cuisses, ses jambes devant), clignant, parlant, en
  musique, l'arrivée et le départ dessin par dessin (nés d'un trait sur le bord, au même endroit
  que sa pose assise), les deux poses côte à côte (à 1,20, la valeur retenue, et à 1,11, celle du projet d'origine) ; et le repli : planches
  refusées par la carte graphique, ou absentes, son dessin d'avant debout comme posée ;
- les annonces (`CAPRI_ASSETS=… cargo test -p capri-app --test musique_sans_titre -- --ignored
  --test-threads=1`, le 11 novembre 2026) : `capri music rehearse` reçoit chaque annonce d'essai,
  postée par un autre processus (lecture, pause, morceau suivant, arrêt, valeur inconnue, sans
  état) en 20 à 25 ms, processus lancé compris, et en lit l'état ; le lecteur d'essai introuvable
  est oublié ; Spotify, qui tourne, est bien trouvé par son identifiant. La vraie app (version de
  débogage, lieux d'essai, `CAPRI_MUSIC_REHEARSAL`) reçoit l'annonce en moins d'une milliseconde
  **alors qu'elle n'est pas active** ; oublie le lecteur d'essai introuvable au bout de 5,0 s ;
  et, la livraison suspendue à la main comme AppKit le ferait, reçoit encore la sienne, quand un
  abonnement ordinaire, lui, ne reçoit rien. Mesuré au passage : AppKit n'avait pas suspendu la
  livraison (Capri n'ayant jamais été active, elle n'a jamais cessé de l'être) ; la livraison
  immédiate la protège pour le jour où il le ferait. Ni la sortie ni le journal (au niveau
  `trace`) ne contiennent les faux titre, artiste et album de l'annonce. Pas vérifié ce jour-là :
  une vraie annonce de Spotify ou de Musique (celles de Spotify l'ont été le 12 novembre 2026 :
  « Vérifié à la main sur un vrai Mac », point 22, plus bas ; celles de Musique jamais). Relancé
  le 15 novembre 2026, avec les quatre lieux d'essai (`CLAUDE_CONFIG_DIR` compris) : les deux
  essais passent ; la répétition ne dit plus des vrais lecteurs que des nombres, pour eux tous
  ensemble (« les 2 lecteurs connus, ensemble : 0 annonce(s) […] ; tournent en ce moment : 1 »),
  et ni sa sortie, ni la sortie d'erreur de la vraie app, ni son fichier du journal ne nomment
  un lecteur ; la vraie app dit « ouverture de session : dossier d'essai
  <CAPRI_CONFIG_DIR>/LaunchAgents », ne crée rien d'autre que son journal, ne dit pas un mot
  d'Ollama, et le vrai `~/Library/LaunchAgents` n'a pas bougé (date de modification du dossier
  et de l'agent de Capri relevées avant et après : les mêmes) ;
- la vraie app lancée quelques secondes avec des lieux d'essai : planches lues en 44 ms, 47 Mo de
  textures, 2,3 % d'un cœur flottante au repos ; puis avec son seul dessin d'avant
  (`CAPRI_ASSETS`) : elle démarre, le journal dit qu'elle garde son dessin d'avant, 0,4 Mo de
  textures. Ce jour-là, ni le mouvement, ni le suivi d'une vraie fenêtre, ni une vraie musique
  n'ont été regardés (le mouvement et la musique de Spotify l'ont été le 12 novembre 2026 :
  « Vérifié à la main sur un vrai Mac », points 21 et 22, plus bas).

**Vérifié en ligne de commande sur ce Mac** (le 10 novembre 2026, sans la clé d'un vrai
fournisseur) :

- `https://` par le TLS du système : la liste publique des modèles d'OpenRouter est lue ; des
  certificats expiré, auto-signé, à un autre nom et de racine inconnue (badssl.com) sont
  refusés ;
- une clé factice rangée dans le vrai trousseau (sous un service d'essai), tapée dans un
  pseudo-terminal sans s'afficher ou lue sur l'entrée standard, puis envoyée à un faux serveur
  local dans `Authorization: Bearer`, et retirée. Après la saisie, comme après un Ctrl+C pendant
  la saisie, l'écho du terminal est revenu ;
- la même clé, rangée pour un port : elle part vers ce port, et vers aucun autre (`use`,
  `models`, `test`, `status`) ; son compte s'appelle bien `custom@127.0.0.1:<port>` ; une clé
  rangée à l'ancienne, sans adresse, est signalée, jamais envoyée, et retirée par `--forget` ;
  une clé d'OpenRouter ne suit pas `--url` vers un autre serveur (refus, personne contacté) ;
- le test qui touche au vrai trousseau, lancé une fois à la main ;
- la fenêtre de réglages, sans la voir (binaire de débogage, `CAPRI_SETTINGS_REHEARSAL=1`, avec
  un dossier, un service de trousseau et une socket d'essai, quatre lancements de quelques
  secondes) : elle s'ouvre, elle est fenêtre clé, se refait pour chacun des sept fournisseurs et
  pour « Aucun » sans planter ; une clé factice collée dans son vrai champ secret est rangée dans
  le trousseau d'essai pour `openrouter@openrouter.ai:443`, relue (« Une clé est rangée pour
  openrouter.ai:443… »), puis retirée ; elle n'apparaît ni dans le journal ni dans le dossier, et
  le trousseau d'essai est vide après. Le processus quitte de lui-même (code 0).

**Vérifié sur ce Mac, pour l'API d'Anthropic** (le 11 novembre 2026, sans clé et sans contacter
Anthropic) : la répétition des réglages (binaire de débogage, `CAPRI_SETTINGS_REHEARSAL=1`, un
dossier, un service de trousseau et des réglages de Claude Code d'essai) se refait pour chacun des
huit fournisseurs et pour « Aucun » sans planter ; une clé factice collée dans le vrai champ secret
est rangée dans le trousseau d'essai pour `anthropic@api.anthropic.com:443` (« Une clé est rangée
pour api.anthropic.com:443… »), puis retirée ; elle n'apparaît ni dans le journal ni dans le
dossier, et le trousseau d'essai est vide après. Le processus quitte de lui-même (code 0).

**Vérifié en ligne de commande sur ce Mac, pour Capri dans Claude Code** (le 10 et le 11 novembre
2026, avec des dossiers d'essai, sans jamais lancer Claude Code) :

- `capri hook status`, `capri hook style install | uninstall` et `capri hook mirror on | off` :
  le style écrit puis retiré, un `capri.md` étranger refusé et laissé intact, le miroir écrit dans
  `claude-code.json` du dossier de Capri, et ce qui manque encore dit ;
- le binaire livré `target/release/capri-hook`, une fin de tour avec une ligne `[Capri]` sur son
  entrée : Capri absente, il part en 14 ms ; avec un écouteur d'essai, en 8 à 9 ms, sortie
  standard vide, code 0 ; la ligne reçue est celle d'avant le miroir quand il est désactivé ou
  illisible, et ne porte que `"said":"**Tout** passe, on peut souffler."` quand il est activé ;
- la répétition des réglages (binaire de débogage, `CAPRI_SETTINGS_REHEARSAL=1`, tous les
  dossiers d'essai) : l'onglet « Claude Code » s'affiche ; « Installer le style Capri »,
  « Retirer », « Brancher », « Débrancher » et la case du miroir, appuyés dans la vraie fenêtre,
  font ce qu'ils disent ; une vraie fin de tour envoyée pendant ce temps par `capri-hook` à cette
  Capri d'essai arrive (« Claude Code lui fait dire 33 caractères ») ; le journal ne contient
  jamais le texte de la réponse.

**Vérifié sans un bruit sur ce Mac, pour les effets de voix** (le 11 novembre 2026, sans rien
écouter) :

- d'abord, dans un projet d'essai à part, ce que fait vraiment le système, et dont tout dépend :
  `writeUtterance:toBufferCallback:` rend une phrase en paquets sur le thread principal, par sa
  boucle (sans elle, rien n'arrive), en 20 à 50 ms pour une phrase de deux secondes ; en flottants,
  mono, à 22,05 kHz (voix « compactes ») ou 16 kHz (« eloquence ») ; deux énoncés confiés à la
  suite sont rendus en même temps et finissent parfois dans le désordre ; un paquet vide apparaît
  au milieu d'un long énoncé de plusieurs phrases, et seul `didFinishSpeechUtterance` marque la
  fin ; `isSpeaking` reste faux pendant un tel rendu, et juste après `speakUtterance` (une dizaine
  de millisecondes) ; un débit de 0,5 écrit (la valeur par défaut) change le rendu des voix
  « eloquence » ; la hauteur et le débit agissent sur le rendu en mémoire (durée d'une même
  phrase, fréquence fondamentale par autocorrélation) ;
- `capri voice rehearse` (version de débogage), lancé à la main et par le test ignoré
  `voix_en_silence`, avec des voix d'essai muettes (énoncés à volume nul, mélangeur principal à
  zéro) ou rendues hors ligne (sans périphérique), sans lire aucun réglage : « Naturelle » passe
  par le chemin direct sans demander de hauteur ni de débit ; avec chacun des trois effets, trois
  phrases confiées d'un coup sont rendues puis jouées dans l'ordre, en temps réel, et le moteur
  s'arrête après la queue ; la pause fige le son et la reprise le relance sans rien perdre ;
  l'arrêt coupe net, et plus rien n'est rendu ni joué ; une autre voix (16 kHz après 22,05 kHz)
  puis d'autres effets remontent la chaîne entre deux phrases, dans l'ordre ; une phrase sans effet
  entre deux phrases avec attend la précédente ; quatre pannes simulées (chaîne impossible à
  monter, format illisible, moteur qui s'arrête seul, rien de rendu) font redire tout le reste
  sans effet, dans l'ordre, puis les effets reviennent après un arrêt ; hors ligne, chaque
  préréglage à chaque intensité change le son (écart de 0,85 à 1,26 fois le son sec), sans
  saturer (crête de 0,83 à 0,93), à un niveau de -4 à 0 dB du son sec ;
- la répétition des réglages (`CAPRI_SETTINGS_REHEARSAL=1`, dossiers d'essai) : l'onglet « Voix »
  s'affiche avec ses nouvelles listes ; un effet, une intensité, une hauteur et un débit choisis
  dans la vraie fenêtre sont écrits dans `voice.json`, puis « Naturelle » de nouveau. « Écouter »
  n'y est jamais pressé.

**Vérifié sur ce Mac, pour le jalon 3** (le 11 novembre 2026, sans rien regarder à l'écran) :

- la vraie liste des fenêtres, par le test ignoré `liste_des_fenetres` (version optimisée,
  `cargo test --release -p capri-platform --test liste_des_fenetres -- --ignored --nocapture`) :
  17 à 19 fenêtres à l'écran ; six séries de 500 lectures : 0,14 ms au mieux, 0,16 à 0,17 ms en
  médiane, 95 % sous 0,23 à 0,46 ms, 0,25 à 0,40 ms en moyenne, et quelques pointes de 4 à 7 ms ;
  savoir si un bouton de la souris est enfoncé coûte 0,1 µs (médiane) ;
- `capri perch rehearse` (version de débogage), lancé à la main et par le test ignoré
  `fenetres_du_bureau` : l'écran principal vu comme l'overlay le voit (3024 × 1964 px, 2 px par
  point, origine en (0, 0)), 15 fenêtres à l'écran dont 9 comptées (6 écartées parce qu'elles ne
  sont pas de la couche 0), les bords visibles, et aucun ne lui laissait la place ce
  jour-là (des fenêtres agrandies, la plus en avant à 33 points du haut) : « aucun bord ne lui
  laisse la place », comme il se doit. Sa sortie ne contient que des nombres et des mots de son
  propre code (le test le vérifie), et aucun réglage n'est écrit. Attention : lancé depuis un
  terminal qui a lui-même l'Enregistrement de l'écran, le processus en héritait (« accordé, rien
  n'a été demandé ») ; le code n'en dépend pas (il ne lit que des clés présentes sans elle), mais
  c'est depuis `Capri.app` qu'il faut le constater (liste ci-dessous) ;
- la vraie app en version de débogage, cinq secondes, avec un dossier, une socket et un trousseau
  d'essai, à côté d'une Capri déjà lancée et sans y toucher : elle démarre, son menu se construit
  avec la nouvelle case, rien ne plante, rien n'est écrit. Elle n'a été ni attrapée ni posée
  (impossible sans souris) ;
- le suivi d'une fenêtre (le 11 novembre 2026, plus tard), par la répétition
  `CAPRI_PERCH_REHEARSAL=1` de la vraie app : un second processus (`capri perch window`, version de
  débogage) ouvre une petite fenêtre d'essai à lui (400 × 240 points, au milieu de l'écran, sans
  prendre le clavier), Capri y est posée comme si on l'avait lâchée au-dessus de son bord, la
  fenêtre reste immobile, puis fait un va-et-vient de 250 points par programme pendant deux
  secondes, et se ferme : moins de quatre secondes à l'écran. Le journal donne le processeur de
  chaque étape, les lectures et les images par seconde, et le retard : ce sont les chiffres
  ci-dessus. `CAPRI_PERCH_REHEARSAL=avant` fait la même chose avec la cadence d'avant, pour
  comparer. Mesuré en version optimisée avec les assertions de débogage de `capri-app` et
  `capri-platform` seulement (la répétition n'existe pas dans la version livrée) : `cargo build
  --release -p capri-app --config 'profile.release.package.capri-app.debug-assertions=true'
  --config 'profile.release.package.capri-platform.debug-assertions=true'`, puis lancée avec un
  dossier, un trousseau et une socket d'essai, à côté de la Capri de l'utilisateur sans y toucher
  (deux Capri à l'écran pendant une douzaine de secondes, ses raccourcis restant à la première).
  Cinq passages dans cette configuration (quatre avec la nouvelle cadence, un avec celle d'avant),
  et d'autres avant, compilés autrement, qui disent la même chose ;
- sa taille, dans la même répétition : partie de 60 % (lue dans un `size.json` d'essai), posée
  sur la fenêtre d'essai, elle passe par le vrai chemin de l'app à 140 % (440 × 840 pixels), 40 %
  (126 × 240) puis 100 % (314 × 600) : toujours posée, les pieds déplacés de 0 pixel. Lancée trois
  secondes avec un `size.json` illisible : une ligne dans le journal (« elle prend sa taille
  d'origine : … « scale » n'est pas un nombre »), la taille d'origine, et le fichier laissé tel
  quel. Ni le menu ni la molette n'ont été essayés (impossible sans souris).

Le rendu réel sous Linux avec un GPU logiciel (le sprite s'affiche, flotte et « bout ») avait été
vérifié avant le passage à la fenêtre « Overlay » ; il n'a pas été revérifié depuis.

**Vérifié sur ce Mac, pour l'ouverture de session** (le 12 novembre 2026, sans inscrire Capri) :

- notre agent, tel que Capri l'écrit (seuls l'étiquette, l'identifiant associé et le chemin de
  l'app changés pour l'essai, vers une app qui n'existe pas), accepté par `plutil -lint` et chargé
  par `launchctl bootstrap gui/501` : `launchd` y lit `/usr/bin/open -g -a <app>`, le lance aussitôt
  (`RunAtLoad` : une exécution, `open` sort en erreur faute d'app), et lui donne pour `PATH`
  `/usr/bin:/bin:/usr/sbin:/sbin` (d'où les emplacements fixes d'Ollama). Retiré aussitôt
  (`launchctl bootout`, fichier supprimé, rien dans `~/Library/LaunchAgents`) ;
- `ollama serve --help` (Ollama 0.40.14, Homebrew) : `OLLAMA_HOST`, « default 127.0.0.1:11434 ».

**Vérifié à la main sur un vrai Mac** (MacBook Pro M5 Pro, macOS 27.2, le 10 novembre 2026) :

1. le fond est transparent (pas de rectangle noir) ;
2. les clics traversent l'écran partout sauf sur elle ;
3. on peut l'attraper, la poser, la lancer ;
4. elle reste visible en changeant de bureau et au-dessus d'une app en plein écran ;
5. clic droit, Ctrl + clic, icône de la barre des menus et ⌃⌥C répondent ; « Quitter » la ferme
   proprement ;
6. le clavier reste dans l'app en cours quand on l'attrape, qu'on la lance ou qu'on ouvre son
   menu, et elle ne prend pas le focus à son lancement ;
7. elle suit un changement de résolution de l'écran ;
8. le bandeau suit une vraie session Claude Code, passe au rouge pour une demande, disparaît
   après la fin du tour et accompagne Capri quand on la déplace ;
9. brancher puis débrancher Claude Code (au terminal et par le menu) : les hooks existants sont
   intacts, et le `settings.json` redevient identique à l'original, à l'octet près ;
10. Capri fermée, ou binaire `capri-hook` absent : aucune erreur ni ralentissement dans Claude Code ;
11. le champ de saisie prend le clavier (accents et émojis compris) et le rend à la fenêtre
    d'avant en se fermant ; la bulle répète la phrase, tourne ses pages, et s'affiche même quand
    Claude Code attend l'utilisateur.
12. avec un modèle local (Ollama), elle répond en français dans sa bulle, se souvient de la
    conversation, l'oublie avec « Nouvelle conversation », et « La faire taire » coupe sa réponse ;
13. sa voix dit la réponse phrase par phrase, se coupe net avec « La faire taire », se met en
    pause quand on cache Capri et reprend à son retour ; « Couper sa voix » la rend muette.
14. depuis `Capri.app`, macOS demande le micro et la reconnaissance vocale à la première écoute ;
    en maintenant ⌃⌥D, la bulle bleue montre ce qu'elle comprend, la phrase part au relâchement,
    elle se tait quand on lui coupe la parole, et un appui sans rien dire ne lui envoie rien.
    (Le geste bref et la détection de fin de phrase sont décrits plus bas : ils n'ont jamais été
    essayés avec une vraie voix.)
15. la fenêtre de réglages s'ouvre devant sans figer Capri ; ⌘V colle dans ses champs et dans le
    champ ⌃⌥P ; une clé enregistrée vide son champ et n'y revient pas avec ⌘Z ; l'avertissement
    d'envoi apparaît pour un fournisseur distant ; la liste de modèles se filtre ; « Essayer » et
    « Utiliser ce cerveau » fonctionnent ; le clavier revient à l'app d'avant à la fermeture.

16. avec une vraie clé d'OpenRouter rangée depuis la fenêtre : une clé refusée s'affiche en rouge
    (401), un modèle gratuit saturé aussi (429), et « Essayer » avec un autre modèle gratuit
    obtient une vraie réponse, en français, en moins de trois secondes. C'est la première
    conversation aboutie avec un fournisseur à clé. Avec une clé d'Ollama en ligne, seule la
    liste des modèles a été reçue : elle est publique, ce qui ne prouve pas que la clé est
    acceptée.

17. avec OpenRouter choisi comme cerveau, elle répond dans sa bulle ; fenêtre de réglages
    ouverte, ⌘Q et ⌘H ne ferment que la fenêtre, et Capri reste là ; dans le champ ⌃⌥P, ils ne
    ferment que le champ ;
18. sans clé, la bulle le dit et renvoie à « Réglages… », sans commande de terminal ; une clé
    refusée (401) cite la raison que donne le fournisseur.

19. Capri dans Claude Code, dans une vraie session (le 11 novembre 2026, style installé depuis
    l'onglet « Claude Code », `/output-style Capri`, miroir activé) : « J'ai vérifié le jalon 4,
    cela fonctionne très bien », sans retour cas par cas. Le style s'installe depuis l'onglet,
    Claude Code le propose et, une fois choisi, répond avec son ton et termine par la ligne
    `[Capri] …` ; miroir activé, Capri dit cette ligne sur le bureau (voir plus bas les cas qui
    n'ont pas été confirmés un par un).

20. Les effets de voix, écoutés le 11 novembre 2026 depuis `Capri.app` : « cela fonctionne bien »,
    sans retour cas par cas (voir plus bas ceux qui n'ont pas été confirmés un par un).

21. Ses dessins, regardés le 12 novembre 2026 : sa boucle debout et son flottement vont bien, et
    elle s'assoit bien sur les fenêtres, avec ses planches. Pas de retour point par point (voir
    plus bas la liste « Ses dessins et la musique ») ; l'échelle de 1,20 entre ses deux poses n'a
    pas encore été jugée en mouvement.

22. Sa musique avec Spotify, le 12 novembre 2026 : elle se balance à la lecture et s'arrête à la
    pause. La vraie app a reçu de vraies annonces de Spotify (quatre pauses, quatre lectures), et
    l'utilisateur a confirmé que ça fonctionne. Musique (Apple Music) n'a jamais été essayée.

23. L'ouverture de session, le 12 novembre 2026 : la case cochée dans le vrai menu, le fichier de
    l'agent écrit, et valide. Puis l'agent chargé à la main (`launchctl bootstrap`), Ollama arrêté :
    Capri a été lancée, elle a lancé `/opt/homebrew/bin/ollama serve` 7 secondes plus tard, qui a
    répondu une seconde après sur `127.0.0.1:11434`, et qui a continué de tourner une fois Capri
    quittée (par un signal, pas par son menu). Pas fait : une vraie fermeture puis réouverture de
    session, ce que dit son bandeau, le micro quand elle est lancée ainsi, ce qu'affiche Réglages
    Système.

**Pas encore vérifié** : une vraie conversation avec DeepSeek, ProxyAPI ou Ollama en ligne (ils
passent par le même code qu'OpenRouter, mais n'ont pas été essayés) ; rien avec le vrai service
d'Anthropic (voir la liste plus bas) ; un vrai LM Studio ; la
demande d'accès au trousseau quand `Capri.app` lit une clé rangée depuis le terminal. Capri dans
une vraie session de Claude Code a été essayée dans l'ensemble (point 19), pas cas par cas.

**L'API d'Anthropic : à vérifier à la main, avec ta propre clé** (rien n'a encore parlé au vrai
service ; sur ton Mac, `Capri.app` reconstruite) :

1. rubrique « Cerveau », « Anthropic » : l'avertissement orange dit que la conversation part chez
   Anthropic (api.anthropic.com:443) ; colle ta clé, « Enregistrer la clé » : « Une clé est rangée
   pour api.anthropic.com:443 » ;
2. « Demander la liste » : les modèles que ta clé peut utiliser arrivent (aucun nom n'est écrit
   dans Capri), le champ de recherche les filtre ; rien n'est demandé avant d'appuyer ;
3. un modèle choisi, « Essayer » : une vraie réponse, en français, sans Markdown, sans rien de sa
   réflexion ; puis « Utiliser ce cerveau », et une vraie conversation dans sa bulle (⌃⌥P), sur
   plusieurs messages, et à voix haute si sa voix est activée ; « La faire taire » la coupe ;
4. une clé refusée (une clé révoquée, ou une clé valable dont on a changé un caractère) : le
   message est en rouge, dit 401 et cite la raison d'Anthropic, sans le moindre morceau de la clé
   (attention : un mot qui ressemble à un morceau de la clé, comme « -api » dans « x-api-key »,
   peut être masqué lui aussi), et dit de la remettre ci-dessus ;
5. si l'occasion se présente : un 429 ou un 529 dit en clair, et un refus du modèle dit par sa
   phrase plutôt qu'un silence ;
6. `capri chat key anthropic`, `capri chat models anthropic`, `capri chat test` au terminal :
   mêmes résultats ;
7. la demande d'accès au trousseau de macOS, si la clé a été rangée depuis le terminal puis lue
   par `Capri.app`.

**Effets de voix, cas pas encore confirmés un par un** (écoutés dans l'ensemble, voir le
point 20 ; sa voix activée, depuis `Capri.app` ou `cargo run --release`) :

1. « Naturelle » (le défaut) : elle sonne exactement comme avant ce changement ;
2. dans la rubrique « Voix », chaque effet avec « Écouter » : Construct, un léger grain et une petite
   salle, la voix restant claire ; Liaison radio, une voix serrée et un peu saturée, plus discrète ;
   Hologramme, un timbre métallique et une réverbération brillante, plus marqué. Aucun ne doit
   grésiller fort, saturer ni rendre les mots incompréhensibles ;
3. l'intensité, de « légère » à « forte » : l'effet doit s'entendre davantage, sans devenir
   pénible ;
4. la hauteur et le débit, aux deux extrêmes, avec et sans effet : un écart net mais naturel, sans
   voix de dessin animé ;
5. une vraie réponse avec un effet : les phrases s'enchaînent dans l'ordre, sans trou gênant entre
   elles, et le début n'arrive pas nettement plus tard qu'en « Naturelle » ;
6. « La faire taire » pendant qu'elle parle avec un effet : silence immédiat, sans traîne de
   réverbération ;
7. la cacher (⌃⌥C) au milieu d'une phrase traitée, attendre, la montrer : la phrase reprend là
   où elle s'était arrêtée ;
8. changer d'effet dans la fenêtre pendant une longue réponse : la phrase suivante prend le nouvel
   effet ;
9. le niveau : avec un effet, elle n'est pas nettement moins forte qu'en « Naturelle » ;
10. brancher ou débrancher un casque pendant qu'elle parle avec un effet : elle continue, sans
    effet jusqu'à la réponse suivante (une ligne « voix : effets abandonnés » dans le journal) ;
11. `capri voice test` au terminal, avec un effet : on entend l'effet, et la commande attend la fin
    de la queue avant de rendre la main.

**Le geste bref et la fin de phrase détectée seule : à essayer avec ta propre voix** (aucun test
ne peut ouvrir le micro ; seule la logique de décision, sur une horloge factice, est testée) :

1. un appui bref sur ⌃⌥D, puis une phrase : la bulle bleue suit ce que tu dis, et la phrase part
   seule environ une seconde et demie après ta dernière parole ; le témoin orange s'éteint ;
2. maintenir ⌃⌥D, parler, relâcher : exactement comme avant, et même après une longue pause
   pendant que la touche est enfoncée, elle n'envoie pas avant le relâchement ;
3. un appui bref puis un second appui au milieu de la phrase : elle envoie tout de suite ce qu'elle
   a compris ;
4. un appui bref puis rien : au bout de 7 s environ, le micro se ferme (le témoin orange s'éteint),
   « Je n'ai rien entendu », et rien n'est envoyé ;
5. le même geste par le menu (un clic commence, un second termine tout de suite) ;
6. une pause naturelle au milieu d'une phrase (réfléchir une seconde) : elle ne coupe pas ; si elle
   coupe trop souvent, ou si elle met trop de temps à envoyer, dis-le : les délais sont des
   constantes ;
7. parler plus d'une minute (en maintenant, puis en écoute libre) : le micro se ferme vers 55 s, ce
   qui a été compris part, et le témoin orange s'éteint ;
8. un appui long mais lent à relâcher, ou un appui très court ressenti comme maintenu : le seuil
   (350 ms) tombe-t-il où tu l'attends ?
9. après sa réponse, le micro ne se rouvre pas tout seul ;
10. la première fois, sans permission accordée : elle dit « Autorise le micro et la dictée »,
    puis « Appuie sur ⌃⌥D pour me parler » une fois accordées.

**Capri dans Claude Code, cas plus fins pas encore regardés un par un** :

1. une réponse dans un sous-agent ne la fait pas parler ; un nouveau prompt envoyé avant qu'elle
   ait parlé l'empêche de dire une ligne périmée ;
2. pendant qu'elle répond à ce que tu lui as écrit (⌃⌥P), ou pendant que tu lui parles au micro (⌃⌥D), une
   fin de tour de Claude Code attend : elle dit sa ligne après, pas en même temps ;
3. « Brancher » et « Débrancher » de la rubrique, comme ceux du menu : `/hooks` montre les entrées,
   le menu et la rubrique restent d'accord, et `settings.json` redevient identique à l'octet près ;
4. un `capri.md` à toi dans `output-styles/` n'est jamais touché.

**Jalon 3 : à regarder à la main** (le 11 novembre 2026, sur le MacBook Pro à écran ProMotion :
**se poser a été vu fonctionner** ; le reste de la liste n'a pas été regardé point par point, et
elle saccadait en suivant sa fenêtre, d'où la nouvelle cadence ; le 12 novembre 2026, elle s'y
assoit bien, avec ses planches : « Vérifié à la main sur un vrai Mac », point 21, plus haut ;
depuis `Capri.app` reconstruite, ou `RUST_LOG=debug cargo run --release` pour lire le journal) :

1. **se poser** : une fenêtre ordinaire (Finder, TextEdit) dont le haut est vers le milieu de
   l'écran ; lâche Capri doucement, les pieds un peu au-dessus du bord : elle disparaît et
   apparaît assise sur le bord (voir la liste suivante pour ce qu'il faut y regarder). Sans ses
   planches assises : elle descend s'y poser, ses pieds sur le bord, s'écrase un instant, rebondit,
   puis ne bouge plus. Lâchée les pieds dans la barre de titre : elle s'y pose aussi. Lâchée
   nettement plus haut (au-delà d'environ 45 points) : elle flotte, comme avant ;
2. près d'un coin arrondi : ses pieds rentrent un peu sur le bord, elle ne se tient pas dans le
   vide ; contre le bord de l'écran, elle reste entière à l'écran ;
3. **la lancer** vers une fenêtre : si elle s'arrête près d'un bord, elle s'y pose ; sinon elle
   flotte. Les rebonds sur les bords de l'écran sont ceux d'avant ;
4. **suivre** : déplace sa fenêtre lentement puis vite, sur l'écran ProMotion : elle suit **sans
   saccades**, glisse avec la fenêtre au lieu d'avancer par petits sauts, reste sur le bord et dans
   l'écran, et part avec la fenêtre dès le début du déplacement. Un retard d'environ une image
   (quelques points à grande vitesse) est attendu ; un décalage plus grand, ou des à-coups
   réguliers, ne le sont pas. Ses dessins restent au rythme d'avant pendant ce
   temps. Lâche la fenêtre : elle s'arrête avec elle, sans rebond ni dernier saut un instant après.
   Fais de même en la tenant elle-même (attrapée, sans fenêtre) : elle suit le curseur aussi
   doucement. Redimensionne-la par la gauche : elle ne bouge pas ; par la droite,
   jusqu'à plus étroite que l'endroit où elle était : elle glisse au bout du bord, sans le quitter ;
   par un coin du haut : elle monte ou descend avec le bord ;
5. **fenêtre fermée** (⌘W), réduite dans le Dock (⌘M), app masquée (⌘H) : en un quart de seconde
   au plus, elle s'efface du bord là où elle était (une seconde), puis flotte debout au même
   endroit, avec un petit étirement, sans sauter ailleurs ;
6. **bord recouvert** : clique sur une autre fenêtre qui chevauche le bord sous ses pieds, elle
   repart ; une fenêtre devant mais à côté de ses pieds : elle reste ;
7. **plein écran** : sa fenêtre en plein écran (bouton vert), elle repart ; une fenêtre agrandie
   jusqu'en haut de l'écran ne peut pas la porter (pas la place) ;
8. **second écran** (si tu en as un) : sa fenêtre glissée vers l'autre écran, elle la suit
   jusqu'au bord de son écran puis repart ; les fenêtres de l'autre écran ne la portent pas ;
9. **changement de bureau** (⌃→ puis ⌃←) : elle flotte sur l'autre bureau, et au retour elle
   n'est plus posée ;
10. **⌃⌥C** : posée, cache-la, déplace sa fenêtre, montre-la : elle rejoint la fenêtre aussitôt
    (ou flotte si la fenêtre a disparu entre-temps) ; depuis ses planches de vie, elle s'efface
    de son bord et y réapparaît (ou se matérialise debout) : voir « Elle apparaît et s'efface :
    à regarder à la main » ;
11. **le menu** : « S'asseoir sur les fenêtres » est coché, dans le menu de l'icône comme au clic
    droit ; décoche-le : posée, elle repart, et lâchée près d'un bord elle flotte ; les deux menus
    restent d'accord ; quitte et relance Capri : toujours décoché ; recoche-le ;
12. **le processeur**, dans le Moniteur d'activité (% processeur de Capri) : flottante, puis posée
    sans que rien ne bouge (pareil), pendant qu'on déplace sa fenêtre (nettement plus, une dizaine
    de % d'un cœur mesurés, seulement le temps du déplacement), une demi-seconde après l'avoir
    lâchée (de retour au repos), puis cachée (comme cachée avant ce jalon) ;
13. aucune demande de permission n'apparaît (ni Accessibilité, ni Enregistrement de l'écran), et
    elle se pose quand même ;
14. avec `RUST_LOG=debug`, les lignes « posée sur un bord », « aucun bord sous ses pieds » et
    « quitte le bord : … » ne contiennent que des nombres ;
15. si tu utilises Stage Manager ou Mission Control : rien n'a été prévu pour eux, regarder
    seulement que rien ne casse ;
16. **sa taille, par le menu** : « Taille : 100 % » dans les deux menus ; « Plus petite » plusieurs
    fois : elle rapetisse tout de suite, ses pieds au même endroit, jusqu'à 40 %, où « Plus petite »
    s'éteint ; « Plus grande » jusqu'à 140 %, où elle s'éteint à son tour ; « Taille d'origine »
    revient à 100 %. Le titre du sous-menu suit, dans les deux menus. Son bandeau (une session
    Claude Code) et sa bulle (⌃⌥P) se placent au-dessus de sa tête à chaque taille ;
17. **sa taille, d'un geste** : curseur sur elle, ⌥ tenue, la molette ou deux doigts vers le haut :
    elle grandit doucement ; vers le bas : elle rapetisse ; doigts levés, elle s'arrête net (pas
    d'élan). Sans ⌥, faire défiler sur elle ne fait rien ; faire défiler une page à côté d'elle, ⌥
    tenue ou non, ne la change pas ; la tenir et faire défiler ne la change pas non plus ;
18. **posée et changée de taille** : posée sur une fenêtre vers le milieu de l'écran, plus petite
    puis plus grande : elle reste sur le bord, les pieds au même endroit ; posée sur une fenêtre
    dont le haut est assez haut pour qu'à 140 % sa tête sortirait de l'écran : en grandissant, elle
    repart flotter quand il n'y a plus la place ; réduite à 40 %, elle se pose sur une fenêtre qui
    ne pouvait pas la porter à 100 % ;
19. **près des bords de l'écran** : contre le bord droit ou en bas, agrandie, elle reste entière à
    l'écran ;
20. **retenue** : change sa taille, quitte Capri, relance-la : même taille, même titre de
    sous-menu ;
21. **le flou** : à 140 %, son dessin est nettement plus doux qu'à 100 % (attendu) ; à 40 %, son
    trait ne doit ni scintiller ni s'émietter sur l'écran Retina.

**Ses dessins et la musique : à regarder et à écouter à la main** (le 12 novembre 2026, sa boucle
debout et son flottement, elle assise sur les fenêtres, et Spotify en lecture puis en pause ont été
regardés et confirmés, sans retour point par point : « Vérifié à la main sur un vrai Mac », points
21 et 22, plus haut ; le reste de cette liste n'a pas été regardé en mouvement ; les images fixes,
elles, l'ont été, voir plus haut) :

1. **debout** : elle flotte doucement, monte et descend en 2,5 s ; ses cheveux retombent quand
   elle est au plus bas : les deux ensemble, sans à-coup ni dessin qui saute à la fin d'un tour.
   Elle cligne de temps en temps (quatre fois en 20 s), pas à chaque tour ;
2. **la netteté** : à 100 %, sur l'écran Retina, ses bords sont-ils assez nets ? (ses planches y
   sont agrandies 1,73 fois ; légèrement doux sur les images rendues) ; à 140 %, nettement plus
   doux ; à 40 %, son trait ne scintille-t-il pas quand elle flotte ?
3. **attrapée, lancée** : la même boucle, qui continue pendant qu'on la tient ; lancée, étirée dans
   le sens de sa course, écrasée en touchant un bord de l'écran ; on l'attrape bien partout sur
   elle (cheveux, main sur la hanche, pointe du pied), et le clic passe à côté d'elle ;
4. **elle parle**, debout : écris-lui (⌃⌥P) ; sa bouche ne bouge pas pendant « … », puis bouge
   tant que sa bulle montre ses mots, et se ferme une fois la bulle partie. Avec sa voix activée :
   sa bouche bouge pendant qu'on l'entend, et seulement alors (pas pendant « … », ni une fois la
   dernière phrase dite) ; à toi de dire si le décalage entre ses lèvres et sa voix gêne. La bouche
   est-elle bien sur son visage, même pendant un clignement ou un lancer ?
5. **se poser** : sur une fenêtre (Finder, TextEdit) : elle apparaît à partir d'un trait sur le bord
   (un peu plus d'une seconde), puis s'assoit : **le bord de la fenêtre passe sous ses cuisses**,
   sa main tient le bord à gauche, ses jambes pendent devant la fenêtre (pas derrière, pas dans le
   vide au-dessus). Pas de saut entre la fin de l'arrivée et sa boucle assise ;
6. **assise** : elle respire, cligne aux mêmes moments que debout ; sa fenêtre déplacée, elle suit
   (comme au jalon 3) ; une fenêtre dont le haut est à environ 175 points du haut de l'écran la porte
   maintenant (il en fallait plus de 300) ; une fenêtre devant sa main ou son genou la fait partir ;
7. **elle repart** : ferme sa fenêtre (⌘W) : elle s'efface jusqu'à un trait, là où elle était,
   puis flotte debout, avec un petit étirement ; attrape-la pendant qu'elle s'efface : debout tout de
   suite. Attrape-la assise par les cheveux, puis par les pieds : elle se lève sous le curseur,
   tenue à peu près par le même endroit, sans saut ;
8. **elle parle assise** : écris-lui : sa bouche bouge, sans que son corps saute ;
9. **la même échelle** : passe d'une pose à l'autre plusieurs fois (pose-la, attrape-la) : a-t-elle
   l'air de la même taille ? Le rapport est tranché (1,20, le 12 novembre 2026, d'après ce qu'on
   avait vu à 1,11 en mouvement) ; ce qui reste à voir, c'est 1,20 lui-même en mouvement. Les
   images rendues `cote-a-cote.png` (à 1,20) et `cote-a-cote-a-1-11.png` (à 1,11, celui du projet
   d'origine) montrent les deux ;
10. **Spotify, lecture puis pause** (fait le 12 novembre 2026 pour la lecture et la pause :
    « Vérifié à la main sur un vrai Mac », point 22 ; reste à essayer : lui écrire pendant la
    musique) : Capri lancée, assise, mets un morceau dans Spotify : au début du tour suivant de sa
    boucle (jusqu'à 2,5 s), elle se balance, les yeux fermés ; mets en pause : elle reprend sa
    boucle au tour suivant ; relance la lecture : elle se balance de nouveau. `capri music
    rehearse` (version de débogage) dit combien d'annonces de Spotify elle a reçues pendant qu'elle
    tourne. Écris-lui pendant la musique : elle parle tout de suite, puis reprend la musique au tour
    suivant ;
11. **Musique, lecture puis pause** : la même chose dans l'app Musique d'Apple ;
12. **changement de morceau** : pendant la lecture, passe au morceau suivant (bouton, ou laisse
    finir le morceau) dans Spotify, puis dans Musique : elle continue de se balancer, sans revenir
    à sa boucle entre les deux ;
13. **quitter le lecteur pendant la lecture** : en musique, quitte Spotify (⌘Q) : elle reprend sa
    boucle au plus 5 s plus tard (plus un tour) ; refais-le en forçant Spotify à quitter (Moniteur
    d'activité) : pareil. Puis avec Musique ;
14. **musique déjà en cours au lancement** (limite connue) : mets la musique, puis lance Capri et
    assieds-la : elle ne se balance pas ; pause puis lecture (ou morceau suivant) : elle se balance ;
15. **un autre son** : une vidéo dans un navigateur, un jeu, Spotify coupé : elle ne se balance pas
    (voulu) ;
16. **debout, la musique ne change rien** : avec un morceau, attrape-la : debout, sa boucle
    habituelle ; repose-la : elle se balance de nouveau dès son arrivée assise finie (au début d'un
    tour), sans attendre d'annonce ;
17. **la case décochée** : « Se balancer sur la musique » est cochée dans les deux menus ;
    décoche-la pendant la musique : assise, elle reprend sa boucle au tour suivant ; recoche-la, la
    musique continuant : elle ne se balance pas avant la prochaine annonce (pause puis lecture) ;
    quitte et relance, case décochée : toujours décochée (`music.json`), et la musique ne la fait
    pas se balancer ; recoche-la ;
18. **cachée** (⌃⌥C) pendant la musique : rien ne bouge ; montrée de nouveau, elle reprend la
    musique au tour suivant ; mets en pause pendant qu'elle est cachée, puis montre-la : sa boucle ;
19. **le processeur et la mémoire** (Moniteur d'activité) : flottante, environ 2 % d'un cœur
    (comme avant) ; assise, pareil ; en musique, pas plus ; « Mémoire » d'environ 250 Mo (contre
    200 sans ses planches) ;
20. **le repli** : lance-la avec `CAPRI_ASSETS` vers un dossier qui n'a que
    `capri/capri-cutout.png` : son dessin d'avant, qui bout, posée debout sur les fenêtres, sans
    bouche, et sans se balancer ;
21. aucune demande de permission n'apparaît (ni micro, ni Automatisation, ni Enregistrement de
    l'écran) quand elle guette la musique ; `RUST_LOG=debug` ne dit que « se balance » ou « ne se
    balance plus » (et « elle guette les annonces des lecteurs »), jamais un lecteur, un titre ni un
    artiste ;
22. **dans `Capri.app`** (et non le binaire seul) : les points 10 et 13 au moins, puisque les
    essais automatiques n'ont lancé que le binaire de débogage.

**Elle apparaît et s'efface : à regarder à la main** (écrit et testé sans écran le 23 novembre
2026 ; images fixes rendues et regardées ; regardé par l'utilisateur le soir même, dans
l'ensemble : aucun de ces points n'a été confirmé un par un) :

1. **au lancement** : un trait, des éclats, elle de face, un bras tendu, puis la coupe vers sa
   boucle debout. Ses pieds restent au même endroit et sa taille ne change pas ; seule sa pose
   change, d'un coup (ce sont deux dessins différents). Elle ne flotte pas pendant qu'elle
   apparaît, puis son flottement reprend sans à-coup ;
2. **⌃⌥C debout** : elle s'efface sur place, et ce qui est écrit au-dessus de sa tête disparaît
   dès le début. La case « visible » de son menu se décoche tout de suite ; sa fenêtre ne se cache
   qu'une seconde plus tard ;
3. **⌃⌥C de nouveau** : elle se rematérialise au même endroit ;
4. **⌃⌥C deux fois vite**, pendant qu'elle s'efface puis pendant qu'elle apparaît : elle revient
   sur ses pas, sans saut ;
5. **attrapée pendant qu'elle apparaît** : debout tout de suite. Attrapée par son bras tendu,
   elle est tenue un peu à côté du curseur ;
6. **pendant qu'elle s'efface**, un clic sur elle passe à la fenêtre du dessous ;
7. **assise sur une fenêtre** : ⌃⌥C puis ⌃⌥C sans toucher à la fenêtre, elle s'efface de son bord
   puis y réapparaît ; la fenêtre déplacée pendant qu'elle est cachée, elle réapparaît au nouvel
   endroit ; la fenêtre fermée, elle se matérialise debout ; la fenêtre déplacée pendant qu'elle
   s'efface ou réapparaît, elle la suit ;
8. **ce qui attend son tour** : une annonce de mise à jour ou la ligne du miroir arrivée pendant
   ces animations attend la fin. « Je t'écoute… » (⌃⌥D quand elle est cachée) s'affiche pendant
   qu'elle apparaît ;
9. **⌃⌥P quand elle est cachée** : elle apparaît, et le champ s'ouvre sous ses pieds ;
10. **cachée au milieu d'une phrase** : sa voix se met en pause dès qu'elle commence à s'effacer,
    et reprend quand on la montre ;
11. **cachée assise pendant la musique** : au retour, elle se balance une fois arrivée ;
12. **« Quitter » pendant une de ces animations** : immédiat ;
13. **au repos**, le processeur ne travaille pas plus qu'avant ; pendant ces animations, environ 12
    dessins par seconde ;
14. **le tout début de son apparition** : pendant une demi-seconde, elle prend les clics sur toute
    la place qu'elle occupera, alors que presque rien n'y est dessiné. Dire si cela gêne.

**Son intro et son bonjour : à regarder à la main** (écrit et testé sans écran le 23 novembre
2026 ; regardé par l'utilisateur le soir même, dans l'ensemble : l'intro s'est jouée en entier
d'après son journal, et aucun de ces points n'a été confirmé un par un). Il faut l'app installée par
`tools/install-macos.sh`, ou lancée depuis le dépôt, sans `CAPRI_CONFIG_DIR` :

1. **l'intro au lancement** : 12 dessins par seconde, environ 1,8 s, l'image remplit l'écran. La
   première image est un aplat rouge presque plein écran : dire si c'est trop brutal ;
2. **tes clics passent au travers** pendant l'intro, et le focus ne bouge pas ;
3. **le raccord à la fin** : les dernières images ne montrent plus que les pointes de ses
   cheveux, puis plus rien, puis elle se matérialise à sa place. À juger ;
4. **le bonjour** : sa bulle, sa bouche qui bouge, sa voix si elle est activée. Rien au-dessus de
   sa tête pendant l'intro ;
5. **⌃⌥C pendant l'intro** : elle s'arrête net et Capri est masquée. ⌃⌥C de nouveau : elle se
   matérialise, sans intro ni bonjour. **Le point à regarder de près** : rien de l'intro ne doit
   réapparaître à ce moment-là, même un instant ;
6. **⌃⌥P et ⌃⌥D pendant l'intro** : elle se matérialise tout de suite, le champ ou l'écoute
   s'ouvre, sans bonjour ;
7. **« Quitter » pendant l'intro** : immédiat ;
8. **la case « Intro au démarrage »**, dans ses deux menus : décochée, ni intro ni bonjour au
   lancement suivant ; recochée, l'intro revient ;
9. **changer d'écran ou de résolution** pendant l'intro : rien ne casse ;
10. **dans le Moniteur d'activité** : sa mémoire revient au même niveau après l'intro ;
11. **« La faire taire » pendant l'intro** : l'intro continue, et elle ne dit pas bonjour ensuite ;
12. **les dix phrases de bonjour** : dire si le ton lui va, et lesquelles retirer.

**Regardé le 7 décembre 2026**, la Capri du dépôt lancée avec de vrais réglages, sur une liste de
treize points. Validés : sa fluidité, la lancer, « Changer de place » dans un glitch, assise
tournée vers l'intérieur de l'écran et qui garde son côté, guetter depuis un bord de l'écran, la
caresser, et rien pour un simple passage sur ses cheveux. Son balancement en flottant, pas vu
d'abord, a été essayé à 2° puis remis à 0,8° : discret, c'est voulu. Sa timidité ne joue pas à
chaque approche : après deux dérobades, elle se laisse approcher trois minutes, c'est la règle.
Les deux réactions à Claude Code ont été vues le même jour dans une vraie session, par son
journal : une commande ratée (« elle encaisse »), et une question de Claude Code (« elle vient
près du curseur », deux secondes après). Une fois, pendant dix minutes, elle n'a réagi à rien
et n'a pas bougé d'elle-même ; relancée, tout marchait. La cause n'est pas trouvée (relu le 8
décembre 2026 : son intro, « tombe du ciel », s'était jouée jusqu'au bout, et une caresse vers la
fin l'a fait sourire, libre, sans bonjour en attente) ; son journal dit maintenant ce qui la
retient quand Claude Code l'appelle, un appel resté sans réponse faute d'être là, une commande
ratée qu'elle n'encaisse pas et pourquoi (une fois par raison, rien quand elle est cachée), et
sa vie retenue une minute par la même raison, dite avec l'état exact où elle en est (écrit et
testé sans écran ; le 9 décembre, l'essai `claude_l_appelle` est passé dans la vraie app, sans
qu'aucune de ces trois lignes n'y soit vue). Les
listes qui suivent restent à dérouler point par point.

**Ses deux côtés : à regarder à la main** (écrit et testé sans écran le 2 décembre 2026 ; vu le
7 décembre : assise, tournée vers l'intérieur de l'écran, et elle garde son côté quand sa
fenêtre bouge ; le reste de cette liste n'a pas été déroulé). Après avoir réinstallé l'app avec
ses 17 nouvelles planches :

1. **« Changer de place » ou la lâcher sur une fenêtre de la moitié droite de l'écran** : elle
   s'assoit tournée vers la gauche, bien posée sur son bord ; est-ce bien elle, et pas un
   miroir (ses jambes) ?
2. **la même chose dans la moitié gauche** : comme avant ; **au milieu** : elle garde le côté
   qu'elle avait ;
3. **traîner sa fenêtre d'une moitié à l'autre** : elle garde son côté ;
4. **tournée** : elle parle, se balance sur la musique, cligne, a ses éclats, s'allonge (sa
   tête à droite), s'endort, se rassoit, et on peut la caresser ;
5. **un trajet d'un côté à l'autre** : dans un glitch ou par ses dessins d'arrivée et de
   départ, sans rien d'invisible ni dessin du mauvais côté ;
6. **tout près des bords gauche et droit de l'écran** : elle s'y assoit encore ;
7. **debout et quand elle guette** : rien n'a changé ;
8. **la cacher pendant un trajet, puis la montrer** ;
9. **son journal** : « côté : elle prend son côté tourné (vers l'intérieur de l'écran) », puis,
   une minute plus tard, ses planches de l'autre côté rendues à la carte graphique ;
10. **la mémoire dans le Moniteur d'activité** : au repos, comme avant ;
11. **à juger** : est-ce le bon moment pour se tourner, et faut-il qu'elle se tourne aussi
    debout, quitte à sauter d'un côté à l'autre quand elle parle ?

**La caresser : à essayer avec une vraie souris et un trackpad** (écrit et testé sans écran le
1er décembre 2026 ; essayée à la main le 7 décembre, dans l'ensemble : elle réagit, et un simple
passage ne fait rien ; souris ou trackpad, pas précisé, et cette liste n'a pas été déroulée) :

1. **deux allers et retours sur ses cheveux**, sans cliquer : debout elle sourit ; assise ou
   allongée elle ferme les yeux une seconde, au plus deux secondes et demie après, puis sa
   boucle reprend sans saut ;
2. **le geste est-il naturel à trouver ?** Lent, rapide, en débordant de ses cheveux, sur une
   petite Capri (40 %) et une grande (140 %) ;
3. **rien** quand on traverse ses cheveux, qu'on s'y arrête, qu'on passe sous ses yeux, qu'on
   lit un texte derrière elle ou qu'on secoue la souris ; rien dans les vingt secondes qui
   suivent une réaction ;
4. **un glissé commencé dans une autre app** (sélectionner du texte, dessiner) qui passe sur
   ses cheveux : rien ;
5. **un clic ou une prise** pendant un va-et-vient : comme d'habitude ;
6. **endormie**, elle ne se réveille pas ; quand elle guette, rien (elle se dérobe, comme
   avant) ; assise sur la musique, rien ;
7. **à juger** : ses yeux fermés une seconde se lisent-ils comme un plaisir ? Le délai avant
   qu'ils se ferment gêne-t-il ?

**Son élan : à regarder à la main** (écrit et testé sans écran le 1er décembre 2026 ; rien n'a
encore été vu en mouvement) :

1. **la lancer à gauche et à droite**, doucement puis fort : le sens et la force de son
   inclinaison, sans excès ; en douceur au lâcher, au rebond (elle bascule de l'autre côté) et à
   l'arrêt (droite en une seconde environ) ;
2. **la lancer contre un bord** : elle penche moins en approchant, rien de plus qu'avant ne
   sort de l'écran, et elle rebondit comme avant ;
3. **son balancement en flottant**, avec et sans ses planches : plus vivante, sans mal de mer ni
   tremblement ? Son trait reste-t-il net d'une pose à l'autre ?
4. **la prendre en vol ou en flottant** : aucun saut, le point tenu reste sous le curseur ;
5. **le début d'une marche, d'un sommeil debout, la fin de son apparition** : droite d'un coup,
   sans à-coup gênant ;
6. **un glitch sur elle penchée** (« Changer de place », une erreur de Claude Code) ;
7. **le processeur au repos** : comme avant (pas mesuré dans la vraie app).

**Claude Code l'appelle, et elle encaisse ses erreurs : à regarder dans une vraie session**
(écrit et testé sans écran le 30 novembre 2026 ; regardé le 9 décembre 2026 dans une vraie
session, l'app installée, avec des questions par `AskUserQuestion` et des commandes ratées
exprès : le glitch vu, « bien dosé », et sa venue près du curseur vue deux fois, « telle
quelle » ; pas essayé : une demande de permission, et ce qu'elle fait après ta réponse n'a pas
été décrit ; le reste de cette liste n'a pas été déroulé). Claude Code branché sur elle par
« Réglages… » :

1. **une demande de permission laissée deux secondes** : elle se défait dans un glitch et
   apparaît debout à droite du curseur (à gauche près du bord droit), entière, pas dessous ;
   son journal dit ce qu'elle a fait ;
2. **une permission accordée tout de suite** : elle ne bouge pas ;
3. **elle reste tant que Claude Code attend**, puis repart 30 s à 2 minutes après ; une
   permission accordée pour une commande longue : elle reste jusqu'à la fin de la commande,
   cinq minutes au plus (gênant ?) ;
4. **une question, la sortie du mode plan**, et Claude Code qui t'attend depuis une minute :
   elle vient aussi (trop souvent ?) ;
5. **une rafale de permissions, ou deux sessions qui attendent** : jamais deux arrivées à moins
   de dix secondes, et rien si le curseur est déjà près d'elle ; son journal ne dit « déjà
   près du curseur » qu'une fois par attente ;
6. **pendant l'attente, la poser ailleurs**, « Changer de place », la cacher puis la montrer :
   elle n'y revient pas ;
7. **Échap à une permission** : elle part au plus tard au bout de cinq minutes ;
8. **elle ne vient pas** pendant qu'on lui parle, champ de saisie ouvert, cachée, pendant
   l'intro, ni « Vivre sa vie » décochée ; endormie, elle se réveille et vient ; assise sur la
   musique, elle vient ;
9. **une commande qui échoue** (`false`, par exemple) : le glitch debout, assise, sur la
   musique, allongée et quand elle guette (la coupe au bord tient-elle ? des bandes sortent-elles
   de derrière la fenêtre ?) ; endormie, rien ;
10. **une commande interrompue par Échap, ou qui échoue dans un sous-agent** : rien ; plusieurs
    erreurs de suite : un glitch toutes les dix secondes au plus ;
11. **appelée pendant qu'elle change de place** : elle vient une fois arrivée ; **le curseur
    sur un second écran** : elle ne vient pas ; **le curseur sur la barre des menus** : elle
    vient dessous, et flotte sans toucher la barre ;
12. **à l'œil** : la violence du glitch et sa demi-seconde, le côté où elle regarde quand elle
    arrive près du curseur, et si deux secondes d'attente sont le bon délai.

**Elle suit le curseur : à regarder dans une vraie session** (le seizième lot, écrit et testé
sans écran le 9 décembre 2026 ; vus le soir même : les points 1 et 3, son rythme jugé bien, et
le début du point 4, la prendre et la poser ailleurs, avec sa nouvelle règle). Pendant qu'une question de Claude
Code attend, elle près du curseur :

1. **emmener le curseur loin d'elle et l'y laisser** : trois secondes après, elle se défait
   dans un glitch et réapparaît à côté de là où il est, jamais dessous ; son journal dit
   « Claude Code attend encore : elle rejoint le curseur » ;
2. **revenir près d'elle avant trois secondes** : elle ne bouge pas ; **bouger sans cesse loin
   d'elle** : elle vient quand même après trois secondes (le décompte ne repart que si le
   curseur revient près d'elle) ;
3. **la promener d'un coin à l'autre de l'écran** : jamais deux arrivées à moins de dix
   secondes ; est-ce trop collant, ou pas assez ?
4. **la prendre et la poser ailleurs** : tant qu'on la tient, elle ne suit pas ; posée, elle
   reste là au moins dix secondes, puis rejoint le curseur s'il est loin d'elle (vu et validé
   le 9 décembre 2026) ; **« Changer de place », la cacher puis la montrer** : elle ne suit plus
   jusqu'à la fin de cette attente ;
5. **lui parler pendant l'attente** : elle ne suit pas tant qu'on se parle, puis reprend ;
   **le curseur sur un second écran** : elle ne suit pas ;
6. **la réponse donnée** : elle cesse de suivre et reprend sa vie après une attente ordinaire ;
   et cinq minutes au plus après sa première venue, même si elle a suivi entre-temps ;
7. **son journal** : « déjà près du curseur, elle y reste » une fois par attente au plus.

**Sa téléportation dans un glitch : à regarder à la main** (écrit et testé sans écran le 30
novembre 2026 ; rien n'a encore été vu en mouvement) :

1. **« Changer de place » debout**, vers un bord et vers le bas de l'écran : elle se défait puis
   se refait, une demi-seconde à chaque bout ; on la reconnaît au début ; jamais son ancien
   dessin ;
2. **d'un bord à un autre**, une dizaine de fois : les deux façons se voient, et son journal le
   dit (« dans un glitch », « par les dessins de son artiste ») ;
3. **⌃⌥P pendant qu'elle se défait** : elle se refait sur place, à l'envers, sans saut de dessin ;
4. **⌃⌥C pendant qu'elle se défait ou se refait** : aucun reste d'image quand on la montre ;
5. **la prendre pendant qu'elle se refait** : tenue tout de suite, sans saut ;
6. **aucun à-coup** au moment où elle réapparaît ;
7. **ce qui ne doit pas avoir changé** : sa marche à gauche, sa glissade et sa timidité quand
   elle guette, l'intro et son glitch ;
8. **à 40 % et à 140 %** de sa taille ;
9. **le processeur** pendant un glitch, puis son retour au repos.

**Les bords de l'écran et sa timidité : à regarder à la main** (écrit et testé sans écran le 30
novembre 2026 ; rien n'a encore été vu en mouvement). Avec une app agrandie sous la barre des
menus, puis « Changer de place » :

1. **elle sort du bord gauche, puis du droit** : la pose, la glissade, rien au-delà de l'écran,
   rien sous la barre des menus ni l'encoche, rien dans le Dock (en bas, puis sur un côté) ;
2. **sa timidité** : le curseur posé à côté d'elle un quart de seconde, elle se retire, son
   bandeau avec elle, et ressort ailleurs ; un curseur qui passe vite, rien ; amusant ou agaçant ?
3. **l'attraper** : le curseur sur elle, elle reste ; pendant qu'elle se retire, sans saut ;
4. **après deux dérobades**, elle se laisse approcher pendant trois minutes ;
5. **jamais timide** pendant qu'elle parle ou qu'un message est au-dessus de sa tête ;
6. **prise à un bord** : elle se redresse, déborde de l'écran tant qu'on la tient, puis revient ;
7. **les cases** : « S'asseoir sur les fenêtres » décochée, elle guette encore aux bords de
   l'écran ; « Vivre sa vie » décochée, elle est debout, entière ;
8. **changer la résolution**, afficher, masquer ou déplacer le Dock, changer sa taille pendant
   qu'elle est à un bord ;
9. **elle va encore debout** de temps en temps, et peut s'y endormir ;
10. **un espace plein écran natif**, sur ce Mac à encoche ;
11. **le processeur** quand elle guette à un bord sans bouger.

**Sa timidité en trois niveaux : à regarder à la main** (le lot 17 ; écrit et testé sans écran le
12 décembre 2026, la rubrique rendue en images ; rien n'a été vu en mouvement). Avec une app
agrandie sous la barre des menus, « Changer de place » jusqu'à ce qu'elle guette à un bord :

1. **Aucune** : le curseur posé à côté d'elle, longtemps, elle ne se retire pas ; elle change
   encore de place d'elle-même ;
2. **Normale** : comme avant, deux dérobades, puis trois minutes où elle se laisse approcher ;
3. **Farouche** : trois dérobades de suite, puis une minute ; amusant ou agaçant ?
4. **passer d'un niveau à l'autre** pendant qu'elle guette : il vaut tout de suite, sans la
   relancer (ses dérobades déjà faites comptent encore : passée farouche après deux, elle en
   fait une troisième) ;
5. **à chaque niveau**, jamais timide pendant qu'elle parle ou qu'un message est au-dessus de sa
   tête, et l'attraper marche toujours (le curseur sur elle, ou pendant qu'elle se retire) ;
6. **le niveau gardé** après l'avoir quittée et relancée.

**Tous ses dessins, 24 par seconde : à regarder à la main** (écrit et testé sans écran le 30
novembre 2026 ; rien n'a encore été vu en mouvement) :

1. **la fluidité** debout, assise, quand elle parle, sur la musique, allongée, quand elle guette ;
2. **aucun saut** d'un pixel d'un dessin au suivant, sur son bord et à ses pieds ;
3. **le contraste de cadence** entre ses arrivées, ses départs et ses éclats (12 par seconde) et
   ses boucles (24) : se voit-il au moment de la coupe ?
4. **quand elle s'endort** : le passage de 24 à 8 dessins par seconde ;
5. **sa bouche debout** (12 par seconde) sur sa boucle (24) ;
6. **dans le Moniteur d'activité** : sa mémoire et son processeur au repos, surtout assise ;
7. **mesuré le 30 novembre 2026, écran allumé**, par la répétition des fenêtres
   (`CAPRI_PERCH_REHEARSAL=1`), qui les écrit maintenant : chaque dessin dure 41,7 ms à 2 ms
   près, et le processeur passe d'environ 2,6 % à 5 % d'un cœur quand elle flotte.

**Elle guette de derrière une fenêtre : à regarder à la main** (écrit et testé sans écran le 24
novembre 2026 ; vu par l'utilisateur le même jour, « tout est bon », dans l'ensemble : aucun de
ces points n'a été confirmé un par un ; d'après son journal du 24 au 25 novembre, elle est allée
trois fois derrière un côté d'elle-même, sans avertissement ni erreur). Il faut qu'aucun bord ne convienne : une
fenêtre dont le haut est près de la barre des menus, avec de la place à côté, puis « Changer de
place » dans son menu :

1. **elle sort du côté** en glissant, en 0,6 s environ : la glissade paraît-elle naturelle ?
2. **la pose** des deux côtés : l'angle, ce qui dépasse, la coupe nette au bord, rien de dessiné
   sur la fenêtre, aucun artefact autour d'elle ;
3. **ses clignements** (celui à glitch toutes les 20 s) et **sa bouche** quand elle parle ;
4. **déplacer et redimensionner la fenêtre** : elle suit. La recouvrir ou la fermer : elle est
   debout, entière, puis repart vite ;
5. **les clics** : le curseur la prend sur sa tête ; un clic juste à côté, sur la fenêtre, passe
   à la fenêtre ; un clic bref sur elle ne fait rien ;
6. **la prendre** : le point tenu reste sous le curseur et elle se redresse, sans saut, même
   près d'un bord de l'écran ;
7. **lui parler** : son bandeau au-dessus de sa tête penchée, dans l'écran ;
8. **la cacher et la montrer** pendant qu'elle guette, et pendant qu'elle glisse ;
9. **changer sa taille**, décocher « S'asseoir sur les fenêtres » ou « Vivre sa vie » pendant
   qu'elle guette ;
10. **libérer un bord** : elle va s'y asseoir en 30 à 120 s ;
11. **les coins arrondis** de la fenêtre : s'en tient-elle assez loin ?
12. **le processeur** : au repos quand elle guette sans bouger.

**Elle se repose : à regarder à la main** (écrit et testé sans écran le 24 novembre 2026 ;
d'après son journal du 24 au 25 novembre, elle s'est endormie debout six fois dans la vraie
app, ses planches chargées en 35 à 43 ms puis rendues, réveillée quatre fois parce qu'on
s'occupait d'elle et une fois d'elle-même ; elle ne s'y est jamais assise d'elle-même, aucun
bord ne convenant, donc jamais allongée ; rien n'a été confirmé à l'œil). Il faut la laisser tranquille 6 à 12 minutes, assise sur un
bord assez large, sans musique :

1. **elle s'allonge** : le passage d'assise à allongée, et sa hanche qui reste au même endroit ;
2. **sa taille allongée** : paraît-elle de la même taille qu'assise ?
3. **son sommeil allongée** : sa respiration à 8 dessins par seconde, douce ou saccadée ;
4. **elle se rassoit** d'elle-même, après un moment ;
5. **son sommeil debout** (sans aucun bord où s'asseoir) : elle ne flotte plus ; son réveil,
   puis la coupe vers sa boucle ;
6. **sur de vraies fenêtres** : elle ne s'allonge que là où il y a de la place à sa gauche ; ses
   jambes et ses cheveux peuvent pendre par-dessus d'autres fenêtres ;
7. **son bord qui se ferme ou se recouvre** pendant qu'elle est allongée : elle ne reste pas
   dans le vide ;
8. **ce qui la réveille** : un clic, une prise, ⌃⌥P, ⌃⌥D, et une demande de permission de Claude
   Code dans une vraie session ;
9. **aucun à-coup** au moment où ses planches se chargent ; son journal le dit (« pose
   allongée : chargée… », puis « rendue ») ;
10. **dans le Moniteur d'activité** : sa mémoire monte quand elle s'allonge et redescend une
    minute après qu'elle s'est relevée.

**Son intro en deux temps et son glitch : à regarder à la main** (écrit et testé sans écran le
24 novembre 2026 ; vus par l'utilisateur le même jour, « le glitch me paraît très bien » ; aucun
de ces points n'a été confirmé un par un). « Voir une
intro », dans son menu, rejoue le film puis l'entrée suivante, sans relancer :

1. **le glitch de « de tout près »** : assez marqué au début et à la fin ? Son visage reste-t-il
   lisible quand elle le colle à la vitre ? Voit-on les rafales du milieu ? C'est le point à
   trancher : sa force se règle par une constante ;
2. **le violet et le vert** de ses doubles, à l'écran ;
3. **le raccord** entre la fin du film et chacune des quatre entrées, sans image vide ;
4. **relancer plusieurs fois** : jamais la même entrée deux fois de suite, et son journal le dit
   (« intro : jouée (de tout près, puis …) ») ;
5. **pendant le film** : ⌃⌥C la masque net, et rien du film ne réapparaît quand tu la montres ;
   ⌃⌥P la met à sa place tout de suite, sans entrée ni bonjour ;
6. **pendant l'entrée** : l'attraper (elle pend, sans saut), lui parler, changer sa taille, la
   masquer ;
7. **le bonjour**, après toute la suite, et seulement si rien ne l'a coupée ;
8. **« Voir une intro »**, dans ses deux menus : le film, puis les entrées dans l'ordre, sans
   bonjour ; refusée pendant qu'on se parle ; depuis un bord de fenêtre, elle finit debout ;
9. **sur un écran 16:9** : les déchirures peuvent laisser voir un vide sur les bords, l'image n'y
   dépassant pas ;
10. **la case « Intro au démarrage » décochée** : ni film, ni entrée tirée au sort, ni bonjour ;
11. **le processeur** pendant le film et pendant une chute ou une marche, puis au repos.

**Elle vit sa vie : à regarder à la main** (écrit et testé sans écran le 23 novembre 2026 ;
regardé par l'utilisateur le soir même, dans l'ensemble : aucun de ces points n'a été confirmé un
par un) :

1. **20 à 40 secondes après le lancement**, elle s'efface et réapparaît assise sur un bord, sans
   que rien ne clignote. Ce qui est écrit au-dessus de sa tête disparaît le temps du trajet, puis
   revient ;
2. **d'un bord à un autre**, on ne voit que ses dessins assis ;
3. **« Changer de place »**, dans ses deux menus : elle part tout de suite, change de bord, et
   préfère une autre fenêtre ;
4. **elle n'apparaît pas sous ton curseur** (sauf s'il a bougé pendant la seconde où elle
   s'efface) ;
5. **pendant ⌃⌥P, ⌃⌥D ou une réponse, et pendant qu'elle se balance** : aucun départ ; « Changer
   de place » lui fait dire pourquoi. ⌃⌥P juste quand elle s'efface pour partir : elle revient
   sur ses pas, et le champ s'ouvre bien sous ses pieds ;
6. **ton curseur posé sur elle la retient** ; posée ou lâchée à la main, elle reste 5 minutes ;
   de même après avoir changé sa taille ou décoché « S'asseoir sur les fenêtres » alors qu'elle
   était assise ;
7. **fermer sa fenêtre** : elle s'efface comme avant, puis repart dans les 5 à 20 secondes ;
8. **fermer la fenêtre où elle va**, pendant qu'elle s'efface : elle apparaît debout ;
9. **⌃⌥C pendant qu'elle s'efface** pour partir : elle finit sur place, et réapparaît là quand
   tu la montres ;
10. **l'attraper pendant qu'elle arrive** : debout tout de suite ;
11. **sans « S'asseoir sur les fenêtres »** : elle change de place debout, en bas de l'écran,
    toutes les 3 à 8 minutes seulement (« Changer de place » pour ne pas attendre). Regarder
    qu'elle dégage le Dock, à 40 % et à 140 % de sa taille, Dock en bas, sur le côté, masqué ;
12. **« Vivre sa vie » décochée** : elle ne bouge plus, et le choix est retenu après une relance ;
13. **au repos**, le processeur ne travaille pas plus qu'avant ;
14. **son journal** : « elle change de place : … », des décisions et des nombres, rien d'une
    fenêtre ;
15. **à l'usage** : dire si ses durées conviennent (elle part trop souvent, ou pas assez), et si
    elle gêne là où elle s'assoit.

**Elle bouge et réagit : à regarder à la main** (écrit et testé sans écran le 23 novembre 2026 ;
rien n'a encore été vu en mouvement) :

1. **tenue** : aucun saut quand tu la prends, où que tu la prennes ; puis sa mèche vient sous
   ton curseur à mesure que tu la déplaces. Prise en bas de l'écran ou assise sur une fenêtre
   haute : elle te suit tout de suite, sans temps mort ;
2. **lancée** : elle reste en l'air, puis se relève là où elle s'arrête. Un lancer après une
   courte pause doit partir aussi fort qu'avant ;
3. **lâchée doucement** : elle se relève, puis la coupe vers sa boucle ;
4. **lâchée sur un bord** : elle s'y assoit comme avant, sans se relever ;
5. **un clic bref** : elle sourit debout, ou a un éclat assise, sans être déplacée. Un appui de
   plus de 0,3 s ou un déplacement doit toujours la prendre, sans retard gênant. Le clic droit
   doit toujours ouvrir son menu ;
6. **Claude Code qui finit son tour**, dans une vraie session : elle sourit debout, une fois par
   minute au plus ; rien assise ;
7. **sa marche** : à quel point ses pieds glissent, si sa vitesse convient, et si elle regarde
   bien vers la gauche. Pour la voir : décoche « S'asseoir sur les fenêtres », puis « Changer de
   place » jusqu'à ce qu'elle parte vers la gauche ;
8. **les éclats assise** au fil des minutes, et un clignement à glitch toutes les 20 s environ ;
9. **lui parler pendant un geste ou une marche** : elle s'arrête net ;
10. **au repos**, le processeur ne travaille pas plus qu'avant ; en marche, la boucle suit le
    rafraîchissement de l'écran, comme quand tu la tiens.

**L'ouverture de session : à vérifier à la main** (le 12 novembre 2026, une partie du point 1 et
du point 4, voir « Vérifié à la main sur un vrai Mac », point 23 : la case cochée dans le vrai
menu et le fichier écrit, valide ; Capri lancée par l'agent chargé à la main, Ollama lancé par
elle et qui répond, toujours là après qu'elle a été quittée par un signal ; ni son bandeau, ni
« Quitter » de son menu. Le reste de la liste n'a pas été fait ; dans `Capri.app`, refaite par
`tools/bundle-macos.sh`) :

1. **la case** : « Se lancer à l'ouverture de session » décochée dans les deux menus ; cochée dans
   l'un, elle l'est dans l'autre, et le bandeau le dit ; le fichier
   `~/Library/LaunchAgents/local.capri-daemon.capri.login.plist` est là, et nomme ton
   `Capri.app` ; une notification de macOS sur les éléments d'arrière-plan, ou pas (à noter) ;
2. **Réglages Système** → Général → Ouverture (éléments d'arrière-plan) : Capri y figure, sous son
   nom ;
3. **l'ouverture de session** : ferme ta session (ou redémarre), rouvre-la : Capri apparaît seule,
   sans prendre le clavier à l'app au premier plan ; le micro (⌃⌥D) marche comme après un
   double-clic ;
4. **Ollama arrêté** (`brew services stop ollama`, puisqu'il tourne aujourd'hui par
   `brew services`), cerveau Ollama sur `localhost:11434` : relance Capri ; au bout de 6 à 10 s,
   « J'ai lancé Ollama, mon cerveau est prêt », et elle répond (⌃⌥P) ; quitte Capri : Ollama tourne
   encore (`curl http://127.0.0.1:11434/` répond « Ollama is running ») ;
5. **Ollama déjà lancé** : relance Capri : rien n'est dit, aucun second Ollama
   (`pgrep -fl "ollama serve"`) ;
6. **décoche** : le bandeau le dit, le fichier a disparu, les autres fichiers du dossier sont
   intacts ; à la session suivante, elle ne se lance plus ;
7. **déplacée** : case cochée, déplace `Capri.app`, lance-la depuis sa nouvelle place : le
   fichier nomme la nouvelle place ;
8. **depuis le terminal** (`cargo run --release`) : cocher la case dit « Pour m'inscrire,
   lance-moi depuis Capri.app », et rien n'est écrit.

**L'app installée (`tools/install-macos.sh`)** : essayée le 12 novembre 2026 vers des dossiers
temporaires seulement (jamais vers `/Applications`), avec des `settings.json` d'essai
(`CLAUDE_CONFIG_DIR`), sans lancer l'app. Vérifié : l'app assemblée contient les dix images que lit
le code (identiques à l'octet à celles de `assets/`) et `CREDITS.md`, scellés par sa signature ;
`codesign --verify --strict` passe avant et après la copie, et échoue sur une copie dont une image
a été remplacée ; `plutil -lint` passe ; sans images, ou avec une partie seulement, le script
s'arrête avant de compiler ; installée dans un dossier vide, puis par-dessus trois fois ; refusée
vers un dossier non inscriptible, absent, ou `target/` lui-même, et par-dessus une autre app du
même nom ou un lien ; `target/Capri.app` retirée à la fin. Le hook : branché sur l'ancienne app, il
suit (le fichier est le même à l'octet près, le chemin du hook mis à part, et sauvegardé) ; branché
nulle part, ou sans `settings.json`, rien n'est écrit ni créé (pas même une sauvegarde) ; avec
`--no-hook`, rien n'est touché. Le refus « Capri tourne » : la détection a été essayée seule, sur
la vraie Capri qui tournait depuis `target/Capri.app` (la liste des processus lue, rien d'autre),
pas le script entier. **Pas essayé** : la remise en place d'une installation précédente quand le
renommage échoue ou qu'on interrompt le script (lue, pas exécutée).

**Sa signature** : essayée le 23 novembre 2026 vers un dossier temporaire, avec les mêmes lieux
d'essai, sans lancer l'app. Sans identité de signature (une fausse commande `security` en tête du
`PATH`, qui n'en rend aucune de cette sorte, puis `CAPRI_SIGN_IDENTITY=-`) : signée « ad hoc »,
comme avant. Avec la vraie identité « Developer ID Application » du Mac de l'utilisateur, trouvée
d'elle-même, deux fois de suite par-dessus : `codesign --verify --strict` passe, les deux
programmes portent l'identité et sa chaîne jusqu'à la racine d'Apple, `codesign -dv` ne montre
aucun horodatage par un serveur (pas de ligne `Timestamp=`), et ce que macOS retient de l'app
(`codesign -d -r-` : son identifiant, la chaîne d'Apple et l'équipe, et non plus l'empreinte de
son contenu) est le même d'une fois à l'autre. Une identité inconnue : la signature échoue,
`target/Capri.app` est retirée, l'installation précédente reste en place, signature intacte.
Plusieurs identités (fausse commande `security`) : le script s'arrête avant de compiler et les
liste. Le faux `settings.json` est identique à l'octet après chaque essai. Le même jour, installée
pour de bon dans `/Applications`, signée avec cette identité (elle était « ad hoc ») ; le vrai
`settings.json`, comparé à sa sauvegarde, a les mêmes réglages à l'ordre des hooks près.
Lancée depuis cette installation le même jour, puis mise à jour par elle-même vers la 0.2.0
(voir « Installer une version, sur un geste ») : d'après l'utilisateur, macOS n'a pas redemandé
le micro ensuite (le point 3 de la liste ci-dessous, rapporté dans l'ensemble : le journal ne dit
pas si le micro a été ouvert depuis).
**Pas vérifié** : la reconnaissance vocale, à part du micro ; d'une installation par le script à
la suivante (seule la mise à jour par l'app l'a été) ; une identité expirée ; un refus dans la
fenêtre du trousseau.

**L'app installée : à vérifier à la main** (le 12 novembre 2026, installée pour de bon dans
`/Applications` sur le Mac de l'utilisateur : le point 1 ; du point 2, la ligne du journal, pas
ce qui se voit ; du point 4, l'agent qui nomme `/Applications/Capri.app` après le premier
lancement (« réparée » dans le journal), pas l'ouverture de session ; du point 5, `hook status`
et les événements d'une session ouverte reçus par l'app installée, pas `/hooks`. Dans le vrai
`settings.json`, comparé à sa sauvegarde : tout est identique en dehors de nos entrées, mais
celles-ci ne changent pas seulement de chemin, elles passent **à la fin** de la liste de chaque
événement (`install` les retire puis les rajoute) ; sans conséquence, les hooks d'un événement
ne dépendant pas de leur ordre. Le reste de la liste n'a pas été fait) :

1. quitte Capri par son menu, puis `./tools/install-macos.sh` : il dit que le hook suit (si
   Claude Code était branché), que `target/Capri.app` est retirée, et ne lance rien ;
2. lancée par `open --stderr /tmp/capri.log /Applications/Capri.app` : elle apparaît avec ses
   planches (debout, puis assise sur une fenêtre), et `/tmp/capri.log` dit
   `sprite : /Applications/Capri.app/Contents/MacOS/../Resources/assets/capri/capri-cutout.png` ;
3. le micro (⌃⌥D) : macOS redemande le micro et la reconnaissance vocale, puis elle t'écoute.
   Signée avec une identité : il les redemande à la première installation ainsi signée, et ne
   doit plus les redemander à la suivante ;
4. case « Se lancer à l'ouverture de session » cochée avant l'installation : après ce premier
   lancement, `~/Library/LaunchAgents/local.capri-daemon.capri.login.plist` nomme
   `/Applications/Capri.app` ; à l'ouverture de session suivante, elle apparaît seule ;
5. `/Applications/Capri.app/Contents/MacOS/capri hook status` : le binaire est
   `/Applications/Capri.app/Contents/MacOS/capri-hook (présent)` ; dans une session de Claude Code,
   `/hooks` le montre, et le bandeau suit ce que fait Claude ;
6. avec une clé d'API rangée : à la première réponse, macOS peut demander l'accès au trousseau
   pour la nouvelle app (voir plus haut) ; « Toujours autoriser », puis elle répond ;
7. `cargo clean` dans le dépôt : elle se relance toujours, avec ses images ;
8. dans le Finder, `Capri.app` porte son icône, son visage (voir « Son icône », plus haut) ; après
   une réinstallation ou une mise à jour, le Finder peut montrer l'ancienne un moment (pas encore
   regardé).

Note : jusqu'au 12 novembre 2026, Ollama était lancé à la main par `brew services run`, qui ne
l'inscrit pas pour les ouvertures de session suivantes : c'est sans doute pour cela qu'il ne
tournait plus après un redémarrage (une déduction). Depuis l'essai de ce jour-là, `brew services`
est arrêté pour Ollama, et c'est Capri qui l'a lancé ; case cochée, c'est elle qui le relancera.
`brew services start ollama` l'inscrirait pour de bon, indépendamment de Capri.

**Son journal : à vérifier à la main** (écrit et testé sans écran le 15 novembre 2026 ; le même
jour, `Capri.app` refaite par `tools/install-macos.sh` et lancée depuis `/Applications` sur le Mac
de l'utilisateur : **le point 1 est fait**, le fichier est apparu, dossier en `drwx------`, fichier
en `-rw-------`, avec la ligne de lancement puis les lignes habituelles ; **le point 2 a été essayé** par
l'utilisateur, qui a dit « ça fonctionne » : dans l'ensemble, sans préciser lequel des deux menus ;
les points 3 à 8 n'ont pas été faits ; dans `Capri.app` installée, ou par `cargo run --release`
pour les points 1 à 4) :

1. **le fichier** : lancée (double-clic sur l'app), `~/Library/Logs/Capri/capri.log` apparaît ; la
   ligne de ce lancement dit `Capri 0.1.0 lancée ; journal : …`, suivie des lignes habituelles
   (images, taille, dessins, écran) ; `ls -ld ~/Library/Logs/Capri ~/Library/Logs/Capri/capri.log`
   dit `drwx------` et `-rw-------` ;
2. **« Montrer le journal »**, dans le menu de l'icône puis au clic droit sur elle : le Finder
   s'ouvre sur le dossier, `capri.log` sélectionné ; Capri continue de flotter sans à-coup, et ne
   prend pas le clavier ;
3. **un vrai « détails dans le journal »** : le premier que tu verras dans son bandeau, la ligne
   `ERROR` ou `WARN` qui l'explique est à la fin du fichier ;
4. **le fichier retiré pendant qu'elle tourne** (`rm ~/Library/Logs/Capri/capri.log`) : elle
   continue comme avant ; « Montrer le journal » dit « Je n'ai pas de journal à te montrer : il
   n'a pas pu s'écrire » ; relancée, le fichier revient ;
5. **d'un terminal** (`RUST_LOG=debug /Applications/Capri.app/Contents/MacOS/capri`, Capri quittée
   d'abord) : les mêmes lignes sur le terminal, en couleurs, et dans le fichier, sans couleurs ;
6. **l'app Console** : `capri.log` y figure-t-il, sous « Rapports de journal » (ou « Log
   Reports ») ? Pas vérifié ;
7. **sur la durée** : après des jours, le fichier ne dépasse jamais 1 Mio (1 048 576 octets) ;
   `capri.old.log` apparaît quand il est plein ; le processeur au repos ne change pas ;
8. **sous Windows** : la ligne « Montrer le journal » est grisée ; `%LOCALAPPDATA%\Capri\logs\capri.log`
   est écrit (ses essais tournent dans la CI, pas encore vu).

**Pas encore testé sur un vrai PC Windows** : la CI de GitHub y compile et y lance les tests
(477 réussis le 12 novembre 2026 au commit `81e348b`, dont ceux du tube nommé et du hook ; au
commit `807ab78`, quatre essais de l'ouverture de session y ont échoué, écrits pour des chemins
d'Unix, puis corrigés par `6f8b876`, où la CI est verte sur les trois systèmes : 507 réussis sous
Windows, 512 sous Linux, 524 sous macOS), mais personne n'y a encore lancé Capri (la page pour qui
veut l'essayer : « Installer sous Windows »). Il n'y a pas
encore de fenêtre de réglages. Le tube nommé de `capri-ipc` n'y a
tourné que dans ces tests, le champ de saisie et la voix n'y existent pas encore,
et le chat n'y a jamais été lancé : ni le https (SChannel), ni le Gestionnaire d'identification,
ni la saisie d'une clé sans écho n'y ont tourné. « Se lancer à l'ouverture de session » y est
grisée : ni l'inscription, ni le lancement d'Ollama n'y sont écrits. Le style de sortie (dans
`%USERPROFILE%\.claude\output-styles`) et le miroir (dans `%LOCALAPPDATA%\Capri`) n'y ont pas
tourné non plus. La liste des fenêtres (jalon 3 : `EnumWindows`, le cadre et l'état « masquée »
de DWM, l'état des boutons de la souris) est écrite et compilée, jamais exécutée : sur un vrai PC,
`cargo test --release -p capri-platform --test liste_des_fenetres -- --ignored --nocapture`, puis
les points du jalon 3 ci-dessus (les fenêtres d'un autre bureau virtuel et les fenêtres réduites
ne doivent pas la porter). Sa taille y passe par les mêmes menus et par **Ctrl** + molette sur
elle (l'état de Ctrl lu auprès du système, la fenêtre n'ayant jamais le clavier) : écrit et
compilé, jamais exécuté ; que la molette arrive bien à sa fenêtre non activable, et que le suivi à
la fréquence de l'écran y soit fluide, reste à voir.

Points à surveiller :

- **Windows** : la combinaison transparence (DirectComposition) + passage des clics est la partie
  la moins certaine. Si la fenêtre est invisible ou noire, regarder `capri-platform/src/windows.rs`.
- **macOS** : non testé avec plusieurs écrans, ni en branchant ou débranchant un écran externe
  (elle vit sur l'écran qui porte la barre des menus).
- **macOS** : au tout premier lancement, l'icône de la barre des menus n'a pas été vue ; elle
  était là à tous les lancements suivants. Non reproduit, cause inconnue.

## Feuille de route

1. ~~Elle flotte, on l'attrape, on la lance~~ ← jalon 1
2. ~~Le hook Claude Code : un petit binaire Rust, une socket Unix réservée à ton utilisateur, et
   un bandeau qui affiche ce que fait Claude~~ ← jalon 2
3. ~~Elle s'assoit sur tes fenêtres~~ ← jalon 3 (macOS : CoreGraphics, sans aucune permission ;
   Windows : Win32) : écrit et testé sans écran ; se poser vu sur un vrai Mac le 11 novembre 2026,
   puis le suivi rendu fluide (à la cadence de l'écran, mesuré sans écran) ; ~~les dessins de
   l'artiste du projet Capri, debout et assise~~, ~~se balancer sur ta musique~~ (écrits, testés
   sans écran, images fixes rendues et regardées ; regardés en mouvement le 12 novembre 2026 : sa
   boucle debout, son flottement, assise sur les fenêtres, l'échelle de 1,20 pas encore jugée ainsi ;
   la musique reconnue par les annonces de Spotify et de Musique : de vraies annonces de Spotify
   reçues par la vraie app et confirmées le 12 novembre 2026, Musique jamais essayée) ; reste à
   regarder le reste sur un vrai Mac, et à l'exécuter sur un vrai PC Windows.
4. Le chat avec un modèle d'IA : ~~la saisie et la bulle~~, ~~un modèle local par Ollama~~,
   ~~les fournisseurs à clé compatibles OpenAI (OpenRouter, DeepSeek, ProxyAPI, Ollama en ligne)
   avec leurs clés dans le trousseau~~, ~~une fenêtre de réglages (macOS)~~, ~~Capri dans Claude
   Code pour qui a un abonnement (un style de sortie et le miroir)~~ (écrit, testé sans Claude
   Code, puis essayé dans une vraie session le 11 novembre 2026), ~~l'API d'Anthropic~~ (écrite et
   testée contre un faux serveur local ; reste à l'essayer avec une vraie clé). Sa voix : ~~ses
   réponses dites à voix haute~~, ~~lui parler au micro~~ (reconnaissance sur la machine), ~~des
   effets de voix, la hauteur et le débit~~ (écrits, vérifiés sans bruit, puis écoutés le 11 novembre 2026),
   ~~la fin de la phrase détectée seule~~ (écrite et testée sans micro ; reste à l'essayer avec ta
   voix). Le mot d'éveil est écarté : il demanderait un micro ouvert en permanence, et Capri ne
   l'ouvre que sur un geste.
5. ~~Une `Capri.app` qui ne dépend plus du dépôt : ses images dedans, installée dans
   `/Applications` par `tools/install-macos.sh`~~ (écrit, essayé vers un dossier temporaire, puis
   installée pour de bon le 12 novembre 2026 : elle lit ses images dans l'app, son inscription à
   l'ouverture de session et le hook de Claude Code ont suivi ; ce qui se voit, le micro et une
   vraie ouverture de session restent à vérifier, voir plus haut). Sa signature par une identité
   « Developer ID Application » du trousseau : écrite, et essayée le 23 novembre 2026 vers un
   dossier temporaire (voir « État de validation »). Des mises à jour à la manière de Droppy, en
   trois lots : publier les versions (le workflow de publication, écrit le 23 novembre 2026 ; la
   0.2.0 publiée par lui le même jour, la 0.3.0 le 7 décembre 2026) ; savoir qu'une version
   existe (écrit et répété le même
   jour contre un faux serveur de cette machine, puis contre GitHub par `capri update check` et
   par l'app elle-même) ; la télécharger, la vérifier et l'installer sur un geste (écrit le même
   jour, macOS seulement, répété de bout en bout dans un dossier temporaire, puis essayé pour de
   bon : la 0.1.0 installée s'est mise à jour vers la 0.2.0 depuis GitHub et est revenue seule ;
   ce qui se voit rapporté dans l'ensemble, pas étape par étape). Reste aussi : un installeur.
   Celui de Windows est en cours, lot par lot : l'app prête à être lancée par un double-clic,
   la liste unique des images, la règle de réseau des images, ce qu'il demande à Windows
   (dossiers, raccourci, programme en cours d'utilisation ; passé dans la CI Windows), et, le 10
   décembre 2026, son cœur pur : ce qu'il télécharge, l'ordre de l'installation, ses refus, ses
   retours en arrière et ses phrases, écrit et testé sans Windows, relu à part deux fois puis
   corrigé ; et, le même jour, le programme `capri-setup` lui-même (sa console, ses exécutants,
   son journal, et ce qu'il demande de plus à Windows), écrit le même jour, relu à part puis
   corrigé le 11 décembre 2026 ; la série complète passe sur ce Mac ; son code Windows compilé par
   le Clippy croisé, puis passé dans la CI le 11 décembre 2026 sur les trois systèmes, jamais
   exécuté sur un vrai PC. Sa publication
   (l'installeur joint à la version, hors de `latest.json`) est écrite le 11 décembre 2026 et
   répétée le même jour (le workflow lancé à la main : sept fichiers déposés, rien de publié),
   puis passée pour de bon avec la 0.3.1, le même jour ; la page pour qui l'essaie est « Installer sous
   Windows ».
   Pas de notarisation tant que l'app emporte ses images : elle les enverrait chez Apple.
6. Lui donner vie, avant l'installeur (demandé le 23 novembre 2026), en cinq lots : ~~elle
   apparaît et s'efface~~ (écrit et testé sans écran le 23 novembre 2026, images fixes rendues et
   regardées) ; ~~une intro en plein écran au démarrage, puis elle dit bonjour~~ ; ~~elle va
   s'asseoir seule sur les fenêtres~~ (écrits et testés sans écran le même jour ; les trois
   regardés par l'utilisateur le soir même, dans l'ensemble, pas point par point) ; ~~elle
   marche, pend quand on la tient, sourit~~ (écrit et testé sans écran le même jour ; reste à
   regarder en mouvement) ; ~~elle
   s'allonge, s'endort et se réveille~~ (écrit et testé sans écran le 24 novembre 2026 ; reste
   à regarder en mouvement) ; ~~plusieurs intros tirées au sort~~ (écrit le 23 et le 24 novembre
   2026, vues à l'écran le 24 : le coucou de mochiiwuff ne plaisait pas, il est retiré ; « de
   tout près » est suivie d'une entrée tirée au sort, avec un effet de glitch calculé : écrit le
   24, vu le même jour, le glitch convient) ; ~~elle guette de derrière le côté d'une fenêtre
   quand aucun bord ne convient~~ (écrit et testé sans écran le 24 novembre 2026, vu le même
   jour dans l'ensemble) ; ~~tous les dessins de ses boucles, 24 par seconde~~ (écrit et testé
   sans écran le 30 novembre 2026 ; regardé le 7 décembre : validé). Avant de publier la 0.3.0,
   décidé le 29 et le 30 novembre 2026, dans cet ordre : ~~guetter depuis les bords de l'écran et
   se retirer quand la souris approche~~ (écrit et testé sans écran le 30 novembre 2026 ;
   regardé le 7 décembre : guetter validé ; sa timidité ne joue pas à chaque approche, c'est sa
   règle, pas tranché s'il la faut plus farouche) ; ~~se téléporter dans un glitch~~ (écrit le
   30 novembre ; regardé le 7 décembre : validé) ; ~~venir te chercher quand Claude Code
   attend, et encaisser ses erreurs~~ (écrit le 30 novembre ; vu le 7 décembre dans une vraie
   session de Claude Code, par son journal) ; ~~bouger avec son élan~~ (écrit et testé sans
   écran le 1er décembre 2026 ; regardé le 7 : la lancer validé, son balancement gardé discret) ;
   ~~la caresser~~ (écrit le 1er décembre ; essayée à la main le 7 : validé) ; ~~se tourner
   des deux côtés~~ (écrit et testé sans écran le 2 décembre 2026, assise et allongée ; regardé
   le 7 : assise, validé ; allongée, rien de rapporté). ~~Publier la 0.3.0~~ : publiée le 7
   décembre 2026 (voir « Publier une version »).

## Crédits et droits

**Capri est un projet de fan, non officiel et non commercial, créé par Thai_v4.** Il n'a aucune
affiliation avec les ayants droit du personnage.

### Le personnage

**Capri** (*Project Capricorn*) est un personnage de *Cyberpunk: Edgerunners* saison 2. Capri,
Cyberpunk et *Cyberpunk: Edgerunners* appartiennent à **CD PROJEKT RED**, **Studio Trigger** et
**Netflix**, qui détiennent tous les droits sur le personnage et sur la série. Ce projet ne
revendique aucun droit sur eux, et si un ayant droit souhaite le retrait de quoi que ce soit,
il suffit d'ouvrir une issue.

### Merci aux projets dont viennent ses dessins

Les images de Capri ne sont pas dans ce dépôt et ne sont couvertes par aucune licence de ce
projet, qui ne revendique aucun droit sur elles : l'installeur de Windows et `tools/fetch-assets.sh` les téléchargent depuis les dépôts
ci-dessous, à une révision figée, et vérifient leur empreinte. Un grand merci à leurs auteurs :

- **[mochiiwuff/capri-desktop](https://github.com/mochiiwuff/capri-desktop)** : la sélection et la
  préparation des premières images de Capri (captures de la série, détourage réalisé par un fan,
  fan art), et l'idée d'une compagne de bureau qui commente un assistant de code. Merci aussi aux
  fans qui ont créé ces images.
- **[lachydotmcg/capri-desktop](https://github.com/lachydotmcg/capri-desktop)** (projet **Capri**,
  de **Lachy**) : ses poses assise, debout et allongée, son côté gauche, et ses petits dessins de
  vie (apparaître, marcher, sourire, dormir) et l'intro « de tout près ». Les poses sont dessinées
  par **l'artiste du projet, qui préfère rester privé** ; pour les planches de sa vie et l'intro,
  ce dépôt ne nomme aucun auteur (voir [CREDITS.md](CREDITS.md)). Ce projet est sous la
  [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0) : ses
  images ne servent qu'à un usage **non commercial**. Mentions obligatoires, recopiées telles
  quelles :
  « Required Notice: Copyright 2026 Lachy (https://github.com/lachydotmcg) » et
  « Required Notice: Anyone who uses Capri's code, art, animations or any of its other assets must
  credit the Capri project (https://github.com/lachydotmcg/capri-desktop). Capri's art and
  animations are by her artist, who prefers to stay private. Parts made by others keep their own
  licences, listed in its README. »
- Merci aussi à **[CyberMoonie/capri-macos](https://github.com/CyberMoonie/capri-macos)**, le
  portage macOS du projet de mochiiwuff, et à
  **[CapriChooms/CapriCore](https://github.com/CapriChooms/CapriCore)** (GPL-3.0), dont les idées
  ont inspiré Capri (la compagne qui commente un assistant de code, un bandeau sobre qui sait se
  taire). Aucune ligne de leur code n'est reprise, ni aucune image de CapriCore.

Le détail de ce qui vient d'où, avec les révisions et les vérifications d'attribution, est dans
[CREDITS.md](CREDITS.md).

## Licence

Le **code** est sous licence **MIT** ou **Apache-2.0**, au choix de qui l'utilise :
[LICENSE-MIT](LICENSE-MIT) et [LICENSE-APACHE](LICENSE-APACHE).

Sauf demande contraire de votre part, toute contribution soumise pour être incluse dans ce projet,
au sens de la licence Apache-2.0, est placée sous cette même double licence, sans condition
supplémentaire.

Les **images** n'en relèvent pas, et elles ne sont pas dans le dépôt : voir
[CREDITS.md](CREDITS.md). Cela ne change rien au reste : Capri reste un projet de fan non
commercial, sans affiliation avec les ayants droit du personnage (voir
[Crédits et droits](#crédits-et-droits)).
