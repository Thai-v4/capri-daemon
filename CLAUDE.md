# Capri — consignes pour Claude Code

Compagne de bureau (Capri, *Cyberpunk: Edgerunners* 2) écrite en Rust, 100 % native, pour macOS
(cible principale, Apple Silicon) et Windows. Projet de fan non commercial. Le README décrit l'état
du projet et la feuille de route ; jalons 1 (elle flotte) et 2 (le bandeau Claude Code) faits,
jalon 3 (elle s'assoit sur tes fenêtres) écrit et testé sans écran, puis regardé sur un vrai Mac
le 12 novembre 2026 dans l'ensemble, pas point par point (sa boucle debout et son flottement vont
bien, elle s'assoit bien sur les fenêtres ; avec Spotify, elle se balance à la lecture et s'arrête
à la pause ; l'échelle de 1,20 entre ses deux poses pas encore jugée en mouvement, Musique jamais
essayée), jalon 4 (lui parler) en cours : saisie, bulle, modèle local (Ollama, LM Studio),
fournisseurs compatibles OpenAI avec leur clé dans le trousseau (OpenRouter, DeepSeek, ProxyAPI,
Ollama en ligne, serveur personnalisé), l'API d'Anthropic avec sa clé d'API (son propre format ; testée
contre un faux serveur local seulement, pas encore essayée avec une vraie clé), voix et écoute au
micro en place, effets de voix, hauteur et débit écrits, vérifiés sans bruit et écoutés dans
l'ensemble ; Capri dans Claude Code (un style de sortie, et le miroir qui lui fait dire la ligne
que Claude écrit pour elle) en place, essayé dans une vraie session le 11 novembre 2026 (dans
l'ensemble, pas cas par cas) ; elle détecte seule la fin de la phrase (un appui bref sur le
raccourci suffit ; pas essayé avec une vraie voix) ; le mot d'éveil est écarté (il demanderait un
micro ouvert en permanence). Sur macOS, une fenêtre de réglages
(« Réglages… » dans son menu) règle son cerveau, sa voix et Claude Code sans terminal ; sa
présentation refaite à la manière de Réglages Système (barre latérale, cartes, son portrait, son
violet), demandée par l'utilisateur le 9 décembre 2026 sur maquettes, les mêmes réglages et les
mêmes textes : écrite et rendue en images le 9 décembre 2026 (`capri settings shots`), passée
par la répétition de la vraie fenêtre, relue à part puis corrigée (rien de grave ; cinq défauts
mineurs, dont le nom de ses interrupteurs pour VoiceOver et ses rendus refusés dans le dépôt).
**Regardée par l'utilisateur le 10 décembre 2026**, la Capri du dépôt lancée avec ses vrais
réglages : « Je valide », dans l'ensemble, pas point par point (ni le clair et le sombre, ni
chaque rubrique ne sont dits). Un seul mot de ses textes a changé, avec son accord : « la raison
est affichée dans cet onglet » dit maintenant « dans cette rubrique », puisqu'il n'y a plus
d'onglets. Laissé tel quel : cliquer le titre d'un interrupteur ne le bascule pas (il faut
cliquer l'interrupteur, comme dans Réglages Système ; avec l'ancienne case, le titre aussi
basculait). Sur
macOS toujours, « Se lancer à l'ouverture de session » (case de son menu, décochée par défaut)
l'inscrit par un agent de lancement et, cochée, lui fait lancer Ollama à chaque lancement s'il est
son cerveau sur cette machine et que rien n'y répond (écrit et testé sans ouverture de session ;
le 12 novembre 2026, case cochée dans le vrai menu et agent chargé à la main par `launchctl
bootstrap` : Capri lancée, et Ollama lancé par elle ; pas encore essayé à une vraie ouverture de
session). Jalon 5, sa première moitié : une `Capri.app` qui emporte ses images, installée dans
`/Applications` par `tools/install-macos.sh` (écrit, essayé vers un dossier temporaire, puis
installée pour de bon le 12 novembre 2026 : images lues dans l'app, inscription à l'ouverture de
session réparée, hook de Claude Code qui suit ; ni ce qui se voit, ni le micro, ni une vraie
ouverture de session vérifiés depuis). Sa signature : « ad hoc » par défaut, ou par l'identité
« Developer ID Application » du trousseau s'il y en a une (écrit, et essayé le 23 novembre 2026
vers un dossier temporaire avec la vraie identité de l'utilisateur, puis installée ainsi dans
`/Applications` ; le même jour, d'après l'utilisateur, macOS n'a pas redemandé le micro après la
mise à jour vers la 0.2.0, signée par la même identité : rapporté dans l'ensemble, le journal ne
disant pas si le micro a été ouvert depuis, une écoute réussie n'y écrivant rien). Pas de
notarisation ; ses mises à jour sont écrites, et essayées pour de bon sur macOS (voir plus bas).
Son journal, lancée comme app à fenêtre, s'écrit aussi dans un fichier borné
(`~/Library/Logs/Capri/capri.log` sur macOS), que « Montrer le journal » de son menu montre dans
le Finder (écrit et testé sans écran le 15 novembre 2026 ; le même jour, l'app réinstallée et
lancée depuis `/Applications` a écrit le fichier, dossier et fichier réservés à l'utilisateur, et
« Montrer le journal » a été essayé par l'utilisateur, dans l'ensemble, pas point par point).

Jalon 5, sa seconde moitié : des mises à jour à la manière de Droppy, en trois lots (publier les
versions ; savoir qu'une version existe ; la télécharger, la vérifier et l'installer, sur un
geste). Le premier est écrit le 23 novembre 2026 (`.github/workflows/release.yml`,
`tools/release-manifest.sh` essayé avec de faux fichiers) et lancé sur GitHub le même jour, en
répétition puis pour de bon : la version 0.2.0 est publiée (tag `v0.2.0`, six fichiers, tailles et
empreintes du manifeste contrôlées à part). Le deuxième est écrit et testé sans réseau le même jour : la case « Chercher les
mises à jour » de son menu (cochée par défaut), une vérification par jour sur un thread à elle,
ce qu'elle en dit, et `capri update check` ; répété dans la vraie app contre un faux serveur de
cette machine, puis, avec l'accord de l'utilisateur, contre GitHub par `capri update check` de
l'app installée (la 0.2.0 trouvée depuis la 0.1.0, par les vraies redirections), puis par la
veille de l'app elle-même (son journal : « version 0.2.0 disponible » une minute après son
lancement, et « à jour » une minute après la mise à jour) ; pas exécuté sous Windows. Le
troisième est écrit et testé sans écran le 23 novembre 2026 (macOS seulement) : sur un geste, la
ligne « Installer la version … » de son menu la télécharge, la vérifie, refait son app à côté de
l'installée et la signe comme elle ; « Redémarrer pour passer à la … » la met en place par le
programme de fin de la nouvelle app. Répété de bout en bout depuis une `Capri.app` d'essai signée
« ad hoc », contre un faux serveur de cette machine, puis, le même jour, depuis la même app
d'essai signée par la vraie identité de l'utilisateur (la nouvelle signée par elle aussi, son nom
écrit nulle part). Puis essayé pour de bon le même jour, par l'utilisateur, sur son Mac : la Capri
installée en 0.1.0 dans `/Applications`, signée par son identité, a téléchargé la 0.2.0 de GitHub
sur son geste (les trois fichiers, tailles et empreintes vérifiées, en une seconde), l'a refaite
et signée par la même identité, puis, au redémarrage, le programme de fin l'a mise en place et
relancée par `open` (tout le relais dans la même seconde, d'après son journal) ; ensuite
`/Applications/Capri.app` est en 0.2.0, sa signature se vérifie, rien n'est resté à côté. D'après
l'utilisateur : aucune fenêtre du trousseau, elle est revenue seule, macOS n'a pas redemandé le
micro ; ce qui se voit est rapporté dans l'ensemble, pas étape par étape. Pas essayé : un échec
en vrai (réseau coupé, relais manqué), une app « ad hoc » mise à jour pour de bon, une identité
qui n'est plus dans le trousseau.

Avant l'installeur, « lui donner vie », demandé par l'utilisateur le 23 novembre 2026, en cinq
lots : elle apparaît et s'efface ; une intro en plein écran au démarrage ; elle va s'asseoir
seule sur les fenêtres ; elle bouge et réagit ; elle se repose. Le premier est écrit et testé
sans écran le même jour (ses planches `arrive` et `leave`, au lancement et quand on la masque ou
la montre ; portraits rendus et regardés). Le troisième aussi (`roam` : elle choisit seule un bord
de fenêtre, s'efface où elle est et apparaît là-bas ; la case « Vivre sa vie » et la ligne
« Changer de place » de son menu). Le deuxième aussi (l'intro « Up close » en plein écran au
lancement, puis son bonjour ; la case « Intro au démarrage » : images fixes rendues et regardées,
son poids mesuré). Les trois ont été regardés par l'utilisateur le soir même, la Capri du dépôt
lancée par `cargo run --release` avec ses vrais réglages, pendant une vingtaine de minutes : il
dit avoir tout vu et que cela lui convient, dans l'ensemble, pas point par point (son journal :
l'intro jouée, 22 images sur 22 ; six changements de place d'elle-même, assise quand un bord
existait, debout sinon ; l'écoute au micro refusée hors de son app, comme prévu). Le quatrième
(elle pend quand on la tient, se relève, sourit à un clic bref et quand Claude Code finit son
tour, marche vers la gauche, et varie par des éclats et des clignements à glitch) est écrit et
testé sans écran le même jour ; pas encore regardé en mouvement. Le sixième, ajouté à la
demande de l'utilisateur (plusieurs intros tirées au sort, comme dans le projet Capri : six, dont
le coucou de mochiiwuff et trois écrites par nous ; « Voir une intro » dans son menu), est écrit
et testé sans écran le même jour ; les six intros vues par l'utilisateur le 24 novembre : le
coucou ne lui plaisait pas du tout. Le huitième l'a retiré et a changé la suite du lancement :
toujours « de tout près », avec un effet de glitch calculé à l'affichage, puis une entrée tirée
au sort (écrit et testé sans écran le 24 novembre 2026 ; vu par l'utilisateur le même jour :
« le glitch me paraît très bien », le reste pas confirmé point par point). Le
cinquième (elle s'allonge sur son bord, s'endort, se réveille ; ses planches de repos chargées
à la demande) est écrit et testé sans écran le 24 novembre 2026 ; pas regardé en mouvement.
Le neuvième, demandé le 24 novembre 2026 (sans bord où s'asseoir, elle guette de derrière le
côté d'une fenêtre, penchée et coupée au bord, au lieu d'aller debout en bas de l'écran), est
écrit et testé sans écran le même jour ; vu par l'utilisateur le soir même, la Capri du dépôt
lancée avec ses vrais réglages : « tout est bon » (la pose, la glissade, un clic à côté d'elle
qui va à la fenêtre), dans l'ensemble, pas point par point (son journal : derrière le côté
gauche puis le droit sur demande, assise dès qu'un bord existait, debout en bas de l'écran sans
bord ni côté). Le 25 novembre 2026, la Capri du dépôt, avec tous ces lots, est installée dans
`/Applications` par `tools/install-macos.sh`, signée par l'identité de l'utilisateur : 49 images
dans l'app, signature vérifiée, rien resté à côté ; pas lancée par le script. Elle porte encore
le numéro 0.2.0, comme la version publiée, qui n'a aucun de ces lots ; le hook de Claude Code
n'était pas branché, rien n'y a été écrit.

Le 29 novembre 2026, avant de publier la 0.3.0, l'utilisateur demande plus de fluidité et de
variété quand elle vit sa vie. Décidé avec lui, en sept lots, un après l'autre (ils touchent les
mêmes fichiers). Le dixième : ses boucles montrent **tous les dessins de son artiste**, 24 par
seconde au lieu de 12 (écrit et testé sans écran le 30 novembre 2026, relu à part puis corrigé ;
pas regardé en mouvement ; mesuré dans la vraie app le soir du 30, écran allumé, par la répétition
des fenêtres : chaque dessin dure 41,7 ms à 2 ms près, et le processeur passe d'environ 2,6 % à
5 % d'un cœur quand elle flotte). Le
treizième (sans bord où s'asseoir ni côté de fenêtre, elle guette depuis un bord de l'écran ou
va debout, au sort ; et elle est timide : la souris qui s'approche pendant qu'elle guette la
fait se retirer et ressortir ailleurs) est écrit et testé sans écran le même jour, relu à part
puis corrigé ; pas regardé en mouvement. Le onzième (elle se téléporte dans un
glitch calculé sur son dessin du moment : il **remplace** son effacement quand elle change de
place debout, où se montrait son ancien dessin, et se tire au sort une fois sur deux d'un bord à
un autre ; son rythme ne change pas) est écrit et testé sans écran le même jour, relu à part
puis corrigé ; pas regardé en mouvement. Le quatorzième (elle vient se tenir à côté du curseur
quand Claude Code attend une réponse et que l'attente dure, et un gros glitch passe sur son
dessin quand une de ses commandes échoue) est écrit et testé sans écran le même jour, relu à
part puis corrigé, et passé une fois dans la vraie app par l'essai ignoré `claude_l_appelle`
(dossiers d'essai, faux événements) ; ni regardé en mouvement, ni essayé dans une vraie session
de Claude Code. Le douzième (elle bouge avec son élan, sans aucun nouveau dessin : lancée, elle
penche dans le sens de son vol, jusqu'à 10°, et se redresse en ralentissant ; en flottant, elle
se balance de 0,8° au plus, en poses tenues) est écrit et testé sans écran le 1er décembre
2026, relu à part puis corrigé. Le quinzième (la caresser : un
va-et-vient de la souris sur ses cheveux, sans cliquer, la fait sourire debout, et fermer les
yeux un moment assise ou allongée, avec les dessins de son clignement tenus plus longtemps) est
écrit et testé sans écran le 1er décembre 2026, relu à part puis corrigé ; jamais essayé avec
une vraie souris. Le septième (elle a deux côtés : assise et allongée, elle se tourne vers
l'intérieur de l'écran en prenant une place, avec les planches que son artiste a dessinées
pour son côté gauche) est écrit et testé sans écran le 2 décembre 2026, relu à part puis
corrigé ; pas regardé en mouvement. Mesuré le 30 novembre : ces planches (`*_flipped`) ne la
montrent pas tournée telles quelles (elle y regarde du même côté, les couleurs de ses membres
échangées ; ce ne sont pas des miroirs de ses planches ordinaires), elles sont rangées déjà
retournées, pour être affichées en miroir. **Décidé par l'utilisateur le 2 décembre 2026 : ce
miroir-là est permis, et lui seul** ; et elle se tourne vers l'intérieur de l'écran (pas vers
le curseur, pas au hasard). Debout, elle ne se tourne pas pour l'instant (une constante,
`look::STANDS_TURNED`) : faute de bouche retournée, elle devrait basculer pour parler, un saut
de presque tout son dessin. Les sept lots sont écrits. **Regardés par l'utilisateur le 7 décembre 2026**, la Capri du
dépôt lancée avec ses vrais réglages, point par point sur une liste de treize : validés, sa
fluidité (lot 10), la lancer (12), « Changer de place » dans un glitch (11), assise tournée
vers l'intérieur de l'écran et qui garde son côté quand sa fenêtre bouge (7), guetter depuis
un bord de l'écran (13), la caresser et ne rien faire d'un simple passage (15). Son
balancement en flottant, d'abord pas vu à 0,8°, a été essayé à 2° le jour même, puis remis à
0,8° à sa demande (« celui au début était bien »). Sa timidité « ne marche pas tout le temps » : son journal montre deux dérobades, puis
elle se laisse approcher trois minutes, ce qui est la règle (`DODGES`, `TAME`). **Tranché par
lui le 12 décembre 2026** : elle reste ainsi par défaut, et sa timidité devient un réglage à trois
niveaux (le lot 17, voir `roam::Shyness`). Le branchement de Claude Code a d'abord
été refusé huit fois, son `settings.json` ayant été réécrit par un autre outil avec une
espace avant chaque deux-points (190 lignes) ; remis en forme depuis, il a pu être branché.
**Le lot 14 a alors été vu dans une vraie session**, l'app installée relancée avec un journal
détaillé : une commande ratée par Claude Code, et son journal dit « une commande a échoué :
elle encaisse » ; une question posée par `AskUserQuestion`, et « Claude Code attend : elle
vient près du curseur » deux secondes après ; ce qui se voit n'a pas été décrit par
l'utilisateur. **Pas expliqué** : au lancement précédent (dix minutes, même app), elle n'a
réagi à aucun des deux ni changé de place d'elle-même, alors que le hook remettait les
événements et que son bandeau les montrait ; relancée, tout marchait. Corrigé le 8 décembre
2026 : c'est ce lancement-là qui a joué l'entrée « tombe du ciel », jusqu'au bout d'après son
journal, et le suivant « se rassemble ». Son journal exclut une intro restée ouverte, une
répétition et sa case « Vivre sa vie » décochée, et une caresse vers la fin, qui l'a fait
sourire, prouve qu'elle était alors là, debout, libre, sans bonjour en attente ; la cause reste
inconnue (deux pistes : « on se parle » resté vrai, ou une apparition qui ne finissait pas,
pendant laquelle un appel était gardé sans rien écrire). Depuis, son journal dit ce qu'elle
répond à chaque appel, qu'elle vienne ou non ; depuis le 8 décembre, aussi un appel resté sans
réponse faute d'être là, une commande ratée qu'elle n'encaisse pas et pourquoi (une fois par
raison, rien quand elle est cachée), et sa vie retenue une minute par la même raison (écrit et
testé sans écran ; le 9 décembre, l'essai `claude_l_appelle` est passé dans la vraie app, où
elle encaisse et répond à l'appel comme avant ; aucune de ces trois lignes n'y a été vue).
Mémoire relevée ce
jour-là : 353 Mo d'empreinte au repos, 663 Mo en pointe ; la version installée d'avant
(lots jusqu'au 9) : 315 Mo et 520 Mo ; les 38 Mo de plus au repos sont ceux du lot 10.
Le même jour, la caresse corrigée (elle ne compte plus que le mouvement de la main : le
défaut n'apparaissait qu'avec un balancement plus fort), la Capri du dépôt, avec les sept lots, est installée dans
`/Applications` par `tools/install-macos.sh`, signée par l'identité de l'utilisateur : 66
images dans l'app, dont ses 17 planches retournées, signature vérifiée, rien resté à côté ; pas
lancée par le script, qui a trouvé Claude Code déjà branché sur son hook. Elle porte encore le
numéro 0.2.0. **La 0.3.0 est publiée le 7 décembre 2026**, à la demande de l'utilisateur (tag
`v0.3.0`, sur le commit du numéro ; la CI verte sur les trois systèmes avant le tag ; six
fichiers, tailles et empreintes du manifeste contrôlées à part, `bundle` 3). Son vrai manifeste
a été lu par le code de l'app, sans réseau : depuis une 0.2.0 de format 3, elle s'installe par
le menu (le plan donne ses trois fichiers, son `Info.plist` est accepté) ; depuis un format 1
(la 0.2.0 publiée) ou 2, non : il faut `tools/install-macos.sh`. **Essayée pour de bon le 8
décembre 2026**, par l'utilisateur, depuis l'app installée chez lui (le numéro 0.2.0, le format
3, signée par son identité). D'après son journal : sa veille a trouvé la 0.3.0 une minute après
son lancement ; sur son geste, les trois fichiers reçus en une seconde, tailles et empreintes
vérifiées, l'app refaite à côté et signée par la même identité ; au redémarrage, le programme de
fin l'a mise en place et relancée dans la même seconde, et la 0.3.0 se dit « à jour » une minute
après. Ensuite `/Applications/Capri.app` est en 0.3.0, sa signature se vérifie, ses 66 images y
sont, rien n'est resté à côté. D'après l'utilisateur, cela a bien fonctionné : rapporté dans
l'ensemble, pas étape par étape (ni le trousseau ni le micro ne sont dits). Pas essayé : la
commande `capri update check` contre GitHub depuis la publication (la veille de l'app, elle,
l'a regardé deux fois). **Le lot 14 regardé par l'utilisateur le 9 décembre 2026**, dans une
vraie session de Claude Code, l'app installée : des questions posées par `AskUserQuestion` (pas
une demande de permission) et des commandes ratées exprès. Le glitch d'une commande ratée a
été vu, « bien dosé » ; sa venue près du curseur vue deux fois, qui lui convient « telle
quelle ». Pas essayé : une demande de permission ; ce qu'elle fait après sa réponse n'a pas
été décrit. Le même jour, il demande **le lot 16, elle suit le curseur** : pendant l'attente,
le curseur parti loin d'elle, elle le rejoint, sans va-et-vient (`FOLLOW_AFTER`, 3 s de
curseur loin sans interruption ; `FOLLOW_EVERY`, 10 s au moins entre deux arrivées :
**deux valeurs de départ choisies par nous, puis validées par lui en mouvement** le soir même,
« Bien comme ça » ; `WAITS_AT_LEAST` et `WAIT_LONGEST` inchangés, et la suivre ne prolonge pas
l'attente). Écrit et testé sans écran le même jour. **Regardé par l'utilisateur le soir du 9
décembre 2026**, la Capri du dépôt lancée avec ses vrais réglages, des questions posées par
`AskUserQuestion` depuis une session : elle l'a rejoint 2 fois sur 2, puis 5 fois sur 5 (« Oui,
les cinq fois » ; son journal : une arrivée toutes les 10 à 11 s). Le tout premier essai n'est
**pas expliqué** : un seul suivi, puis plus rien pendant 45 s, alors qu'aucun événement de
Claude Code n'avait mis fin à l'attente (transcript relu), qu'aucune autre session ni
sous-agent ne travaillait, sur un seul écran ; l'utilisateur ne sait plus s'il l'avait prise à
la souris, ce qui l'écartait alors jusqu'à sa réponse (la piste la plus cohérente, pas
prouvée). Depuis, son journal détaillé dit où en est sa venue (« près du curseur : … »,
niveau `debug`). **Posée ailleurs à la main pendant l'attente**, elle restait là jusqu'à sa
réponse (notre choix) : vu et **refusé par lui** le même soir (« Restée, mais non » : il
préfère qu'elle recommence à le suivre). Changé aussitôt : prise ou lancée, elle n'est plus
écartée ; posée, c'est une arrivée (elle reste là au moins `FOLLOW_EVERY`, **délai choisi par
nous**, puis le rejoint) ; cachée ou envoyée ailleurs par « Changer de place », elle reste
écartée. Écrit et testé sans écran, puis **regardé par lui le soir même** : prise, posée
ailleurs, le curseur éloigné, elle l'a rejoint, « Rejoint, c'est bien » (son journal : tenue,
jamais écartée, et son arrivée près du curseur dix secondes après avoir été posée) ; le délai
de `FOLLOW_EVERY` après le lâcher, choisi par nous, lui convient donc tel quel. Le même soir, un défaut trouvé en lisant son
journal détaillé et corrigé : l'outil d'un sous-agent en arrière-plan mettait fin à l'attente
(voir `capri-claude` plus bas). Notre
interprétation, pas décidée par lui : `COME_EVERY` retirée (`FOLLOW_EVERY` est la seule règle
d'espacement, pour un appel comme pour la suivre) ; `WAIT_LONGEST` compté depuis sa réponse au
premier appel de l'attente (avant, une seconde venue dans la même attente le prolongeait) ;
allongée ou endormie, elle ne le suit pas ; la musique ne l'en retient pas ; un curseur qui
bouge en restant loin ne remet pas les 3 s à zéro, seul son retour près d'elle le fait ; et
chaque réponse n'est écrite qu'une fois par attente au journal (sauf « elle vient »). Les
idées des lots 13, 14 et 15 viennent de
mochiiwuff/capri-desktop : des idées seulement, réécrites. Écartés le 29 novembre : une danse
(planche `dance` de son ancien dessin), des gestes d'elle-même debout, et un nouvel essai
d'images générées (« d'abord ce qui existe »).
Des dessins
générés par un outil d'images ont été essayés le même jour pour un coucou de la main, trois
fois, et écartés : aucun ne se mêlait à ses dessins ; deux essais de plus le 24 novembre, pour
une pose accrochée au côté d'une fenêtre, écartés aussi (elle guette avec ses vrais dessins).

**Répondre à Claude Code depuis une bulle** (TES-214, demandé par l'utilisateur le 23 décembre 2026),
macOS seulement, **éteinte par défaut** : écrite et essayée le 26 décembre 2026 avec de vraies
sessions de Claude Code 2.1.358 (terminal, chat Orca), par une instance, une socket et des réglages à
part. **Essayée par lui le même jour : « Tout marche, on la garde »**, dans l'ensemble, pas point par
point ; puis, après la relecture de sécurité, écran verrouillé et Mac en veille, cliquer dès le retour
n'autorise rien : « OK aux deux ». Pas essayés : un écran débranché, un second écran, VoiceOver.
**Publiée dans la 0.4.0** (format 3 inchangé : elle s'installe par le menu depuis une 0.3.0 ou plus
récente). **Décidé par lui** : Capri peut lire les commandes et les questions seulement s'il active la
fonction ; un refus arrête Claude, qui attend, comme « No » dans le terminal ; les demandes des
sous-agents en arrière-plan restent dans Claude. Ses règles sont plus bas (« Répondre depuis Capri »).

## Architecture : où va quoi

- `capri-core` : logique pure, **aucune dépendance système ni GPU**. Tout ce qui peut être testé
  sans écran va ici, avec des tests. Dont `form` : la description d'un formulaire de réglages
  (rubriques, lignes, événements, `Secret` au `Debug` masqué), que le modèle des réglages produit
  et que la fenêtre de `capri-platform` affiche ; elle est ici parce que les deux doivent la voir
  et que `capri-chat` ne peut pas dépendre de `capri-platform`. Sa présentation y est décrite par
  des choses neutres seulement : les lignes d'une rubrique groupées en cartes (`Card`, un
  identifiant qui commence par celui de la rubrique ; `Section::rows` les parcourt toutes), l'icône
  d'une rubrique (`Icon`, un nom que la fenêtre traduit en symbole du système) et sa pastille d'état
  (`Section::badge`, un `Tone`), le bouton principal d'une carte (`Button::primary`, qui ne change
  que sa couleur), et, pour tout le formulaire, un portrait (`Pixels` : RGBA non prémultiplié,
  toujours de sa taille, `Debug` sans ses octets) et une couleur d'accent (`Rgb`), que l'app donne
  (`capri_chat::settings` n'en met pas). Et `sound`, pour la même raison :
  la **description neutre** de comment dire une phrase (`Delivery` : voix, hauteur, débit, et une
  chaîne de traitements `Effect` — réverbération, délai, distorsion, égaliseur — avec leurs
  paramètres), ramenée dans les bornes documentées par Apple (`Delivery::bounded`), et la remise
  des échantillons du système en canaux séparés (`planar`). Elle ne sait rien de Capri.
  Et `sheets` : les planches de sa pose assise (cases, dessins tenus en deux, ligne du bord de la
  fenêtre), et dans `sheets::stand` celles de sa pose debout (sa hauteur, ses pieds, son échelle
  face à la pose assise ; la boucle ne flotte pas, le flottement reste au programme), mesurées sur
  les images ; ses boucles de 60 dessins et leurs clignements montrent chaque dessin, un par
  image (`LOOP_HOLD` ; `HOLD`, « en deux », reste pour ses suites jouées une fois), et `shown` dit
  quels dessins vont dans les grilles confiées à la carte graphique : tous pour ses boucles
  (`Shown::is_whole` : la grille est alors confiée telle quelle, sans copie), un sur trois pour
  son sommeil allongée. Et dans `sheets::life` les planches
  de sa vie : des cases de 240 px d'un dessin plus ancien d'elle (de face, un bras tendu) :
  `arrive` et `leave` (`APPEAR`, qui vont ensemble), `walk`, `dangle`, `glitch` et `grin`
  (`MOVES`, chacune facultative à part), à la même échelle que sa pose debout et alignées sur elle
  par ses pieds et sa hauteur (`STAND_LEFT` : la case de sa boucle commence 73 px plus à droite).
  Mesuré sur les images : la mèche par où elle pend (`GRIP`), la longueur d'un pas et sa vitesse
  (`WALK_STEP`, `walk_speed` : sa marche est une marche sur place, ses pieds glissent un peu
  quelle que soit la vitesse), le côté où elle regarde (`FACING` : la gauche ; jamais retournée
  en miroir), et la tenue de chaque planche (`hold` : deux images, trois pour son sourire).
  Une planche de plus s'y ajoute sans rien refaire (sa doc dit comment). Les variantes de son
  nouveau dessin sont avec leurs jeux : `sheets` (`PerchGlitch`, `PerchBlinkGlitch`) et
  `sheets::stand` (`StandBlinkGlitch`). Et dans `sheets::lie` sa pose allongée, de son artiste :
  six planches (cases de 372 px, et de 440 px pour son éclat et son départ), à 0,85 fois
  l'échelle de sa pose assise, sa hanche sur le point où elle était assise (`SEAT_X`, `SEAT_Y`),
  sa boucle montrée en entier et son sommeil un dessin sur trois ; `Shown::pack_strip` serre
  une grille directement depuis la bande, et `pack_strip_owned` la range dans la bande même,
  sans seconde allocation (la grille de sa boucle allongée, 2232 × 2500 px, pèse 22,3 Mo). `sheets::life` porte aussi `sleep` et `wake`, son
  sommeil debout (`NAP`, lues à la demande, à part de `AT_LAUNCH`).
  Et `look` : **son dessin**, quelle case montrer à chaque image (debout, la boucle et ses
  clignements aux tours de `BLINKS`, sa bouche posée par-dessus quand elle parle ; posée,
  l'arrivée, sa boucle assise, parlante ou en musique, le départ), où (sa ligne d'assise sur le
  bord), ce qui l'attrape (un masque par pose, l'union de sa boucle), ce qu'il lui faut sur un bord
  (`Look::stature`, que `perch` reçoit), et le repli sur son dessin d'avant quand des planches
  manquent (`Wardrobe`). Et son apparition et son départ (`Look::enter` au lancement, `appear`,
  `vanish` ; `is_here`, `is_away`, `is_gone`) : `arrive` puis sa boucle, par une **coupe franche**
  (ce ne sont pas le même dessin : ni fondu ni interpolation), `leave` avant que la fenêtre ne se
  cache ; montrée pendant qu'elle s'efface, ou cachée pendant qu'elle apparaît, l'animation est
  rejouée à l'envers depuis le dessin où elle en est ; assise, `perch_leave` et `perch_arrive` ;
  sans ses planches de vie, tout est immédiat, comme avant. Depuis le lot 11, **un changement
  de place se fait dans un glitch** (`Way`, `Teleport`, `Clip::Glitch`, `Picture::glitch` ;
  `Look::travel(…, way)`, `set_seed`) : son dessin du moment, figé, se défait là où elle est et
  se refait là où elle va. Debout à un bout du trajet, toujours ; d'un bord à un autre (ou entre
  un bord et un côté où elle guette), selon la façon tirée par `roam` (`GLITCH_SEATED` : une
  fois sur deux, d'un hasard à part, `WAY_SEED`, qui ne touche pas à celui de ses départs) :
  le glitch, ou `perch_leave` et `perch_arrive`. `arrive` et `leave` ne servent plus qu'à la
  masquer, à la montrer et au lancement : seuls ces cas restent immédiats sans ses planches de
  vie. Ramenée pendant son glitch (on lui parle, on la cache puis la montre), il se rejoue à
  l'envers et sa boucle reprend au dessin où elle s'était figée, debout comme assise. `body` ne connaît que son image
  debout, le point posé sur le bord (`Capri::seat`), combien d'images dure son départ, et le tour
  que partagent son flottement et sa boucle debout (`Capri::tour`, `still`, `unstill` : arrêté
  pendant qu'elle apparaît ou s'efface, il reprend où il s'était arrêté). Et son trajet d'une
  place à l'autre (`Look::travel`, `arrive` ; `is_traveling`, `is_between`) : elle s'efface ici
  et apparaît là-bas **sans que la fenêtre se cache** ; `is_gone` et `is_hidden` ne valent que
  pour « cachée ». `body` sait aussi la placer d'un coup (`Capri::set_on`, `set_at`).
  Et ses **gestes** (`look::Gesture` : se relever, sourire, un éclat assise ; `poke` pour un clic,
  `cheer` pour une fin de tour de Claude Code, `fidget` pour un éclat de sa vie) : un seul à la
  fois, toujours fini (`LONGEST_GESTURE`), après la prise et la conversation, avant sa boucle ;
  un clignement sur quatre est la variante à glitch (`blinks_glitchy`, déterministe comme
  `BLINKS`). Un geste à part, **le glitch d'une erreur** (`Gesture::Jolt`, `Look::jolt`,
  `Picture::jolt`, `Picture::glitched`) : il ne remplace pas son dessin, il passe **par-dessus**
  son dessin du moment (`Gesture::overlays`) sans rien arrêter dessous (son tour, son
  flottement, sa boucle, la musique continuent ; fini, son dessin est celui d'une Capri à qui
  rien n'est arrivé), debout, assise, allongée et quand elle guette ; jamais cachée, tenue, en
  vol, en marche, en chemin, en glissade, pendant une intro, tant que son bonjour attend,
  pendant qu'on se parle, ni endormie (rien ne la réveille pour cela) ; au plus un par
  `JOLT_EVERY` (dix secondes). Tenue, elle pend (`Look::hold`, `grip_offset`, `Capri::hold_toward`) : **jamais de
  saut à la prise ni de temps mort**, son corps ne bouge pas quand on la prend, puis sa mèche
  rejoint le curseur à mesure qu'il se déplace (au plus de la moitié de son chemin à chaque pas),
  bords de l'écran compris. Elle marche (`Stance::Walking`, `Capri::walk_to`, `halt` ;
  `Look::walk`) : sa position avance à la cadence de l'écran, toute fin de marche est une arrivée,
  une nouvelle taille l'arrête. Et `input` : **clic ou prise** (`Hand`, `Grab`, `Let` ;
  `CLICK_SLOP`, `CLICK_LONGEST`), décidé en code pur que la boucle et l'essai de gestes au hasard
  appellent tous deux ; le curseur relevé pendant l'attente est rejoué à la prise, pour qu'un
  lancer garde exactement la vitesse qu'il avait avant que le clic existe.
  Et son **repos** (`look` : `Rest`, `lie_down`, `doze`, `rouse`, `stir`, `sit_up`) : assise,
  elle s'allonge (une coupe franche vers son éclat allongé, puis sa boucle), cligne, parle
  allongée ; elle s'endort, allongée ou debout (debout, elle ne flotte plus) ; elle se rassoit
  par l'éclat de sa pose assise ; `laydown_leave` est un effacement, pour quand elle quitte son
  bord allongée. Elle ne se repose qu'avec ses planches prêtes (`Wants`, `offer`,
  `dress_lying`, `dress_sleeping`) et la place pour elle allongée (`perch::fits`,
  `set_room_to_lie`) ; l'une ou l'autre manquant, elle reste ou redevient assise, jamais
  allongée dans le vide.
  Et `roam` : **sa vie**, elle change seule de place. Un générateur pseudo-aléatoire à graine,
  écrit sur place (`Rng`, SplitMix64 : la même graine donne la même vie) ; ses durées, en
  constantes nommées (`FIRST`, `SEATED`, `STANDING`, `BY_HAND`, `LOST`, `NOWHERE`, `PATIENCE` ;
  et celles de son repos, `LIE_AFTER`, `DOZE_AFTER`, `UP_AWAKE`, `UP_ASLEEP`, `STAND_DOZE_AFTER`,
  `LIE_LONGEST`, tirées d'un générateur à part, `NAP_SEED`) ;
  le choix (`choose` : un morceau de bord où elle tient, `perch::Bench`, tiré au sort avec des
  poids, jamais le même deux fois de suite quand un autre existe, de préférence sur une autre
  fenêtre, loin du curseur ; debout en bas de l'écran seulement si elle part debout et qu'aucun
  bord ne convient) ; ce qui la retient (`Busy`, `Hold` : tenue, en vol, on se parle, la musique,
  cachée, en train d'apparaître, le curseur sur elle) ; et `Roamer`, qui pilote le tout dans
  l'ordre de la boucle, derrière un trait `World` (l'écran, le curseur, les fenêtres déjà triées)
  et une horloge passée en paramètre. Il ne sait rien du système.
  Et `intro` : **la suite de son lancement**, un film puis une entrée (`Suite` : `Part`,
  `film_over`, `entry_over`, ce qui vient après, `After`, si elle est coupée, `was_cut`, et si
  elle dit bonjour, `greets`). Le film est toujours « de tout près » (`FILM`, 22 images de
  1920 × 1080 px tenues en deux, avec sa feuille d'exposition) ; où et à quelle taille dans
  l'overlay (`place` : il remplit l'écran, centré, calé en bas, ce qui dépasse étant coupé) ;
  son déroulé (`Intro` : `due`, `wants`, `shown`, `step` ; ce qui le coupe, `Cut` ; la première
  image a `START_WAIT` pour arriver). Les entrées sont écrites à un seul endroit (`LIST`, des
  `Entry` : un nom court, un nom pour le journal, un poids, et ce qui se joue) ; le tirage
  (`draw` : parmi celles que ses planches permettent, jamais la dernière jouée quand une autre
  est possible ; `next`, dans l'ordre, pour « Voir une intro »). Une entrée jouée par elle est un
  `Act` (`intro::act` : elle tombe du ciel, `Fall` ; elle arrive en marchant, `Walk` ; elle se
  rassemble, `Gather`, ses premiers dessins d'apparition en bandes étirées sur l'écran qui se
  resserrent), que `look` exécute (`perform`, `is_performing`, `cut_performance` ; `bow_out`
  pour « Voir une intro » ; `Drawing::Gather`) avec `body` (`Stance::Falling`,
  `Capri::set_beyond`, qui la pose hors de l'écran le temps d'y entrer) ; la dernière entrée,
  « se matérialise », est son apparition ordinaire. Et `intro::glitch` : **l'effet de glitch du
  film**, calculé, jamais dessiné : pour un dessin et une graine, des bandes horizontales
  (`Band`) décalées de côté, leurs doubles violet et vert (`Double` ; les couleurs mesurées sur
  les doubles de sa planche `arrive`), des bandes manquantes et un tremblement, bornés
  (`reach`), selon une enveloppe de force par dessin (`Envelope`, `UP_CLOSE` : fort au début et
  à la fin, léger quand son visage est à la vitre, une ou deux rafales) et **une seule constante
  qui règle le tout** (`STRENGTH` ; à zéro, la toile se dessine d'un seul tenant, exactement
  comme avant). Déterministe : la graine de sa vie et le numéro du dessin, rien d'autre ; il ne
  change donc qu'avec le dessin. Le même module porte **le glitch de sa téléportation**
  (`Glitch::teleport` ; l'enveloppe `AWAY` : 6 dessins tenus deux images, une demi-seconde à
  chaque bout, d'entière mais déchirée à plus rien ; `TELEPORT_STRENGTH`, sa constante à elle,
  et les `TELEPORT_*` ; `teleport_reach`) : toute la hauteur de son dessin en 13 bandes au
  plus, tirées à nouveau à chaque dessin, avec les doubles du film ; son dernier dessin est
  vide, pour qu'aucune image ne reste. Le glitch du film n'en est pas changé d'un pixel (deux
  empreintes figées en essais). Et **le glitch d'une erreur** (`Glitch::jolt` ; l'enveloppe
  `HIT` : 6 dessins tenus deux images, une demi-seconde, de pleine force à presque rien ;
  `JOLT_STRENGTH`, sa constante à elle, et les `JOLT_*` ; `jolt_reach`) : plus violent que le
  début de sa téléportation, mais elle ne disparaît jamais (une bande sur 13 manque pendant les
  deux premiers dessins, plus aucune ensuite). Le découpage en bandes est écrit une fois pour
  les deux (`Tear`, `Dissolve`) ; une troisième empreinte figée prouve que la téléportation
  n'en a pas changé d'un pixel. `Look::hide_unseen` la cache avant qu'elle ne soit apparue.
  Et `scale` : **sa taille**, choisie par l'utilisateur, est une échelle `Scale` rapportée à sa
  hauteur **debout** d'origine (300 points pour sa silhouette, `stand::STATURE`, pas pour la case),
  de 40 % à 140 % (borne choisie pour son dessin d'avant, agrandi 2 fois à 140 % sur un écran
  Retina ; ses planches le sont 2,42 fois), jamais des dimensions en dur. Tous ses dessins se
  rapportent à sa hauteur debout à l'écran (`Look::set_height`) : un nouveau dessin n'ajoute pas
  sa propre taille.
  Et `perch` : où se poser sur les fenêtres des autres apps, d'après la description neutre qu'en
  donne `capri-platform` (`DeskWindow` : un numéro, un rectangle, ordinaire ou non, l'opacité, à
  elle ou non ; rien d'autre) : le passage du repère du système à celui de l'overlay (`DeskFrame`,
  AppKit compris), le tri (`skip`, `sift`), les morceaux visibles des bords (`ledges`),
  l'accroche (`landing`), le suivi et le départ (`follow`, `Leave`), la cadence de lecture
  (`Watch`, en images), d'après ce qu'il lui faut autour du point posé (`Stature` : sa hauteur
  debout, la place qu'elle occupe, le morceau de bord qui la porte). Le corps (`body`) a la
  posture `Perched` et ses deux gestes, ancrés à ses pieds (`AlphaMask::feet`).
  Et **guetter de derrière le côté d'une fenêtre**, quand aucun bord ne convient. Dans `perch` :
  les côtés (`Side`), leurs morceaux visibles (`jambs`, le pendant de `ledges`), ceux où elle
  tient (`flanks`, le pendant de `benches` : ce qui se voit d'elle tient dans l'écran, sans
  fenêtre devant le côté ni devant la bande dehors où elle se voit, loin des coins, `CORNER`),
  le suivi et le départ (`follow_flank`, `Leave::describe_side`), et la veille de son côté
  (`Watch::flank` : la cadence d'une fenêtre où elle est posée, pas une lecture de plus). Dans
  `sheets::stand`, la pose, mesurée sur ses planches : sa hanche (`HIP`), ses yeux (`EYES`), sa
  silhouette en bandes (`OUTLINE`, `BAND`), et **deux constantes qui règlent tout** :
  `LEAN_DEGREES` (22°, vers l'extérieur de la fenêtre, autour de sa hanche) et `EYE_MARGIN` (la
  coupe à 9 px de planche de ses yeux ; 14 et 23 donnent la pose où son épaule et son bras
  dépassent) ; `cut`, `lean`, `lurk_bounds` (ce qui se voit d'elle, jamais moins que le réel).
  À droite d'une fenêtre, sa tête, ses cheveux et un mince bord de son corps dépassent ; à
  gauche, en plus, son épaule, son bras et un bout de jupe le long de la coupe (c'est la pose
  choisie par l'utilisateur, pas un défaut). Sa boucle et son clignement ordinaire tiennent la
  marge sur chaque dessin ; son clignement à glitch non (`GLITCHY_EYE_MARGIN`, mesurée : un bout
  de ses yeux passe sous le bord pendant un dessin). Dans `body` : `Stance::Lurking`, sa
  glissade hors du côté et derrière lui (`emerge`, `withdraw`, `GLIDE` : 0,6 s, à la cadence de
  l'écran), `take_off` (son côté parti : debout, entière, dans l'écran) et
  `Capri::follows_screen` (seule la glissade presse la boucle ; immobile, elle guette au
  repos). Dans `look` : le dessin penché et coupé (`Lean`, `Picture::lean` : sa boucle, ses
  clignements et sa bouche, rien d'autre ; ni geste ni repos là, sauf le glitch d'une erreur,
  qui passe sur ce dessin coupé), la glissade à la place
  d'`arrive` et de `leave` (`Clip::Slide`), le masque de clic redressé et coupé (seul ce qui se
  voit l'attrape ; sa marge, `lurk_edge`, se calcule de l'angle), `Look::visible` (tout ce qui
  se voit d'elle) à part de `shown` (la place du bandeau, autour de sa tête penchée),
  `lurk_stature`, `lurk_fit`. Prise, elle se redresse autour du point tenu, sans saut, et
  n'est pas ramenée dans l'écran à la prise. Dans `roam` : `Choice::Flank`, un côté seulement
  quand aucun bord ne convient, à la place de debout en bas de l'écran ; guettant, elle regarde
  les bords à la cadence `LURKING` et ne change de côté qu'après `LURK_STAY`.
  Et **les bords de l'écran, et sa timidité**. Une place où elle guette a un support
  (`perch::Support` : une fenêtre ou l'écran ; `wall` dit où est le bord) : `edges` donne ses
  places aux bords gauche et droit de l'écran (au bord gauche, la pose qu'on voit à droite d'une
  fenêtre, et l'inverse), dans la part de l'écran que laissent la barre des menus, l'encoche et
  le Dock (`Overlay::work_area`, lue du système sur macOS, refus ailleurs ; le passage du repère
  d'AppKit est une fonction pure, `perch::appkit_work_area`) ; `follow_edge`, `edge_area`,
  `Leave::describe_edge`. Un bord de l'écran ne demande ni la liste des fenêtres ni la case
  « S'asseoir sur les fenêtres » (`Watch::flank` porte cette règle : `Kept::Off` derrière une
  fenêtre, case décochée ; `Capri::leave_windows` la fait quitter un bord ou un côté de fenêtre,
  jamais un bord de l'écran), et sa zone n'est relue qu'à la cadence lente de sa veille et après
  un changement de taille, bouton de la souris enfoncé ou non. Dans `roam`, son choix : un bord
  où s'asseoir ; sinon les côtés de fenêtres, sinon les bords de l'écran, **toujours tirés au
  sort avec debout** (`LURK_OVER_FLOOR` : chaque place où guetter pèse trois fois debout, pour
  qu'elle aille encore debout, où elle s'endort) ; les bords de l'écran ne se mêlent jamais aux
  côtés de fenêtres. Et sa timidité (`SHY`, `STARTLE`, `DODGES`, `TAME`, `LIE_LOW` ;
  `Event::Shies`, `Busy::showing`, `Roamer::is_lying_low`) : le curseur resté `STARTLE` à moins
  de `SHY` de ce qui se voit d'elle, sans être dessus, la fait se retirer (`Look::is_retreating` :
  on peut encore la prendre, sans saut) et ressortir ailleurs, de préférence derrière le côté
  d'une fenêtre, sinon à l'autre bord de l'écran ; sans autre place, elle attend derrière son
  bord que le curseur s'éloigne, `LIE_LOW` au plus. Jamais plus de `DODGES` dérobades de suite :
  elle se laisse ensuite approcher pendant `TAME`. **Son niveau se règle** (le lot 17, décidé par
  l'utilisateur le 12 décembre 2026 : `Shyness`, `Roamer::set_shyness`, dès le pas suivant) :
  `Off`, « Aucune », jamais de dérobade ; `Normal`, « Normale », par défaut, `DODGES` et `TAME`
  inchangés ; `Wary`, « Farouche », `WARY_DODGES` (3 : une de plus ; quatre demanderaient cinq
  approches pour la prendre) puis `WARY_TAME` (une minute). Ses dérobades déjà faites comptent
  pour le nouveau niveau. Son nom de fichier (`Shyness::key` : `aucune`, `normale`, `farouche`)
  ne change jamais. Jamais timide avec quelque chose à dire ou à
  montrer (`BannerView::busy` compose ce `Busy`, essayé sans écran), ni pendant qu'elle attend
  avec Claude Code ou qu'un de ses appels attend son délai. `look::ROUNDING` vaut 2 px,
  l'arrondi de sa taille compris (1,7 px mesuré au plus).
  Et `summon` : **elle vient te chercher** quand Claude Code attend une réponse. Où se tenir
  (`beside` : debout, entière dans la part libre de l'écran, son image à `BESIDE` du curseur
  sur le côté, jamais dessous, le milieu de son image à sa hauteur ; à sa droite d'abord, d'où
  elle le regarde d'après `life::FACING`, à sa gauche sinon, nulle part si aucun côté ne lui
  laisse la place ; la place de son flottement comprise, `FLOAT_ROOM`, qui vaut
  `body::FLOAT_RISE`, plus `ROUNDING`, un pixel) ; le curseur hors de son écran (`on_screen` :
  un autre écran), elle ne vient pas ; y est-elle déjà (`near`, à moins de `NEAR` de ce qui se
  voit d'elle) ; ce que l'app lui dit à chaque pas (`Calls` : un appel vient d'arriver, une
  session attend encore) ; ce qu'elle en fait (`Answer`, pour le journal) ; où en est sa venue
  (`Venue` : en chemin ou à côté du curseur, l'un et l'autre jusqu'à la fin de l'attente, ou
  écartée jusqu'à une heure) ; et ses durées : `WAITS_AT_LEAST` (2 s : elle ne vient que si
  Claude Code attend encore ce temps après l'appel, compté depuis l'appel, même pendant un
  trajet ou un geste), `WAIT_LONGEST` (cinq minutes au plus depuis sa réponse au premier appel
  d'une attente, ni la suivre ni un autre appel ne la prolongent, et autant écartée). **Elle
  suit le curseur** (le lot 16) : pendant l'attente, le curseur resté loin d'elle (au-delà de
  `NEAR` de ce qui se voit d'elle) `FOLLOW_AFTER` (3 s) sans interruption, elle le rejoint
  (`may_follow`) ; jamais deux arrivées près du curseur à moins de `FOLLOW_EVERY` (10 s),
  qu'elle vienne pour un appel ou pour le suivre (`may_arrive` : la seule règle d'espacement ;
  `COME_EVERY`, une venue par minute, est retirée le 9 décembre 2026 : elle la laissait loin
  du curseur le reste de l'attente). Un appel arrivé moins de `FOLLOW_EVERY` après son arrivée
  la laisse à côté du curseur (`Answer::Again`), d'où elle le suivra. `roam` l'y emmène
  (`Roamer::hear`, puis `answer`, `come`, `head_beside`, `released` ; pour le suivre, `stray`,
  qui compte depuis quand le curseur est loin, et `follow`, `Event::Follows` ; `venue`) par son
  trajet ordinaire, dans un glitch, sans lire la liste des fenêtres ; arrivée, elle se place à
  côté de là où est alors le curseur ; l'attente finie pendant son trajet, elle arrive quand
  même, puis prend une attente ordinaire tirée à son arrivée. Elle ne le suit ni écartée
  (cachée, ou envoyée ailleurs par « Changer de place », pendant l'attente), ni allongée ou
  endormie, ni retenue (on se parle, cachée, tenue…), ni le curseur sur un autre écran ; la
  musique ne la retient pas. **Prise ou lancée pendant qu'elle attend avec lui, elle n'est pas
  écartée** (décidé par l'utilisateur le 9 décembre 2026) : posée ou retombée, c'est une
  arrivée près du curseur (`arrived`, et `strayed` repart de là : elle reste là au moins
  `FOLLOW_EVERY`, délai choisi par nous et validé par lui en mouvement le soir même, puis le
  rejoint comme d'habitude) ; l'attente finie
  avant qu'elle soit repartie, elle garde là ses `BY_HAND`, comptées de son lâcher
  (`Roamer::put`), et jamais moins qu'une attente ordinaire. Rien de
  l'événement n'y est lu : seulement qu'un appel est arrivé, et si une session attend encore ;
  pour le suivre, rien de plus que la position du curseur que chaque pas lit déjà.
  Et **son élan** (le lot 12 ; calculé à l'affichage, aucun dessin de plus). Dans `body`, deux
  choses de nature différente. **En vol, c'est du mouvement** : son élan (`Capri::heel`) suit sa
  vitesse horizontale à la cadence de l'écran (`TILT_PER_SPEED`, 2° par hauteur par seconde
  au-dessus de la vitesse où son vol s'arrête ; `TILT_MOST`, 10° ; sa tête du côté où elle va),
  par un rappel amorti (`TILT_EASE`, 0,12 s) : jamais un saut d'angle, ni au lâcher, ni à un
  rebond, ni à l'arrêt ; la boucle reste pressée tant qu'il n'est pas retombé
  (`Capri::follows_screen`). **En flottant, c'est du dessin** : son balancement (`SWAY`, dix
  angles tenus six images sur le tour de `FLOAT`, `SWAY_DEGREES` au plus, 0,8° : discret
  exprès, l'utilisateur l'a préféré à 2° le 7 décembre 2026) commence et
  cesse **d'un coup**, aux instants où son dessin change déjà ; il ne passe jamais dans son
  élan et ne presse jamais la boucle. `Tilting::NONE` (les trois constantes à zéro) la rend
  exactement comme avant, portraits et trajectoire compris ; **son élan ne change jamais sa
  course** (le rebond est celui d'avant le lot). Elle tourne autour de sa hanche (`Build::hip` :
  `stand::HIP`, ou `look::CUTOUT_HIP` pour son dessin d'avant), tous ses calques ensemble
  (`Picture::tilt`). **Penchée, aucune partie d'elle n'est plus loin hors de l'écran que la
  même partie droite au même endroit** : ses silhouettes (`Build`, jusqu'à `SHAPES` `Shape` de
  `BANDS` bandes : son dessin debout, sa planche en l'air, celle où elle se relève, son
  sourire ; `AlphaMask::bands` les tire des masques) bornent l'angle toutes ensemble, bande
  par bande (`Capri::bands_fit`). Au repos, c'est l'angle montré qui est réduit ; **en vol,
  c'est son élan lui-même qui est borné** par ce qui tiendra sur la suite de sa course
  (`Capri::flight_room`, qui la prévoit par le calcul même du pas, `fly`) : l'angle montré est
  toujours son élan, jamais coupé, et ne change d'un pas au suivant que de ce que l'élan lissé
  permet (`Tilting::heel_step_most`), bords, coins, haut et bas compris ; il s'y prépare aussi
  d'avance (`TILT_AHEAD`). Limite connue : la borne suppose des pas de même durée pendant un
  vol (un écran qui change de cadence, ou un pas de plus d'un vingt-quatrième de seconde). Elle
  est toujours droite en apparaissant et en s'effaçant (`arrive`, `leave`), en marche,
  endormie debout, tenue, assise, allongée et en chute d'intro (`Look::leans`,
  `Capri::straighten`) ; quand elle guette, sa pose (`Lean`) n'en est pas changée. Son masque
  de clic et `Look::visible` suivent l'inclinaison ; prise penchée, elle se redresse autour du
  point tenu, sans saut. Un glitch (téléportation, erreur) se calcule sur son dessin penché,
  son balancement figé avec son tour.
  Et `caress` : **la caresser** (le lot 15 ; l'idée vient de mochiiwuff/capri-desktop, rien de
  son code). Le geste, reconnu en code pur (`Strokes`, horloge passée en paramètre) : `SWEEPS`
  passages alternés (quatre : deux allers et retours) du curseur sur ses cheveux, aucun bouton
  enfoncé, en `WITHIN` (4,5 s) du premier au dernier ; un passage finit par un demi-tour d'au
  moins `TURN` et ne compte que s'il a parcouru ses cheveux d'au moins `TRAVEL` (rapportés à sa
  hauteur debout). Où est le curseur (`Spot`, que donne `Look::hair_spot`) : sur ses cheveux
  (ce qui l'attrape, au-dessus du haut de ses yeux, dans son dessin redressé : `stand::EYES`,
  `sheets::EYES`, `lie::EYES` ; allongée, à gauche de sa hanche seulement), autour d'eux, à
  côté et au-dessus, dans une marge (`MARGIN` autour des boîtes `stand::HAIR`, `sheets::HAIR`,
  `lie::HAIR`, mesurées), où le geste continue et où le demi-tour peut se faire ; sous la ligne
  de ses yeux, toléré `OFF_HAIR` ; au-delà de la marge, tout recommence tout de suite (lire
  une ligne de texte derrière elle, secouer la souris ne la caressent pas). Les passages se
  mesurent sur le curseur lui-même, à l'écran, jamais sur sa place dans son dessin redressé :
  son balancement n'est pas un mouvement de la main (à 2°, il suffisait d'un tremblement de la
  souris pour la caresser à sa plus petite taille ; corrigé le 7 décembre 2026). `Touch` porte le
  tout pour la boucle (`press` : un appui sur elle annule ; `step`, qui rend `Touched` : ce
  qu'elle a senti et la ligne du journal) et reçoit une fonction pour l'état des boutons du
  système, appelée seulement pendant un va-et-vient (un glissé commencé dans une autre app ne
  la caresse pas) ; `Running` et `gestes_au_hasard` appellent ce même code. Sa réaction
  (`Look::caress`, `CARESS_EVERY` : une par vingt secondes au plus) : debout, son sourire ;
  assise ou allongée, **ses yeux fermés** (`Gesture::PerchEyesShut`, `LieEyesShut` ;
  `sheets::shutting`, `lie::shutting`, `CLOSEST` : le dessin le plus fermé de son clignement,
  mesuré, tenu `EYES_SHUT`, une seconde). **Sans saut de dessin** : elle attend le prochain
  passage de sa boucle par le dessin où son clignement commence (2,5 s au plus ; le tour
  suivant si son clignement ordinaire est en cours), son clignement y prend la suite de sa
  boucle, et sa boucle reprend au dessin d'après (`AFTER_BLINK`) ; le temps de sa boucle est
  figé pendant la tenue, ses clignements ordinaires et le début de la musique décalés
  d'autant. Ses yeux fermés à venir sont annulés par un autre geste, une prise, lui parler, la
  musique, la cacher, s'allonger ou se rasseoir ; la ligne du journal ne s'écrit que quand
  ils se ferment vraiment (`Look::take_reacted`).
  Et **ses deux côtés** (le lot 7). `sheets::Aspect` : `Ordinary` (assise, elle regarde vers la
  droite ; allongée, sa tête est à gauche) et `Turned`, son côté gauche, dessiné à part par son
  artiste (`*_flipped.png`). Ces planches sont rangées déjà retournées sur les cases des
  planches ordinaires : `sheets::mirror_cells` les retourne case par case **au chargement**,
  et rien d'autre n'y passe ; le rendu ne change pas, et masques et glitchs se calculent sur
  son vrai dessin tourné. Mesuré sur ces planches : une fois retournées, elles sont à la place
  exacte du miroir des ordinaires ; la plupart de ses mesures valent donc par miroir (`seat_on`,
  `hip`, ses yeux, ses cheveux), quelques-unes ont la leur (`sheets::TURNED_SPAN`,
  `stand::TURNED_OUTLINE`, `lie::TURNED_CLOSEST`). Dans `look` : `Picture::aspect` porte le
  côté de chaque dessin ; son côté **se décide quand elle prend une place** (fin d'un trajet,
  pose sur un bord, lâchée, fin d'un lancer, apparition) : `inward` (moitié gauche de l'écran,
  ordinaire ; moitié droite, tournée ; `SIDE_BAND`, une bande morte de 10 % au milieu où elle
  garde le côté qu'elle avait), et elle n'en change plus tant qu'elle reste là, même si sa
  fenêtre traverse l'écran. Jamais une bascule au milieu de sa boucle. Allongée, elle garde le
  côté qu'elle avait assise, et la place qu'il lui faut est de ce côté-là. Quand elle guette,
  toujours ses planches ordinaires ; ses planches de vie et son dessin d'avant n'ont qu'un
  côté, jamais retourné (lancée tournée, elle penche autour de sa hanche ordinaire).
  **Debout, elle ne se tourne pas** : `STANDS_TURNED` vaut `false` (il n'existe pas de bouche
  debout retournée ; à `true`, elle se tourne debout aussi, vers le curseur quand elle vient
  pour Claude Code, `facing`, `look_toward`, et revient à son côté ordinaire pour parler, par
  une coupe mesurée à 27 982 pixels d'un coup ; les deux valeurs sont essayées,
  `Look::set_stands_turned`). **Mémoire** : jamais ses deux côtés d'une pose lourde à
  demeure. `Look::side_wants` dit ce qu'elle veut chargé, `head_for` annonce le côté où elle
  va ; ses planches assises, confiées au lancement, sont devenues lâchables : l'autre côté se
  charge hors du thread principal, elle ne se montre d'un côté que s'il est prêt (sinon elle
  prend sa place du côté chargé), le côté qu'elle dessine reste voulu tant que le sien n'est
  pas prêt, et celui dont elle n'a plus besoin est rendu `on_demand::KEEP` après ; cachée, un
  seul côté par pose. Un jeu qui échoue est perdu jusqu'au relancement (`Look::lose_perch`) et
  elle s'assoit de l'autre côté. Mesuré, en textures : 122,2 Mo au repos comme avant le lot,
  197,1 Mo le temps de `KEEP` quand elle vient de se tourner assise. **La place qu'il lui faut
  sur un bord est celle du côté qu'elle y prendra** (`Look::stature_at`, `seated_regions`,
  `roam::benches_by_side`) : ses places possibles ne sont donc plus exactement celles d'avant
  (avec ses planches tournées offertes, `rythme` garde le nombre de ses haltes et leurs durées,
  pas toutes ses places). Chaque jeu tourné est facultatif à part (debout, assise, allongée) :
  sans lui, elle ne se tourne pas dans cette pose, et rien d'autre ne change. Le journal ne
  dit que son côté, en mots (« côté : elle prend son côté tourné (vers l'intérieur de
  l'écran) »).
  Et `bubble` : **la bulle où l'on répond à Claude Code**, sans rien savoir de lui : ce qu'elle montre
  (`Bubble`, `Content`, au `Debug` masqué), le texte **démasqué** (`bubble/unmask.rs`) : `Text::code`
  pour ce qu'on autorise, où **deux textes différents ne se montrent jamais pareil** (chaque espace est
  un point, `SPACE` ; tout ce qui n'est ni ASCII ni d'une courte liste, `is_plain`, porte son numéro ;
  seuls « ’ » entre deux lettres, « — » entre deux espaces, « … » et « → » s'en passent, orange et
  soulignés, `is_at_home`, `Kind::Sign`, liste fermée proposée par la relecture de sécurité ; un essai
  retrouve le texte exact depuis ce qui est montré), `Text::numbered` pour PowerShell, sans cette
  dispense, `Text::of` pour de la prose, et `Text::spoken` pour VoiceOver, qui dit toujours le numéro ;
  dans les deux façons d'écrire, tout caractère invisible, de contrôle, de sens de lecture ou de droite à gauche devient une
  marque `⟦U+202E⟧`, un retour à la ligne `⏎`, jamais une coupe. Ce qui est trop long pour y être lu
  (`Bubble::is_showable`, `MOST_LINES`), où elle se pose (`place` : jamais sur le curseur ni à moins de
  `CLEARANCE`), et **quand un clic compte** (`Guard`) : rien n'est acquis sans avoir été constaté à un
  pas (`tick`, `Sight`) où elle était visible ; `ARM_AFTER`, une seconde, la souris vue ailleurs que sur
  les boutons, et, pour « Autoriser », la fin du texte vue ; tout recommence à chaque demande, à chaque
  déplacement, dès qu'elle n'est plus visible et après `GAP` sans pas ; un appui est jugé à l'heure où il
  a été **fait** (`press`, `release`, `allows`). Horloge passée en paramètre.
  Et `music` : de la musique joue-t-elle, d'après l'état que les lecteurs connus ont annoncé
  (`PlayerState`, lu de la seule valeur de `STATE_KEY` : trois valeurs exactes, tout le reste vaut
  « ne joue pas ») ; sans délai (une lecture compte tout de suite, une pause l'arrête tout de
  suite ; `look` ne prend et ne quitte la musique qu'au début d'un tour, ce qui suffit contre le
  clignotement) ; et quand vérifier qu'un lecteur cru en lecture tourne encore (`Alive`, toutes
  les `ALIVE_EVERY`, horloge passée en paramètre). Il ne sait pas de quel lecteur il s'agit.
  Et `login` : le texte de son **inscription à l'ouverture de session** (un agent de lancement
  `launchd.plist(5)` : `LABEL`, `FILE_NAME`, `/usr/bin/open -g -a <Capri.app>`, `RunAtLoad`, session
  `Aqua`, `AssociatedBundleIdentifiers`), la reconnaissance du nôtre (`LoginState::of` : le
  commentaire `MARK` avant `<plist>`), l'app qu'il lance (`registered_app`), sa réparation quand
  l'app a changé de place (`repair`), et l'app autour d'un programme (`app_bundle`).
  Et `journal` : quand son **journal en fichier** passe au fichier suivant (`must_rotate` : avant
  la ligne qui ferait dépasser `MAX_BYTES`, et au lancement s'il la dépasse déjà) et la ligne trop
  longue rognée sans couper un caractère (`clip`). L'écriture est dans `capri-app` (`journal.rs`).
  Et `bundle` : ce qu'une mise à jour remplace dans `Capri.app` (`PROGRAM`, `HOOK_PROGRAM`,
  `BUNDLE_ID` repris de `login`), la lecture stricte d'un `Info.plist` en XML (`info_strings`,
  `info_string` : les chaînes du dictionnaire de premier niveau, les cinq entités de XML et
  rien d'autre, une clé en double refusée), les noms de ce qu'une mise à jour fabrique à côté de
  l'app (`staging_name`, `previous_name`, `leftover`, qui ne reconnaît qu'eux, au chiffre près ;
  `MARKER`, `MARKER_TEXT`, `NEXT`), et le protocole du relais entre l'ancienne Capri et le
  programme de fin (`HANDOVER_READY`, `HANDOVER_GO`). Et `codesign` : la signature de l'app lue
  dans ce qu'écrivent `codesign -d --verbose=2` (`signature` : `Signature=adhoc`, ou le premier
  `Authority=`) et `security find-identity -v -p codesigning` (`identities`), le choix de
  l'identité (`choose` : « ad hoc » comme l'installée, la seule identité valide du même nom, aucune
  et « ad hoc », plusieurs et refus ; le trousseau n'est pas lu pour une app « ad hoc »), et les
  arguments de `codesign` (`sign_args`, toujours `--timestamp=none`). `IdentityName` et
  `IdentityHash` n'ont pas de `Display`, et leur `Debug` les masque.
  Et `images` : **la liste des images**, seule source de vérité (`tools/images.list`, lue par
  `include_str!`, `Catalog::bundled`). Elle dit, pour chaque fichier, son dépôt, sa révision
  figée, son dossier d'origine et son dossier local (relatif à `assets/`), sa taille, son
  empreinte SHA-256 et si l'app le lit (`Use::App`, les 66 de `IMAGES`) ou non (`Use::Extra`,
  23) ; 89 fichiers, 12 215 463 octets pour ceux de l'app, mesurés le 9 décembre 2026 sur les
  images de l'utilisateur, dont chaque empreinte était celle des scripts. Pure : aucune adresse
  réseau (savoir où télécharger est un autre lot), aucun fichier lu. Lecture stricte (une espace
  entre champs, révision de 40 chiffres hexadécimaux, empreinte de 64 minuscules, taille de 1 à
  64 Mio, noms de `[A-Za-z0-9._-]` sans point final, aucun chemin local en double sans tenir
  compte de la casse, aucun fichier qui soit aussi un dossier, caractères de contrôle refusés) ;
  `\n` et `\r\n` se lisent pareil (le dépôt n'a pas de `.gitattributes`). **La liste fait
  foi** ; `fetch-assets.sh` et `.ps1` en portent encore chacun une copie, écrite à la main, et
  ce sont eux qui téléchargent et vérifient aujourd'hui (rien en Rust ne télécharge encore) ; des
  essais de `capri-app` (`assets.rs`, `images_list_…`) vérifient que dépôts, révisions,
  dossiers, empreintes et noms sont identiques dans la liste et dans les deux scripts, que les
  entrées `app` sont exactement ce que lit le code et la liste `IMAGES` de `bundle-macos.sh`,
  et, avec les vraies images (`CAPRI_ASSETS`, le dossier qui contient `capri/`), que la taille
  et l'empreinte de chaque fichier présent sont celles de la liste (essai sauté sans elles).
  Changer une image : la liste et les deux scripts ensemble, puis
  `CAPRI_ASSETS=… cargo test -p capri-app images_list`. Pas vérifié : le `.ps1` n'a jamais été
  exécuté depuis cette machine (lu comme du texte), ni la liste sous un vrai Windows.
  Et `setup` : **les noms et les textes de l'installeur de Windows**, le pendant de `bundle`. Le
  dossier d'installation (`FOLDER`, `Capri`, dans le dossier des programmes que le système donne)
  contient exactement `capri.exe`, `capri-hook.exe`, `CREDITS.md`, la marque de l'installation
  (`INSTALL_MARK`, texte de `install_mark` : `INSTALL_MARK_HEADER`, sa version, son numéro de
  bundle ; relue strictement par `read_install_mark`, `\n` seulement, ses trois lignes connues
  strictes, puis des lignes inconnues de la même forme stricte, `is_extra_line`, ignorées : un
  installeur plus récent pourra y ajouter un champ sans que les anciens prennent notre dossier
  pour un dossier étranger), et sous `assets` les images que l'app lit, à leur chemin local
  (`image_path`, `folders`). À côté, seulement le dossier de préparation (`staging_name` :
  `.Capri.capri-setup-<pid>`, **pas caché** sous Windows, aucun attribut posé : il ne vit que le
  temps d'une installation ; sa marque `STAGING_MARK` au texte exact `STAGING_MARK_TEXT`,
  `is_staging_mark`) et l'installation mise de côté (`previous_name`), chacun avec ses noms
  d'essai (`staging_name_at`, `previous_name_at` : `…-<pid>-<n>`, `n` de 1 à `NAME_ATTEMPTS - 1`,
  car Windows réutilise les numéros de processus) ; `leftover` ne reconnaît que ces noms, au
  chiffre et à la casse près. Une réparation récrit la marque avec les seules lignes que son
  installeur connaît : le jour où un champ y sera ajouté, un ancien installeur le perdra. Le verrou d'instance unique (`INSTANCE_LOCK`), le
  raccourci (`SHORTCUT`, `SHORTCUT_DESCRIPTION`) et les arguments du hook (`HOOK_FOLLOW`,
  `HOOK_UNINSTALL`) y sont nommés une fois. Une marque est toujours retirée en dernier.
- `capri-claude` : tout ce que Capri sait de Claude Code, lui aussi **sans dépendance système** :
  lecture de l'entrée des hooks, protocole (et la forme pour le journal d'un message,
  `Message::for_log`), **une seule règle pour « la session principale »**, celle du miroir et
  celle de son sourire en fin de tour (`hook_input::in_an_agent` : un événement sans `agent_id` ;
  d'après la documentation des hooks, `agent_id` désigne le sous-agent ou le coéquipier où le hook
  se déclenche, et `agent_type` est présent aussi dès qu'une session est lancée avec `--agent` ;
  `Message::ends_main_turn` : un `Stop` de la session principale ; `Message::waits_for_the_user` :
  Claude Code attend une réponse, une demande de permission, `AskUserQuestion`, `ExitPlanMode` ou
  une notification qui attend l'utilisateur, ce qui la réveille et la fait venir près du
  curseur ; `Message::fails_in_main_session` : un outil qui échoue dans la session principale,
  hors interruption par l'utilisateur, ce qu'elle encaisse), suivi des sessions (dont
  `Tracker::awaits_the_user` : une session attend-elle encore l'utilisateur, d'après ses
  attentes, et pas sans nouvelles depuis `STALE_AFTER_MS`. **Ses attentes sont tenues à part de
  ce que fait Claude** (`Wait`, à côté de `Phase` : une question posée par un outil, une
  question sans outil, une demande de permission, `idle_prompt` ; chacune avec son acteur, la
  session principale ou le type du sous-agent, `Message::agent`), et **chacune ne finit que par
  ce qui la résout** : une question par la fin de son appel (le même `tool_use_id`), une
  permission par la fin de l'outil demandé ou par le même acteur qui passe à un autre outil
  (`PermissionRequest` ne porte pas de `tool_use_id`, d'après la documentation des hooks : son
  appel est retrouvé parmi les outils en cours), une question sans outil et `idle_prompt` par un
  outil du même acteur ; **jamais par l'outil d'un autre acteur, ni, pour une question, par un
  autre appel lancé avec elle** ; toutes par un nouveau prompt, la fin d'un tour, le début ou la
  fin de la session. Corrigé le 9 décembre 2026 : avant, tout outil lancé ou fini dans la
  session mettait fin à l'attente, celui d'un sous-agent en arrière-plan compris (vu dans le
  journal détaillé de la vraie app : ses événements arrivent dans la même session), et Capri
  reprenait sa vie pendant que la question était encore à l'écran. Tant qu'une session attend,
  le bandeau dit son attente la plus récente, jamais l'outil d'un sous-agent. **Vu dans la vraie
  app le soir même**, par son journal détaillé, l'utilisateur ne regardant pas : une question
  restée posée pendant qu'un sous-agent lançait trente commandes, 55 de ses événements reçus
  pendant l'attente, aucun n'y a mis fin (elle est venue, est restée, a rejoint le curseur une
  fois, puis a repris sa vie au bout de ses cinq minutes)), édition de `settings.json` de
  texte à texte, le style de sortie « Capri » (`style` : son texte, la signature qui reconnaît le
  nôtre), le miroir (`mirror` : son réglage, l'extraction de la ligne `[Capri]`, l'attente d'une
  ligne arrivée pendant qu'elle parle), et où vivent les réglages (`places` : le dossier de Capri
  et celui de Claude Code, calculés une seule fois pour le hook et pour l'app, l'environnement
  passé par l'appelant ; et le fichier du journal de l'app, `log_file`, à côté de `capri_dir`
  parce qu'il suit la même règle de `CAPRI_CONFIG_DIR` : le hook ne s'en sert pas ; de même celui
  de l'installeur de Windows, `setup_log_file` (`<dossier de Capri>/logs/setup.log`) ; de même le
  dossier où elle s'inscrit à l'ouverture de session, `login_agents` : le vrai, ou
  `<CAPRI_CONFIG_DIR>/LaunchAgents` dès que la variable est posée). Les phrases
  que disent à la fois `capri hook` et la fenêtre de réglages
  sur Claude Code y sont écrites une fois. Avec des tests.
  Et `answer` : **répondre depuis Capri**. Le réglage (`answers.json`, éteint sans lui ou au moindre
  doute), la demande lue de `PermissionRequest` (`Ask::from_hook` ; `None` : laissée à Claude), ce que
  Capri répond (`Verdict` : oui, non ou des rangs, jamais un texte), ce que le hook en écrit pour
  Claude (`hook_output`), l'état de la session (`awaits`) et la file des demandes (`Desk`). Ce que dit
  la documentation des hooks et ce qui a été essayé est dans l'en-tête du module.
- `capri-chat` : la conversation, **sans dépendance système ni réseau** : historique borné, format
  des fournisseurs (ce qu'on envoie, comment lire le flux : `wire::Wire` dit lequel parle chaque
  fournisseur, `openai` et `anthropic` les décrivent, chemins, en-têtes, corps, flux, liste des
  modèles), fournisseurs et besoin d'une clé (`brain`), règles d'adresse et règles de la clé
  (`endpoint`, `key` : jamais en clair, liée à son adresse, et l'en-tête qui la porte,
  `key::key_header` : son nom et sa valeur sont décidés ici), réglages du cerveau, personnalité,
  nettoyage du Markdown, et les effets de voix (`voice` : les préréglages `VoiceEffect` écrits
  pour Capri, l'intensité, la hauteur, le débit, `voice.json`, et `delivery()` qui en fait la
  description neutre), et `startup` : faut-il lancer Ollama au lancement (`plan` : case cochée,
  fournisseur Ollama, adresse de cette machine, en `http`), où le chercher (`candidates` :
  emplacements fixes, l'app seulement pour l'adresse par défaut), `OLLAMA_HOST`, le déroulé (`Wake` :
  un délai de grâce, un seul lancement, l'attente qu'il réponde, horloge passée en paramètre) et ce
  qu'elle en dit (`say`). Avec des tests. Les phrases que disent à la fois `capri chat` et la fenêtre
  de réglages (où part ce qu'on lui dit, clé rangée ou retirée…) sont dans `phrases`, écrites une
  seule fois. Le modèle de la fenêtre de réglages est dans `settings` (voir plus bas) ; sa
  rubrique « Claude Code » dépend de `capri-claude` (pur lui aussi) pour ses états et ses phrases.
  Et `update` : savoir qu'une version plus récente existe, sans réseau. `Version`
  (`MAJEUR.MINEUR.CORRECTIF`, écriture canonique, car l'étiquette `v<version>` en est calculée) ;
  la lecture stricte du manifeste `latest.json` (`manifest` : champs inconnus ignorés à tous les
  niveaux, tout le reste refusé en entier ; un `format` inconnu n'est lu que pour sa version) ;
  le verdict (`verdict` : à jour, installable depuis l'app, ou pas, avec son `Obstacle` : `format`
  inconnu, `bundle` différent, cible absente) ; l'adresse du dépôt, écrite une fois
  (`REPOSITORY`), d'où sont calculées celle du manifeste et celle d'un fichier (`asset_url`,
  jamais lue dans le manifeste) ; la règle des redirections (`route::Route`, prise en paramètre
  par `capri-net` : `Route::github` en vrai, `Route::this_machine` dans les essais) ; quand
  regarder (`schedule`, horloge passée en paramètre) ; où regarder (`source` : jamais GitHub
  depuis un essai) ; ce qu'elle en dit (`say`, et `Failure`, les causes d'un échec). Ici plutôt
  que dans `capri-core` parce que `serde_json` y est déjà, et que `capri-net`, qui doit recevoir
  la règle, ne dépend que de ce crate. Et `update::digest` : l'empreinte SHA-256, écrite d'après
  FIPS 180-4, sans dépendance (essayée contre ses constantes recalculées en nombres entiers, les
  exemples de la norme et des empreintes de `shasum`). Et `update::install`, sur un geste : le
  plan (`plan` : une version `Installable` dont la cible macOS donne exactement `capri`,
  `capri-hook` et `Info.plist`, chacun à sa place, `Slot`), l'`Info.plist` reçu vérifié
  (`check_info` : notre identifiant de bundle, la version du manifeste deux fois, notre
  programme), les refus et leurs phrases (`Refusal`, `say` et `for_log` ; `say_on`, hors de
  macOS, ne renvoie à aucun outil pour une version qui change l'app), et le déroulé, une
  machine à états (`Installation` : la ligne choisie, les étapes, l'app prête, le redémarrage,
  et la ligne du menu qui en découle). L'adresse d'un fichier se calcule par la source
  (`Source::asset_url` : `asset_url` chez GitHub, la même forme sous le faux serveur d'essai).
  Et **les images**, pour l'installeur de Windows (`capri-setup`, écrit, jamais exécuté sur un
  vrai PC) : `route::IMAGE_HOSTS` (`raw.githubusercontent.com` **seul**, ce que la
  documentation de GitHub en dit et ne dit pas est dans la doc de la constante : elle ne dit pas
  s'il redirige), `Route::images()` (`https`, port 443, pas d'identifiants, **zéro redirection** :
  une réponse qui redirige est refusée, jamais suivie) et `Route::images_this_machine(port)`, son
  pendant des essais (`http://127.0.0.1:<port>` seulement, zéro redirection aussi) ;
  `image_url` : l'adresse d'une image de `capri_core::images`,
  `https://raw.githubusercontent.com/<dépôt>/<révision>/<dossier d'origine>/<fichier>`,
  **calculée depuis la liste, jamais lue ailleurs** (un essai lit `tools/fetch-assets.sh` comme du
  texte et vérifie que c'est la forme de son `curl`) ; `Source::image_url` et
  `Source::image_route` : la même forme et la règle sans redirection sous le faux serveur de cette
  machine (`None` si son adresse n'a pas la forme `http://127.0.0.1:<port>/…` : jamais
  `raw.githubusercontent.com` depuis un essai).
  Et `update::setup` : **le cœur de l'installeur de Windows, tout ce qu'il décide sans rien
  faire** (aucune entrée-sortie, aucun réseau, aucune horloge lue). Le programme de l'installeur
  (`capri-setup`) branche deux traits et appelle `run(&Context, &mut dyn Front, &mut dyn
  World) -> Outcome` : `Front`, la façade (`step`, `note`, `ask` une `Question` à `Choice`,
  `progress` en octets sur un total connu d'avance, `conclude`) ; `World`, les exécutants, un
  ordre par méthode, sans décision (`lock` et `unlock`, le verrou d'instance unique, premier et
  dernier ordres ; `stop_requested`, `wait`, `log`, `usage`, `fetch`, `download`, `examine` qui
  rend un `Seen` avec taille et empreinte, `read_mark`, `list`, `make_dir`, `write`, `copy`,
  `rename` qui ne remplace jamais, `remove_file`, `remove_folder` sans suivre un lien et sa
  marque en dernier, `write_shortcut`, `remove_shortcut`, `run_program` borné, `launch`). Le
  verrou déjà pris : refus sans aucun autre ordre, pas même une ligne de journal ; c'est lui qui
  permet de tenir pour abandonné un dossier de préparation trouvé au lancement. **Une
  installation mise de côté n'est jamais retirée au simple vu de sa marque** : seulement après
  une installation ou une réparation vérifiée fichier par fichier, ou par « Désinstaller » (et
  on le dit) ; au lancement, remise en place si sa place est vide et qu'elle est la seule, sinon
  gardée et dite avant la question (décidé le 10 décembre 2026, après une relecture : sinon une
  mise à jour « en place mais pas vérifiée », relancée, perdait la seule installation bonne).
  **Jamais de retour en arrière** : une version publiée plus ancienne que celle installée est
  refusée (`Refusal::Older`), « Désinstaller » reste possible (tranché par le coordinateur du lot
  le 10 décembre 2026, **confirmé par l'utilisateur le 11 décembre 2026**). Une conclusion « je n'ai rien changé » dit à la place ce qui a été fait
  au lancement (`Tidied`). Des traits plutôt qu'une machine
  à états comme `Installation` : l'installeur fait une chose à la fois, chaque étape dépendant de
  la précédente. Le plan est pur : `wanted` (dans l'ordre de `verdict`, sans lui : format,
  bundle de l'installeur, cible `windows-x86_64` donnant **exactement** `capri.exe` et
  `capri-hook.exe` ; les adresses par `Source::asset_url` et `Source::image_url`, jamais lues
  ailleurs), puis `Wanted::plan` d'après ce qui est constaté dans l'installation en place (repris
  s'il a la taille et l'empreinte attendues, programmes compris, sinon téléchargé ; un fichier en
  trop part avec l'ancienne installation). `Places` calcule tous les chemins depuis les deux
  dossiers du système et le numéro du processus ; les noms du dossier de préparation et de la
  mise de côté sont ensuite les premiers libres, choisis avant de rien télécharger (un reste
  gardé au nom de ce numéro ne bloque pas chaque relance). L'arrêt demandé : `on_stop(Phase)` (`Looking` :
  rien à défaire ; `Building` : le dossier de préparation retiré ; `Swapping`, `Finishing`,
  `Removing` : pas écouté) ; fermer la console tue le processus à tout moment, renommages
  compris : la reprise au lancement suivant couvre ce cas. Les refus (`Refusal`, `Left` pour la
  mise en place), la conclusion (`Outcome`) et les étapes (`say`) ont leur phrase et leur forme
  pour le journal. **Écrit et testé sans Windows le 10 décembre 2026** (34 essais, de bout en
  bout dans un faux monde en mémoire, dont un où `rename` remplace, pour prouver que les
  garde-fous du cœur tiennent seuls ; une mutation de chaque garde-fou y a été rejouée) ; ses
  exécutants réels sont ceux de `capri-setup` (aucun changement du cœur pour les brancher).
- `capri-net` : **le seul crate qui parle au réseau** (ureq). Il se connecte et rien d'autre :
  quoi envoyer et comment lire la réponse est décidé par `capri-chat` (`Wire`, `key_header`, qu'il
  pose tels quels). Et `knock` : quelque chose répond-il à une adresse **de cette machine
  seulement** (une connexion TCP ouverte et refermée, rien d'envoyé ; `localhost` vaut `127.0.0.1`
  puis `::1`, sans résolution ; toute autre adresse, ou `https`, refusée avant de se connecter).
  En `https://`, le TLS du système (fonction `native-tls-no-default` de ureq,
  `RootCerts::PlatformVerifier`), sur macOS et Windows seulement ; sous Linux, pas de TLS (il y
  faudrait OpenSSL) et `https://` est refusé. Testé contre un faux serveur local ; aucun test ne
  sort de la machine.
  Et `update::fetch` : le manifeste des versions, par une entrée **à part** de la conversation
  (aucun paramètre de clé, aucun `Ask`, aucun corps) : un `GET` qui suit lui-même, une à une,
  les redirections que la règle passée en paramètre permet (ureq à zéro redirection), sans proxy,
  sans `User-Agent` ni `Accept` (retirés : ureq les enverrait de lui-même), sans connexion
  gardée ouverte, borné en durée et en taille (64 Kio). Avec `update::download`, sur un geste
  seulement, les deux seules entrées qui suivent des redirections : le fichier d'une version, par
  la même règle et le même agent, écrit au fil de l'eau dans un fichier que l'appelant a créé,
  **exactement** à la taille du manifeste (refusé dès un `Content-Length` différent), son
  empreinte calculée pendant la lecture, borné en durée (connexion, silence à chaque lecture,
  échange entier) et par un arrêt demandé ; refusé, le fichier est retiré. `download` sert tel
  quel aux **images** de l'installeur de Windows, avec `Route::images` (une redirection y donne
  `Failure::TooManyRedirects`, la cible n'est jamais contactée, le fichier est retiré) et
  `DownloadLimits::image()` (même connexion et même silence, 2 minutes l'échange au lieu des 15
  d'un programme, qui restent `DownloadLimits::default()`) : seul ajout à `capri-net`, essayé
  contre le faux serveur local (image reçue, redirections refusées de cinq sortes, taille et
  empreinte, adresses refusées avant de se connecter).
- `capri-render` : wgpu, et le tracé du texte du bandeau et de la bulle (cosmic-text, polices du
  système). Ses images sont confiées une fois (`Renderer::add_image`, qui compte ce qu'elles
  pèsent) ; chaque dessin en prend une part (`Crop` : une case de grille), lue à un demi-texel des
  bords de la case. Une **toile** (`add_canvas`, `paint_canvas`) est une image repeinte sur place,
  pour les intros en images : une seule texture pour toutes leurs images ; `remove_image` lâche
  une image, et
  `image_bytes` diminue d'autant. Ce que wgpu ne dit pas d'emblée, vérifié dans ses sources
  (version 30) et mesuré : une copie vers une texture attend la soumission suivante, donc
  `paint_canvas` soumet à vide après chaque copie (sinon elles s'accumulent quand rien n'est
  présenté) ; une texture lâchée n'est rendue qu'au tri suivant, donc `Renderer::settle` (borné,
  `SETTLE`) le provoque quand plus rien ne va se dessiner ; et `render` dit s'il a présenté une
  image (sur Metal, rien n'est présenté tant que la fenêtre n'est pas redevenue visible : la
  boucle redessine alors au pas suivant, `awaiting_present`). Une **teinte** par calque
  (`Tint`, `SpriteDraw::tint`) dessine la silhouette d'une image d'un aplat de couleur, pour les
  doubles du glitch : prémultipliée comme le reste, et `Tint::NONE`, la valeur par défaut, rend
  exactement le résultat d'avant. De même une **inclinaison** et une **coupe** par calque
  (`Turn`, `Keep`, `SpriteDraw::turn` et `keep`), pour quand elle guette (et l'inclinaison
  seule, sans coupe, pour son élan) : le quad tourne dans
  le shader autour d'un pivot, la part d'image lue ne change pas, et la coupe est le rectangle
  de découpe du rendu (`set_scissor_rect`, ramené dans la surface ; une découpe vide n'est pas
  dessinée) ; `Turn::NONE` et `Keep::ALL`, les valeurs par défaut, rendent exactement le
  résultat d'avant. `settle` ne garde que `SLOTS_KEPT` jeux de réglages : les
  calques du film ne coûtent plus rien ensuite. `Renderer::trim` les lâche **sans attendre** la
  carte graphique : il sert à la fin d'un glitch, quand elle est à l'écran ; `settle`, qui attend,
  reste pour les moments où plus rien ne se dessine. `Offscreen` fait le même rendu dans une image en mémoire, pour les essais.
  Couleurs prémultipliées de bout en bout. Une erreur de wgpu qu'aucune portée ne prend
  (`Device::on_uncaptured_error`, posé à la création du périphérique : `uncaptured`) est écrite
  par `log` au niveau `error`, puis l'arrêt, comme le gestionnaire par défaut de wgpu (une
  panique, dont le message ne répète pas l'erreur). Son texte, lu dans les sources de wgpu 30 :
  « Out of Memory », ou l'arbre des erreurs de wgpu-core (fonction de wgpu, étiquette de la
  ressource, dimensions, formats, et ce que dit le pilote) ; nos étiquettes et nos shaders sont
  écrits en dur, rien de l'utilisateur n'y entre. Toute étiquette nouvelle reste écrite en dur.
- Les appels système et l'`unsafe` lié à l'OS vivent dans **deux crates, et nulle part
  ailleurs** : `capri-platform` (la fenêtre, la voix, le micro, le trousseau, la liste des
  fenêtres, l'inscription à l'ouverture de session, le lancement d'Ollama, un fichier montré dans
  le Finder, la signature de l'app qu'une mise à jour refait et le relais vers son programme de
  fin, la console de Windows quittée par l'app à fenêtre, et ce que demande l'installeur de
  Windows) et `capri-ipc` (le canal local).
- `capri-ipc` : socket Unix ou tube nommé Windows, réservés à l'utilisateur. À part de
  `capri-platform` parce que `capri-hook` le charge à chaque événement de Claude Code : ni winit
  ni AppKit ici. Sous Windows, un tube n'a pas la file d'attente d'une socket : un thread
  (« capri-tube ») le sert sans arrêt et garde toujours une instance à l'écoute, pour qu'un hook
  arrivé pendant que Capri fait autre chose ne soit pas perdu (`windows.rs`, qui cite la
  documentation de Microsoft ; exécuté par la CI seulement, jamais sur un vrai PC).
  Et `ask` (macOS seulement, refus ailleurs) : la socket des réponses, `…-answers.sock`, à part de
  celle des événements et ouverte seulement si la fonction est allumée. La connexion **est** le lien
  entre une demande et sa réponse. Chaque bout vérifie l'autre avant tout échange : même utilisateur,
  et le programme attendu (`LOCAL_PEERPID`, `proc_pidpath`).
- `capri-hook` : le binaire que les hooks appellent. Deux dépendances (`capri-claude`,
  `capri-ipc`), rien d'autre. À chaque appel, il relit le réglage du miroir dans le dossier de
  Capri (`capri_claude::places`, le même que l'app) ; désactivé ou douteux, il ne lit pas la
  réponse de Claude.
- `capri-setup` : **l'installeur de Windows**, une bibliothèque mince et son binaire. **Il exécute,
  il ne décide rien** : le cœur (`capri_chat::update::setup::run`) décide, lui branche derrière
  ses deux traits `front::Console` (`Front` : une console en français, choix numérotés ; lecture
  et écriture injectables ; les lignes lues par un fil « capri-saisie », parce que la bibliothèque
  standard relance `ReadConsoleW` interrompu par un Ctrl+C, lu dans ses sources : une question
  attend sa ligne **et** le compteur `capri_platform::setup::interruptions`, et un Ctrl+C tapé
  pendant elle rend « pas de réponse » ; la progression n'avance qu'à la fin de chaque fichier,
  et le dit) et `world::Executor` (`World` : le disque par std, jamais `std::fs::rename` ni
  `remove_dir_all` ; le réseau par `capri_net::update` ; le système par `capri_platform::setup` ;
  `tree::remove_folder` ; `run_program` borné par `RUN_LIMIT`, jamais tué ; ses lignes de journal
  ne disent qu'un ordre et un code). `journal` : `setup.log` (voir la règle du journal).
  `setting::resolve` : d'où il part (en vrai : GitHub et les deux dossiers connus de Windows ;
  ailleurs que sous Windows, il le dit et s'arrête ; en version de débogage, une **répétition**,
  `CAPRI_SETUP_URL`, `CAPRI_SETUP_PROGRAMS`, `CAPRI_SETUP_START_MENU` et `CAPRI_CONFIG_DIR`
  ensemble ou refusée, plus `CAPRI_SETUP_WITNESS` et `CAPRI_SETUP_CATALOG`, facultatifs ; son
  verrou porte un nom tiré de `CAPRI_CONFIG_DIR`). `witness` : le programme témoin
  (`capri-setup temoin <fichier> …`, version de débogage seulement), lancé à la place du
  programme installé pendant une répétition : **aucun essai ne lance une vraie Capri**. Lancé
  par un double-clic (`capri_platform::console::is_alone`), il attend Entrée avant de laisser sa
  fenêtre se fermer. **Aucun `unsafe`** (`#![forbid(unsafe_code)]`). Ailleurs que sous Windows,
  `world::elsewhere`, des exécutants de repli en std sûr (verrou par `File::try_lock` dans le
  dossier d'essai, renommage regardé puis fait, raccourci en fichier texte) font tourner ses
  essais : **pas le produit**. Ses essais (`tests/deroule.rs`, dans ce processus par les vrais
  exécutants ; `tests/programme.rs`, le vrai binaire, entrée par un tube) tournent contre un faux
  serveur `127.0.0.1` qui compte ce qu'on lui demande, vers des dossiers temporaires : installer,
  relancer (intacte, rien retéléchargé, le hook suit), réparer en ne retéléchargeant que l'image
  abîmée, désinstaller sans réseau, un fichier abîmé, une redirection d'image refusée et sa cible
  jamais jointe, un dossier `Capri` étranger jamais touché, l'arrêt demandé pendant un
  téléchargement, une version d'un autre bundle, un second installeur refusé pendant que le
  premier attend à sa question, une répétition à moitié posée ; sous Windows seulement, un
  programme en cours d'utilisation (attente puis refus), une jonction et un fichier tenu ouvert
  (`tree`), un refus passager retenté, le manifeste. En version de débogage seulement (le témoin
  n'existe que là). Ses lieux d'essai (le fichier de verrou de repli compris, rangé sous
  `CAPRI_CONFIG_DIR`) partent avec l'essai. Ajoutés après une relecture à part, le 11 décembre
  2026 : **`run_program` lance le hook avec `CREATE_NO_WINDOW`** (pas attaché à la console de
  l'installeur : d'après « CTRL+C and CTRL+BREAK Signals », un Ctrl+C va à tous les processus de
  la console, et `capri.exe` n'a pas de gestionnaire ; tué, il laissait en désinstallation
  `settings.json` branché sur un programme retiré) ; **les refus passagers de Windows**
  (`ERROR_ACCESS_DENIED`, `ERROR_SHARING_VIOLATION`) au renommage et au retrait, retentés
  (`RETRIES`, `RETRY_EVERY` : deux secondes en tout), une ligne au journal quand il a fallu s'y
  reprendre ; **ce qui est tapé d'avance** dans une vraie console (`IsTerminal`, jamais par un
  tube) jeté avant chaque question et avant l'attente de fermeture, et **aucune réponse par
  défaut** (une ligne vide repose la question : « Désinstaller » se tape) ; **une panique** :
  `journal::watch_panics` (son emplacement et son fil, jamais son message, sans jamais attendre le
  verrou du journal, seulement s'il est déjà ouvert), une phrase à l'écran (`catch_unwind` dans
  `main`), l'attente d'Entrée au double-clic ; **une variable de répétition posée, même vide**,
  en fait une répétition (refusée si elle est vide), jamais le vrai. **« Installer Detection »**
  (tranché par le coordinateur du lot le 11 décembre 2026) : d'après « UAC settings and
  configuration », le réglage « Detect application installations and prompt for elevation » est
  activé par défaut sur l'édition Famille seulement, et Microsoft ne documente plus à quels
  programmes il s'applique ; un cas rapporté (openai/codex, rapport 24050 : un programme Rust 64
  bits sans manifeste nommé `…-setup.exe`, refusé par l'erreur 740, réparé par un manifeste
  `asInvoker` ; la cause « nom du fichier » y est une hypothèse de son auteur). Sans manifeste,
  un administrateur aurait tout lancé élevé, Capri comprise ; un utilisateur ordinaire aurait dû
  donner les identifiants d'un autre compte, et l'installation serait allée dans ses dossiers.
  D'où `build.rs` : sous Windows avec l'éditeur de liens de Microsoft seulement,
  `cargo::rustc-link-arg=/MANIFEST:EMBED` et `/MANIFESTUAC:level='asInvoker'` (pages `/MANIFEST`
  et `/MANIFESTUAC` de Microsoft ; comme `compiler/rustc/build.rs`) ; `rustc-link-arg` et non
  `-bins`, pour que ses programmes d'essais, « setup » dans leur nom eux aussi, le portent. Le nom
  ne change pas. Un essai (Windows) et une étape de `ci.yml` vérifient que le programme construit
  le porte ; **reste à voir sur un vrai PC** : que Windows Famille ne demande plus rien. **État** :
  écrit le 10 décembre 2026 ; relu à part puis corrigé le 11 décembre 2026 (le contrat de
  `World` tenu ; corrigés : un Ctrl+C pendant l'étape du hook qui tuait `capri.exe hook …`, « la
  marque en dernier » qu'aucun essai ne protégeait hors de Windows, les refus passagers de
  Windows, des lignes tapées d'avance, une panique sans trace, un dossier laissé vide sans sa
  marque) ; la série complète passe sur ce Mac ; **passé dans la CI le 11 décembre 2026, sur les
  trois systèmes** (commit `398658e`), dont son runner Windows, qui est un Windows Server, pas un
  Windows Famille. Y ont passé sous Windows : dans `capri-platform`, renommer sans jamais
  remplacer, le verrou d'instance pris une fois et rendu, le gestionnaire de Ctrl+C qui ne fait
  que lever le drapeau ; dans `capri-setup`, une jonction retirée sans toucher à ce qu'elle
  désigne, la marque retirée en dernier, un dossier qui ne part pas garde sa marque, un programme
  en cours d'utilisation qui fait attendre puis refuser, un refus passager retenté, le déroulé
  complet par les vrais exécutants de Windows (installer, réparer, désinstaller), le vrai
  programme de bout en bout, un second installeur refusé pendant que le premier attend, et le
  manifeste `asInvoker` présent dans le programme et dans son programme d'essais ; et, dans les
  étapes de la CI, aucun des trois programmes n'importe le runtime C de Visual C++, et le
  `capri-setup.exe` optimisé porte son manifeste. Tailles affichées par la CI (version optimisée,
  Windows) : `capri.exe` 13 717 504 octets, `capri-hook.exe` 569 344, `capri-setup.exe` 1 325 056.
  Au premier passage (`4fcba71`), tout le code Windows de l'installeur a passé sauf un essai ;
  **trois défauts d'essais ont été corrigés en route, aucun dans l'installeur** : sous Windows,
  l'essai « un dossier qui ne part pas garde sa marque » ouvrait le dossier sans aucun partage, ce
  qui empêchait même de le lire (il partage maintenant la lecture et l'écriture, pas la
  suppression) ; hors de Windows, le verrou d'instance de repli (un fichier verrouillé) était
  lâché sans être rendu, et un programme lancé au même instant par un autre fil en gardait une
  copie jusqu'à son `exec` (rendu explicitement par `File::unlock` ; mesuré sur un Mac : 11 échecs
  sur 60 passages sans la correction, aucun sur 60 avec) ; les essais écrivaient leurs réponses
  sur l'entrée d'un installeur refusé d'emblée, déjà sorti (« tube rompu », vu sur Ubuntu :
  l'écriture n'est plus exigée). **Jamais exécuté sur un vrai PC** ; `ERROR_ACCESS_DENIED` au
  verrou (un installeur lancé élevé) n'a pas d'essai.
- `capri-platform` : la fenêtre et son `unsafe`.
  L'API publique est dans `lib.rs` (le type `Overlay` et ses événements), avec une
  implémentation par plateforme : `macos.rs` (un `NSPanel` non activant, sans fenêtre winit :
  cliquer sur Capri ne doit jamais prendre le focus) et `winit_overlay.rs` (fenêtre winit, réglée
  par `windows.rs` ou `other.rs`). Toute nouvelle fonction doit exister partout, au besoin sous
  la forme d'un refus explicite (le champ de saisie n'existe encore que sur macOS).
  **Deux fenêtres seulement prennent le clavier**, parce qu'on le leur demande, et elles le
  rendent à la fenêtre d'avant en se fermant : le champ de saisie (`macos/input.rs`) et la
  fenêtre de réglages (`settings_window.rs`, `macos/settings_window.rs`). Ce sont les seules
  exceptions voulues à « Capri ne prend jamais le focus » : toutes deux sont des `NSPanel` non
  activants (elles deviennent fenêtre clé sans faire passer l'app au premier plan), et aucune ne
  s'ouvre toute seule. Pas de boucle modale. La bulle de réponse (`bubble_window.rs`,
  `macos/bubble_window.rs`), elle, s'ouvre toute seule mais **ne prend pas** le clavier : il faut le
  lui donner (⌃⌥R, ou un clic dans son texte), et elle le rend en se fermant.
  Capri n'a ni barre des menus ni menu Édition (app « accessoire ») : ⌘X, ⌘C, ⌘V, ⌘A, ⌘Z et ⇧⌘Z
  ne passeraient pas aux champs. La vue de contenu de ces deux panneaux (`macos/edit_keys.rs`)
  les reconnaît dans `performKeyEquivalent:` et envoie l'action d'édition au premier répondeur.
  Toute nouvelle fenêtre avec des champs doit l'utiliser.
  La fenêtre de réglages affiche un `capri_core::form::Form` et ne sait rien de Capri ; elle
  garde d'un formulaire à l'autre les contrôles de même identifiant et de même sorte (où qu'ils
  soient : ce sont tous des enfants de la page, les cartes ne sont que leur fond), ne réécrit
  jamais un champ en cours de saisie, valide la saisie en cours avant toute action (et en changeant
  de rubrique, comme un changement d'onglet), et ne lit un champ secret qu'au moment de l'appui qui
  l'emporte, avant de le vider. Ailleurs que sur macOS : refus explicite
  (`SettingsWindowError::Unavailable`). **Sa présentation** (depuis le 9 décembre 2026), à la
  manière de Réglages Système : 780 × 560 points, barre de titre fondue dans le contenu
  (`FullSizeContentView`, titre caché, toujours non activant) ; une barre latérale de 200 points
  au matériau du système (`NSVisualEffectView`, `Sidebar`, `Active`) : le portrait (`PortraitView`,
  découpé en rond **à l'affichage**, ses pixels jamais modifiés, sur un rond pâle de l'accent), le
  titre du formulaire, puis une entrée par rubrique (symbole du système, macOS 11 et suivants,
  sinon aucun ; titre ; pastille d'état ; l'entrée choisie sur un fond de la couleur d'accent ; un
  bouton transparent par-dessus, titré de la rubrique pour l'accessibilité) ; à droite, le titre
  de la rubrique, qui ne défile pas, et sa page, faite de cartes (`NSBox`, coins de 10 points,
  filet fin ; leur fond, un voile choisi d'après l'apparence par
  `colorWithName:dynamicProvider:`). Dans une carte : libellé à gauche, contrôle à droite, sur une
  colonne mesurée sur les libellés de la page (90 à 170 points) ; des filets entre les lignes ;
  une ligne sans libellé qui n'est qu'une note, un texte ou des boutons commente celle d'avant
  (dessous, sans filet) ; une note est une pastille de la couleur de son ton suivie de son texte
  (une note discrète, `Tone::Quiet`, et un texte sont des légendes, petites et secondaires, sans
  pastille) ; une case à cocher est un interrupteur (`NSSwitch`) à droite de son titre (avec un
  libellé : le libellé dessus, le titre en légende) ; les boutons sont alignés à droite, le bouton
  principal dans la couleur d'accent (`bezelColor`) quand il est allumé. Les contrôles sont posés
  d'après leur rectangle d'alignement (`frameForAlignmentRect:`), pas leur cadre. En version de
  débogage, `SettingsWindow::for_shots` (la fenêtre construite, jamais montrée, dans un processus
  sans icône du Dock) et `shoot` (une rubrique rendue en PNG par le cadre de la fenêtre lui-même,
  `cacheDisplayInRect:toBitmapImageRep:`, en clair ou en sombre, en haut ou défilée jusqu'en bas ;
  l'apparence et la rubrique montrée d'avant sont remises ensuite) : ni l'écran, ni la permission
  d'enregistrer l'écran. Ce rendu ne montre pas fidèlement : le matériau de la barre latérale
  (aplat, sans ce qu'il y a derrière la fenêtre), l'ombre de la fenêtre, et, fenêtre jamais clé,
  les couleurs d'une fenêtre active (boutons principaux gris, interrupteurs gris, boutons de la
  barre de titre éteints) ; rendue depuis la répétition (fenêtre à l'écran, clé), l'accent se voit.
  Sa voix vit ici aussi (`voice.rs`, `macos/voice.rs`, `macos/voice_stage.rs`) ; ce qu'elle dit,
  avec quelle voix et quels effets est décidé par `capri_chat::voice`, qui est pur, et reçu sous la
  forme neutre de `capri_core::sound::Delivery`. Deux chemins, une seule file qui garde l'ordre
  entre eux : sans traitement, le **chemin direct** (`speakUtterance`), celui d'avant les effets,
  inchangé — à hauteur et débit normaux, l'énoncé ne reçoit que sa voix (même une valeur égale à
  la normale change le rendu de certaines voix) ; avec, le **chemin traité** : un second
  synthétiseur rend la phrase en mémoire (`writeUtterance:toBufferCallback:`), un `AVAudioEngine`
  la joue (lecteur au format de la voix → mélangeur vers 48 kHz stéréo → unités d'effet →
  sortie). **Règle du repli** : au moindre problème du chemin traité (chaîne impossible, format
  illisible, moteur qui ne démarre pas ou s'arrête, son qui ne sort pas, rien de rendu), ce qui
  n'a pas été joué jusqu'au bout est redit par le chemin direct, sans effet, avec une ligne
  `warn` dans le journal ; les effets reviennent au prochain `stop`. Une panne des effets ne doit
  jamais la rendre muette ni la faire planter. Les rappels du système (paquets, fin d'énoncé,
  minuteur) ne portent qu'un numéro et retrouvent la voix dans un registre propre au thread
  principal ; seuls les blocs de fin de paquet, appelés ailleurs, ne touchent qu'à des atomiques.
  Le moteur ne tourne que pendant qu'elle parle (plus 1,5 s de queue), le minuteur aussi.
  Son oreille de même (`ear.rs`, `macos/ear.rs` : `AVAudioEngine` et le framework Speech) ; le
  déroulé d'une prise de parole est dans `capri_chat::dictation`, pur lui aussi.
  Le trousseau aussi (`keychain.rs` ; `macos/keychain.rs` : les `SecItem` de
  `security-framework`, déjà tiré par native-tls ; `windows/keychain.rs` : `CredWriteW`,
  `CredReadW`, `CredDeleteW` ; ailleurs : refus) et la saisie d'une clé sans écho
  (`terminal.rs` : `readpassphrase(3)` sur macOS, qui rend l'écho même sur un signal ; mode de la
  console sous Windows ; ailleurs : refus).
  La liste des fenêtres des autres apps aussi (`desk.rs` ; `macos/desk.rs` :
  `CGWindowListCopyWindowInfo` de CoreGraphics, dont le tableau « Copy » est libéré par
  `CFRetained` ; `windows/desk.rs` : `EnumWindows` et DWM, jamais exécuté ; ailleurs : refus), rendue
  sous la forme neutre de `capri_core::perch::DeskWindow`, dans le repère du système ;
  `Overlay::desk_frame` dit où est l'overlay dans ce repère.
  Le guetteur des annonces des lecteurs de musique connus aussi (`music.rs` : `Announcements`,
  les constantes `SPOTIFY`, `MUSIC` et `KNOWN` ; `macos/music.rs` :
  `NSDistributedNotificationCenter`, abonné avec `NSNotificationSuspensionBehaviorDeliverImmediately`
  par un observateur déclaré (`define_class!`, sélecteur `announced:`), qui ne vit que sur le
  thread principal, où l'en-tête dit que les annonces arrivent, et que `Drop` désabonne avant de
  le lâcher, le centre ne le retenant pas ; `+[NSRunningApplication
  runningApplicationsWithBundleIdentifier:]` pour un lecteur disparu ; ailleurs : refus,
  `MusicError::Unavailable`), rendu sous la forme neutre de `capri_core::music::PlayerState`. En
  version de débogage seulement : le lecteur d'essai (`Player::Rehearsal`, nom et identifiant
  donnés par l'appelant), l'abonnement ordinaire pour comparer, le poste d'une annonce d'essai,
  la suspension à la main.
  L'inscription à l'ouverture de session aussi (`login.rs` : `status`, `register`, `unregister`
  dans un dossier **passé en paramètre**, écriture d'un seul coup en `0644` par un fichier
  temporaire qui ne finit pas par `.plist`, jamais par-dessus ni à la place d'un fichier qui n'est
  pas le nôtre, d'un lien ou d'un dossier, aucun appel à `launchctl` ; seul `user_agents_dir` désigne
  le vrai `~/Library/LaunchAgents`, et ailleurs que sur macOS il refuse : `LoginError::Unavailable`),
  et le lancement d'Ollama (`launch.rs` : `start_program`, un programme par son chemin absolu,
  détaché dans son propre groupe de processus, entrée et sorties fermées, sa fin attendue par un
  thread « capri-lance » ; `open_app`, une app par `/usr/bin/open -g -a` ; `is_program`, `is_app` ;
  ailleurs : `LaunchError::Unavailable`). Ni l'un ni l'autre ne sait ce qu'est Ollama : c'est
  `capri_chat::startup` qui décide quoi lancer. Et `reveal` : un fichier montré dans le Finder
  par `/usr/bin/open -R`, chemin absolu seulement, `open` attendu par un thread « capri-montre »
  et jamais par la boucle (ailleurs : `LaunchError::Unavailable`). Et `hand_over`, le relais
  d'une mise à jour : le `capri` de la nouvelle app, détaché (son propre groupe), son entrée sur
  un tube (`std::io::pipe`, dont les deux bouts sont fermés à l'exécution d'un autre programme :
  seul le sien lui passe) ; sa première ligne lue par un thread « capri-relais » (`Relay::ready`),
  puis « go » écrit (`Relay::go`) et le bout du tube gardé jusqu'à la sortie
  (`Gone::keep_until_exit`). Rien d'autre n'est lu de lui ; aucun processus n'est signalé.
  La signature de l'app qu'une mise à jour refait aussi (`codesign.rs` : `describe`, `sign`,
  `verify` par `/usr/bin/codesign`, avec les arguments de `capri_core::codesign` ; `identities`
  par `/usr/bin/security find-identity -v -p codesigning`, appelée seulement pour une app
  installée signée par une identité ; leur sortie n'est jamais recopiée ; ailleurs :
  `CodesignError::Unavailable`).
  Et la console de Windows (`console.rs` : `detach_if_alone`, que `main` appelle pour l'app à
  fenêtre seulement, au tout début, jamais pour une commande de terminal). `capri.exe` reste un
  programme console, parce qu'il est aussi une ligne de commande, dont la saisie d'une clé sans
  écho : le sous-système fenêtre est écarté (d'après « Console Allocation Policy » et « Creation
  of a Console » de Microsoft, un shell ne l'attendrait plus et lirait le même clavier que lui).
  Lancée par l'Explorateur, la console n'a qu'elle (`GetConsoleProcessList` : `alone`, essayé
  partout) : ses poignées standard qui sont des consoles sont remplacées par `NULL`
  (`SetStdHandle` ; Rust écrit alors comme vers `NUL`) et **laissées ouvertes, exprès** (notre
  prudence, pas une règle documentée : une DLL du processus a pu en garder une copie, et un numéro
  fermé pourrait désigner ensuite un de nos fichiers ; le coût, trois poignées au plus) ; puis
  `FreeConsole`, dont la page ne dit pas ce qu'il advient d'elles. Partagée (un terminal, ou le
  programme qui l'a lancée), elle la garde. Le prix : la console apparaît un instant. **Limite,
  et contrainte pour le futur installeur** : le nombre n'est lu qu'au lancement ; lancée par un
  programme console qui partage sa console sans attendre sa fin (`start /b`,
  `Start-Process -NoNewWindow`, un lanceur sans option), elle la garde, et ce programme fini, la
  fermer l'arrête encore. Un lanceur doit la lancer avec `DETACHED_PROCESS` (« Process Creation
  Flags » : elle n'hérite d'aucune console, aucune fenêtre ne s'ouvre ; `GetConsoleProcessList`
  échoue alors et elle n'a rien à quitter, `Detach::NoConsole`) ; `CREATE_NEW_CONSOLE` marche
  aussi (une console à elle seule, qu'elle quitte), avec l'instant de console en plus. `Detach` dit
  ce qu'elle a fait, `for_log` la ligne du journal ; ailleurs que sous Windows, `Detach::NotHere`,
  rien à faire. Compilé par le Clippy croisé et la CI, **jamais exécuté sur un vrai PC**. Un
  manifeste `consoleAllocationPolicy` (Windows 11 24H2 et suivants) effacerait l'instant : pas fait.
  Et ce que demande l'**installeur de Windows** (`setup.rs`, `windows/setup.rs` ; ailleurs :
  `SetupError::Unavailable`). Il ne décide ni quoi installer, ni où, ni sous quel nom (le cœur
  pur de l'installeur, un autre lot) : il reçoit des chemins et des noms. Quatre choses :
  - les dossiers connus : `programs_dir` (`FOLDERID_UserProgramFiles`, par défaut
    `%LOCALAPPDATA%\Programs`) et `start_menu_dir` (`FOLDERID_Programs`), par
    `SHGetKnownFolderPath` (windows-sys), le chemin libéré par `CoTaskMemFree` que l'appel
    réussisse ou non (sa page le demande), ni créés ni vérifiés (`KF_FLAG_DONT_VERIFY` : sans
    lui, un dossier absent fait échouer l'appel). **Ce sont les seules fonctions qui désignent
    les vrais dossiers** ; tout le reste les reçoit en paramètre ;
  - un programme en cours d'utilisation (`usage` : `Free`, `InUse`, `Absent`, `NotAFile`,
    `Failed(code)`) : `CreateFileW` en écriture, sans partage, `OPEN_EXISTING`, sans suivre un
    lien, la poignée refermée aussitôt ; `ERROR_SHARING_VIOLATION` vaut « en cours
    d'utilisation ». Rien n'est écrit, aucun processus n'est énuméré, tué ni signalé.
    **Pas documenté, vérifié dans la CI** : qu'un `.exe` qui tourne refuse cette ouverture (la
    page de `CreateFileW` ne parle que des poignées et des projections en écriture) ; l'essai
    `the_running_test_program_is_in_use` le vérifie sur le programme d'essai ;
  - le raccourci du menu Démarrer (`write_shortcut`, `find_shortcut`, `remove_shortcut`,
    `Shortcut` : cible, dossier de travail, description ; `Found`) : `IShellLinkW` et
    `IPersistFile` (le crate `windows`), écrit sous un nom temporaire du même dossier
    (`.<nom>.lnk.capri-tmp-<pid>`, sans extension `.lnk`), **relu** (`Save` peut rendre `S_FALSE`
    pour un échec, que le crate compte comme une réussite), puis renommé si celui qui était là
    n'a pas changé. **Jamais par-dessus ni à la place d'un raccourci dont la cible ne mène pas
    dans notre dossier d'installation** (passé en paramètre), ni d'un fichier illisible comme
    raccourci, d'un lien ou d'un dossier ; et une cible hors de ce dossier n'est jamais écrite.
    La comparaison est pure et essayée partout (`points_into`, `same_path` : lettre de lecteur
    exigée, `.` et `..` refusés, casse ASCII seule ignorée, jamais la racine d'un lecteur :
    l'erreur possible est un « non » de trop) ; le nom aussi (`name_is_allowed`, d'après
    « Naming Files, Paths, and Namespaces »). Un raccourci n'est jamais « résolu » (`Resolve`
    pourrait chercher ailleurs et ouvrir une fenêtre). COM est initialisé et rendu sur le
    thread appelant le temps de l'opération (`COINIT_APARTMENTTHREADED`, `S_OK` et `S_FALSE`
    rendus ; `RPC_E_CHANGED_MODE`, COM déjà là dans un autre modèle, utilisé tel quel et pas
    rendu : **supposé** que `ShellLink` y marche aussi) ;
  - lancer un programme sans console (`start_detached`) : chemin absolu, `DETACHED_PROCESS`,
    entrée et sorties nulles, dossier de travail celui du programme, sans attendre sa fin
    (sous Windows, rien à relever : pas de thread comme `launch::start_program` sur macOS).
  Pas documentés non plus, et vérifiés dans la CI par l'essai d'aller-retour du raccourci : que
  `GetPath` sans drapeau rend la cible et le dossier tels qu'ils ont été écrits, et que `Save`
  accepte un nom sans `.lnk`. Rien n'est écrit au journal ici. Ses essais Windows
  (raccourci écrit, relu, remplacé, retiré ; refus d'un raccourci étranger, d'un fichier qui
  n'en est pas un, d'un dossier ; programme d'essai en cours d'utilisation ; fichier libre,
  ouvert, absent, dossier ; dossiers connus ; `cmd.exe` lancé sans console, qui écrit un
  fichier et s'arrête) travaillent dans un dossier temporaire, jamais dans le vrai menu
  Démarrer ni le vrai dossier des programmes. Écrit et compilé depuis un Mac (Clippy croisé) le
  9 décembre 2026, et **passé dans la CI le même jour, sur son runner Windows** (ses douze
  essais, dont les huit qui touchent au système). **Jamais exécuté sur un vrai PC.** Reste
  supposé : `ShellLink` depuis un thread où COM est d'un autre modèle, et qu'un programme qui
  tourne se laisse renommer.
  Et, pour le programme `capri-setup` (écrits le 10 décembre 2026, **compilés par le Clippy
  croisé, puis passés dans la CI le 11 décembre 2026, sur son runner Windows**) :
  `rename_no_replace` (`MoveFileExW` sans drapeau :
  rien n'est jamais remplacé ; que cela vaille pour un fichier n'est dit qu'en creux par sa page,
  vérifié par l'essai `renaming_never_replaces_anything`) ; `lock_instance` et `InstanceLock` (un
  mutex `Local\<nom>` créé sans propriété ni héritage, `ERROR_ALREADY_EXISTS` vaut « pris », et
  `ERROR_ACCESS_DENIED` aussi (le nom tenu par un installeur lancé élevé) ; la
  page de `CreateMutexW` prévient qu'un autre programme de la session peut prendre le nom avant
  nous : l'installeur refuse alors sans rien toucher) ; `watch_interrupts`, `interrupted`,
  `interruptions` (le gestionnaire, `on_control`, ne touche qu'à deux atomiques et rend `TRUE`
  pour Ctrl+C et Ctrl+Pause seulement ; l'essai l'appelle directement, jamais
  `GenerateConsoleCtrlEvent`) ; et `console::is_alone` (`GetConsoleProcessList`, sans rien
  changer). Ailleurs : `SetupError::Unavailable`, `None` pour `is_alone`.
- `capri-app` : assemble le tout. Pas d'appel système direct ici (sauf menus via `tray-icon`).
  La fenêtre passe toujours par `capri_platform::Overlay`, jamais par `winit::window::Window`.
  Les clés passent par `keys` (le trait `KeyStore` : le trousseau du système, ou un trousseau en
  mémoire pour les tests) ; les commandes `capri chat` par la structure `Cli` de `brain_setup`,
  qui reçoit son dossier, son trousseau, sa saisie et sa sortie : c'est ce qui les rend testables.
  `settings_look` donne à la fenêtre de réglages son portrait et sa couleur (`dress`) : la
  couleur, `ACCENT`, est `capri_core::intro::glitch::VIOLET` ; le portrait, un recadrage carré
  (`crop`, `STAND_SQUARE`, centré sur `stand::EYES`) du premier dessin de son clignement debout
  (`stand/idle_blink.png`, yeux ouverts), sinon de `capri-cutout.png` (`CUTOUT_SQUARE`), sinon
  rien ; lu à l'ouverture de la fenêtre, jamais retourné, modifié, généré ni écrit, et aucune
  image de plus dans la liste. `settings_shots` (version de débogage) est `capri settings shots
  <dossier>` : la vraie fenêtre, jamais montrée, nourrie par le vrai modèle de faux réglages et de
  faux résultats (aucun fichier lu hors ses images, aucun trousseau, aucun réseau, rien au
  journal), chaque état rendu en clair et en sombre (`<état>-clair.png`, `-sombre.png`, et
  `<état>-fin-…` défilé jusqu'en bas quand la page dépasse). **Jamais dans le dépôt** : ces
  images montrent son portrait ; un dossier de destination dont le chemin résolu (liens compris,
  le plus proche parent qui existe pour un dossier à créer) est sous la racine du dépôt connue à
  la compilation est refusé, avec une phrase, sans rien écrire (`outside_repository`, essayé ; de
  même pour `CAPRI_SETTINGS_SHOTS`). **À relancer après tout changement de
  ce qui se voit dans la fenêtre de réglages**, et regarder les images :
  `CAPRI_ASSETS=… cargo run -p capri-app -- settings shots <dossier>`.
  `settings_view` relie le modèle des réglages à la fenêtre et exécute ses effets avec les
  fonctions de la ligne de commande (`brain_setup::load`, `save`, `list_models`, `talk`,
  `keys::store`, `keys::forget`, `voice_setup`, `hook_setup::install`, `uninstall`,
  `load_mirror`, `save_mirror`, `style_setup`) : la fenêtre et `capri chat` / `capri voice` /
  `capri hook` restent d'accord parce qu'elles passent par le même code. Trousseau et réseau sur
  un thread à part, résultats relevés à chaque pas de la boucle. `style_setup` écrit le style de
  sortie dans `output-styles/` du dossier de Claude Code ; `claude::Feed` reçoit la ligne du
  miroir, que `banner_view` fait dire par `chat::Chat::relay` quand Capri est libre. Le même
  `Feed` retient ce que Claude Code fait d'elle (`claude::Signals` : une commande a échoué, un
  tour a fini, il l'appelle, une session attend encore), que la boucle relève à chaque pas
  (`BannerView::take_signals`) et que `claude::react` exécute dans cet ordre : l'erreur
  (`Look::jolt`), la fin de tour (`cheer`), l'appel (`Look::stir`, puis les `Calls` rendus pour
  `RoamView::step`). Tant qu'elle n'est pas là (`BannerView::listen_only`,
  `Feed::forget_signals`), l'erreur et la fin de tour sont oubliées ; l'appel n'est gardé que
  pendant un trajet à elle, jamais cachée (elle ne vient pas en réapparaissant).
  Sa taille est retenue par `size_setup` (`size.json` du dossier de Capri, rien d'autre) et
  appliquée par `Running::resize` (menus « Taille », et `OverlayEvent::Zoom` : la molette sur elle
  avec `capri_platform::ZOOM_MODIFIER` tenue, ⌥ sur macOS, Ctrl sous Windows).
  `voice_setup::delivery` fait la description de la voix pour la conversation, « Écouter » et
  `capri voice test` ; un changement fait dans la fenêtre est relu par `Chat::refresh_voice` dès
  la phrase suivante. `voice_rehearsal` (version de débogage seulement) est `capri voice
  rehearse` : la vraie voix, avec et sans effets, exercée sans un bruit (ordre, fin, pause, arrêt,
  repli sur quatre pannes simulées, rendu hors ligne de chaque préréglage).
  `perch_view` lit la liste des fenêtres quand elle sert et fait faire à Capri ce que décide
  `capri_core::perch` ; `perch_setup` lit et écrit `perch.json` (la case « S'asseoir sur les
  fenêtres » de son menu). `perch_rehearsal` (version de débogage seulement) est `capri perch
  rehearse` : la vraie liste, lue et triée sans rien afficher, qui n'imprime que des nombres.
  `roam_view` lui donne de quoi vivre sa vie (`capri_core::roam` décide) : la liste des fenêtres
  par `perch_view`, l'overlay, le curseur, une graine prise à l'horloge du système au lancement ;
  il écrit au journal ce qu'elle décide, en nombres, et rend la phrase qu'elle dit quand on lui
  demande de changer de place et qu'elle ne le peut pas. Il lui passe aussi ce que Claude Code
  dit d'elle (`RoamView::step(…, calls, …)`, derrière un `&mut dyn World` que les essais
  remplacent), et son journal dit ce qu'elle fait d'un appel (« Claude Code attend : elle vient
  près du curseur », « … elle est déjà près du curseur, elle y reste », et, depuis le 7
  décembre 2026, ses autres réponses aussi, pour qu'on sache ce qui la retient : « … on se
  parle », « … pas de place à côté du curseur » ; « … attend depuis cinq minutes : elle
  reprend sa vie » ; et, depuis le 8 décembre 2026, un appel gardé faute d'être là, puis oublié
  sans réponse, une ligne par appel : « Claude Code attendait : l'appel est resté sans réponse,
  gardé … s parce qu'elle n'était pas là … » ; et, depuis le lot 16, « Claude Code attend
  encore : elle rejoint le curseur » quand elle le suit, et chaque réponse à un appel une fois
  par attente au plus, sauf « elle vient » (`RoamView::first_answer`, la mémoire remise à zéro
  quand plus aucune session n'attend) ; tout au niveau `info`), rien de l'événement. Au niveau
  `debug` seulement, où en est sa venue chaque fois que cela change (`roam_view::Beside`,
  `RoamView::trace` : « près du curseur : elle attend avec lui, Claude Code attend, le curseur
  loin d'elle, ce qui la retient : rien »), pour savoir pourquoi elle ne rejoint pas le
  curseur : **jamais une position** (du curseur, seulement près d'elle, loin d'elle, hors de
  son écran ou inconnu ; un essai vérifie qu'aucun chiffre n'y est écrit). Et
  sa vie retenue par la même raison, sans interruption, depuis `roam::HELD_LONG` (une minute)
  alors qu'elle serait partie, une ligne par épisode (« sa vie est retenue depuis 60 s : … », où,
  faute d'être là, l'état exact à cet instant, `Look::absence` ;
  pas pour la musique, son repos ni son attente près du curseur, longs en temps normal et déjà
  dits, ni pour le curseur sur elle pendant l'un d'eux ; cachée, aucun pas) : `roam::Note`,
  relevées par `Roamer::take_notes`. Une commande ratée qu'elle n'encaisse pas le dit aussi,
  avec la raison prise dans les états de son dessin (`Look::unjolted` ; « une commande a
  échoué : elle n'encaisse pas (…) », par `claude::react`, ou par `BannerView::listen_only`
  quand elle n'est pas là : un seul état, `Look::absence`, « elle apparaît », « elle est en
  chemin », « elle s'efface pour une intro », « une intro se joue », le film du lancement
  compris, que l'app lui dit ; **rien quand elle est cachée**, un état ordinaire qui peut durer
  des heures ; **ni pour « elle vient d'en encaisser une »**, le cas ordinaire, que la ligne
  « elle encaisse » moins de dix secondes plus haut dit déjà ; **et une raison de refus ne
  s'écrit que si elle diffère de la dernière écrite** : Claude Code compte comme erreur une
  commande qui sort en erreur sans gravité, et le journal est borné. Une seule mémoire,
  `claude::Refusals`, tenue par `BannerView` et partagée par `react` et `listen_only` ; quand
  elle encaisse, elle est remise à zéro, et la même raison se réécrit à la fois suivante).
  Quand elle guette, `figure` traduit sa
  pose penchée en calques inclinés et coupés, `perch_view` suit son côté (`Watch::flank`), et le
  journal ne dit que le côté, gauche ou droit, et des nombres. `roam_setup` lit et écrit `roam.json`
  (la case « Vivre sa vie » de son menu, cochée par défaut ; la ligne « Changer de place » la
  fait partir sur un geste, case cochée ou non). `shyness_setup` lit et écrit `shyness.json`
  (sa timidité, `{ "shyness": "farouche" }` ; sans fichier ni champ, « Normale » ; un niveau
  inconnu est refusé, et l'app la garde « Normale » en le disant au journal) : lu au lancement
  sur tous les systèmes, écrit par la seule fenêtre de réglages (`Effect::SaveShyness`), qui le
  fait valoir aussitôt (`settings_view::Change::Shyness`, `RoamView::set_shyness`). Sous
  Windows, sans fenêtre de réglages, rien ne l'écrit : elle y est « Normale ».
  `intro_view` joue le film de l'intro (`capri_core::intro` en donne la feuille et le glitch,
  que `film_layers` traduit en calques : au plus 39, par `glitch_layers` et `Part`, qui servent
  aussi à `figure::with_glitch` pour sa téléportation et pour le glitch d'une erreur, posé sur
  ses calques du moment, coupe au bord comprise ; les entrées passent par `look`) : un thread
  « capri-intro »
  décode une image à la fois, à la demande (`assets::intro`, qui ne lit d'abord que les en-têtes),
  la boucle la peint sur une seule toile de la carte graphique et ne bloque jamais sur un
  décodage (une image en retard : le dessin précédent est tenu) ; l'intro finie ou coupée, le
  thread s'arrête et tout est lâché. `intro_setup` lit et écrit `intro.json` (la case « Intro au
  démarrage », cochée par défaut, et le nom de la dernière entrée jouée ; un nom ancien ou
  inconnu vaut « aucune » ; jamais écrit pendant un essai, ni au lancement s'il est illisible) et
  dit si un essai est en cours (`testing`). La ligne « Voir une intro » de ses menus rejoue le
  film puis l'entrée suivante, tout de suite, sans bonjour. Son bonjour
  (`capri_chat::greeting`, des phrases écrites par nous, tirées avec la graine de sa vie ; et
  `Hello`, qui dit s'il est attendu, en attente ou passé : attendu dès que l'intro commence,
  oublié si on lui parle, la fait taire, repart de zéro ou la cache, pendant l'intro comme après)
  se dit par `Chat::greet`, le chemin de la ligne du miroir.
  `on_demand` charge **à la demande** un jeu de planches (générique : un trait `Kind`,
  `OnDemand`) : un thread « capri-repos » lit, décode, serre en grille et prémultiplie, par un
  canal d'une place que la boucle ne fait que consulter (le thread attend que chaque grille ait
  été confiée et lâchée avant de lire la planche suivante : jamais deux blocs de cette taille à
  la fois, **tous jeux confondus** depuis le lot 7 : un verrou commun, `LOADING`, que seul un
  thread de chargement prend, jamais la boucle ; limite connue : un décodage bloqué bloquerait
  aussi les autres chargements). Un jeu a un côté (`OnDemand::sided` ; `ready`, pour sa pose
  assise ordinaire, confiée au lancement puis lâchable), et seul un fichier `_flipped` est
  retourné à ce moment-là ; les planches sont confiées à la carte
  graphique quand elles sont prêtes, et rendues `KEEP` (60 s) après qu'elle n'en veut plus, puis
  `settle`. Une panne (fichier disparu, illisible, mauvaise taille, refus de la carte graphique)
  lâche tout, le dit au journal, et elle s'en passe jusqu'au prochain lancement. `assets::rest`
  ne vérifie au lancement que les en-têtes de ses planches de repos ; `Figure::offer_rests` et
  `sync_rests` les relient à son dessin ; `PerchView::room_to_lie` dit s'il y a la place pour
  elle allongée, d'après la liste des fenêtres déjà lue, sans lecture de plus.
  `figure` confie ses images à la carte graphique (les planches lues par `assets`, puis lâchées),
  fait les masques de clic, et traduit ce que décide `capri_core::look` en dessins pour le rendu
  (`draw_layers` ; `turning` fait de son élan un seul `Turn` pour tous ses calques, ce qu'un
  essai ordinaire vérifie sans carte graphique) ; `main` donne à son corps ses silhouettes
  (`Capri::set_build`, d'après `Look::build`). L'essai ignoré
  `every_drawing_that_can_lean_holds_in_its_silhouette` de `assets.rs` vérifie sur les vraies
  planches que chaque dessin qui peut pencher tient dans sa silhouette (à relancer après tout
  changement de ses silhouettes ou de ses planches :
  `CAPRI_ASSETS=… cargo test -p capri-app every_drawing_that_can_lean -- --ignored`) ;
  `portraits` (essais ignorés) rend de vraies images de chaque pose par ce même code, pour les
  regarder : à relancer après tout changement de ce qui se voit,
  `CAPRI_PORTRAITS_DIR=… cargo test --release -p capri-app portraits -- --ignored` (les essais
  qui pèsent la mémoire du processus y prennent un verrou et tournent seuls).
  `music_view` tient l'abonnement aux annonces tant que la case est cochée (dès le lancement,
  assise ou non ; sur le thread principal, aucun thread à elle), vérifie qu'un lecteur cru en
  lecture tourne encore et dit si elle se balance ; `music_setup` lit et écrit `music.json` (la
  case « Se balancer sur la musique » de son menu). `music_rehearsal` (version de débogage
  seulement) est `capri music rehearse` (une annonce d'essai, postée par un autre processus,
  `capri music announce`, reçue et son état lu) et `CAPRI_MUSIC_REHEARSAL=1` au lancement de la
  vraie app (reçue alors que l'app n'est pas active, et livraison suspendue à la main), lancés
  par le test ignoré `musique_sans_titre`.
  `login_setup` tient la case « Se lancer à l'ouverture de session » (l'état lu dans le système
  par `capri_platform::login::status`, aucun fichier de réglages à part ; la réparation au
  lancement par `capri_core::login::repair` ; la bascule, qui n'inscrit que l'app d'où elle
  tourne, `this_app`, jamais un binaire nu ; le dossier, `agents_dir` et `checked_at_launch`,
  d'après `capri_claude::places::login_agents` : le vrai, ou le dossier d'essai que donne
  `CAPRI_CONFIG_DIR`, que la case reflète alors). `ollama_view` veille sur Ollama au lancement, case
  cochée, sur un thread « capri-ollama » (le cerveau lu là, `startup::plan`, `capri_net::knock`,
  `capri_platform::launch`), derrière un trait `Machine` que les essais remplacent par une fausse
  machine à l'horloge factice ; ce qu'elle en dit est relevé par la boucle (`App::handle_ollama`).
  `journal` installe son journal : `start`, appelé par `main` pour l'app à fenêtre seulement (ses
  commandes de terminal sont servies avant et n'écrivent aucun fichier ; l'essai
  `journal_des_commandes` les lance pour de vrai) ; `NoWireLog`, qui enveloppe deux journaux
  d'`env_logger` réglés par le même `RUST_LOG`, la sortie d'erreur (inchangée) et le fichier
  (`LogFile`, sans couleurs) ; `show`, ce que fait « Montrer le journal » de ses menus (le
  fichier montré par `capri_platform::launch::reveal` s'il est là, sinon une phrase pour le
  bandeau) ; `fatal`, l'erreur rendue qui arrête l'app à fenêtre (`main` : `windowed`), écrite
  au niveau `error` avec toutes ses causes, puis le code de sortie 1 ; `RUST_LOG` fermé au niveau
  `error`, sur la sortie d'erreur seulement, comme avant (`Error: {err:?}`) (essayé sans écran,
  et sur macOS le 9 décembre 2026 avec un dossier d'images vide, `RUST_LOG=info` et `off`) ; et
  `watch_panics`, le crochet de panique de l'app à fenêtre seulement, posé après `start` : au
  niveau `error`, l'emplacement de la panique et le nom du fil, **jamais son message**
  (arbitraire), puis le crochet d'avant. Il n'attend jamais le verrou du fichier : rien si ce fil
  y écrit (`WRITING`, posé par `LogFile::write`, rendu même sur une panique) ou s'il écrit déjà
  une panique (`IN_HOOK`). Limite : une panique pendant l'écriture du fichier empoisonnerait le
  verrou d'`env_logger`, dont chaque ligne suivante paniquerait ; `LogFile` ne panique jamais.
  `update_setup` tient la case « Chercher les mises à jour » (`update.json`, cochée sans
  fichier, décochée s'il est illisible), ce qui tourne ici (`installed` : la version du
  `Cargo.toml`, `tools/macos/bundle-format` lu par `include_str!`, `capri_chat::update::TARGET`),
  où regarder (`source` : `CAPRI_CONFIG_DIR` ou une des `REHEARSALS`, nulle part ;
  `CAPRI_UPDATE_URL` en version de débogage seulement) et `capri update check`. `update_view`
  regarde sur un thread « capri-maj », derrière un trait `Line` que les essais remplacent par un
  faux monde à l'horloge factice ; la lâcher l'arrête, et rien ne l'attend en quittant. Ce
  qu'elle trouve est relevé par la boucle (`App::handle_updates`) : dit une fois au-dessus de sa
  tête par `BannerView::announce` (un message de l'app qui attend qu'elle soit visible et libre),
  et rappelé par une ligne glissée sous la case, dans ses deux menus (`update_view::Found` : le
  verdict et le manifeste dont il vient). Sur macOS, cette ligne est le geste qui installe
  (« Installer la version … »), puis celui qui redémarre (« Redémarrer pour passer à la … ») ;
  ailleurs, ou pour une version qui ne s'installe pas depuis l'app, « Version … disponible », qui
  dit pourquoi. `install_view` exécute ce qu'ordonne `capri_chat::update::install::Installation`
  (`App::choose_update`, `App::handle_install`, `App::exiting` qui abandonne tout en quittant).
  `update_install` (macOS seulement) : la préparation sur un thread « capri-installe »
  (`Preparation` ; `prepare`, derrière un trait `Workshop` que les essais remplacent : le dossier
  caché `Staging` en `0700`, sa marque verrouillée par `File::try_lock`, les fichiers créés par
  `create_new`, les dossiers par `create_dir` sans jamais recréer un parent retiré,
  `Contents/Resources` de l'installée recopié octet par octet, fichiers et dossiers seulement),
  l'arrêt borné (`Preparation::stop`, `STOP_WAIT`), les restes au lancement
  (`clear_leftovers`, appelé par `main` pour l'app à fenêtre), et le relais (`start_relay`,
  `complete_relay`, `HANDOVER_WAIT`). `update_finish` : `capri update finish` (le programme de fin)
  et, en version de débogage, `capri update rehearse`.
- `tools/` : `fetch-assets.sh` (et `.ps1`), qui télécharge les images et vérifie leurs
  empreintes ; `bundle-macos.sh`, qui fabrique `target/Capri.app` : les deux binaires, l'`Info.plist`
  (`tools/macos/Info.plist`), les images que lit le code et seulement elles (sa liste `IMAGES`, prise
  dans `assets/` ou dans le dossier de `CAPRI_ASSETS` ; l'essai
  `the_app_bundle_carries_exactly_the_images_the_code_reads` de `assets.rs` vérifie qu'elle suit
  `assets::SPRITE`, `capri_core::sheets`, `sheets::stand`, `sheets::life`, `sheets::lie` et
  `capri_core::intro` ;
  une liste qui change change aussi le numéro de `tools/macos/bundle-format`, sauf tant
  qu'aucune version n'a été publiée à ce numéro **et qu'aucune app installée ne l'attend** :
  2 depuis ses planches de vie (les images de l'intro s'y sont ajoutées sans le changer), **3
  depuis ses 17 planches retournées**, parce qu'une app de format 2 avec 49 images est
  installée chez l'utilisateur depuis le 25 novembre 2026 : une mise à jour par le menu y
  aurait gardé les anciennes images, et elle ne se serait jamais tournée, sans rien dire
  (`update_setup` garde la liste de chaque format : 49 images pour le 2, 66 pour le 3) ; une version d'un autre numéro ne s'installe pas depuis
  l'app : il faut `tools/install-macos.sh`)
  dans `Contents/Resources/assets/`, et
  `CREDITS.md` dans `Contents/Resources/`, et son icône `Contents/Resources/Capri.icns` (nommée par
  `CFBundleIconFile`), fabriquée sur place à partir de `capri-face.png` du même dossier d'images
  (`sips` puis `iconutil`, de 16 à 256 px : l'image mesure 256 px, jamais agrandie ; fichiers de
  travail dans un dossier temporaire retiré à la sortie). Cette image n'est **pas** dans `IMAGES`
  (le code ne la lit pas) : sans elle, l'app est fabriquée sans icône, avec une ligne qui le dit
  (l'essai `the_app_icon_is_named_alike…` vérifie que l'`Info.plist` et le script nomment le même
  fichier). Signée **après** la copie des ressources et la fabrication de l'icône, que la
  signature scelle : par `CAPRI_SIGN_IDENTITY` si elle est posée (un nom ou une empreinte, ou `-`
  pour « ad hoc »), sinon par la seule identité « Developer ID Application » valide du trousseau
  (`security find-identity -v -p codesigning`, dont il ne lit que les noms ; plusieurs : il
  s'arrête avant de compiler), sinon « ad hoc ». Toujours `--timestamp=none`, le second programme
  d'abord ; une signature qui échoue retire l'app à moitié faite (l'essai
  `signing_the_app_bundle_never_leaves_the_machine` vérifie l'horodatage refusé et l'absence
  d'outil de notarisation dans les deux scripts). Il ne télécharge rien : sans les images, il
  s'arrête et dit quoi lancer.
  L'app cherche ses images dans cet ordre (`assets::candidates`, essayé) : `CAPRI_ASSETS`, à côté de
  l'exécutable, `Contents/Resources/assets` de son app, puis le dépôt.
  `install-macos.sh [--no-hook] [dossier]` l'installe (par défaut dans `/Applications`) : refus si
  une Capri tourne depuis `target/Capri.app` ou depuis la destination (regardé avant de fabriquer,
  puis avant de mettre en place ; `pgrep`, `lsof`, `ps`, rien d'autre), `bundle-macos.sh`, copie
  complète sous un nom caché à côté et signature vérifiée, puis renommage (une installation
  précédente, seulement si c'est une Capri, mise de côté puis retirée, ou remise en place en cas
  d'échec ; `touch` de l'app installée ensuite, pour que le Finder relise son icône), le hook de
  Claude Code qui suit s'il était branché (`capri hook install
  --if-plugged` de l'app installée : `hook_setup::follow`, `capri_claude::settings::follow`), puis
  `target/Capri.app` retirée, pour que l'agent d'ouverture de session se répare au lancement suivant
  (`login_setup::at_launch`, `capri_core::login::repair` : l'app inscrite n'existe plus).

## La fenêtre de réglages : ajouter une rubrique

Le modèle (`capri_chat::settings`) est pur et testé sans écran : à partir des réglages lus, des
`FormEvent` de l'utilisateur et des `Outcome` des opérations lancées, il produit le `Form` à
afficher et des `Effect` à exécuter. Chaque entrée de la barre latérale est une rubrique, qui
implémente le trait `Rubric` (`brain.rs` : « Cerveau », `voice.rs` : « Voix », `claude.rs` :
« Claude Code », `shyness.rs` : « Timidité », sa seule liste et une légende qui dit le niveau
choisi, courte exprès : l'utilisateur trouvait l'ancien panneau trop bavard).

Pour en ajouter une :

1. un module pur dans `crates/capri-chat/src/settings/` qui implémente `Rubric` : son
   identifiant (qui commence celui de chacune de ses lignes et de ses cartes : `micro.status`,
   `micro.card.ecoute`), son titre, son icône (`icon`, un `capri_core::form::Icon` ; un nouveau
   symbole s'ajoute à l'énumération et à sa traduction dans `macos/settings_window.rs`), sa
   pastille d'état (`badge`, d'après ce qu'elle sait déjà ; `None` par défaut), ses lignes rangées
   en cartes (`cards` ; `rows`, toutes cartes confondues, en découle), son bouton principal par
   carte s'il en a un (`Button::primary`), ce qu'elle relit à l'ouverture (`open`), ce qu'elle
   fait d'un événement et d'un résultat ; les règles et les textes vivent là, avec ses tests, et
   réutilisent les phrases et les règles de la ligne de commande plutôt que de les réécrire.
   Pour la présentation : une ligne sans libellé faite d'une note, d'un texte ou de boutons se pose
   sous la ligne d'avant, comme son commentaire ; une explication est un `Control::Text` ou une
   note discrète (`Tone::Quiet`), une légende ;
2. son inscription dans `Settings::new` ;
3. seulement si elle demande au système quelque chose qu'aucun `Effect` ne sait faire : la
   variante d'`Effect` et son `Outcome`, et leur exécution dans `capri-app/src/settings_view.rs`
   (`Effects::run`), en passant par les mêmes fonctions que la commande correspondante.

La fenêtre (`capri-platform`) n'a pas à changer tant que les contrôles de `capri_core::form`
suffisent. Pour la regarder : `capri settings shots <dossier>` (voir `settings_shots`), en y
ajoutant un état de la nouvelle rubrique. Pour vérifier qu'elle s'ouvre sans planter, en version
de débogage :
`CAPRI_SETTINGS_REHEARSAL=1` (avec `CAPRI_CONFIG_DIR`, `CAPRI_KEYCHAIN_SERVICE` et `CAPRI_SOCKET`
d'essai) l'ouvre au lancement, y choisit chaque fournisseur, range et retire une clé factice par
le vrai champ secret, et quitte ; le journal dit ce qu'elle affiche, jamais la clé. Avec aussi
`CLAUDE_CONFIG_DIR` d'essai (et seulement alors), elle installe et retire le style, branche et
débranche Claude Code par les boutons de la vraie fenêtre, puis coche et décoche le miroir.
Avec `CAPRI_SETTINGS_SHOTS=<dossier>` en plus, elle rend aussi, à sa première étape, chaque
rubrique de la fenêtre à l'écran (clé, donc dans les couleurs d'une fenêtre active), en clair et
en sombre (`<rubrique>-clair.png`, `-sombre.png`), jamais dans le dépôt (refusé comme pour
`capri settings shots`), sans rien écrire au journal (la fenêtre
à l'écran peut passer un instant en clair ou en sombre).

Toute répétition de la vraie app (celle-ci, `CAPRI_PERCH_REHEARSAL`, `CAPRI_MUSIC_REHEARSAL`)
pose les quatre lieux d'essai : `CAPRI_CONFIG_DIR` (ses réglages, son journal, et son dossier
d'ouverture de session, `<CAPRI_CONFIG_DIR>/LaunchAgents` : rien n'est lu ni écrit dans le vrai
`~/Library/LaunchAgents` ; vide, la case est décochée et Ollama n'est pas veillé),
`CAPRI_KEYCHAIN_SERVICE`, `CAPRI_SOCKET` et `CLAUDE_CONFIG_DIR` (sans elle, elle lit le vrai
`~/.claude/settings.json`). Ce qu'elle touche encore hors de ces lieux : le système (la liste des
fenêtres, les annonces des vrais lecteurs si la musique est permise, ses raccourcis globaux, son
icône dans la barre des menus), ses images (`CAPRI_ASSETS`), et, dans la fenêtre de réglages,
la liste des modèles qu'elle demande d'elle-même à un serveur de cette machine.

Pendant une répétition (`update_setup::REHEARSALS`), elle ne change jamais de place d'elle-même
(`roam_setup::rehearsing`) : cela fausserait ce que la répétition mesure ; avec `CAPRI_CONFIG_DIR`
seule, elle vit sa vie. Pendant une répétition, ou dès que `CAPRI_CONFIG_DIR` est posée, ni intro
ni bonjour (`intro_setup::testing`) : les essais qui lancent `capri` ne sont ni rallongés ni
faussés. Une répétition se reconnaît à sa variable **posée, vide ou non**, comme elle démarre :
la règle est écrite une fois (`update_setup::rehearsing`) et reprise par `roam_setup` et
`intro_setup` ; une variable vide ne doit jamais laisser une répétition regarder GitHub.

Pendant une répétition (ou avec `CAPRI_CONFIG_DIR`), elle ne regarde jamais les versions : ni
l'app, ni `capri update check`. Une nouvelle répétition de la vraie app s'inscrit dans
`update_setup::REHEARSALS` (l'essai `every_rehearsal_the_app_reads_is_known_here` le vérifie), et
tout essai qui lance `capri` pose `CAPRI_CONFIG_DIR` (`every_test_that_launches_capri_sets_a_test_folder`).
Pour répéter la vérification : `CAPRI_UPDATE_URL=http://127.0.0.1:<port>/…` (version de débogage),
un faux serveur de cette machine et rien d'autre, regardé 3 s après le lancement
(`CAPRI_ASSETS=… cargo test -p capri-app --test mises_a_jour -- --ignored`).
Pour répéter l'installation : `capri update rehearse` (version de débogage, macOS), lancé depuis
une `Capri.app`, avec `CAPRI_CONFIG_DIR` et un `CAPRI_UPDATE_URL` de la forme de GitHub
(`http://127.0.0.1:<port>/…/releases/latest/download/latest.json` : ses fichiers sont cherchés sous
`…/releases/download/v<version>/`), refusé sans eux. L'essai ignoré
`cargo test -p capri-app --test mise_a_jour_installee -- --ignored --test-threads=1` le lance
depuis une petite `Capri.app` d'essai d'un dossier temporaire, signée « ad hoc » par le vrai
`codesign` (le vrai `capri` de débogage, un faux second programme, de fausses ressources), contre
un faux serveur qui redirige comme GitHub vers des adresses « signées » : l'app refaite, signée,
mise en place par le programme de fin, vérifiée ; et un fichier abîmé, qui n'installe rien. Il ne
relance pas l'app (avec `CAPRI_CONFIG_DIR`, le programme de fin saute la relance) et n'écrit ni
dans `/Applications`, ni dans `~/Library`, ni dans `~/.claude`. À relancer après tout changement
de l'installation. La signature par une identité s'y essaie à part, à la main, et **seulement
après l'avoir dit à l'utilisateur** : `CAPRI_SIGN_IDENTITY=<nom ou empreinte>` devant la commande
signe la petite app d'essai avec elle (la nouvelle doit alors l'être aussi, et son nom n'être
écrit nulle part), et macOS peut afficher sur son écran une fenêtre du trousseau qui demande
d'autoriser `codesign` (c'est arrivé le 23 novembre 2026).

## Vérifier avant de dire « c'est fait »

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings
cargo clippy --release --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --release --workspace
```

Les deux en version optimisée parce que du code n'existe qu'en version de débogage
(`debug_assertions`) : le 12 novembre 2026, deux défauts n'apparaissaient qu'ainsi (`1272f8a` :
un essai qui appelait une fonction de débogage seulement, et un `return` que clippy refuse
quand le bloc de débogage qui le suit disparaît).

**La CI compile avec la dernière version stable de Rust** (`dtolnay/rust-toolchain@stable`),
pas avec celle de cette machine : un Clippy local plus ancien ne voit pas tout. Le 7 décembre
2026, l'étape Clippy échouait sur les trois systèmes pour une boucle d'essai du lot 12
(`needless_range_loop`, relevée par la 1.100.1 et pas par la 1.99.1 qu'avait alors cette
machine, passée en 1.100.1 le 8 décembre), alors que les quatre Clippy locaux passaient. Avant
de pousser ce qui sera publié : `rustup check` ; si la version stable est plus récente que
celle d'ici, refaire Clippy et les essais avec elle (sans toucher au
rustup de l'utilisateur sans son accord : une copie à part suffit,
`RUSTUP_HOME=<dossier> rustup toolchain install <version> --profile minimal --component clippy`
avec les deux cibles croisées, puis son dossier `bin` en tête du `PATH` et un `CARGO_TARGET_DIR`
à part). Et ne poser un tag de version que sur un commit dont la CI est verte.

Les essais tournent aussi sous Windows, dans la CI : un essai ne suppose pas des chemins à la
façon d'Unix. Les deux cas rencontrés (`6f8b876`) :
- un chemin assemblé par `join` et comparé comme du texte (sous Windows, `join` met `\`) :
  comparer des chemins, pas du texte ; et `is_absolute`, qui y exige une lettre de lecteur, sur
  un chemin écrit à la façon d'Unix : `has_root` ;
- un vrai dossier temporaire, dont le chemin porte une lettre de lecteur sous Windows, donné à du
  code qui exige à raison un chemin d'Unix (le texte de l'agent de lancement) : l'essai est
  réservé à Unix (`#[cfg(unix)]`), et le refus est essayé à part, avec des chemins écrits.

Le code Windows ne se teste pas depuis un Mac : la CI GitHub Actions le compile et le teste.
Les deux clippy croisés tiennent parce qu'aucune dépendance ne compile de C (sous Linux,
wayland-backend tire `cc`, mais ne s'en sert qu'avec sa fonction `log`, qui n'est pas active) :
pas de rustls (son fournisseur par défaut dans ureq, ring, compile du C, et son script de
construction échoue vers Windows depuis un Mac), pas d'OpenSSL. Ne pas en ajouter sans revérifier
les trois. **Le runtime C de Microsoft est lié dans les programmes Windows**
(`.cargo/config.toml` : `+crt-static` pour `x86_64-pc-windows-msvc` seulement, d'après « Static
and dynamic C runtimes » de la référence de Rust) : sans lui, ils demanderaient
`VCRUNTIME140.dll`, absent d'un Windows neuf. Sans `--target`, sur la CI Windows, scripts de
construction et macros procédurales le reçoivent aussi (documentation de Cargo) : sans
conséquence tant qu'aucune dépendance ne compile de C (un tel code devrait l'être en `/MT`).
`RUSTFLAGS` ou `CARGO_ENCODED_RUSTFLAGS`, posées, **remplaceraient** ce réglage : ni la CI ni la
publication n'en posent (ni `dtolnay/rust-toolchain`, ni `Swatinem/rust-cache`, d'après leur
documentation). La CI et la publication vérifient les `.exe` sur leur runner Windows après
`cargo build --release` : `tools/windows/no-vcruntime.ps1` (`DUMPBIN /DEPENDENTS`, trouvé par
`vswhere` à sa place documentée ; Visual Studio 2022 et ses outils MSVC sont sur les runners,
d'après leur README) refuse toute DLL `vcruntime*` ou `msvcp*`. Écrit le 9 décembre 2026, et
passé dans la CI le même jour, sur son runner Windows : les deux `.exe` n'importent que des DLL
du système (pour `capri.exe`, vingt, dont aucune `vcruntime*`, `msvcp*` ni `api-ms-win-crt-*`).
Pas essayé sur un Windows neuf. La CI y vérifie aussi `capri-setup.exe` (le script prend une
liste de programmes), affiche la taille de chacun en octets, et une étape à part vérifie le
manifeste `asInvoker` de `target/release/capri-setup.exe` : ajoutés le 10 décembre 2026, passés
dans la CI le 11 décembre 2026 (tailles de la version optimisée : 13 717 504, 569 344 et
1 325 056 octets). La publication fait les mêmes deux vérifications sur les trois programmes
(écrit le 11 décembre 2026, passé avec la 0.3.1). Un décodeur WebP en Rust pur (la fonction
`webp` du crate `image`) a servi
quelques heures à l'intro du coucou, puis a été retiré avec elle le 24 novembre 2026 : le crate
`image` ne décode que du PNG.
Tout comportement visible (transparence, clics, animation) se vérifie à la main : dire
précisément quoi vérifier plutôt que de l'affirmer.
Après un changement de `tools/bundle-macos.sh` ou de `tools/install-macos.sh` (bash 3.2, celui de
macOS : pas de tableau vide sous `set -u`, et `${VAR}` entre accolades devant un caractère non
ASCII) : `bash -n`, puis l'installation vers un dossier temporaire (vide, puis par-dessus), avec
`CLAUDE_CONFIG_DIR` et `CAPRI_CONFIG_DIR` d'essai, `codesign --verify --strict` de la copie, et le
faux `settings.json` regardé avant et après. Ces essais se font avec `CAPRI_SIGN_IDENTITY=-`
(sans elle, le script signe avec l'identité du trousseau, et macOS peut demander la clé) ; la
signature par une identité s'essaie à part, et les cas « aucune » et « plusieurs » identités par
une fausse commande `security` placée en tête du `PATH`.

## Règles

- **API des crates** : wgpu 30, winit 0.30, objc2 0.6 / objc2-app-kit 0.3 / objc2-avf-audio 0.3 /
  objc2-speech 0.3 / block2 0.6, windows-sys 0.61, windows 0.62 (seulement pour les interfaces
  COM du raccourci, que windows-sys ne déclare pas ; la version que tire déjà wgpu-hal, sans
  script de construction), tray-icon 0.26, cosmic-text 0.19, ureq 3.5
  (avec `native-tls-no-default` sur macOS et Windows seulement), security-framework 3.7. Une
  fonction C du système déclarée à la main (`readpassphrase`) se vérifie dans l'en-tête du SDK ;
  de même une méthode qu'objc2-avf-audio ne lie pas (`renderOffline:toBuffer:error:`, appelée par
  `msg_send!` dans les essais seulement). Les bornes et le comportement des unités d'effet se
  lisent dans les en-têtes d'AVFAudio du SDK (`AVAudioUnitReverb.h`, `…Delay.h`,
  `…Distortion.h`, `…EQ.h`, `AVAudioPlayerNode.h`, `AVSpeechSynthesis.h`). Ce que la
  documentation ne dit pas et qui a été **mesuré** sur ce Mac (à revérifier si le système
  change) : les paquets de `writeUtterance` arrivent sur le thread principal par sa boucle ; deux
  énoncés confiés à la suite sont rendus en même temps et peuvent finir dans le désordre (n'en
  confier qu'un à la fois) ; un paquet vide n'est pas la fin (seul `didFinishSpeechUtterance` du
  délégué l'est) ; `isSpeaking` reste faux pendant un tel rendu et juste après `speakUtterance`.
- **Exceptions Objective-C** : AVFAudio en lève sur un format ou un branchement invalide, et Rust
  ne sait pas les attraper (le processus s'arrête). La fonction `exception` d'objc2 le permettrait
  mais tire `objc2-exception-helper`, qui compile du C : pas ajoutée. Tout appel qui pourrait en
  lever est donc précédé de la vérification de ses conditions documentées (formats créés par nous,
  nœuds attachés avant d'être branchés, paquets au format même du branchement, `play` moteur
  démarré). Ne pas appeler une API d'AVFAudio sans relire ce qu'elle exige.
  Ces API changent souvent : vérifier dans les sources
  (`~/.cargo/registry/src`) ou docs.rs, pas de mémoire. Même règle pour Claude Code : le format
  des hooks se vérifie dans sa documentation (<https://code.claude.com/docs/en/hooks>).
- Chaque bloc `unsafe` a un commentaire `// SAFETY:` qui justifie pourquoi il est sûr.
- Commentaires et textes affichés en français ; identifiants en anglais.
- Animation façon anime : poses clés tenues un nombre entier d'images à 24 i/s, pas
  d'interpolation (voir `capri-core/src/anim.rs`). Ses boucles de 60 dessins montrent chaque
  dessin de son artiste, un par image (décidé par l'utilisateur le 29 novembre 2026 : 24 dessins
  par seconde, 12 avant) ; un tour dure toujours 60 images (`look::TOUR`). Ses apparitions, ses
  départs, ses éclats et ses planches de vie restent tenus en deux ; son sommeil, plus lent
  encore. Jamais un dessin inventé ni interpolé. Cela vaut pour ses **dessins**, pas pour sa
  **position** : ce qui la porte (le curseur qui la tient, la fenêtre où elle est posée, son vol)
  est suivi à la cadence de l'écran (`capri_core::pace`, `perch::Watch`, en secondes et non en
  images d'animation). Son élan suit la même ligne de partage : l'inclinaison d'un vol est du
  mouvement, lissée à la cadence de l'écran ; son balancement en flottant est du dessin, des
  angles tenus six images, qui commencent et cessent d'un coup.
- Elle tourne toute la journée : ne redessiner que quand la pose ou la position change, rester
  léger en CPU et en batterie. Au repos, la boucle se réveille à 60 Hz (`pace::REST`), et à
  l'instant exact où son dessin change (`pace::rest_wake`, d'après `Look::changes` et
  `anim::frame_start`), pour que chaque dessin dure le même temps à l'écran : 5 rafraîchissements
  d'un écran à 120 Hz, au lieu de 2 puis 3 réveils en alternance ; endormie, seulement quand son
  dessin change ; cachée, `REST` seul. Pressée
  seulement (tenue, en vol, tant que l'élan d'un vol n'est pas retombé, en marche, en chute, en
  glissade vers ou depuis le côté d'une fenêtre ou un bord de l'écran, ou sa fenêtre qui bouge
  ou un bouton de la souris enfoncé, plus une demi-seconde), elle suit l'écran : `Overlay::follow_refresh` (sur macOS 14 et suivants, un
  `CADisplayLink` de la vue, en pause le reste du temps ; ailleurs, refus, et un `pace::Clock` à
  la fréquence de `Overlay::refresh_rate`), et seuls les réveils de l'écran
  (`Overlay::refreshed`) refont le pas. Mesurer avant de changer la cadence :
  `CAPRI_PERCH_REHEARSAL=1` (version de débogage ; voir le README).
- **Ne jamais copier de code** de mochiiwuff/capri-desktop, CyberMoonie/capri-macos ou
  lachydotmcg/capri-desktop (licence PolyForm Noncommercial). S'inspirer des idées, réécrire.
- **Images** : jamais commitées (`assets/capri/` est ignoré). Elles viennent de
  `tools/fetch-assets.sh` (et `.ps1`), qui les prend dans leur dépôt d'origine à une révision
  figée et vérifie leurs empreintes. Le code les charge au lancement. Sa pose assise
  (`assets/capri/perch/`) vient de lachydotmcg/capri-desktop : seulement la famille « perch »
  créditée à l'artiste du projet, jamais une image créditée à quelqu'un d'autre, et ses mentions
  obligatoires recopiées dans `CREDITS.md`. Son chargement est tolérant : sans elles, elle se pose
  debout. Sa pose debout (`assets/capri/stand/`) en vient aussi, aux mêmes conditions (la boucle
  `idle`, son clignement et sa bouche) ; sans elle, elle garde `capri-cutout.png`. Les planches de
  sa vie (`assets/capri/life/`) en viennent aussi : l'ancien jeu de cases de 240 px, dont ce
  dépôt **ne nomme pas l'auteur**, écarté jusque-là et autorisé par l'utilisateur le 23 novembre
  2026 (sa licence dit que tout son dessin est de son artiste, et son README ne les range pas
  parmi les parties faites par d'autres) : `arrive`, `leave`, `walk`, `dangle`, `glitch`, `grin`,
  `sleep` et `wake`. Trois variantes à glitch de son nouveau dessin viennent des jeux de son
  artiste (`perch_glitch`, `perch_blink_glitch`, `idle_blink_glitch`), et sa pose allongée aussi
  (`assets/capri/laydown/`, six planches). **Son côté gauche** vient du même dépôt, à la même
  révision : 17 planches `*_flipped.png` (assise 8, debout 3, allongée 6), que son artiste a
  dessinées à part et rangées déjà retournées ; attribution vérifiée le 2 décembre 2026
  (licence, README, messages des commits : « in her artist's flipped frames, not a mirror of
  the right-facing ones »). **Le seul miroir permis est celui d'une planche `_flipped`** (au
  chargement, `sheets::mirror_cells`) : jamais celui d'une planche ordinaire, de ses planches
  de vie, de sa bouche ni de son dessin d'avant ; l'essai `only_a_flipped_sheet_is_ever_mirrored`
  le garde. **Ses planches de repos** (allongée, sommeil debout)
  **ne sont jamais gardées en permanence sur la carte graphique** : chargées à la demande, hors
  du thread principal, et rendues après usage ; sans elles, elle ne s'allonge pas, ou ne
  s'endort pas debout, et rien d'autre ne change. `CREDITS.md` dit ce qu'on en sait,
  sans leur prêter un auteur. **Jamais une image que ce dépôt crédite à quelqu'un d'autre**
  (`click.png`, `form.png`, l'intro « Peek », les emotes) : une attribution se vérifie dans son
  README, sa licence et l'historique du fichier, pas de mémoire. Sans ses planches de vie, elle
  apparaît et disparaît d'un coup quand on la masque, qu'on la montre et au lancement ; ses
  changements de place, eux, se font dans un glitch calculé sur son dessin du moment. Les 22 images de son intro « de tout près » (`assets/capri/intro/`,
  l'intro « Up close » de ce dépôt) en viennent aussi, sans auteur nommé non plus, par la même
  décision. Les neuf gros plans de l'intro de mochiiwuff (`intro-*.webp`, téléchargés
  depuis le début) ne servent pas : une intro, « le coucou », les a joués quelques heures, d'un
  autre style de dessin ; l'utilisateur l'a vue le 24 novembre 2026 et l'a refusée, elle est
  retirée. Sans les images du film, l'entrée se joue seule ; une entrée dont il manque une
  planche n'est pas tirée ; sans aucune, elle se matérialise simplement. **Le repli** : seul `capri-cutout.png` est indispensable ; une
  planche absente, illisible ou refusée par la carte graphique ne fait jamais planter, sa pose
  revient à son dessin d'avant (`look::Wardrobe`), et chaque combinaison (debout, assise, vie :
  les huit) est testée ; chacune des sept planches de ses gestes est facultative à part (sans
  `dangle`, elle est tenue comme avant ; sans `walk`, elle se téléporte ; sans les
  autres, rien ne se joue), toutes leurs combinaisons essayées.
  Dans un worktree sans images, utiliser `CAPRI_ASSETS=/chemin/vers/assets`.
- **Une `Capri.app` qui contient les images ne se distribue jamais** : ni téléversée, ni publiée,
  ni partagée, ni jointe à une version, ni fabriquée par la CI. Les images ne sont pas à ce projet
  (PolyForm Noncommercial pour ses poses, captures et fan art pour son dessin d'avant), et chacun
  les télécharge pour soi : l'app de `tools/bundle-macos.sh` est faite sur une machine, pour cette
  machine. Son icône (`Capri.icns`), tirée de `capri-face.png`, en fait partie : jamais dans le
  dépôt (ni elle, ni un `.iconset`, ni une image de travail), seulement dans l'app fabriquée.
  La CI (`.github/workflows/ci.yml`) ne télécharge aucune image, ne lance ni
  `fetch-assets` ni `bundle-macos.sh`, et ne téléverse que les deux binaires (`capri`, `capri-hook`),
  qui ne contiennent aucune image (elles sont lues au lancement, jamais `include_bytes!`) : ne rien
  y ajouter qui en contienne.
  **La signer avec une identité « Developer ID Application » n'y change rien**, et se fait sur la
  machine sans rien envoyer : `--timestamp=none` à chaque signature (pas d'horodatage par le
  serveur d'Apple), et **jamais de notarisation** (`notarytool`, `altool`, `stapler`), qui la
  téléverserait chez Apple avec ses images. Le nom de l'identité, celui de son titulaire,
  l'identifiant d'équipe et l'empreinte du certificat ne s'écrivent **jamais dans le dépôt** (ni
  script, ni documentation, ni essai, ni message de commit) : le script les trouve dans le
  trousseau, ou les reçoit par `CAPRI_SIGN_IDENTITY`. Ni certificat ni clé dans le dépôt, ni dans
  la CI.
  Le workflow de publication (`.github/workflows/release.yml`, déclenché par un tag `v*.*.*`)
  obéit à la même règle et à celle de la signature : il ne nomme ni `fetch-assets`, ni
  `bundle-macos`, ni `install-macos`, ni `codesign`, ni `assets/`, ne signe rien, ne reçoit ni
  certificat ni clé, et ne joint à la version que les deux binaires de chaque système,
  `Info.plist` et `latest.json`, **et l'installeur de Windows, `capri-setup-windows-x86_64.exe`,
  hors de `latest.json`** (écrit le 11 décembre 2026 : sept fichiers ; répété le même jour par
  `workflow_dispatch`, voir la règle de l'installeur ; passé pour de bon avec la 0.3.1,
  le même jour). Un essai de `assets.rs` le vérifie, sur
  lui et sur `ci.yml` : les sept noms dans la commande qui crée la version, l'installeur
  absent du script du manifeste, et le vrai script, essayé avec de faux fichiers, qui écrit le
  même manifeste avec ou sans lui. Sur son runner Windows, il vérifie aussi que les trois
  `.exe` (`capri.exe`, `capri-hook.exe`, `capri-setup.exe`) n'importent pas le runtime C de
  Visual C++ (`tools/windows/no-vcruntime.ps1`, comme la CI) et que `capri-setup.exe` porte son
  manifeste `asInvoker`.
- `tools/release-manifest.sh <dossier> <version> <format> <bundle>` écrit `latest.json` sur la
  sortie standard (bash 3.2 et Ubuntu, `shasum` ou `sha256sum`, pas de `jq`, aucun réseau) ; le
  contrat du manifeste (noms des fichiers de la version, champs) est celui que lit l'app, et le
  workflow de publication l'appelle. `tools/macos/bundle-format` en donne le numéro de bundle. Il
  ne lit **que** les cinq fichiers qu'il décrit, par leurs noms, jamais le dossier : un fichier de
  plus dans le dossier de la version (l'installeur de Windows) n'y change rien, octet pour octet
  (essayé le 11 décembre 2026 avec de faux fichiers, et par un essai de `assets.rs`) ; le
  workflow refuse en plus un `latest.json` qui nommerait l'installeur.
- **`tools/install-macos.sh`** ne quitte, ne tue ni ne signale **jamais** Capri ni aucun processus :
  il refuse et dit de la quitter par son menu. Il ne demande jamais `sudo`. Il ne touche au
  `settings.json` de Claude Code **que par `capri hook install --if-plugged`** de l'app installée,
  et seulement pour faire suivre une inscription existante (`settings::follow` ne branche jamais
  un fichier où Capri ne l'est pas) : ni `sed`, ni `jq`, ni lecture du fichier par le script. Il
  n'écrit rien dans `~/Library/LaunchAgents` (c'est l'app qui répare son agent) et ne lance pas
  l'app. Ses essais se font vers un dossier temporaire, jamais vers `/Applications` ni
  `~/Applications`, avec `CLAUDE_CONFIG_DIR` et `CAPRI_CONFIG_DIR` d'essai posés à chaque
  lancement (sans eux, l'étape du hook toucherait le vrai `~/.claude/settings.json`).
- Aucune télémétrie, rien n'envoyé sur le réseau sans action explicite de l'utilisateur. La
  fenêtre de réglages ne demande d'elle-même la liste des modèles qu'à un serveur de cette
  machine ; à tout autre, seulement quand on appuie sur « Demander la liste ».
- **Une seule exception à la règle précédente, explicite et étroite : savoir qu'une version
  existe.** Décidée par l'utilisateur le 23 novembre 2026, comme Droppy : la case « Chercher les
  mises à jour » de son menu, **cochée par défaut**. Rien d'autre ne devient permis.
  1. **Ce qui part** : un `GET` sans corps du seul fichier `latest.json` de la dernière version
     publiée (`capri_chat::update::manifest_url`, calculée de `REPOSITORY`), et **rien sur
     l'utilisateur ni sur la machine** : la ligne de requête et `Host`, ni `User-Agent`, ni
     `Accept`, ni cookie, ni clé (`capri_net::update::fetch` n'en prend aucune, ni `Ask`). Ce qu'on
     ne peut pas cacher : **GitHub voit l'adresse IP** (et l'heure, et que ce fichier a été lu),
     et le réseau voit le nom des hôtes joints.
  2. **Quand** : `schedule::GRACE` (60 s) après son lancement, sur le thread « capri-maj » (rien
     ne retarde son apparition), puis une fois par jour de marche (`EVERY` ; la veille de la
     machine ne compte pas) ; après un échec, 15 min, puis le double, jamais plus d'un jour.
     Chaque lancement en refait une, une minute après.
  3. **Vers quels hôtes** : `route::GITHUB_HOSTS` seulement (`github.com`,
     `release-assets.githubusercontent.com`, d'après la documentation de GitHub citée dans
     `route.rs`), en `https`, au port 443, sans identifiants, trois redirections au plus, suivies
     une à une par la règle, ureq restant à zéro ; sans proxy ; 64 Kio au plus. Une autre liste
     se vérifie dans la documentation de GitHub, pas de mémoire.
  4. **Comment la couper** : décocher la case (`update.json` : `{ "enabled": false }`) ; un
     fichier illisible la coupe aussi. Le thread s'arrête, et elle oublie ce qu'elle avait trouvé.
  5. **Ce qui ne change pas** : elle ne télécharge ni n'installe rien d'elle-même (c'est un
     geste : voir la règle suivante) ; l'adresse d'un fichier se calcule (`asset_url`), jamais lue
     dans le manifeste ;
     rien n'en est envoyé à son cerveau ; le journal ne dit que la conclusion (« à jour », « version
     … disponible », « vérification impossible » et une cause courte), jamais une adresse signée
     (`Address` ne montre que l'hôte ; ureq masque le chemin au niveau `debug`, et ses traces sont
     refusées) ; la bulle et le menu ne renvoient à aucune commande.
  6. **Les essais et répétitions ne sortent jamais de la machine** : `CAPRI_CONFIG_DIR` posée ou
     une répétition en cours, elle ne regarde nulle part, ni l'app ni `capri update check`. En
     version de débogage seulement, `CAPRI_UPDATE_URL` désigne un faux serveur de cette machine
     (`http://127.0.0.1:<port>/…`, `Route::this_machine`) ; une autre adresse est refusée, jamais
     remplacée par GitHub. Aucun essai ne contacte GitHub, et le chemin réel ne s'essaie qu'avec
     l'accord de l'utilisateur.
- **Installer une version : seulement sur un geste, et sur macOS seulement.** Décidé par
  l'utilisateur le 23 novembre 2026. D'elle-même, elle ne fait toujours que lire le manifeste.
  1. **Le geste** : la ligne « Installer la version … » de son menu (là seulement si la version
     est `Installable` et que ce système sait l'installer ; ailleurs, la ligne dit pourquoi :
     Windows et Linux, une version qui change ce que contient l'app, avec alors, sur macOS
     seulement, le seul renvoi permis à une commande, `tools/install-macos.sh`, puisque l'app ne
     sait pas faire cette installation-là ; sous Windows et Linux, aucun outil n'est nommé, pas
     même l'installeur de Windows : « il faudra me réinstaller »,
     `Refusal::say_on`). Puis « Redémarrer pour passer à la … », le second geste.
  2. **Ce qui part** : les trois fichiers de la version (`capri`, `capri-hook`, `Info.plist` de
     la cible `macos-arm64`, exactement ceux-là), chacun par un `GET` à l'adresse que calcule
     `asset_url` (jamais lue dans le manifeste), par la même règle que le manifeste (mêmes hôtes,
     redirections une à une, ni proxy, ni `User-Agent`, ni `Accept`, ni clé possible :
     `capri_net::update::download`). Rien d'autre.
  3. **Ce qui est vérifié avant d'installer** : chaque fichier à la taille exacte et à l'empreinte
     SHA-256 du manifeste (calculée en route ; sinon il est retiré) ; l'`Info.plist` reçu, notre
     identifiant de bundle, la version du manifeste, notre programme ; la signature de l'app
     installée, avant de recopier ses ressources ; la signature de la nouvelle, à côté puis à sa
     place.
  4. **Où** : un seul dossier caché à côté de l'app installée (`.Capri.app.capri-update-<pid>`,
     `0700`, qui ne finit pas par `.app`, sa marque `capri-managed` verrouillée tant qu'on s'en
     sert), et, le temps du remplacement, l'installation précédente mise de côté à côté
     (`…-previous`). La nouvelle app y est refaite avec `Contents/Resources` de l'installée recopié
     tel quel (les images ne sont jamais téléchargées : elles restent celles de l'utilisateur, et
     l'app ne se distribue toujours pas), jamais son ancien `_CodeSignature`. Au moindre refus,
     case décochée ou Capri quittée, ce dossier est retiré. **Au lancement**, un reste n'est
     retiré que s'il est à nous sans doute possible (vrai dossier, notre nom au chiffre près, notre
     marque au texte exact, son verrou libre) ; sinon il est laissé, avec une ligne au journal.
     L'installation mise de côté n'est retirée que si l'app en place se vérifie (elle est
     peut-être la seule bonne) ; sinon elle reste, et son dossier caché avec elle. Du dossier
     listé pour les trouver, seuls nos noms sont gardés, jamais ceux des autres apps.
  5. **La signature** : celle de l'app installée, refaite sur la machine (`codesign` par son
     chemin absolu, toujours `--timestamp=none`, le second programme puis l'app, puis
     `--verify --strict`) ; jamais de notarisation ni d'outil qui téléverse (l'essai
     `signing_never_leaves_the_machine` de `capri_core::codesign` le vérifie sur les arguments).
     « Ad hoc » si l'installée l'est ; sinon l'identité valide du trousseau au même nom (seuls les
     noms et les empreintes des identités de signature sont lus, et seulement dans ce cas) : une,
     on signe avec elle ; aucune, « ad hoc », et elle dit que macOS redemandera le micro ;
     plusieurs, refus. **Le nom et l'empreinte d'une identité ne s'écrivent jamais**, ni dans le
     journal, ni dans un message, ni dans le dépôt. Les essais ne signent qu'en « ad hoc » et ne
     lisent jamais le trousseau.
  6. **La mise en place, au redémarrage** : l'ancienne lance, détaché, `capri update finish
     <app>` de la nouvelle app (`capri_platform::launch::hand_over`), puis se quitte par le même
     chemin que « Quitter » (la boucle s'arrête, `App::exiting`). Le programme de fin attend sa
     sortie **sans jamais signaler aucun processus, pas même par le signal 0** : son entrée est un
     tube dont elle garde l'autre bout ; « go » écrit, puis le tube fermé à sa sortie ; 30 s au
     plus, sinon il renonce et ne touche à rien. Il prend ensuite le verrou du dossier caché, que
     l'ancienne tenait jusqu'à sa sortie, en réessayant 2 s au plus (`LOCK_WAIT` : le système peut
     fermer le tube un instant avant de lâcher le verrou). Puis il fait comme `tools/install-macos.sh` :
     jamais une demi-app (des renommages), jamais par-dessus autre chose qu'une Capri (identifiant
     de bundle), jamais à travers un lien, l'ancienne remise en place au moindre échec, jamais
     `sudo`. Si elle ne peut pas l'être (sa place est prise : la nouvelle, dont la signature ne
     se vérifie plus, n'a pas pu en être retirée ; ou le renommage échoue), rien n'est mis
     par-dessus : l'ancienne reste de côté, rien n'est relancé, et le journal le dit (`Left` dit
     ce qu'il y a à la place après un échec ; seule `Left::Installed` se relance). Ses renommages
     et ses vérifications passent par un trait `Ground`, que les essais remplacent.
     Il relance l'app par `/usr/bin/open`, sauf avec `CAPRI_CONFIG_DIR` (un essai : `open`
     ne lui passerait pas ses lieux d'essai, et pourrait retrouver la Capri de l'utilisateur, du
     même identifiant). **Ce relais est un contrat entre deux versions** (l'ancienne lance le
     programme de la nouvelle : `capri update finish <app>`, la ligne `HANDOVER_READY`, puis
     `HANDOVER_GO` et la fermeture du tube, dans `capri_core::bundle`) : il ne change pas, ou par
     des ajouts que l'autre côté ignore. Une nouvelle qui ne prend pas le relais en 5 s laisse
     l'ancienne en place, qui le dit.
  7. **Ce qui se voit** : chaque étape se dit au-dessus de sa tête, à son tour
     (`BannerView::announce`), jamais une commande de terminal sauf le cas du point 1 ; la ligne
     du menu dit où en est l'installation. Le travail se fait hors du thread principal.
  8. **Le journal** ne dit que les étapes et la conclusion : jamais une adresse signée, jamais une
     identité, jamais la sortie de `codesign` ni de `security`.
  Limite connue : pendant le remplacement (quelques millisecondes), un hook de Claude Code qui
  appellerait `capri-hook` ne le trouverait pas.
- **Installer Capri sous Windows : seulement quand on lance l'installeur et qu'on choisit
  « Installer » ou « Mettre à jour ou réparer ».** Décidé par l'utilisateur le 9 décembre 2026.
  **Écrit** : la règle des hôtes des images (`Route::images`, `IMAGE_HOSTS`), l'adresse d'une
  image (`capri_chat::update::image_url`) et leurs essais, y compris le téléchargement d'une image
  par `capri_net::update::download` contre un faux serveur de cette machine ; **le cœur de
  l'installeur** (`capri_core::setup`, `capri_chat::update::setup`) : le plan, le déroulé
  (installer, mettre à jour ou réparer, désinstaller, quitter), le verrou d'instance unique, le
  dossier de préparation et sa marque, les restes, l'ordre des renommages et leurs retours en
  arrière, l'attente d'une Capri qui tourne, l'arrêt demandé, les phrases et les lignes du journal
  (écrit et testé sans Windows le 10 décembre 2026) ; et **le programme `capri-setup`** (le crate
  du même nom, voir l'architecture) : la console, les exécutants derrière `Front` et `World`, son
  journal `setup.log`, le gestionnaire de Ctrl+C, et, dans `capri-platform`, ce qu'il demande à
  Windows (voir son état dans l'architecture : écrit le 10 décembre 2026, relu à part puis corrigé
  le 11 ; son code Windows **passé dans la CI le 11 décembre 2026, sur les trois systèmes**,
  dont son runner Windows, détail dans l'architecture ; **jamais exécuté sur un vrai PC**). Ce
  que le cœur exige de lui, et comment c'est tenu : renommer **sans jamais remplacer**
  (`capri_platform::setup::rename_no_replace` : `MoveFileExW` sans `MOVEFILE_REPLACE_EXISTING` ;
  jamais `std::fs::rename`) ; retirer un dossier **sans suivre un lien ni une jonction, sa marque en
  dernier** (`capri_setup::tree`, en std sûr : `is_symlink` de std est vrai pour une jonction,
  lu dans ses sources ; limite : une course entre le regard et la descente ; le dossier vidé qui
  ne part pas, sa marque est récrite telle quelle, lue avant d'être retirée, sinon une ligne au
  journal : il reste reconnu comme le nôtre) ; le **verrou
  d'instance unique** (`capri_platform::setup::lock_instance` : un mutex `Local\capri-setup-instance`
  dont seule l'existence compte, détruit avec son dernier descripteur, mort du processus comprise ;
  il ne dépend d'aucun dossier ; rien au journal avant de le tenir, le fichier ne s'ouvrant qu'à
  la première ligne) ; un **gestionnaire d'arrêt qui ne quitte jamais lui-même**
  (`watch_interrupts` : Ctrl+C et Ctrl+Pause lèvent `interrupted`, lu par
  `World::stop_requested` et passé au téléchargement) ; `run_program` borné (`RUN_LIMIT`,
  30 s), **jamais tué**, et lancé sans être attaché à la console de l'installeur
  (`CREATE_NO_WINDOW` : un Ctrl+C ne le tue pas) ; un manifeste `asInvoker` embarqué (contre
  « Installer Detection », voir l'architecture). **Sa publication est écrite** (point 6, le 11
  décembre 2026, passée pour de bon avec la 0.3.1). **Reste à faire** : le vrai PC. Ce
  qui suit dit ce qu'il respecte.
  Rien en arrière-plan, aucune vérification programmée, rien de réseau pour « Désinstaller ».
  1. **Ce qui part** : un `GET` de `latest.json` (`manifest_url`, `Route::github`, inchangé) ;
     les deux fichiers de la cible `windows-x86_64`, exactement `capri.exe` et `capri-hook.exe`,
     par `asset_url` (jamais lue dans le manifeste) ; les images marquées `app` de
     `tools/images.list` qui manquent ou ne correspondent pas, à
     `https://raw.githubusercontent.com/<dépôt>/<révision>/<dossier>/<fichier>`, adresse
     **calculée depuis la liste** (`image_url`), jamais lue ailleurs. Tout par `capri_net::update` :
     ni `User-Agent`, ni `Accept`, ni cookie, ni clé, ni proxy, aucune connexion gardée ouverte.
     **GitHub voit l'adresse IP** (et l'heure, et ce qui a été lu).
  2. **Hôtes** : fichiers de version, `route::GITHUB_HOSTS`, trois redirections au plus, comme
     aujourd'hui ; images, `raw.githubusercontent.com` **seul**, en `https`, port 443, sans
     identifiants, **zéro redirection** (une réponse qui redirige est refusée, jamais suivie).
     La documentation de GitHub ne dit pas si cet hôte redirige : si un jour il le fait, le
     téléchargement échoue, et la règle ne s'élargit pas sans décision de l'utilisateur. Cet hôte
     n'a jamais été contacté par le code Rust ; un essai réel, une seule fois, avec l'accord de
     l'utilisateur, le tranchera.
  3. **Bornes** : manifeste 64 Kio ; chaque fichier **exactement** à la taille du manifeste ou de
     la liste et à son empreinte SHA-256, sinon il est retiré ; temps : connexion 10 s, silence
     30 s, échange de 15 minutes pour un programme (`DownloadLimits::default`) et de 2 minutes
     pour une image (`DownloadLimits::image`) ; Ctrl+C arrête le téléchargement (le drapeau
     `cancel`) et le cœur retire le dossier de préparation.
  4. **Son journal**, `%LOCALAPPDATA%\Capri\logs\setup.log`
     (`capri_claude::places::setup_log_file`), seconde exception à « seule l'app à fenêtre écrit
     un fichier » (voir la règle du journal) : les lignes que le cœur donne (`for_log` : des
     étapes, des hôtes, des chemins relatifs à l'installation et des nombres) et celles de
     l'exécutant (un ordre et un code d'erreur du système, jamais un chemin), jamais une adresse.
     Le `settings.json` de Claude Code n'est touché que par `capri hook install --if-plugged`
     (mise à jour) et `capri hook uninstall` (désinstallation) de l'installation, lancés par
     `World::run_program` ; jamais autrement.
  5. **Les essais ne contactent jamais GitHub ni `raw.githubusercontent.com`** : seulement un faux
     serveur `127.0.0.1`. En version de débogage seulement, une **répétition** pose ensemble
     `CAPRI_SETUP_URL` (un faux serveur de cette machine ; une autre adresse est refusée, jamais
     remplacée par GitHub), `CAPRI_SETUP_PROGRAMS`, `CAPRI_SETUP_START_MENU` et
     `CAPRI_CONFIG_DIR` ; à moitié posée, elle est refusée, et une variable posée vide la fait
     reconnaître et refuser (jamais le vrai) ; `CAPRI_CONFIG_DIR` seule refuse aussi
     (jamais GitHub depuis un essai). Pendant une répétition, le programme installé n'est **jamais
     lancé** : le témoin (`CAPRI_SETUP_WITNESS`, `capri-setup temoin`) l'est à sa place, ou rien.
     **Aucun essai ne lance une vraie Capri** ni ne touche au vrai `~/.claude/settings.json`.
  6. **Publication** (décidé le 9 décembre 2026, **écrite le 11 décembre 2026 et répétée le même
     jour, puis passée pour de bon avec la 0.3.1** ; la répétition, par `workflow_dispatch`
     sur la branche, au commit `d13c70b` : verte, sept fichiers déposés, `latest.json` qui décrit
     les cinq d'avant, tailles et empreintes contrôlées à part sur les fichiers déposés, et ne
     nomme pas l'installeur ; `capri-setup-windows-x86_64.exe`, 1 325 056 octets, porte son
     manifeste ; les étapes qui publient sautées, aucune version ni aucun tag créé) : l'installeur
     est joint à la
     version publiée sur GitHub, **hors de `latest.json`**, de sorte qu'aucune app installée n'en
     soit gênée (elle ne télécharge que ce que liste le manifeste). Son nom dans la version :
     `capri-setup-windows-x86_64.exe`, sur le modèle des autres. `release.yml` le construit avec
     les deux autres programmes (`--locked`), vérifie sur les trois qu'aucun n'importe le runtime
     C de Visual C++ et que celui-ci porte son manifeste `asInvoker`, le joint à la version (sept
     fichiers) et le dépose avec les autres dans la répétition ; il n'a ni signature, ni
     certificat, ni secret, ni permission de plus. `latest.json` ne le nomme pas : le script du
     manifeste ne lit que les cinq fichiers qu'il décrit, et le workflow refuse un manifeste qui
     le nommerait. **La règle du workflow de publication** (« ne joint que les deux binaires de
     chaque système, `Info.plist` et `latest.json` ») **est donc élargie à ce seul fichier de
     plus.** Ce que l'app dit sous Windows d'une version qui change ce que contient l'app (« il
     faudra me réinstaller ») ne nomme pas l'installeur : pas décidé de le faire.
  7. **Sans signature** (décidé le 9 décembre 2026) : l'installeur et les programmes Windows
     restent **non signés** : ni certificat ni clé, nulle part (ni dépôt, ni CI, ni
     publication). SmartScreen avertira (« Exécuter quand même »), et Smart App Control, s'il est
     activé sur le PC, les bloquera sans recours.
- Le chat : seules la personnalité et la conversation partent vers le modèle, et seulement vers
  l'adresse que l'utilisateur a choisie. Jamais l'activité de Claude Code, ni la ligne du miroir
  (`Chat::relay` ne l'ajoute pas à la conversation). Pas de proxy, aucune
  redirection suivie. `http://` seulement vers la machine ou un réseau privé : toute adresse
  passe par `capri_chat::Endpoint`. Ce qui se dit n'est jamais écrit dans le journal.
- Sa voix : des voix existantes (celles du système pour l'instant), **jamais un clone de la voix
  de la comédienne de la série**, aucun modèle de voix téléchargé. Les effets sont un traitement
  du son appliqué après la synthèse, sur la machine, avec des préréglages écrits par nous (l'idée
  vient de CapriChooms/CapriCore : ni son code ni ses valeurs). « Naturelle » (le défaut) garde le
  chemin direct d'avant, inchangé. Rien n'est enregistré ni envoyé. Désactivée par défaut. Les
  tests ne font aucun bruit et ne créent aucune vraie voix ; la seule exception est le test ignoré
  `crates/capri-app/tests/voix_en_silence.rs`, qui lance `capri voice rehearse` (version de
  débogage) : de vraies voix et un vrai moteur, à volume nul ou rendus hors ligne, sans lire aucun
  réglage. Le relancer après tout changement de la voix :
  `cargo test -p capri-app --test voix_en_silence -- --ignored`. Ce qu'il ne prouve pas : que
  c'est agréable à entendre ; cela se vérifie à l'oreille (liste dans le README).
- La musique : elle sait que de la musique joue par **les annonces des lecteurs connus, et
  seulement par elles** : Spotify (`com.spotify.client.PlaybackStateChanged`) et Musique
  (`com.apple.Music.playerInfo`), deux notifications distribuées. Tout autre son (navigateur,
  vidéo, jeu) ne la fait pas se balancer. (L'écoute de CoreAudio a été retirée : Spotify garde sa
  sortie audio ouverte en pause, mesuré 45 minutes d'affilée ; et macOS n'offre aucun moyen public
  et sans permission de savoir si un son est réellement audible.) La règle d'avant (« un oui ou un
  non, rien d'autre ») est **assouplie sur deux points, et seulement ceux-là**, par décision de
  l'utilisateur :
  1. l'annonce reçue **transporte** aussi le titre, l'artiste, l'album et d'autres champs, dans
     le même dictionnaire. Capri n'en lit **que la clé `Player State`** (`capri_core::music::STATE_KEY`),
     par `objectForKey:` : jamais d'itération du dictionnaire, jamais de `Debug`, de
     `description` ni d'impression de la notification ou de son `userInfo`. Le reste n'est ni lu,
     ni gardé, ni écrit dans le journal, ni affiché, ni envoyé à son cerveau. Toute valeur autre
     que `Playing`, `Paused`, `Stopped` (ou absente, ou pas une chaîne) vaut « ne joue pas » ;
  2. son code **nomme ces deux apps**, en constantes (`capri_platform::music::SPOTIFY`, `MUSIC` :
     le nom de l'annonce et l'identifiant de bundle, vérifiés dans leur binaire et leur
     `Info.plist`, pas de mémoire). Un lecteur cru en lecture est vérifié toutes les
     `ALIVE_EVERY` par `runningApplicationsWithBundleIdentifier:` avec **notre** constante, et
     seul le nombre d'apps rendues compte : jamais une liste des apps, jamais le nom d'une autre.
  Tout le reste tient : **aucune permission** (ni AppleScript, ni Automatisation, ni capture du
  son), **aucune API privée** (pas de MediaRemote), rien ne part sur le réseau, rien n'est envoyé
  à son cerveau ; Capri **ne pilote jamais** un lecteur (ni lecture, ni pause, ni touche
  multimédia) et ne poste jamais l'annonce d'un vrai lecteur, même en essai. Le journal ne dit des
  annonces que ce qu'elle en conclut (« se balance », « ne se balance plus ») et qu'elle s'abonne
  ou se désabonne : jamais le lecteur, ni rien de l'annonce. Ses répétitions non plus (`capri
  music rehearse` et `CAPRI_MUSIC_REHEARSAL`) : des vrais lecteurs, elles ne disent que des
  nombres pour eux tous ensemble (annonces reçues, combien tournent), jamais lequel.
  L'abonnement existe tant que la case de son menu est cochée (`music.json`), dès le lancement,
  assise ou non ; décochée, désabonnée et l'état oublié. Elle ne se balance qu'assise (avec ses
  planches) et visible ; debout, la musique ne change rien. Limite connue : une musique déjà en cours quand elle s'abonne
  ne compte qu'à la prochaine annonce du lecteur. Le lecteur d'essai, ses noms et le poste
  d'annonces n'existent qu'en version de débogage ; un nom d'annonce d'essai est propre au
  processus qui guette. À revérifier après tout changement du guetteur :
  `CAPRI_ASSETS=… cargo test -p capri-app --test musique_sans_titre -- --ignored --test-threads=1`
  (la répétition et la vraie app : reçue, état lu, jamais un faux titre, artiste ni album, ni le
  nom d'un vrai lecteur, dans la sortie ou le journal au niveau `trace`, fichier du journal
  compris ; la vraie app s'en tient au dossier d'essai de son ouverture de session, ne veille pas
  sur Ollama et n'écrit que son journal ; relancé et passé le 15 novembre 2026).
- Son oreille : le micro ne s'ouvre que sur un **geste de l'utilisateur** (le raccourci, ou le
  menu), jamais autrement : pas d'écoute permanente, pas de mot d'éveil, pas de réouverture
  automatique après une réponse. Il se ferme toujours tout seul : au relâchement (touche maintenue),
  à un nouvel appui, à la fin de la phrase (écoute libre : un appui bref ou le menu ;
  `capri_chat::dictation` la décide d'après l'arrivée des textes provisoires et une horloge passée
  en paramètre, sans mesurer le son : plus de texte nouveau après des mots, ou rien du tout au
  bout d'un délai),
  ou à la **borne dure** de 55 s, sous la minute qu'Apple documente (`SFSpeechRecognizer.h`),
  pour les deux gestes. Ces délais sont des constantes nommées, pas des réglages. La
  transcription est **exigée sur l'appareil** (`setRequiresOnDeviceRecognition(true)` : jamais
  de repli sur un serveur), rien n'est enregistré, et ce qui se dit n'est jamais écrit dans le
  journal. Capri ne demande une permission que si son
  `Info.plist` l'explique (`tools/macos/Info.plist`) : sinon macOS tue le processus.
- **Se lancer à l'ouverture de session, et Ollama.** Capri ne s'inscrit **que sur un geste de
  l'utilisateur** (la case de son menu), jamais d'elle-même ; elle ne fait ensuite que réparer
  **son propre** agent quand l'app a changé de place. Elle n'inscrit que `Capri.app` (par `open`,
  pour garder les permissions de l'app), jamais un binaire nu. Elle **ne lance qu'Ollama**, et
  seulement **case cochée, cerveau Ollama, sur cette machine même** (`Reach::ThisMachine`, en
  `http`) et rien n'y répondant : jamais LM Studio, jamais vers une autre machine, jamais un autre
  programme, et toujours pas Claude Code. Ollama est cherché à des emplacements fixes
  (`startup::candidates`), jamais par le `PATH`, et écoute sur l'adresse réglée
  (`OLLAMA_HOST`, `localhost` devenu `127.0.0.1`). Elle ne l'arrête **jamais**, même en la
  quittant. Elle ne retire **que son propre fichier** (signé `capri-managed`), et décocher ne
  retire que lui. Savoir si quelque chose répond passe par `capri_net::knock` (cette machine
  seulement, rien d'envoyé), hors du thread principal : rien ne retarde son apparition. Les essais
  n'écrivent jamais dans le vrai `~/Library/LaunchAgents` et ne lancent jamais un vrai Ollama.
  `CAPRI_CONFIG_DIR` posée, la vraie app n'y lit ni n'y écrit rien non plus : son dossier est
  `<CAPRI_CONFIG_DIR>/LaunchAgents` (`capri_claude::places::login_agents`), que `launchd` ne lit
  jamais, et la case dit ce qu'il contient (vide : décochée, et Ollama n'est pas veillé) ; les
  règles d'écriture ne changent pas. Sans elle, rien ne change. Ce
  qu'elle en dit ne renvoie à aucune commande de terminal. Le format de l'agent se vérifie dans
  `man 5 launchd.plist`, celui d'Ollama dans sa documentation (<https://docs.ollama.com/faq>,
  <https://docs.ollama.com/macos>) et `ollama serve --help`, pas de mémoire.
- Raccourcis globaux : une touche y est désignée par sa place, pas par sa lettre. Ne choisir que
  des lettres à la même place en AZERTY et en QWERTY (ni A, Q, W, Z, M, ni la ponctuation).
- **Les fenêtres des autres apps** : **aucune permission** (ni Accessibilité, ni Enregistrement de
  l'écran, ni rien qui les demanderait), et **jamais le titre d'une fenêtre ni le nom d'une app**,
  ni lus, ni gardés, ni écrits dans le journal : sur macOS, seules les clés que `CGWindow.h`
  promet dans tout dictionnaire de fenêtre (numéro, couche, rectangle, opacité, processus,
  comparé au nôtre puis oublié) et `kCGWindowIsOnscreen`, jamais `kCGWindowName` ni
  `kCGWindowOwnerName`. Capri ne garde que des numéros, des rectangles et leur ordre ; le journal
  et `capri perch rehearse` ne disent que des nombres (le test ignoré `fenetres_du_bureau` le
  vérifie : à relancer après tout changement de la liste,
  `cargo test -p capri-app --test fenetres_du_bureau -- --ignored`). La liste n'est lue que
  quand elle sert (au lâcher, puis posée ou guettant derrière une fenêtre, à la cadence de `perch::Watch` ; un bord
  de l'écran n'en demande aucune ; et, depuis qu'elle vit
  sa vie, une fois par décision quand elle choisit où aller, sa fenêtre étant relue juste avant
  qu'elle apparaisse sur son bord), jamais quand elle est cachée ; son coût se mesure avec le
  test ignoré `liste_des_fenetres` de `capri-platform`, en version optimisée, avant de changer
  une cadence.
- **Sa vie** (`capri_core::roam`, la case « Vivre sa vie », cochée par défaut). Elle ne déplace
  qu'elle-même : jamais une fenêtre, jamais le focus, aucune permission de plus, et de la liste
  des fenêtres rien d'autre que ce que dit la règle précédente. Elle ne part pas pendant qu'on
  la tient ou qu'elle vole, qu'on lui parle, qu'elle parle, que le champ de saisie est ouvert,
  qu'elle se balance sur la musique, que le curseur est sur elle, ni cachée ; si on lui parle
  pendant qu'elle s'efface pour partir, elle revient sur ses pas (`Look::turn_back`). Posée ou
  lâchée à la main, elle y reste `BY_HAND` (5 min) ; un geste qui la fait descendre de son bord
  (sa taille, la case « S'asseoir » décochée : `Roamer::touched`) vaut de même, et seul un bord
  parti sous elle sans geste vaut `LOST` ; la montrer ne raccourcit jamais une attente. **Une
  seule chose passe avant la musique et avant `BY_HAND` : un appel de Claude Code** (voir plus
  bas), comme « Changer de place ». Debout,
  elle cherche un bord à la cadence `STANDING` sans bouger, et ne change de place debout
  qu'après `SEATED`. Sur une demande (« Changer de place »), sans autre bord, elle va debout.
  Ses durées sont des constantes nommées, pas des réglages. Limite connue : ses propres panneaux
  ne cachent pas les bords (`perch::sift` écarte ses fenêtres ; les compter pour ce qu'elles
  cachent la ferait aussi quitter un bord que ses réglages recouvrent : pas décidé). Elle préfère être assise. Un changement de place ne montre plus son ancien dessin : debout à
  un bout du trajet, elle se téléporte dans un glitch ; d'un bord à un autre, une fois sur deux
  dans un glitch, une fois sur deux par les dessins de son artiste. Le hasard vient d'une graine prise à l'horloge du
  système au lancement, jamais écrite ; les essais ont des graines fixes. Aucun réveil de la
  boucle ni thread de plus : à chaque pas, elle compare une heure (le seul thread de sa vie
  est celui qui charge ses planches de repos, le temps du chargement). Le journal n'en dit que ce
  qu'elle décide et des nombres. Décochée, elle se comporte comme avant. Après tout changement
  de `look`, `roam`, `body` ou `perch` : `cargo test -p capri-core --test gestes_au_hasard`
  (des gestes tirés au hasard, à graines fixes, dans l'ordre où la boucle les traite : jamais
  coincée invisible ni à moitié effacée, « cachée » et son état toujours d'accord, son tour
  jamais figé, son dessin assis toujours sur son bord ; depuis ses gestes : jamais deux gestes à
  la fois, un geste finit toujours, aucun départ pendant une retenue, elle ne marche jamais à
  reculons et ses marches s'arrêtent, tenue elle n'est jamais immobile quand le curseur s'éloigne
  d'un bord et sa mèche le rejoint ; depuis qu'elle guette : jamais derrière une fenêtre sans
  rien de visible, jamais coupée sans côté sous elle, tout ce qui se voit d'elle dans l'écran,
  une glissade finit toujours, et prise, le point tenu reste sous le curseur ; depuis les bords
  de l'écran et sa timidité : ce qui se voit d'elle dans la part libre de l'écran, jamais plus de
  dérobades de suite que son niveau n'en permet (et aucune sans timidité : des vies à chaque
  niveau depuis le lot 17), son attente derrière un bord bornée, une prise réussit toujours quand le
  curseur est sur elle, et debout reste tiré quand elle peut guetter ; depuis sa téléportation :
  un glitch finit toujours, jamais de glitch quand elle est là, jamais `arrive` ni `leave`
  pendant un trajet, un départ debout toujours dans un glitch ; depuis que Claude Code
  l'appelle, avec des événements de Claude Code tirés au hasard et perdus comme dans l'app :
  le glitch d'une erreur finit toujours, elle n'arrive jamais sous le curseur et toujours
  entière dans la part libre, d'après son vrai rectangle sur un tour de son flottement, aucune
  réponse à un appel avant `WAITS_AT_LEAST` d'attente sans interruption, jamais deux arrivées
  près du curseur à moins de `FOLLOW_EVERY`, ni départ ni dérobade pendant qu'elle attend près
  du curseur ou va vers lui, une attente ordinaire ensuite, et cachée elle reste cachée ; et,
  depuis qu'elle le suit : elle ne le rejoint qu'après `FOLLOW_AFTER` de curseur loin d'elle
  sans interruption, jamais tenue ni en vol, jamais après qu'on l'a cachée ou envoyée ailleurs
  pendant l'attente, jamais moins de `FOLLOW_EVERY` après qu'on l'a posée pendant l'attente
  (posée, elle n'en est pas écartée : c'est une arrivée), une attente ordinaire au moins quand
  l'attente finit, ses `BY_HAND` au plus si on l'a posée là, jamais au-delà
  de `WAIT_LONGEST`, et une venue ou un « elle vient d'arriver » (`Again`) jamais refusé sans
  raison ; depuis son élan : jamais un saut
  d'élan au-delà de sa borne, en vol son inclinaison montrée toujours égale à son élan (la
  place près d'un bord ne la coupe jamais), aucune bande de sa silhouette penchée plus loin
  hors de l'écran que droite, `visible` contient son dessin penché, son masque suit l'inclinaison, une prise
  réussit toujours et ne déplace son corps que de ce que le redressement impose, droite dès le
  premier pas en marche, endormie debout, en apparaissant ou en s'effaçant, et son élan
  toujours retombé après une seconde et quart de calme ; et, dans 1 000 vies de plus où on la
  caresse, glissés commencés ailleurs compris : jamais deux gestes à la fois, sa réaction
  finit toujours, jamais endormie, tenue, cachée ni quand elle guette, jamais plus d'une par
  période, une prise pendant un va-et-vient réussit toujours, et un seuil pour chaque
  réaction ; et, dans 400 vies de plus avec ses deux côtés, `STANDS_TURNED` à `false` une vie
  sur deux, des chargeurs qui réussissent, bloquent ou échouent : son côté ne change qu'en
  prenant une place, jamais un dessin d'un côté dont les planches ne sont pas prêtes, posée
  elle est toujours dessinée assise dès qu'un jeu assis existe, son dessin assis sur son bord
  des deux côtés, allongée la place du bon côté, quand elle guette toujours son côté
  ordinaire, jamais ses deux côtés d'une pose voulus et chargés au repos, cachée comprise).
  Et
  `cargo test -p capri-core --test rythme` après tout changement de la durée d'un trajet, de
  `look` ou de `roam` : pour des graines fixes, ses places et la durée de chacune de ses haltes
  sont celles d'avant le lot 11 (les instants, eux, ont bougé avec la durée des trajets : une
  demi-seconde à chaque bout ; l'essai tourne sans ses planches tournées : avec elles, le
  nombre de ses haltes et leurs durées restent les mêmes, pas toutes ses places). Après un
  changement de ses planches tournées ou de leurs mesures : l'essai ordinaire
  `the_real_turned_sheets_match_their_description_when_present` d'`assets.rs` les vérifie sur
  ses vraies planches (il se saute sans les images), et l'essai ignoré `sides_weighed_for_real`
  pèse ses textures dans chaque état (il fait partie des portraits). Après un
  changement de l'inclinaison ou de la coupe d'un calque :
  `cargo test --release -p capri-render gpu_tests -- --ignored` (la vraie carte graphique) et
  les portraits. Ses gestes en font partie : debout et libre, elle marche au
  lieu de s'effacer quand elle va vers la gauche pour un trajet court (`WALK_LONGEST`) ; assise
  et libre, un éclat de temps en temps (`FIDGET`, d'un générateur à part, de la même graine).
  Elle ne sourit pour Claude Code qu'une fois par minute au plus (`CHEER_EVERY`), jamais pendant
  qu'on se parle, et du `Stop` reçu rien de plus n'est écrit au journal que ce que
  `Message::for_log` permet. **Claude Code l'appelle, et elle encaisse ses erreurs** (le lot
  14 ; rien ne s'en voit sans Claude Code branché sur elle). Quand Claude Code attend une
  réponse (`Message::waits_for_the_user`, telle quelle) **et que l'attente dure**
  (`summon::WAITS_AT_LEAST`), elle vient se tenir debout **à côté du curseur, jamais dessous**,
  entière dans la part libre de l'écran, par son trajet ordinaire, dans un glitch ; elle y
  reste tant qu'une session attend (`Tracker::awaits_the_user`), `WAIT_LONGEST` au plus, sans
  timidité, puis reprend sa vie après une attente ordinaire. **Elle suit le curseur** (le lot
  16) : le curseur resté loin d'elle `summon::FOLLOW_AFTER` (3 s) sans interruption, elle le
  rejoint, par le même trajet, à côté de là où il est à son arrivée ; cela ne prolonge pas
  l'attente (`WAIT_LONGEST` compte depuis sa réponse au premier appel). Pas de va-et-vient :
  déjà près du curseur, elle ne bouge pas ; jamais deux arrivées près du curseur à moins de
  `FOLLOW_EVERY` (10 s), pour un appel ou pour le suivre (la seule règle d'espacement ;
  `COME_EVERY`, une venue par minute, est retirée). Le journal ne dit qu'une fois par attente
  chacune de ses réponses (« … elle est déjà près du curseur, elle y reste » compris ; « elle
  vient » à chaque venue), et « Claude Code attend encore : elle rejoint le curseur » quand
  elle le suit ; jamais une position. Une même attente envoie plusieurs appels : chaque
  message qui dit que Claude Code attend en est un (l'outil `AskUserQuestion`, une demande de
  permission, ses notifications d'attente, `permission_prompt` environ six secondes après la
  demande d'après sa documentation, `idle_prompt` une minute après la fin de sa réponse), et
  plusieurs sessions peuvent attendre à la fois. Elle ne vient pas
  cachée, tenue ou en vol, pendant qu'on se parle (micro, sa parole, champ de saisie), pendant
  une intro, sa case « Vivre sa vie » décochée, pendant une répétition, ni le curseur hors de
  son écran ; cachée, ou envoyée ailleurs par « Changer de place », pendant l'attente, elle n'y
  revient pas et ne le suit pas tant qu'elle dure, `WAIT_LONGEST` au plus. **Prise et posée
  ailleurs à la main pendant l'attente, elle recommence à le suivre** (décidé par l'utilisateur
  le 9 décembre 2026, après l'avoir vue rester où il l'avait posée) : tenue ou en vol, elle ne
  le suit pas ; posée, elle reste là au moins `FOLLOW_EVERY` (ce délai-là choisi par nous, vu
  et validé par lui le soir même : « Rejoint, c'est bien »), puis le rejoint dès que le curseur est loin d'elle depuis `FOLLOW_AFTER`, assise sur un bord
  comprise ; l'attente finie avant qu'elle soit repartie, elle garde là ses `BY_HAND`. La
  musique et `BY_HAND` ne la retiennent pas.
  Endormie, elle se réveille tout de suite, comme avant, et vient si l'attente dure. Une
  commande qui échoue dans la session principale, hors interruption
  (`Message::fails_in_main_session` : la même règle de session principale que son sourire), fait
  passer un glitch sur son dessin du moment, `JOLT_EVERY` au plus, jamais endormie. **De
  l'événement, rien de plus n'est lu ni écrit** : ni la question, ni l'outil, ni l'erreur ; le
  journal ne dit que ce qu'elle décide. Ni thread ni réveil de la boucle de plus, et la liste
  des fenêtres n'est pas lue pour venir. Limites connues : Claude Code ne signale pas une
  permission accordée, elle reste donc jusqu'à la fin de l'outil (`WAIT_LONGEST` au plus) ;
  Échap à une permission n'envoie rien, elle reste `WAIT_LONGEST` ; une fin d'outil perdue (un
  hook non remis) laisse l'attente ouverte jusqu'à la fin du tour, `WAIT_LONGEST` pour elle ;
  deux sous-agents du même type comptent comme un seul acteur ; la fin du tour d'un coéquipier
  finit aussi les attentes de la session principale ; ses durées comptent le temps de marche de
  la machine (`Instant` : pendant une veille, `WAIT_LONGEST` ne court pas ; vu le 9 décembre
  2026, près de quatre minutes de veille pendant une attente) ; une demande de permission remise après
  la réponse à sa question rouvrirait l'attente jusqu'à la fin du tour (les hooks sont
  asynchrones ; pas observé) ; la session principale qui lance un autre outil pendant qu'une
  de ses permissions attend la fait tenir pour refusée (comme avant) ; une commande qui sort en
  erreur sans gravité compte comme une erreur ; des coéquipiers lancés en sessions à part, sans
  `agent_id`, comptent comme la session principale ; quand elle guette, une bande décalée par
  le glitch peut sortir un instant de sa part cachée (la coupe au bord tient) ; un second écran
  n'a été essayé que sans écran. Après tout changement de ces réactions :
  `CAPRI_ASSETS=… cargo test -p capri-app --test claude_l_appelle -- --ignored` (la vraie app,
  ses quatre lieux d'essai, de faux événements par son canal : elle encaisse, elle répond à
  l'appel, et aucun des faux textes n'est dans sa sortie ni dans son journal ; elle apparaît à
  l'écran une trentaine de secondes et peut se téléporter près du vrai curseur). **La
  caresser** (le lot 15) : un va-et-vient du curseur sur ses cheveux, sans cliquer, la fait
  sourire debout, et fermer les yeux un moment assise ou allongée. **Aucune permission, aucun
  réveil de la boucle ni lecture du curseur de plus** : seulement la position que chaque pas
  lit déjà, et l'état des boutons du système (`desk::mouse_down`, sans permission, que
  `perch_view` lisait déjà) pendant un va-et-vient seulement. Un clic ou une prise l'emporte
  et annule. Rien tenue, en vol, pendant qu'on se parle, cachée, en chemin, en glissade,
  pendant une intro, tant que son bonjour attend, quand elle guette, ni assise sur la
  musique ; **endormie, une caresse ne la réveille pas**. Pour sa vie, elle compte comme un
  clic bref (on s'est occupé d'elle), sans réveiller. Une réaction par `CARESS_EVERY` au
  plus. Le journal n'en dit qu'une ligne quand elle réagit (« caressée : elle sourit »,
  « caressée : elle ferme les yeux »), jamais une position du curseur. Ses seuils sont des
  constantes nommées ; après tout changement de la reconnaissance ou de la zone de ses
  cheveux, sur ses vraies planches :
  `CAPRI_ASSETS=… CAPRI_PORTRAITS_DIR=… cargo test --release -p capri-app caress -- --ignored`
  (540 caresses reconnues dans ses trois poses, à trois tailles et trois cadences, aucun des
  faux positifs essayés, et ses portraits) ; ses yeux fermés sans saut de dessin sont vérifiés
  par un essai ordinaire d'`assets.rs`, qui se saute sans les images. Limites connues : ses yeux se
  ferment jusqu'à 2,5 s après la caresse ; un curseur qui zigzague dans une colonne étroite
  au-dessus d'elle peut la caresser ; jamais essayé avec une vraie souris ni un trackpad.
  **Son repos** : tranquille (ni clic, ni prise, ni caresse, ni conversation ;
  et, assise, pas de musique : debout, la musique ne change rien, comme toujours), elle s'allonge
  puis s'endort ; s'occuper d'elle la réveille (un clic, une prise, lui parler, Claude Code qui
  attend une réponse ; pas une caresse) ; tant qu'elle se repose, elle ne part pas d'elle-même, et « Changer de
  place » la réveille et la fait partir ; jamais plus de `LIE_LONGEST` (une heure) allongée
  d'affilée ; rassise ou réveillée, elle reste là une attente ordinaire. Endormie, elle doit
  coûter moins qu'éveillée (8 dessins par seconde allongée, 6 debout, contre 24). Elle ne
  commence à se reposer que case « Vivre sa vie » cochée, donc jamais pendant une répétition.
  **Guetter** : sans aucun bord où s'asseoir, cases « S'asseoir sur les fenêtres » et « Vivre
  sa vie » cochées, elle va guetter de derrière le côté d'une fenêtre plutôt que debout en bas
  de l'écran (par sa vie et par « Changer de place » ; jamais en la lâchant à la main, jamais
  pendant une répétition). S'asseoir reste son premier choix, dès qu'un bord convient. Elle
  sort de derrière le côté en glissant et s'y retire de même : son ancien dessin ne se montre
  jamais sur un côté. Elle n'y joue aucun geste (un clic n'y fait rien ; seul le glitch d'une
  erreur de Claude Code y passe, calculé sur son dessin du moment) et ne s'y repose pas.
  Son côté perdu sans geste (fenêtre fermée, recouverte, sortie de l'écran, plus la place)
  vaut `LOST` : elle est debout, entière, dans l'écran, et repart vite, debout en bas de
  l'écran compris ; jamais coupée dans le vide, jamais sans rien de visible. Une case
  décochée ou une taille trop grande vaut un geste (`BY_HAND`). **Sa pose est calculée à
  l'affichage sur ses vrais dessins debout : jamais une image générée, modifiée ni
  retournée.** Limites connues : « Vivre sa vie » décochée pendant qu'elle glisse ou qu'elle
  est cachée la fait apparaître entière d'un coup ; redressée par une prise près d'un bord de
  l'écran, son image peut en dépasser tant qu'on la tient.
  **Les bords de l'écran** : sans bord où s'asseoir ni côté de fenêtre, elle guette depuis le
  bord gauche ou droit de l'écran, avec la même pose, dans la part de l'écran que laissent la
  barre des menus, l'encoche et le Dock ; la case « S'asseoir sur les fenêtres » ne les concerne
  pas. **Debout reste toujours dans le tirage** dès qu'elle n'a aucun bord où s'asseoir, qu'elle
  puisse guetter derrière une fenêtre ou à un bord de l'écran (environ une fois sur quatre) :
  c'est debout qu'elle s'endort. **Sa timidité** : la souris qui s'approche pendant qu'elle
  guette la fait se retirer et ressortir ailleurs ; **on peut toujours l'attraper** (le curseur
  déjà sur elle, elle reste ; on peut la prendre pendant qu'elle se retire ; jamais plus de deux
  dérobades de suite, trois si on l'a voulue farouche, aucune si on l'a voulue sans timidité :
  la rubrique « Timidité » de la fenêtre de réglages, `shyness.json`, « Normale » sans lui) ; jamais timide quand elle a quelque chose à dire ou à montrer ; son
  bandeau s'en va avec elle. Ses distances et ses délais sont des constantes nommées. Limites
  connues : prise à un bord de l'écran, elle se redresse et son image en dépasse tant qu'on la
  tient ; « Vivre sa vie » décochée pendant qu'elle y guette la ramène d'un coup dans l'écran ;
  avec le Dock sur un côté, elle sort du bord intérieur du Dock ; un espace plein écran natif et
  plusieurs écrans n'ont pas été essayés.
- Aucun nom de modèle écrit en dur : il vient de l'utilisateur ou de la liste que donne le
  serveur. Même règle que pour les API : format et adresses d'un fournisseur se vérifient dans sa
  documentation, pas de mémoire (les sources de chaque adresse sont citées dans
  `capri_chat::brain`). Aucun en-tête qui présente l'app à un fournisseur (`HTTP-Referer`,
  `X-OpenRouter-Title`…). Le `User-Agent` que ureq envoie de lui-même (`ureq/<version>`) **reste**
  dans les requêtes du chat, par décision de l'utilisateur le 23 novembre 2026 : il ne nomme ni
  Capri ni l'utilisateur, la requête porte déjà sa clé, et des services refusent une requête qui
  n'en a pas (le « Browser Integrity Check » de Cloudflare, d'après sa documentation ; pas
  vérifié fournisseur par fournisseur). Seule la lecture des versions le retire, parce que rien
  d'autre n'y identifie quoi que ce soit.
- **Une clé est liée à l'adresse pour laquelle elle a été donnée.** Son compte dans le trousseau
  nomme le fournisseur et l'adresse, hôte et port (`openrouter@openrouter.ai:443` :
  `capri_chat::KeyAccount`, à ne jamais changer sans perdre les clés rangées). Elle n'est lue que
  par `keys::key_for(trousseau, fournisseur, adresse jointe)`, revient liée à son compte
  (`BoundKey`), et `capri_chat::key::authorization` refuse d'en faire un en-tête pour une autre
  adresse : `capri-net` la traite alors comme absente. Une clé rangée sans adresse par une version
  précédente (`key::legacy_account`) n'est jamais lue pour être envoyée : on la signale, on la
  retire ; pas de migration.
- **Les clés d'API** : uniquement dans le trousseau du système (service `Capri`, un compte par
  fournisseur et par adresse), par `capri_platform::keychain` et `keys`. Jamais dans `chat.json`
  ni aucun fichier, jamais dans le journal, jamais dans un message d'erreur ou une sortie de
  commande, jamais en argument de ligne de commande, jamais dans un champ de la fenêtre de
  réglages (son champ secret n'est jamais prérempli ; elle dit seulement s'il y a une clé pour
  l'adresse affichée). Ce qui y est tapé n'en sort que dans un `capri_core::form::Secret`, aussi
  masqué que `ApiKey`. `capri_chat::ApiKey` n'a pas de `Display`
  et son `Debug` la masque ; son texte ne sort que pour le trousseau et pour l'en-tête qui la
  porte (`key::KeyHeader`, au `Debug` masqué lui aussi : `Authorization: Bearer` pour le format
  d'OpenAI, `x-api-key` pour Anthropic).
  Une clé ne part qu'en `https://`, ou en `http://` vers cette machine même
  (`Endpoint::may_carry_secret`, vérifié par `capri-net` avant toute connexion) ; jamais vers un
  fournisseur qui n'en prend pas. Un message de fournisseur est masqué (`ApiKey::redact`) avant
  d'être cité. Celui d'un refus de la clé (401) est cité aussi, parce que lui seul dit pourquoi
  (clé inconnue, mal formée, révoquée), mais masqué jusqu'au moindre morceau
  (`redact_any_trace`) : des fournisseurs y rappellent le début ou la fin de la clé. Le journal
  de l'app ne contient jamais les traces
  `trace` de ureq (`NoWireLog` dans `journal.rs`), qui écrivent les octets échangés sans masque :
  ni sur la sortie d'erreur, ni dans le fichier du journal.
- **Le journal en fichier.** Seulement l'app à fenêtre (`journal::start`), jamais ses commandes de
  terminal, jamais `capri-hook`. Une seule exception : le programme de fin d'une mise à jour
  (`capri update finish`, `journal::start_finisher`), qui n'est pas une commande de terminal (l'app
  le lance, sur un geste), et n'ouvre le fichier qu'une fois l'ancienne Capri sortie ; refusé ou
  renonçant avant, il n'écrit rien (l'essai `journal_des_commandes` le lance hors d'une mise à
  jour). **Une seconde exception, l'installeur de Windows** (`capri-setup`, `capri_setup::journal`) :
  `setup.log`, à côté de `capri.log` (`capri_claude::places::setup_log_file`, la même règle de
  `CAPRI_CONFIG_DIR`), avec les mêmes garanties (borné à deux fichiers, `setup.log` et
  `setup.old.log` ; réservé à l'utilisateur ; jamais à travers un lien ; jamais une panne ; une
  ligne d'un seul `write`) ; il ne s'ouvre qu'à la première ligne, que le cœur ne donne qu'une fois
  le verrou d'instance tenu ; il n'écrit que les lignes du cœur et de son exécutant (des étapes,
  des hôtes, des chemins relatifs à l'installation, des nombres, des codes d'erreur), chacune
  précédée de l'heure en temps universel (calculée sans dépendance). Où : `~/Library/Logs/Capri/capri.log` sur macOS,
  `<dossier de Capri>/logs/capri.log` ailleurs, et `<CAPRI_CONFIG_DIR>/logs/capri.log` dès que
  `CAPRI_CONFIG_DIR` est posée, sur tous les systèmes (`capri_claude::places::log_file`) : les
  essais et les répétitions posent `CAPRI_CONFIG_DIR` et n'écrivent **jamais** dans le vrai
  `~/Library/Logs`. **Borné** : deux fichiers au plus (`capri.log`, `capri.old.log`), chacun d'au
  plus `capri_core::journal::MAX_BYTES` (1 Mio), la rotation au lancement et avant la ligne qui
  ferait dépasser la borne, même si une ligne se répète en boucle. **Réservé à l'utilisateur** :
  dossier créé en `0700`, fichier en `0600` (resserré s'il existait) sous Unix ; jamais écrit à
  travers un lien ni par-dessus autre chose qu'un fichier ordinaire (alors, pas de fichier, et
  elle continue). **Ce qui y est écrit d'un arrêt** : une erreur rendue par l'app à fenêtre
  (`journal::fatal`, au niveau `error`, « arrêt : » et toute sa chaîne de causes ; ces messages
  sont ceux de son code et des bibliothèques qui la lancent, chemins et refus du système, jamais
  ce qui se dit, une clé, une fenêtre d'une autre app ni une annonce de musique) ; une panique
  (`journal::watch_panics`) : son emplacement (fichier source, ligne, colonne) et le nom du fil,
  **jamais son message**, qui ne part que sur la sortie d'erreur ; une erreur de wgpu non
  capturée : son texte (voir `capri-render`), puis la panique. **Ce qui n'y est pas** : le
  message d'une panique, une panique pendant que ce fil écrit le fichier, un arrêt brutal sans
  panique (le système qui la tue, un abandon). Sans console (Explorateur, double-clic), la sortie
  d'erreur ne mène nulle part : le fichier est alors tout ce qui reste.
  **Jamais une panne d'elle** : quoi qu'il arrive au fichier, il cesse d'écrire, le dit une fois
  sur la sortie d'erreur, ne panique jamais (le verrou d'`env_logger` serait empoisonné : jamais
  d'`unwrap`, jamais de `log::…` depuis son écriture), et la sortie d'erreur continue. Chaque ligne
  est écrite tout de suite, sans tampon. Le même filtre (`RUST_LOG`) et le
  même format (celui d'`env_logger`, en temps universel) que la sortie d'erreur, qui ne change pas.
  Elle ne le relit jamais, et **rien n'en part nulle part** : ni réseau, ni cerveau, ni
  téléversement. **Les interdits du journal valent d'autant plus qu'il reste sur le disque** :
  jamais ce qui se dit (au micro, dans la conversation, la ligne du miroir : seulement sa
  longueur), jamais une clé, jamais le titre d'une fenêtre ni le nom d'une app, rien d'une
  annonce de musique, jamais les traces de ureq. Tout nouvel appel au journal se relit contre
  cette liste, **à tout niveau** : `info`, `warn` et `error` s'écrivent par défaut, et
  `RUST_LOG=debug` (ou `trace`) fait entrer les autres dans le fichier aussi (tous relus le 15
  novembre 2026). Des événements de Claude Code, le journal n'écrit que leur forme pour lui
  (`capri_claude::protocol::Message::for_log`, essayée avec un événement de chaque sorte plein de
  faux secrets) : la sorte d'événement, le nom de l'outil et le type de sous-agent s'ils ont la
  forme d'un nom, les catégories de Claude Code (`permission_prompt`, `rate_limit`) si elles en
  ont la forme, les durées, des longueurs, et une étiquette (`#` et huit chiffres hexadécimaux)
  pour chaque identifiant ; jamais le résumé d'un outil, le message d'une notification, l'erreur
  d'un outil, la ligne du miroir, le dossier de travail, le modèle ni un identifiant lui-même.
  Un nouvel événement, ou un nouveau champ d'événement, oblige à décider ce qui en est écrit (ni
  `_` ni `..` dans son `match`). Limite connue : un nom d'outil ou de sous-agent est écrit tel
  quel s'il a la forme d'un nom (Claude Code les tire de sa configuration : un nom d'outil MCP
  nomme son serveur).
- Trousseau et tests : un test qui touche au vrai trousseau est `#[ignore]`, n'utilise qu'un
  service réservé aux tests et nettoie derrière lui. Pour des essais en ligne de commande :
  `CAPRI_CONFIG_DIR=<dossier temporaire>` et `CAPRI_KEYCHAIN_SERVICE=<service d'essai>`, et ne
  jamais lire d'autre élément du trousseau. Aucun appel authentifié à un vrai fournisseur sans
  la clé et l'accord de l'utilisateur.
- Le canal du hook : socket Unix (Windows : named pipe) accessible au seul utilisateur, jamais
  un port TCP sans authentification.
- `capri-hook` ne doit **jamais gêner Claude Code** : rien sur la sortie standard (sauf, avec
  `--answer`, la réponse de l'utilisateur, et elle seule), toujours le
  code de sortie 0, une durée de vie bornée, miroir activé ou non, réglage lisible ou non, quelle
  que soit la taille de la réponse. Les hooks sont déclarés `async`, sauf celui de `--answer`.
- **Capri n'utilise jamais l'abonnement de l'utilisateur** : elle ne lance jamais Claude Code (ni
  `claude`, ni `claude -p`, ni une session), et aucun code ne doit le faire. Le cerveau Anthropic
  ne prend qu'une **clé d'API**, donnée par l'utilisateur et rangée dans le trousseau comme les
  autres : jamais un jeton OAuth, l'outil `ant`, `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` ni
  les identifiants de Claude Code. Son format (version `anthropic-version`, `max_tokens`, ce qu'on
  n'envoie pas : `temperature`, `top_p`, `top_k`, `thinking`, `fallbacks`) se vérifie dans la
  documentation d'Anthropic, citée dans `capri_chat::anthropic`, pas de mémoire. Aucun test ne
  contacte `api.anthropic.com`. C'est l'utilisateur qui parle à Claude Code dans ses propres
  sessions ; Capri y prend part par un style de sortie qu'il choisit lui-même, et par le miroir.
- Le style de sortie (`capri_claude::style`) ne s'écrit **que sur demande** (`capri hook style
  install`, ou le bouton de la fenêtre), dans `output-styles/` du dossier de Claude Code
  (`CLAUDE_CONFIG_DIR` respectée), d'un seul coup. On n'écrase ni ne retire jamais un fichier qui
  ne porte pas notre signature (le commentaire `# capri-managed` de son en-tête), ni un lien, ni
  ce qui n'est pas un fichier ordinaire. **Capri n'active pas le style** et ne touche pas à
  `settings.json` pour cela : elle dit quoi taper dans Claude Code (`/output-style Capri`, vérifié
  dans <https://code.claude.com/docs/en/output-styles>). Son texte est le nôtre, pas une citation
  de la série, et garde `keep-coding-instructions: true`.
- Le bandeau ne transmet ni n'affiche jamais le texte d'un prompt, le contenu d'un fichier ou la
  sortie d'une commande. Dans le doute, il se tait plutôt que d'affirmer quelque chose de périmé.
  Ni une question de Claude, ni une commande entière : d'un outil, un résumé d'une ligne, 200
  caractères au plus (la description d'une commande, ou son début si elle n'en a pas).
  **Deux exceptions, explicites, éteintes par défaut : répondre depuis Capri (règle suivante), et,
  étroite, le miroir.** Activé par l'utilisateur seulement
  (désactivé par défaut), il ne transmet que la ligne que Claude a écrite pour Capri (la dernière
  qui commence par `[Capri]` dans `last_assistant_message`, sur le `Stop` de la session
  principale, hors des blocs de code, bornée à 240 caractères), par le canal local réservé à
  l'utilisateur ; rien n'est gardé ni envoyé ailleurs, et le journal n'en écrit que la longueur
  (`protocol::Said` masque son `Debug`). Elle n'entre pas dans la conversation envoyée au cerveau
  de Capri. Ce qu'on ne peut pas garantir : cette ligne est écrite par Claude, qui pourrait y citer
  un nom de fichier ou un bout de résultat malgré les consignes du style. Miroir désactivé, le hook
  ne lit même pas la réponse, et la ligne envoyée est la même qu'avant le miroir.
- **Répondre depuis Capri** (`capri_claude::answer`, `capri_core::bubble`, `capri_ipc::ask`,
  `capri-hook --answer`, `capri_platform::BubbleWindow`, `answers_view`). La seconde exception à « le
  bandeau ne lit ni questions ni commandes », **éteinte par défaut**, allumée par l'utilisateur seul
  (rubrique « Claude Code »), qui dit avant ce qui est lu. Un clic y lance une commande sur son Mac :
  1. **Jamais une autorisation par défaut** : ni délai passé, ni erreur, ni touche. Au moindre doute,
     le hook sort sans un mot et la demande reste dans Claude. Pas de « Toujours autoriser », jamais
     `updatedPermissions`, jamais un `updatedInput` pour une autorisation : la commande lancée est
     celle de Claude. **Un refus porte `interrupt: true`** : Claude s'arrête et attend, comme sur
     « No » (comparé à l'écran et par l'événement `Interrupt`). Aucun événement suivi ne le dit :
     l'app le signale elle-même au suivi (`Tracker::stopped`), sinon Capri croirait qu'il attend ;
  2. tout ce que l'outil recevra est montré, entier et par `Text::code` (seule la description d'une
     commande est de la prose) ; une ligne coupée par la bulle porte « ↪ » en marge (`CodeView`). Ce
     qu'on ne sait pas montrer n'est pas transmis : une question avec **un champ de plus** que ceux de la
     documentation reste dans Claude (`Ask::questions`), et ce qui est trop long ou ne tient pas à
     l'écran lui est rendu sans retenir la suite (`is_showable`, `bubble::fits`). Une demande est
     composée une fois, jamais à chaque essai de lui trouver une place. Toute réponse passe par `Guard`,
     avec `NSEvent.timestamp` et `systemUptime` (la même horloge), y compris pendant les essais ;
     « visible » (`is_seen`) : `occlusionState`, écran allumé, session à l'écran et déverrouillée (cette
     dernière clé, `CGSSessionScreenIsLocked`, n'est pas documentée : absente, elle ne dit rien ; toute
     valeur autre que « faux » veut dire verrouillé, `is_unlocked`). Au moment du geste, sans attendre le
     pas suivant, `is_trusted` exige aussi qu'elle soit là où on l'a posée, un pas récent, et pas de
     veille depuis. Redevenue visible, elle est reposée loin de la souris ;
  3. la bulle ne prend ni le premier plan ni le clavier d'elle-même (⌃⌥R le lui donne). Un message de
     l'app tombé pendant qu'elle est ouverte s'affiche quand elle se ferme. Allumée mais pas démarrée
     (`answer::Running` : une autre Capri écoute déjà), la rubrique le dit ;
  4. le hook est branché sur `PermissionRequest`, jamais sur `PreToolUse` (Claude n'afficherait pas la
     question), et ne sollicite Capri que si l'état de la session (`sessions/<processus>.json`, **pas
     documenté**) dit `waiting` : sinon `claude -p` attendrait pour rien. Pour un **sous-agent**,
     Claude n'affiche rien tant qu'un hook attend : **toute demande qui porte `agent_id` reste dans
     Claude**, sans regarder cet état, qui vaut pour toute la session ;
  5. rien n'est gardé, ni écrit au journal à aucun niveau, ni donné au cerveau ou à la voix : le
     journal dit « autorisation » ou « question », combien attendent, et ce que la demande est
     devenue ;
  6. à revérifier à chaque version de Claude Code qui touche aux hooks. Après un changement de ce qui
     se voit : `capri answers shots <dossier>` (hors du dépôt ; ou l'essai ignoré `bulle_de_reponse`), qui vérifie aussi le parcours au
     clavier, ce que VoiceOver y trouve (noms, rôles, ordre, états ; AppKit lui présente la
     **cellule** d'un bouton : c'est elle qu'on nomme), ce que la garde refuse, et que des commandes
     voisines ne donnent jamais la même image ; code de sortie non nul au moindre échec. `CAPRI_ANSWERS_REHEARSAL=<fichier>` (version
     de débogage) joue dans la vraie bulle les gestes écrits dans ce fichier, par la même garde ;
     Capri et sa bulle y sont invisibles, et la vraie souris les traverse ;
  7. la vérification du programme en face (`capri_ipc::ask`) évite les erreurs, **pas un programme
     malveillant du même compte** : ne jamais écrire le contraire.
- Le protocole du hook n'évolue que par des champs facultatifs, sans changer de version : une
  Capri ancienne et un hook récent, ou l'inverse, se comprennent (testé avec une copie de
  l'ancien protocole).
- Au-dessus de sa tête, une seule chose à la fois : ce qu'on lui dit au micro d'abord, puis sa
  parole (on vient de lui parler, ou elle dit la ligne que Claude a écrite pour elle), puis un
  message de l'app, puis l'activité de Claude Code. La ligne de Claude passe après ce que
  l'utilisateur lui dit et ce qu'elle lui répond : arrivée pendant qu'elle parle, elle attend
  qu'elle ait fini (voix comprise) ; seule la plus récente attend, deux minutes au plus, et elle
  est oubliée si sa session repart, si on fait taire Capri, ou si le miroir est désactivé.
  Pendant qu'elle apparaît, la ligne de Claude et un message de l'app attendent qu'elle soit là
  (`Look::is_here`) ; pendant qu'elle s'efface, son bandeau s'en va avec elle, comme cachée.
  Pendant l'intro, rien n'apparaît au-dessus de sa tête (elle n'est pas encore là). Son bonjour
  est une prise de parole à elle, dite avant la ligne de Claude ; il est oublié si on lui parle,
  si on la fait taire ou si on la cache avant.
- **Son intro et son bonjour.** L'intro ne se joue qu'**au lancement**, une fois, ou **sur un
  geste**, « Voir une intro » dans son menu ; jamais quand on la montre après l'avoir cachée.
  C'est une suite : toujours le film « de tout près », puis une entrée tirée au sort (jamais
  deux lancements de suite la même). Elle ne prend jamais le focus. Le film laisse passer tous
  les clics ; pendant l'entrée, on peut l'attraper, ce qui la coupe (elle est tenue, sans saut,
  même prise hors de l'écran). La masquer coupe net (elle est cachée, une image vide présentée
  avant de cacher la fenêtre) ; lui parler coupe (elle est à sa place tout de suite, sans
  entrée) ; changer sa taille pendant l'entrée aussi ; quitter reste immédiat. Hors d'une intro,
  elle n'est jamais hors de l'écran (son corps peut dépasser d'un bord de l'écran quand elle y
  guette ; ce qui se voit d'elle, jamais). Jamais toutes les images du film à la fois, ni en mémoire ni
  sur la carte graphique (elles pèseraient 182 Mo) : une toile, et une image décodée à la fois,
  hors du thread principal ; l'intro finie, ni thread, ni réveil, ni mémoire de plus. **Le
  glitch du film est calculé à l'affichage**, sur les vrais dessins de l'artiste : jamais une
  image générée ni modifiée, et sa force se règle par une seule constante
  (`intro::glitch::STRENGTH`). Les entrées écrites par nous le sont de zéro, avec ses propres
  dessins : **rien des intros dessinées en code par d'autres projets** (« Door », « Hijack »,
  « Shatter », « Wake » du projet Capri), ni de « Peek », créditée à un autre auteur, ni du
  coucou de mochiiwuff, essayé puis refusé. Son bonjour ne se dit qu'après la suite **du
  lancement** jouée jusqu'au bout, sans que rien ne l'ait coupée, jamais après « Voir une
  intro » : une phrase de `capri_chat::greeting`, **écrite par nous, jamais une citation de la
  série**, sans aucun appel à un modèle, hors de la conversation envoyée à son cerveau, et
  jamais écrite dans le journal (c'est ce qu'elle dit) ; tant qu'il attend, elle ne commence
  aucun geste d'elle-même. La case « Intro au démarrage » coupe tout. `intro.json` ne retient
  que la case et le nom de la dernière entrée. Le journal n'en dit qu'une ligne pour la suite,
  avec nos noms et des nombres (« intro : jouée (de tout près, puis tombe du ciel)… »,
  « intro : coupée… », « intro : pas d'images… », « intro : pas de planches… »).
- **Ce qui s'affiche dans la bulle ou dans la fenêtre de réglages ne renvoie jamais à une commande
  de terminal** (`capri chat …`, `capri voice …`) : le but de la fenêtre est que personne n'ait à
  ouvrir un terminal. La bulle renvoie à « Réglages… » dans son menu, la fenêtre dit quoi faire
  sur place (« remets-la ci-dessus »). Seul un terminal garde ses commandes. Une phrase s'écrit
  une fois ; le conseil qui la termine se choisit par `capri_chat::Place` (`Terminal`, `Bubble`,
  `Window`), jamais en dupliquant la phrase. Ce qui se tape **dans Claude Code**
  (`/output-style Capri`, `/hooks`) n'est pas une commande de terminal : la fenêtre peut le dire. Là où la fenêtre ne sait pas encore faire la chose
  (personnalité `persona.md`…), le message peut citer le fichier ou la commande : ne pas promettre
  une rubrique qui n'existe pas.
- **⌘Q et ⌘H ne touchent jamais à Capri tant qu'un de ses panneaux est la fenêtre clé** : dans la
  fenêtre de réglages et dans le champ de saisie, ils ferment seulement ce panneau (comme ⌘W et
  Échap), parce que `EditKeysView` (`macos/edit_keys.rs`) les prend avant le menu par défaut de
  winit (Quitter, Masquer). Capri ne se quitte que par un geste dans son propre menu, « Quitter »,
  ou « Redémarrer pour passer à la … » une fois une mise à jour prête (et seulement si la nouvelle
  version a pris le relais), et ne se masque que par son propre raccourci. Tout nouveau panneau
  qui prend le clavier porte cette vue.
- Le `settings.json` de Claude Code appartient à l'utilisateur et à d'autres outils : toute
  modification passe par `capri_claude::settings` (réécriture à l'octet près, vérification) et
  par `hook_setup` (sauvegarde, écriture atomique). Jamais d'édition directe.
- CapriChooms/CapriCore (GPL-3.0) : on s'inspire de ses idées, on ne copie pas son code.
