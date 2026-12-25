### Les textes français du site. Les espaces avant « : » et dans les guillemets sont insécables.

## Le nom du produit et ceux des deux systèmes, écrits une seule fois.
-app = KeyXtend
-windows = Windows
-linux = Linux

## Le nom de la langue dans cette langue, qui donne aussi le sens de lecture, et le nom de la liste des langues.
language = Français
languages = Langues

page =
    .title = { -app }, le clavier qui s’utilise avec un pointeur

## La ligne de la couverture et de la page de titre, puis ce qui est écrit au dos de la première feuille.
title =
    .line = Le clavier qui s’utilise avec un pointeur
    .icon = L’icône de { -app } : une touche X devant une touche K.
imprint =
    .version = Version { $version }
    .free = Gratuit pour tous, pour { -windows } et { -linux }
    .letters = { notices.name } : touche « { desk.plain-word } », à la fin

## La page qui donne le nom de chaque partie.
contents = Dans ce livre

## Les 15 parties : le nom de chacune, celui de l’application s’il existe, et la phrase de sa première page.
start =
    .name = Premiers pas
    .learn = Installez { -app }, découvrez le clavier et placez-le où vous voulez.
type =
    .name = Écrire
    .learn = Écrivez dans tous vos programmes en cliquant seulement, de la première lettre aux majuscules, aux signes et aux raccourcis comme Ctrl+C.
mouse =
    .name = Souris
    .learn = Faites un clic droit et un glisser-déposer avec le bouton gauche seul.
scroll =
    .name = Défilement
    .learn = Parcourez les longues pages et les listes sans molette, lentement ou vite.
shortcuts =
    .name = Raccourcis et Marche/Arrêt
    .learn = Copiez, annulez ou fermez une fenêtre en un clic, et ouvrez la fenêtre qui éteint l’ordinateur.
words =
    .name = Suggestions de mots
    .learn = Terminez vos mots en un clic, et apprenez à { -app } ceux que vous utilisez.
copies =
    .name = { $app-clip-title }
    .learn = Retrouvez ce que vous avez copié, et collez-le de nouveau.
fill =
    .name = Remplissage rapide
    .learn = Gardez ce que vous écrivez souvent, comme votre adresse, verrouillé sur votre ordinateur et prêt à être inséré.
selected =
    .name = Texte sélectionné
    .learn = Copiez, coupez, traduisez ou remplacez le texte sélectionné, avec les petites touches qui s’affichent à côté.
voice =
    .name = Dictée
    .learn = Parlez : vos mots s’écrivent là où vous tapez.
snip =
    .name = Capture et enregistrement
    .learn = Prenez une image de votre écran, marquez ce qui compte, ou enregistrez une vidéo.
look =
    .name = Apparence et paramètres
    .learn = Choisissez un thème, une taille et des sons, et réglez chaque partie à votre goût.
systems =
    .name = { -windows }, { -linux } et Mac
    .learn = Voyez ce qui change d’un système à l’autre, et ce qui ne marche pas encore.
wrong =
    .name = En cas de problème
    .learn = Partez de ce que vous voyez à l’écran, et trouvez quoi faire.
about =
    .name = À propos, vie privée et remerciements
    .learn = Découvrez qui fait { -app }, ce qui reste sur votre ordinateur, et les travaux sur lesquels il s’appuie.

## Ce que les pages de chaque partie ont en commun : les premiers mots des notes, et si une chose marche.
note =
    .good = Bon à savoir.
    .careful = Attention.
    .linux = Sous { -linux }.
works =
    .yes = Oui.
    .partly = En partie.
    .later = Pas encore.
    .no = Non.

## Premiers pas. Comment marche le clavier, vu en entier, et le menu de son icône.
start-how =
    .name = Comment ça marche
    .seen = Le clavier entier : une barre de boutons en haut, les lettres dessous, et un bloc de touches à images à droite.
    .how = Chaque clic sur une touche va au programme où vous écrivez. Le clavier reste au-dessus des autres fenêtres.
    .clock = Il n’a pas de bouton dans la barre des tâches. Son icône, la touche X, est à côté de l’heure : un clic ouvre ce menu.
    .menu = Le menu de l’icône, avec le pointeur sur { $app-tray-show }.
    .tongue = Le clavier parle la langue où vous écrivez, et ce menu celle de { -windows }.
    .larger = Les images agrandissent parfois ce qu’elles montrent.

## Premiers pas. Quel téléchargement pour qui.
start-which =
    .name = Lequel télécharger ?
    .full = Pour mon ordinateur
    .full-how = L’installateur, avec les pleins pouvoirs : il reste aussi au-dessus du menu Démarrer, et écrit dans les programmes lancés en administrateur.
    .simple = Pour mon ordinateur, sans certificat
    .simple-how = L’installateur, de la manière simple : sans ces deux pouvoirs.
    .zip = Là où je ne peux rien installer
    .zip-how = Le dossier ZIP, sans administrateur.
    .adds = Qu’ajoutent les pleins pouvoirs ?
    .adds-how = Un certificat, « { -app } on this PC », dans la liste de confiance de cet ordinateur. Il ne vaut que pour { -app }, et part avec lui.
    .need = Que me faut-il ?
    .need-how = { -windows } 11 sur Intel ou AMD. Pour { -linux }, voir « <a name="systems">{ systems.name }</a> ».

## Premiers pas. La leçon : télécharger, avec les deux questions de Windows dites avant qu’elles arrivent.
start-download =
    .name = Le télécharger
    .what = Prenez-le seulement sur ce site ou sa page GitHub. Une copie d’ailleurs n’est pas la nôtre.
    .one = Près du livre, cliquez sur la touche { -windows }, puis sur « { get.installer } ».
    .above = Cliquez plus haut sur « { get.installer } ».
    .held = Le navigateur retient le fichier ? Cliquez sur les trois points à côté, puis sur « Conserver ». S’il redemande, affichez la suite et confirmez.
    .two = Ouvrez le fichier « { -app }-Setup… » reçu.
    .three = { -windows } peut afficher un avertissement bleu : cliquez sur « Informations complémentaires », puis sur « Exécuter quand même ».
    .four = { -windows } demande votre accord : dites oui.
    .why-name = Pourquoi cet avertissement ?
    .why = Le fichier est nouveau, sans signature payante.
    .careful = Smart App Control, un gardien sur certains PC, peut le refuser, sans exception.

## Premiers pas. La leçon : installer.
start-install =
    .name = L’installer
    .what = Quelques pages, où le clic gauche suffit.
    .one = Choisissez votre langue, puis cliquez sur Suivant à la page d’accueil.
    .two = Lisez l’accord, acceptez-le et cliquez sur Suivant.
    .three = Laissez cochée l’ouverture avec { -windows } et cliquez sur Suivant : le clavier est toujours là.
    .four = Cliquez sur « Oui, les pleins pouvoirs » ou « Non, la manière simple », puis sur Installer. Voir « <a name="which">{ start-which.name }</a> ».
    .five = À la dernière page, laissez la case cochée et cliquez sur Terminer.
    .signin = La page de l’installateur avec la case cochée « Démarrer { -app } à chaque ouverture de session sur ce PC » et, en bas, le bouton « Suivant ».
    .powers = La question de l’installateur sur les pleins pouvoirs : « Oui, les pleins pouvoirs » est choisi, « Non, la manière simple » est dessous, et le bouton « Installer » est en bas.
    .finish = La dernière page de l’installateur avec la case cochée « Démarrer { -app } » et, en bas, le bouton « Terminer ».
    .done-name = C’est réussi
    .done = quand le clavier est en bas de votre écran. { -app } et ses paramètres sont aussi dans le menu Démarrer.
    .open-name = { -app } est déjà ouvert ?
    .open = L’installateur demande avant de le fermer.

## Premiers pas. La leçon : les quatre parties du clavier.
start-parts =
    .name = Ses quatre parties
    .what = Chacune a son travail.
    .one = <a name="bar">La barre du haut</a> déplace le clavier, change sa taille et le range.
    .two = Le grand bloc écrit, comme un vrai clavier.
    .three = <a name="side">Le bloc de droite</a> : la souris et les outils.
    .four = Le coin rond : <a name="size">la taille</a>.
    .corner = Le bas du clavier à droite, avec le pointeur sur son coin rond.
    .name-name = Une touche sans mot ?
    .name-how = Laissez le pointeur dessus un instant : son nom s’affiche.

## Premiers pas. La leçon : la barre du haut.
start-bar =
    .name = La barre du haut
    .what = Ses boutons, vus de près.
    .one = Lune ou soleil : couleurs <a name="mode">sombres ou claires</a>.
    .two = Les deux loupes : un peu plus petit ou plus grand.
    .three = <a name="size">{ $app-size-s }, { $app-size-m }, { $app-size-l }</a> : petit, moyen, grand.
    .four = − : le clavier devient <a name="away">une petite bulle</a>.
    .five = × : le clavier se cache.
    .seen = Le bout droit de la barre : le bouton du menu, une lune ou un soleil, une loupe avec −, les lettres { $app-size-s }, { $app-size-m } et { $app-size-l }, une loupe avec +, puis − et ×.
    .left-name = À son bout gauche.
    .left = Six points <a name="move">déplacent le clavier</a>. Les mots qui suivent finissent ce que vous écrivez.

## Premiers pas. La leçon : le bloc de droite.
start-side =
    .name = Le bloc de droite
    .what = Ce livre explique chacune.
    .one = <b>{ $app-label-rclick }</b>, <b>{ $app-label-grab }</b>, <b>{ $app-label-shortcuts }</b>.
    .two = <b>{ $app-key-dpad }</b>, tout rond. À côté, du haut vers le bas : <b>{ $app-label-mic }</b>, <b>{ $app-label-clip }</b>, <b>{ $app-label-snip }</b>.
    .three = <b>{ $app-label-fill }</b>, <b>{ $app-label-settings }</b>, <b>{ $app-label-power }</b>.
    .seen = Le bloc à droite des lettres : trois touches, un pavé rond à quatre flèches avec trois touches à côté, puis encore trois touches.
    .grey-name = Une touche grise
    .grey = est désactivée, ou n’a rien à faire pour l’instant. Laissez le pointeur dessus pour lire pourquoi.

## Premiers pas. La leçon : les premiers mots.
start-first =
    .name = Écrire vos premiers mots
    .what = Essayez dans un e-mail.
    .one = Cliquez là où vous voulez écrire : un trait fin y clignote.
    .two = Cliquez sur les lettres : elles s’y écrivent.
    .three = Pour une majuscule, cliquez d’abord sur { $app-label-shift }, la large flèche.
    .line = Une ligne de texte, avec le trait fin après sa dernière lettre.
    .shift = Le bas du clavier à gauche : { $app-label-shift } est allumée, avec le pointeur dessus.
    .wrong-name = Une lettre de trop ?
    .wrong = { $app-key-bksp }, la large touche au bout de la première rangée, l’efface.
    .fast-name = Plus vite.
    .fast = Votre mot est déjà au-dessus des touches ? Cliquez dessus : voir « <a name="words">{ words-finish.name }</a> ».

## Premiers pas. La leçon : la bulle, le clavier caché, et comment le rappeler.
start-away =
    .name = Le ranger et le rappeler
    .what = Voyez tout votre écran. Un clic ramène le clavier.
    .one = Cliquez sur − dans la barre.
    .two = Une bulle ronde attend dans le coin de l’écran. Cliquez dessus : le clavier revient.
    .three = Ou cliquez sur × : le clavier se cache. { -app } continue de tourner.
    .four = Pour le rappeler, cliquez sur son icône à côté de l’heure, la touche X.
    .five = Cliquez sur { $app-tray-show }.
    .bubble = La bulle dans le coin de l’écran : l’icône de { -app } dans un cercle, avec le pointeur dessus.
    .side-name = L’autre coin ?
    .side = Dans les <a name="open">{ $app-label-settings }</a>, ouvrez <b>{ $app-set-section-keyboard }</b> et choisissez le { $app-set-keyboard-bubble-corner }.
    .lost-name = Pas d’icône ?
    .lost = { -windows } la garde parfois derrière la petite flèche à côté de l’heure. Ouvrir { -app } depuis le menu Démarrer ramène aussi le clavier.

## Premiers pas. La leçon : déplacer le clavier.
start-move =
    .name = Le déplacer
    .what = Trois gestes, sans tenir le bouton.
    .one = Cliquez sur les six points, au bout gauche de la barre.
    .two = Bougez le pointeur : le clavier suit.
    .three = Cliquez encore : il reste là.
    .grip = Le haut du clavier à gauche, avec le pointeur sur les six points.
    .good = Il ne peut pas quitter l’écran, et il retient sa place.
    .size-name = Trop petit ou trop grand ?
    .size = Voir « <a name="size">{ look-size.name }</a> ».

## Premiers pas. La leçon : l’ouverture avec Windows, et quitter.
start-auto =
    .name = Démarrage et arrêt
    .what = Au départ, { -app } s’ouvre à chaque session.
    .three = Cliquez sur l’interrupteur de { $app-set-system-sign-in } pour changer cela.
    .row = La ligne { $app-set-system-sign-in } avec son interrupteur.
    .quit-name = Pour fermer { -app } vraiment.
    .quit = Plus bas sur la même page, cliquez sur { $app-set-system-quit }. Le menu Démarrer l’ouvre de nouveau.
    .careful = Vous n’écrivez qu’avec { -app } ? Laissez-le activé.

## Premiers pas. La leçon : les nouvelles versions.
start-update =
    .name = Une nouvelle version
    .what = Il ne change jamais seul : il peut vous prévenir.
    .one = Au premier démarrage, il demande s’il peut vérifier : cliquez sur { $app-button-yes } ou { $app-button-no }.
    .two = Si oui, il regarde environ chaque semaine et vous prévient : cliquez sur { $app-button-open-page }.
    .three = <a name="download">Téléchargez-la</a> et installez-la.
    .ask = La question au-dessus du clavier, avec { $app-button-yes } et { $app-button-no }.
    .read-name = Que lit-il ?
    .read = Un petit fichier sur GitHub, qui voit alors votre adresse Internet.
    .change-name = Changer d’avis ?
    .change = <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-system }</b>, <b>{ $app-set-system-about }</b>, { $app-set-system-look }. { $app-set-system-look-now }, au même endroit, vérifie tout de suite.

## Premiers pas. La leçon : les pleins pouvoirs plus tard.
start-powers =
    .name = Pleins pouvoirs plus tard
    .what = La manière simple ne vous suffit plus ?
    .one = Une bannière le dit à chaque démarrage : { $app-button-got-it } la ferme, { $app-button-no-more } l’écarte pour de bon.
    .two = Pour changer, <a name="download">téléchargez</a> l’installateur et ouvrez-le de nouveau.
    .three = Choisissez cette fois les pleins pouvoirs.
    .banner = La bannière au-dessus du clavier, avec { $app-button-got-it } et { $app-button-no-more }.
    .back-name = Revenir en arrière ?
    .back = Mêmes étapes, autre réponse.
    .again-name = Pour revoir la bannière.
    .again = <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-system }</b>, <b>{ $app-set-control-advanced }</b>, { $app-set-system-simple-note }.

## Premiers pas. La leçon : le dossier qui ne s’installe pas.
start-zip =
    .name = S’en servir sans installer
    .what = Un dossier, à emporter aussi sur une clé USB.
    .one = À côté de ce livre, cliquez sur la grande touche { -windows }, puis sur « { get.portable } ».
    .above = Dans « <a name="download">{ start-download.name }</a> », cliquez sur « { get.portable } ».
    .two = Ouvrez le fichier, puis cliquez sur « Extraire tout » en haut de la fenêtre.
    .three = Dans le nouveau dossier, ouvrez { -app }. Un avertissement bleu ? Voir « <a name="download">{ start-download.name }</a> ».
    .keeps-name = Tout au même endroit.
    .keeps = Vos réglages restent dans son dossier « data ».
    .less-name = La manière simple seulement.
    .less = Il reste sous le menu Démarrer, n’écrit pas dans les programmes lancés en administrateur, et ne s’ouvre seul que si vous <a name="auto">l’activez</a>.
    .careful = Les copies gardées, les mots appris et { fill.name } ne s’ouvrent que sur l’ordinateur et le compte qui les ont écrits.

## Premiers pas. La leçon : l’enlever.
start-remove =
    .name = L’enlever
    .what = { -windows } l’enlève comme tout autre programme.
    .one = Cliquez sur Démarrer, puis sur Paramètres, « Applications » et « Applications installées ».
    .two = Près de { -app }, cliquez sur les trois points, puis sur « Désinstaller ». Dites oui jusqu’à la question sur vos données.
    .three = « Les garder » est déjà choisi. « Les supprimer » efface pour toujours vos réglages, les copies gardées, les mots appris, { $app-fill-title } et les captures de son dossier.
    .careful = Prévoyez un autre clavier, comme le Clavier visuel de { -windows }.
    .gone-name = Que reste-t-il ?
    .gone = Rien de l’installation, pas même le certificat. Les données des autres personnes de cet ordinateur restent.

## Premiers pas. Ce qui marche ou non.
start-works =
    .untried = Pas essayé.
    .only = { -app } est mon seul clavier
    .only-how = Laissez activée son ouverture avec { -windows }.
    .share = Plusieurs personnes se servent de cet ordinateur
    .share-how = Chacune a ses propres réglages.
    .admin = Écrire dans un programme lancé en administrateur
    .admin-how = Seulement avec les pleins pouvoirs.
    .lock = Écrire sur l’écran d’ouverture de session
    .lock-how = { -windows } y a son propre clavier.
    .ten = S’en servir sous { -windows } 10
    .ten-how = Il démarre peut-être, mais personne ne l’a essayé.
    .arm = S’en servir avec un processeur ARM
    .arm-how = L’installateur n’accepte qu’Intel et AMD.

## Premiers pas. Des questions, chacune avec sa réponse.
start-asks =
    .free = Est-ce vraiment gratuit ?
    .free-so = Oui, à la maison, à l’école et au travail.
    .friend = Puis-je le donner à un ami ?
    .friend-so = Oui : le fichier tel quel, et sans argent.
    .data = Une nouvelle version efface-t-elle mes réglages ?
    .data-so = Non, ils restent tels quels.
    .self = Se met-il à jour tout seul ?
    .self-so = Non, c’est voulu. Vous téléchargez vous-même chaque version.
    .net = A-t-il besoin d’Internet ?
    .net-so = Pour le télécharger, et pour <a name="about">quelques fonctions</a> que vous activez vous-même.
    .reader = Marche-t-il avec un lecteur d’écran ?
    .reader-so = Le Narrateur de { -windows } lit les touches et les paramètres. NVDA n’a pas été essayé.

## Écrire. Comment marchent les touches.
type-how =
    .name = Comment ça marche
    .letters = Les touches montrent les lettres de la langue où vous écrivez. Avec une autre langue, elles changent.
    .press = Une touche écrit dès que vous appuyez. Si votre main glisse, rien n’est perdu.
    .follow = Chaque programme peut avoir sa langue : le clavier suit celui qui est devant.

## Écrire. La leçon : écrire et corriger.
type-write =
    .name = Écrire et corriger
    .what = Cliquez d’abord dans votre texte.
    .one = Cliquez sur les lettres.
    .two = { $app-key-space } : un blanc.
    .three = { $app-key-bksp } efface la lettre avant le trait, { $app-label-del } celle d’après.
    .four = { $app-key-enter } : une nouvelle ligne.
    .five = Les quatre flèches déplacent le trait.
    .end = Le bout droit du bloc des lettres : { $app-key-bksp }, { $app-key-enter } et les quatre flèches.

## Écrire. La leçon : les majuscules.
type-capitals =
    .name = Les majuscules
    .what = Une seule, ou plusieurs.
    .one = Cliquez sur <b>{ $app-label-shift }</b>, la large flèche. Elle s’allume, et les touches passent en majuscules.
    .two = Cliquez sur la lettre : la lumière s’éteint seule. Un second clic sur <b>{ $app-label-shift }</b> l’éteint aussi.
    .three = Pour plusieurs, cliquez sur { $app-label-caps }. Cliquez encore pour arrêter.
    .board = Le clavier entier pendant que { $app-label-shift } est allumée : ses lettres sont des majuscules.
    .caps = Le côté gauche du clavier : { $app-label-caps } est allumée, avec le pointeur dessus.

## Écrire. La leçon : les autres signes d’une touche.
type-signs =
    .name = Signes et accents
    .what = Une touche peut montrer deux petits signes de plus.
    .one = Celui en haut à gauche : cliquez d’abord sur <b>{ $app-label-shift }</b>, puis sur la touche.
    .two = Celui en bas à droite : cliquez d’abord sur { $app-label-altgr }, à droite de la longue touche.
    .three = Un accent comme ^ sur sa propre touche : cliquez dessus, puis sur sa lettre.
    .near = Trois touches de la première rangée, de près, avec un grand signe et de petits signes dans les coins.
    .altgr = Les touches à droite de la longue touche : { $app-label-altgr } est allumée, avec le pointeur dessus.
    .marks-name = Les signes de l’arabe
    .marks = sont sur un petit cercle en pointillé. Cliquez sur <b>{ $app-label-shift }</b> pour les voir.

## Écrire. La leçon : une autre langue.
type-language =
    .name = Écrire une autre langue
    .what = Sa touche est à gauche de la longue touche.
    .one = Cliquez sur son côté droit : la suivante vient.
    .two = Cliquez sur son côté gauche : la précédente revient.
    .three = Les lettres changent aussitôt, dans votre programme aussi.
    .key = La touche de la langue, avec le pointeur sur son côté droit.
    .board = Le clavier entier avec les lettres d’une autre langue.
    .more-name = Il manque une langue ?
    .more = Ajoutez-la dans les paramètres de langue de { -windows }. Elle s’affiche ensuite ici toute seule.

## Écrire. La leçon : les trois modèles de la touche de la langue.
type-langkey =
    .name = Changer la touche de langue
    .what = Choisissez ce que fait un clic dessus.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur <b>{ $app-set-section-languages }</b>.
    .three = Cliquez sur un des trois modèles.
    .cards = Trois cartes. Chacune montre une touche de langue, son nom et ce que fait un clic dessus.

## Écrire. La leçon : deux touches ensemble.
type-together =
    .name = Deux touches ensemble
    .what = Ici Ctrl+C, qui copie ce qui est sélectionné.
    .one = Cliquez sur <b>{ $app-label-ctrl }</b> : elle s’allume et attend.
    .two = Cliquez sur C. Les deux agissent ensemble, et la lumière s’éteint.
    .three = Pour trois touches, comme Ctrl+Maj+T, allumez les deux premières, puis cliquez sur la dernière.
    .key = Les rangées du bas du clavier, avec le pointeur sur la troisième lettre à partir de la gauche.
    .win-name = Le menu Démarrer :
    .win = cliquez deux fois sur la { $app-key-win-windows }.
    .short-name = En un seul clic :
    .short = les paires les plus utiles sont dans « <a name="shortcuts">{ shortcuts.name }</a> ».

## Écrire. La leçon : garder une touche enfoncée.
type-hold =
    .name = Garder l’appui
    .what = Pour remplir une ligne, ou la vider.
    .one = Gardez le bouton enfoncé sur une touche. Après { $set-keyboard-repeat_delay_ms }, elle continue seule.
    .two = Relâchez : elle s’arrête.
    .three = Trop tôt, ou des lettres en double ? Dans <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-keyboard }</b>, allongez { $app-set-keyboard-repeat-delay-ms } avec +.
    .four = Trop vite ? Cliquez aussi sur + à la ligne { $app-set-keyboard-repeat-every-ms }.
    .key = Le bout de la première rangée : { $app-key-bksp } est enfoncée, avec le pointeur dessus.
    .rows = Les lignes { $app-set-keyboard-repeat-delay-ms } et { $app-set-keyboard-repeat-every-ms }, chacune avec − et +.

## Écrire. Ce qui marche ou non.
type-works =
    .slip = Ma main glisse de la touche
    .slip-how = La touche compte quand vous appuyez. Relâchez où vous voulez.
    .secret = Écrire un mot de passe
    .secret-how = Avec un cadenas au-dessus des touches, rien n’est appris ni proposé. Pas de cadenas ? Voir « <a name="words">{ words-password.name }</a> ».
    .deaf = Un programme n’affiche pas les lettres
    .deaf-how = Ouvrez le programme. Dans <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-keyboard }</b>, <b>{ $app-set-control-advanced }</b>, { $app-set-keyboard-key-apps }, cliquez dessus, puis sur <b>{ $app-set-control-add }</b>.
    .home = Origine, Fin, ou un pavé numérique
    .home-how = Ils manquent, pour de grandes touches.
    .asia = Le chinois, le japonais ou le coréen
    .asia-how = { -app } ne sait pas les écrire.

## Écrire. Des questions, chacune avec sa réponse.
type-asks =
    .fkeys = Où sont F1 à F12 ?
    .fkeys-so = À la dernière page des <a name="shortcuts">raccourcis</a>.
    .at = Où est le signe @ ?
    .at-so = Sur une des touches, en petit. Sur un clavier français, { $app-label-altgr } le donne.
    .saved = Ce que j’écris est-il enregistré ?
    .saved-so = Non. { -app } n’apprend que des mots et des adresses e-mail, pour les suggestions. Ils restent ici.
    .wrong = D’autres lettres que celles des touches ?
    .wrong-so = Le programme a gardé sa langue. Cliquez encore une fois sur la touche de la langue.
    .real = Puis-je garder un vrai clavier ?
    .real-so = Oui, les deux marchent côte à côte.
    .mine = Connaît-il ma langue ?
    .mine-so = Toute langue de clavier de { -windows }. Essayées à la main : l’anglais, le français et l’arabe.

## Souris. Comment marchent ses deux touches, avec le clavier et les deux touches de près.
mouse-how =
    .name = Comment ça marche
    .seen = Le clavier. { $app-label-rclick } et { $app-label-grab } sont les deux premières touches du bloc de droite.
    .how = Avec deux touches, le bouton gauche fait le travail des deux.
    .rclick = { $app-label-rclick } : un appui long, sans bouger, ouvre le menu.
    .grab = { $app-label-grab } : un clic prend une chose, et le suivant la dépose.
    .tip = Ces touches n’ont pas de mot. Laissez le pointeur dessus un instant pour lire leur nom.

## Souris. La liste de ses leçons.
mouse-list =
    .name = Que voulez-vous faire ?

## Souris. Ce qu’il faut faire avant le premier clic, et le mot de passe que Linux peut demander.
mouse-before =
    .name = Avant de commencer
    .what = Sous { -windows }, tout est prêt. { -linux } peut demander un mot de passe, une seule fois.
    .one = Cliquez sur { $app-label-rclick }. Si la touche s’allume, tout est prêt.
    .two = Si { -linux } ouvre une fenêtre de mot de passe, tapez celui de votre compte { -linux }.
    .three = Après le mot de passe, cliquez de nouveau sur la touche : elle s’allume.
    .good = Seul { -linux } reçoit le mot de passe, jamais { -app }. Si vous avez installé { -app } avec son fichier .deb, { -linux } ne demande rien.
    .careful = Sur GNOME, { -app } ne peut pas écrire dans cette fenêtre. Sans vrai clavier, activez d’abord celui de GNOME, dans ses réglages d’accessibilité.
    .mouse-name = Il faut une souris.
    .mouse = Sous { -linux }, un pavé tactile ou un stylet seul ne suffit pas.

## Souris. La leçon : un clic droit.
mouse-menu =
    .name = Faire un clic droit
    .what = Il ouvre le menu d’un fichier, d’un mot ou du Bureau, avec le bouton gauche seul.
    .one = Cliquez sur { $app-label-rclick }, en haut à droite du clavier, jusqu’à ce qu’elle s’allume.
    .two = Placez le pointeur sur la chose voulue.
    .three = Gardez le bouton gauche enfoncé sans bouger : un anneau se referme autour du pointeur.
    .four = Après { $set-mouse-hold_ms }, l’anneau éclate et le menu s’ouvre : relâchez.
    .five = Cliquez sur votre choix. Votre menu est différent de celui-ci.
    .key = Le bloc de touches à droite des lettres : { $app-label-rclick } est allumée, avec le pointeur dessus.
    .ring = Le pointeur sur un fichier, et l’anneau qui se referme autour de lui.
    .open = Le menu ouvert près du pointeur pendant que l’anneau éclate.
    .leave-name = Rien pour vous ?
    .leave = Cliquez à côté du menu : il se ferme.
    .good = La touche reste allumée, même après un redémarrage, et sa petite image suit le pointeur. Cliquez de nouveau dessus pour l’éteindre.
    .careful = Si vous relâchez dès que l’anneau apparaît, c’est un clic normal. Si vous bougez, c’est un glissement normal.
    .linux = La première fois, le système peut demander <a name="before">votre mot de passe</a>. Un pavé tactile seul ne suffit pas : utilisez une souris.

## Souris. La leçon : déplacer une chose en deux clics, et ce qui l’arrête ou la copie.
mouse-grab =
    .name = Déplacer en cliquant
    .what = Déplacez un fichier, une fenêtre par sa barre du haut ou tout ce qui se fait glisser, sans maintenir le bouton.
    .one = Cliquez sur { $app-label-grab }, en haut à droite du clavier, jusqu’à ce qu’elle s’allume.
    .two = Cliquez une fois sur la chose et relâchez : « { $app-badge-holding } » s’affiche près du pointeur.
    .three = Placez le pointeur au nouvel endroit, sans tenir le bouton.
    .four = Cliquez encore une fois : la chose est déposée là, et la touche s’éteint.
    .key = Le bloc de touches à droite des lettres : { $app-label-grab } est allumée, avec le pointeur dessus.
    .carry = Un fichier en chemin vers un dossier, avec « { $app-badge-holding } » à côté du pointeur.
    .dropped = Le pointeur sur le dossier, qui contient maintenant le fichier.
    .good = Un clic sur la touche vaut pour un seul déplacement. Cliquez de nouveau dessus avant le suivant.
    .copy-name = Pour copier un fichier.
    .copy = Cliquez d’abord sur { $app-label-ctrl }, puis sur { $app-label-grab }, et continuez comme ci-dessus. Le dossier reçoit une copie, et le fichier reste à sa place.
    .careful = Vous avez pris la mauvaise chose ? Cliquez de nouveau sur { $app-label-grab } : elle revient à sa place, si son application le permet. Toute autre touche de { -app } fait de même.
    .linux = Faites d’abord « <a name="before">{ mouse-before.name }</a> ».

## Souris. La leçon : sélectionner un texte en deux clics.
mouse-text =
    .name = Sélectionner en cliquant
    .what = Sélectionnez un mot ou tout un paragraphe sans maintenir le bouton, pour le copier, le changer ou l’effacer.
    .two = Cliquez juste avant la première lettre voulue.
    .three = Placez le pointeur juste après la dernière lettre voulue : le texte se sélectionne au passage.
    .four = Cliquez encore : il reste sélectionné.
    .line = Une ligne de texte, sélectionnée sauf le premier mot et le point final, avec le pointeur à la fin.
    .word-name = Un seul mot.
    .word = Sans { $app-label-grab } : cliquez deux fois dessus, rapidement.
    .use-name = Et maintenant ?
    .use = De petites touches pour le copier ou le couper peuvent s’afficher à côté : voyez « <a name="selected">{ selected.name }</a> ».
    .long-name = Un texte long.
    .long = Laissez la touche de l’étape 1 éteinte. Cliquez avant la première lettre, faites <a name="scroll">défiler</a> jusqu’à la fin, cliquez sur { $app-label-shift }, puis après la dernière lettre.

## Souris. La leçon : plusieurs choses à la fois.
mouse-several =
    .name = Choisir plusieurs choses
    .what = Choisissez deux fichiers ou plus, pour les ouvrir, les copier ou les supprimer ensemble.
    .one = Cliquez sur { $app-label-ctrl }, en bas à gauche du clavier, jusqu’à ce qu’elle s’allume.
    .two = Cliquez sur un fichier : { $app-label-ctrl } s’éteint.
    .three = Recliquez sur { $app-label-ctrl }, puis sur le fichier suivant : les deux sont sélectionnés.
    .key = Le bas du clavier à gauche : { $app-label-ctrl } est allumée, avec le pointeur dessus.
    .files = Quatre fichiers. Deux qui ne se touchent pas sont choisis, et le pointeur est sur le second.
    .more-name = Plus de deux.
    .more = Cliquez de nouveau sur { $app-label-ctrl } avant chaque fichier : la touche ne vaut que pour un clic.
    .row-name = Plusieurs à la suite.
    .row = Cliquez sur le premier fichier, puis sur { $app-label-shift }, la large flèche au-dessus de { $app-label-ctrl }, puis sur le dernier : ceux du milieu sont choisis aussi.
    .careful = Laissez ici { $app-label-grab } éteinte : allumée, elle prend le fichier au clic.
    .linux = Faites d’abord « <a name="before">{ mouse-before.name }</a> », sinon { $app-label-ctrl } et <b>{ $app-label-shift }</b> n’agissent pas sur les clics.

## Souris. La leçon : la durée de l’appui.
mouse-hold =
    .name = Changer la durée d’appui
    .what = Au départ, l’anneau se referme en { $set-mouse-hold_ms }. Trop lent, trop rapide ? Changez la durée.
    .one = Cliquez sur { $app-label-settings }, tout en bas du bloc de droite.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur { $app-set-section-mouse }.
    .three = À la ligne { $app-set-mouse-hold-ms }, cliquez sur − pour raccourcir l’appui, sur + pour l’allonger.
    .key = La dernière rangée du bloc à droite des lettres, avec le pointeur sur { $app-label-settings }, la touche aux deux petits curseurs.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-mouse }.
    .row = La ligne { $app-set-mouse-hold-ms }, avec la durée entre − et +.
    .good = La nouvelle durée compte tout de suite. Vous la voyez au prochain anneau.

## Souris. La leçon : désactiver les deux touches ou les réactiver.
mouse-off =
    .name = Désactiver les touches
    .what = Désactivées, elles sont grises. { $app-label-ctrl } et { $app-label-shift } n’agissent alors plus sur les clics.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur <b>{ $app-set-section-system }</b>.
    .three = En haut, cliquez sur <b>{ $app-set-system-features }</b>.
    .four = Cliquez sur l’interrupteur de la ligne { $app-module-mouse }. Un autre clic les réactive.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-system }.
    .row = La ligne { $app-module-mouse } avec son interrupteur.

## Souris. La leçon : les sons, l’anneau et la petite image.
mouse-sounds =
    .name = Régler les sons et l’anneau
    .what = Un son doux signale qu’un menu s’ouvre, ou que { $app-label-grab } prend ou dépose une chose.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur <b>{ $app-set-section-sounds }</b>.
    .three = Cliquez sur l’interrupteur de la ligne { $app-set-sounds-sound-rclick } pour couper ou remettre ce son.
    .four = Pour cacher l’anneau, cliquez sur la flèche droite sous les lignes, puis sur l’interrupteur de la ligne { $app-set-sounds-hold-ring }.
    .five = Pour cacher la petite image du pointeur, cliquez sur { $app-set-control-advanced } en haut à droite, puis sur l’interrupteur de la ligne { $app-set-sounds-mode-badge }.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-sounds }.
    .row = La ligne { $app-set-sounds-sound-rclick } avec son interrupteur.
    .next = Le bas de la fenêtre, avec le pointeur sur la flèche droite sous les lignes.
    .more = Le haut de la fenêtre à droite, avec le pointeur sur { $app-set-control-advanced }.
    .grab = Juste en dessous, { $app-set-sounds-sound-pick } et { $app-set-sounds-sound-drop } ont chacun leur interrupteur.
    .all-name = Tous les sons à la fois.
    .all = Sur la première page, − et + à la ligne { $app-set-sounds-sound-volume } règlent leur force.
    .good = Il n’y a rien à enregistrer : tout compte dès le prochain clic.

## Souris. Ce qui marche ou non : ce qu’on veut faire, puis ce qui aide ou ce qu’il faut faire à la place.
mouse-works =
    .name = Ce qui marche ou non
    .copy = Copier un fichier en cliquant
    .copy-how = Cliquez d’abord sur { $app-label-ctrl }, puis sur { $app-label-grab }.
    .shaky = Garder l’appui quand ma main tremble un peu
    .shaky-how = Les petits mouvements ne comptent pas. S’ils sont plus grands, réduisez { $app-set-mouse-hold-ms }.
    .press = Appuyer longtemps sur un bouton d’une application
    .press-how = Éteignez d’abord { $app-label-rclick }.
    .double = Faire un double-clic en un seul clic
    .double-how = Cliquez deux fois rapidement, comme toujours.
    .far = Porter une chose vers un endroit caché
    .far-how = Affichez d’abord les deux à l’écran.
    .touchpad = Sous { -linux }, avec un pavé tactile seul
    .touchpad-how = Branchez une souris.

## Souris. Des questions, chacune avec sa réponse.
mouse-asks =
    .name = Questions et réponses
    .why = Le menu ne s’ouvre pas. Pourquoi ?
    .why-so = Souvent, vous avez bougé ou relâché avant que l’anneau soit tout à fait fermé.
    .off = Dois-je éteindre la touche pour cliquer normalement ?
    .off-so = Non. Quand { $app-label-rclick } est allumée, les clics brefs et les glissements ne changent pas.
    .wrong = Et si je me trompe de touche ?
    .wrong-so = Cliquez de nouveau dessus : elle s’éteint.
    .grey = Les deux touches sont grises. Pourquoi ?
    .grey-so = { $app-module-mouse } est désactivée. Cliquez sur ce nom pour voir comment la réactiver.
    .own = Pourquoi pas de menu sur les touches de { -app } ?
    .own-so = Un appui long y répète la lettre.
    .seen = { -app } retient-il où je clique ?
    .seen-so = Non. Vos clics ne sont ni enregistrés ni envoyés.

## Défiler. Comment marche le pavé rond, avec le clavier et le pavé de près.
scroll-how =
    .seen = Le clavier. Le pavé rond du bloc de droite est en marche : sa flèche du bas est allumée.
    .how = Ce pavé remplace la molette, là où vous avez pointé en dernier.
    .slow = Un clic sur une flèche : la page glisse seule, lentement.
    .fast = Un second clic : plus vite, et les deux points du milieu s’allument.
    .two = La moitié basse du pavé : la flèche du bas est allumée, et les deux points sous le carré du milieu aussi.
    .tip = Pas besoin de garder le bouton enfoncé : votre main se repose.

## Défiler. La leçon : lire une longue page.
scroll-read =
    .name = Lire une longue page
    .what = Un clic, et elle avance pendant votre lecture.
    .one = Laissez le pointeur sur la page, sans cliquer.
    .two = Allez tout droit au pavé rond : un cadre fin montre ce qui va bouger.
    .three = Cliquez sur la flèche du bas : la page glisse lentement.
    .four = Recliquez dessus pour aller plus vite.
    .page = Une page de texte entourée d’un cadre fin.
    .pad = La moitié basse du pavé : la flèche du bas est allumée, avec le pointeur dessus, et un des deux points sous le carré du milieu aussi.
    .other-name = Le cadre est ailleurs ?
    .other = Reposez le pointeur sur votre page.
    .stop-name = Pour arrêter.
    .stop = Cliquez sur le carré au milieu.

## Défiler. La leçon : arrêter la page.
scroll-stop =
    .name = Arrêter la page
    .what = Une de ces trois façons suffit.
    .one = Cliquez sur le carré au milieu du pavé.
    .two = Ou cliquez sur la flèche allumée jusqu’à ce qu’elle s’éteigne.
    .three = Ou cliquez dans la page même, si { $app-module-mouse } est activée.
    .pad = La moitié basse du pavé pendant que la page bouge : le pointeur est sur le carré du milieu.
    .alone-name = Elle s’arrête aussi seule.
    .alone = À la fin de la page, { $set-scroll-limit_s } après votre dernier clic sur le pavé, et quand vous cachez le clavier.
    .other-name = Une autre flèche ?
    .other = Elle n’arrête pas la page, mais l’envoie de ce côté, lentement.

## Défiler. La leçon : aller sur le côté, et les listes de l’application elle-même.
scroll-side =
    .name = Aller sur le côté
    .what = Pour une page ou un tableau plus large que sa fenêtre.
    .one = Laissez le pointeur sur le tableau, puis allez tout droit au pavé rond.
    .two = Cliquez sur la flèche droite pour voir ce qui est à droite.
    .three = Cliquez sur la flèche gauche pour revenir.
    .pad = Le milieu du pavé : la flèche droite est allumée, avec le pointeur dessus.
    .lists-name = Dans les listes de { -app }.
    .lists = Chaque clic tourne une page, comme dans « <a name="copies">{ copies.name }</a> » : bas ou droite pour avancer, haut ou gauche pour revenir.

## Défiler. La leçon : les vitesses et ce qui arrête le pavé, dans les paramètres.
scroll-set =
    .name = Régler la vitesse et l’arrêt
    .what = Au départ, { $set-scroll-slow } lignes par seconde, puis { $set-scroll-fast } après le second clic.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur { $app-set-section-scroll }.
    .three = Aux lignes { $app-set-scroll-slow } et { $app-set-scroll-fast }, cliquez sur − pour ralentir, sur + pour accélérer.
    .four = À la ligne { $app-set-scroll-limit-s }, − et + règlent la durée après votre dernier clic.
    .five = Désactivez { $app-set-scroll-stop-at-end } pour une page qui s’allonge quand vous descendez.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-scroll }.
    .speeds = Les lignes { $app-set-scroll-slow } et { $app-set-scroll-fast }, chacune avec son nombre entre − et +.
    .stops = Les lignes { $app-set-scroll-limit-s }, { $app-set-scroll-stop-at-end } et { $app-set-scroll-stop-on-press }.
    .click-name = Vos clics dans la page l’arrêtent ?
    .click = Désactivez { $app-set-scroll-stop-on-press }, et ils ne l’arrêtent plus.

## Défiler. Ce qui marche ou non.
scroll-works =
    .hands = Lire longtemps, les mains libres
    .hands-how = Cliquez une fois sur la flèche du bas : la page avance seule.
    .files = Parcourir une liste de fichiers
    .files-how = Laissez d’abord le pointeur sur la liste.
    .two = Choisir entre deux fenêtres côte à côte
    .two-how = Laissez le pointeur sur la bonne, puis regardez le cadre.
    .more = Lire une page qui s’allonge sans fin
    .more-how = Désactivez { $app-set-scroll-stop-at-end }.
    .top = Sauter d’un coup tout en haut
    .top-how = Cliquez deux fois sur la flèche du haut et laissez faire.

## Défiler. Des questions, chacune avec sa réponse.
scroll-asks =
    .wrong = Une autre fenêtre bouge. Pourquoi ?
    .wrong-so = Le pointeur y est passé en dernier. Laissez-le sur la bonne, puis allez tout droit au pavé.
    .still = Rien ne bouge. Pourquoi ?
    .still-so = Cet endroit n’a rien de plus à montrer. Laissez le pointeur dans le texte même.
    .gone = Où est passé le pavé ?
    .gone-so = Sous les raccourcis. Recliquez sur { $app-label-shortcuts }.
    .cursor = Est-ce que je perds ma place dans le texte que j’écris ?
    .cursor-so = Non. Le curseur reste où il était.
    .grey = Les flèches sont grises. Pourquoi ?
    .grey-so = Le pavé est désactivé. Faites comme dans « <a name="off">{ mouse-off.name }</a> », mais à la ligne <b>{ $app-module-scroll }</b>.

## Raccourcis et Marche/Arrêt. Comment marchent les deux touches, avec le clavier et les deux touches de près.
shortcuts-how =
    .seen = Le clavier avec les raccourcis ouverts : de petites images remplissent le bloc de droite, et { $app-label-shortcuts } est allumée en haut.
    .how = Un clic vaut deux ou trois touches à la fois. Il y a { $set-keyboard-shortcut_pages } raccourcis.
    .shortcuts = { $app-label-shortcuts } : un clic les affiche, un autre ramène les touches habituelles.
    .power = { $app-label-power } : ouvre la fenêtre qui éteint l’ordinateur. Vous y décidez.
    .tip = Laissez le pointeur sur une image un instant pour lire son nom.

## Raccourcis et Marche/Arrêt. La leçon : ouvrir les raccourcis et tourner leurs pages.
shortcuts-open =
    .name = Ouvrir les raccourcis
    .what = Les raccourcis prennent la place des touches de droite, jusqu’à ce que vous les fermiez.
    .one = Cliquez sur { $app-label-shortcuts }, en haut à droite : de petites images s’affichent.
    .two = Laissez le pointeur sur une image pour lire son nom, puis cliquez.
    .three = Cliquez sur la flèche en bas à droite pour la page suivante.
    .four = Recliquez sur { $app-label-shortcuts } : les touches reviennent.
    .key = Le haut du clavier à droite, avec le pointeur sur { $app-label-shortcuts }.
    .page = La première page des raccourcis : de petites images sur les touches, { $app-label-shortcuts } allumée en haut à droite, et la flèche avec ses points en bas à droite.

## Raccourcis et Marche/Arrêt. Ce que contient la première page : le nom de ses images, rangée par rangée, dans l’ordre de l’application.
shortcuts-one =
    .name = Première page : copier, annuler
    .what = De gauche à droite, sans la touche allumée ni la flèche.
    .one = { $app-shortcut-copy }, { $app-shortcut-paste }
    .two = { $app-shortcut-cut }, { $app-shortcut-select-all }, { $app-shortcut-undo }
    .three = { $app-shortcut-redo }, { $app-shortcut-copy-all }, { $app-shortcut-cut-all }
    .four = { $app-shortcut-delete-all }, { $app-shortcut-find }, { $app-shortcut-save }
    .five = { $app-shortcut-print }, { $app-shortcut-emoji }
    .row = Une rangée des raccourcis, en petites images.

## Raccourcis et Marche/Arrêt. Ce que contient la deuxième page, de la même façon.
shortcuts-two =
    .name = Deuxième page : les fenêtres
    .one = { $app-shortcut-switch-app }, { $app-shortcut-show-desktop }
    .two = { $app-shortcut-file-explorer }, { $app-shortcut-lock-pc }, { $app-shortcut-task-manager }
    .three = { $app-shortcut-close-window }, { $app-shortcut-new-tab }, { $app-shortcut-close-tab }
    .four = { $app-shortcut-reopen-tab }, { $app-shortcut-refresh }, { $app-shortcut-zoom-in }
    .five = { $app-shortcut-zoom-out }

## Raccourcis et Marche/Arrêt. La troisième page, et deux touches à la fois.
shortcuts-three =
    .name = Troisième page : F1 à F12
    .what = Certains programmes demandent une de ces touches.
    .one = Cliquez sur { $app-label-shortcuts }.
    .two = Cliquez deux fois sur la flèche en bas à droite : les touches portent leur nom.
    .three = Cliquez sur celle que demande votre programme, comme { $app-shortcut-f5 }.
    .page = La troisième page des raccourcis : les touches { $app-shortcut-f1 } à { $app-shortcut-f12 }, chacune avec son nom.
    .with-name = Deux touches à la fois.
    .with = Cliquez d’abord sur { $app-label-shift }, puis sur le raccourci : avec <b>{ $app-shortcut-new-tab }</b>, un onglet fermé revient.

## Raccourcis et Marche/Arrêt. La leçon : copier un texte et le coller.
shortcuts-copy =
    .name = Copier et coller
    .what = Mettez le même texte à un second endroit.
    .one = Sélectionnez le texte voulu.
    .two = Cliquez sur { $app-label-shortcuts }, puis sur <b>{ $app-shortcut-copy }</b>.
    .three = Cliquez là où le texte doit aller.
    .four = Cliquez sur <b>{ $app-shortcut-paste }</b> : le texte y est.
    .key = Le haut du bloc avec les raccourcis ouverts : le pointeur est sur { $app-shortcut-copy }, la première image, et { $app-shortcut-paste } est à côté.
    .undo-name = Une erreur ?
    .undo = { $app-shortcut-undo } défait la dernière action, et <b>{ $app-shortcut-redo }</b> la refait.
    .mark-name = Pour sélectionner un texte.
    .mark = Voyez « <a name="mark">{ mouse-text.name }</a> ».
    .all-name = Tout le texte d’un coup.
    .all = Pour { $app-shortcut-copy-all }, il suffit de cliquer d’abord dans le texte.

## Raccourcis et Marche/Arrêt. La leçon : passer à une autre fenêtre.
shortcuts-switch =
    .name = Passer à une autre fenêtre
    .what = Les fenêtres ouvertes s’affichent toutes, même cachées.
    .one = Cliquez sur { $app-label-shortcuts }, puis sur la flèche en bas à droite.
    .two = Cliquez sur <b>{ $app-shortcut-switch-app }</b> : les fenêtres restent affichées.
    .three = Cliquez sur celle que vous voulez.
    .next = Le bas du bloc à droite, avec le pointeur sur la flèche et ses points.
    .key = La deuxième page des raccourcis, avec le pointeur sur { $app-shortcut-switch-app }, la première image.
    .desk-name = Pour voir le Bureau.
    .desk = { $app-shortcut-show-desktop } cache toutes les fenêtres ; un second clic les ramène.

## Raccourcis et Marche/Arrêt. La leçon : éteindre l’ordinateur, ce que seule la fenêtre du système fait.
shortcuts-power =
    .name = Éteindre l’ordinateur
    .what = { $app-label-power } ouvre seulement une fenêtre de { -windows }. Rien ne se passe avant votre choix.
    .one = Enregistrez votre travail, puis cliquez sur { $app-label-power }, en bas à droite du clavier.
    .two = Dans la fenêtre qui s’ouvre, choisissez : veille, redémarrage ou arrêt.
    .three = Confirmez, ou annulez : l’ordinateur reste alors allumé.
    .key = Le bas du clavier à droite, avec le pointeur sur { $app-label-power }, la dernière touche du bloc.
    .careful = Ne cliquez pas sur { $app-key-enter } tant que cette fenêtre est ouverte : cette touche confirme le choix affiché.
    .off-name = Vous ne voulez pas de cette touche ?
    .off = Faites comme dans « <a name="off">{ mouse-off.name }</a> », mais à la ligne { $app-module-power }.

## Raccourcis et Marche/Arrêt. La leçon : l’ordre des raccourcis, dans les paramètres.
shortcuts-order =
    .name = Mettre vos favoris devant
    .what = Les raccourcis que vous utilisez le plus passent en premier.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur { $app-set-section-keyboard }.
    .three = Cliquez sur la flèche droite sous les lignes, puis sur { $app-set-keyboard-shortcut-pages }.
    .four = Cliquez sur vos favoris dans l’ordre voulu : chacun reçoit son numéro.
    .five = Cliquez sur le bouton en bas à droite : l’ordre est enregistré, et le clavier le montre.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-keyboard }.
    .row = La ligne { $app-set-keyboard-shortcut-pages }, qui ouvre la page de tous les raccourcis.
    .tiles = La page des raccourcis : trois d’entre eux portent les numéros 1, 2 et 3, et le bouton qui enregistre est en bas à droite.
    .clear-name = Une erreur ?
    .clear = { $app-set-control-clear }, en bas à gauche, retire les numéros.
    .good = Les autres gardent leur ordre derrière eux.

## Raccourcis et Marche/Arrêt. Ce qui marche ou non.
shortcuts-works =
    .mail = Copier tout un message
    .mail-how = Cliquez dans son texte, puis sur { $app-shortcut-copy-all }.
    .tab = Retrouver un onglet que j’ai fermé
    .tab-how = Cliquez sur { $app-shortcut-reopen-tab }, à la deuxième page.
    .small = Lire une page web écrite en tout petit
    .small-how = Cliquez sur { $app-shortcut-zoom-in } autant de fois qu’il le faut.
    .own = Créer mon propre raccourci
    .own-how = Cliquez sur { $app-label-ctrl } au clavier, puis sur la lettre.
    .hide = Cacher un raccourci inutile
    .hide-how = Mettez vos favoris devant : il passe à la fin.

## Raccourcis et Marche/Arrêt. Des questions, chacune avec sa réponse.
shortcuts-asks =
    .pad = Où est passé le pavé de défilement ?
    .pad-so = Dessous : recliquez sur { $app-label-shortcuts }, il revient.
    .nothing = Un raccourci ne marche pas. Pourquoi ?
    .nothing-so = C’est le programme de devant qui décide de l’effet des touches. Cliquez d’abord dedans.
    .grey = { $app-label-power } est grise. Pourquoi ?
    .grey-so = { $app-module-power } est désactivée dans les paramètres. Si un message a signalé une erreur, redémarrez { -app }.
    .lost = J’ai trop effacé. Que faire ?
    .lost-so = Cliquez tout de suite sur { $app-shortcut-undo }. Dans la plupart des programmes, le texte revient.
    .lock = Comment revenir après { $app-shortcut-lock-pc } ?
    .lock-so = Cliquez sur l’écran. Pour un mot de passe, cliquez en bas à droite sur le petit personnage, « Accessibilité », puis sur « Clavier visuel » : { -app } ne s’y affiche pas.

## Suggestions de mots. Comment ça marche, avec la rangée au-dessus des touches.
words-how =
    .seen = Le clavier avec une rangée de mots au-dessus des touches, et un petit bouton au bout de la rangée, à droite.
    .how = Vos premières lettres font venir des mots au-dessus des touches.
    .finish = Un clic sur un mot écrit le reste.
    .next = Avant la première lettre, il devine le mot suivant.
    .finish-row = La rangée après trois lettres : des mots qui commencent ainsi, avec le pointeur sur le premier.
    .next-row = La rangée après un espace : des mots qui peuvent suivre, avec le pointeur sur le premier.

## Suggestions de mots. La leçon : finir un mot, puis le suivant.
words-finish =
    .name = Finir un mot
    .what = Cliquez d’abord là où vous voulez écrire.
    .one = Tapez deux ou trois lettres.
    .two = Regardez au-dessus des touches : le meilleur mot est le premier.
    .three = Cliquez sur votre mot : il s’écrit en entier, avec un espace.
    .four = La rangée devine déjà le mot suivant : cliquez dessus aussi.
    .dot-name = Une virgule ou un point ensuite ?
    .dot = Effacez d’abord l’espace avec <b>{ $app-key-bksp }</b>.

## Suggestions de mots. La leçon : une adresse e-mail, la première fois et ensuite.
words-emails =
    .name = Écrire votre adresse e-mail
    .what = Tapée une fois, elle revient avec @@.
    .one = Tapez votre adresse jusqu’au @, avec le @.
    .two = Cliquez sur sa fin : l’adresse est complète.
    .three = La fois suivante, tapez seulement @@ : vos adresses s’affichent.
    .four = Cliquez sur la vôtre : elle remplace le @@.
    .endings = La rangée après un @ : des fins d’adresse, avec le pointeur sur la première.
    .known = La rangée après @@ : deux adresses connues, avec le pointeur sur la première.
    .more-name = La vôtre n’y est pas ?
    .more = Cliquez sur <b>{ $app-chip-more }</b> : une liste s’ouvre.
    .ending-name = Votre fin d’adresse n’y est pas ?
    .ending = Tapez-la vous-même, puis un espace.

## Suggestions de mots. La leçon : oublier un mauvais mot.
words-forget =
    .name = Oublier un mauvais mot
    .what = Pour un mauvais mot qui revient toujours.
    .one = Tapez jusqu’à ce qu’il s’affiche.
    .two = Cliquez sur le petit bouton au bout de la rangée, à droite.
    .three = Cliquez sur <b>{ $app-words-forget-short }</b>.
    .four = Cliquez sur le mauvais mot : il disparaît.
    .button = Le bout droit de la rangée au-dessus des touches, avec le pointeur sur le petit bouton.
    .open = Le { $app-words-menu } à la place des mots : { $app-words-forget-short }, { $app-words-pause-short }, { $app-words-off-short } et { $app-words-cancel }.
    .row = Les mots de nouveau, chacun avec le signe de l’oubli, et { $app-words-cancel } au bout.
    .undo-name = Une erreur ?
    .undo = Cliquez aussitôt sur <b>{ $app-chip-undo }</b>.

## Suggestions de mots. La leçon : mettre en pause ou désactiver.
words-pause =
    .name = Mettre en pause ou arrêter
    .what = Par exemple, quand quelqu’un d’autre tape sur votre ordinateur.
    .one = Cliquez sur le petit bouton au bout de la rangée, à droite.
    .two = Cliquez sur <b>{ $app-words-pause-short }</b> : les mots restent, mais rien de nouveau n’est appris.
    .three = Ou cliquez sur <b>{ $app-words-off-short }</b> : plus aucun mot ne s’affiche.
    .back-name = Pour revenir.
    .back = Cela reste ainsi jusqu’à ce que vous ouvriez le même menu et cliquiez sur <b>{ $app-words-resume-short }</b> ou <b>{ $app-words-on-short }</b>.

## Suggestions de mots. La leçon : un mot de passe.
words-password =
    .name = Taper un mot de passe
    .what = Dans un champ de mot de passe, rien n’est lu, proposé ni appris.
    .one = Cliquez dans le champ du mot de passe.
    .two = Regardez au-dessus des touches : un cadenas a pris la place des mots.
    .three = Tapez votre mot de passe, ou laissez { $app-fill-title } le remplir.
    .row = La rangée dans un champ de mot de passe : un cadenas avec une phrase, et { $app-fill-title } à côté.
    .no-name = Pas de cadenas ?
    .no = Le programme ne dit pas que c’est un champ de mot de passe. Faites d’abord comme dans « <a name="pause">{ words-pause.name }</a> ».

## Suggestions de mots. La leçon : une fin d'adresse à soi, dans les paramètres.
words-ending =
    .name = Ajouter votre fin d’adresse
    .what = Pour une adresse dont la fin n’est pas proposée après le @.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur { $app-set-section-predict }.
    .three = Cliquez sur <b>{ $app-set-predict-domains }</b>, puis en bas sur <b>{ $app-set-control-add }</b>.
    .four = Tapez votre fin d’adresse, par exemple example.com.
    .five = Cliquez encore sur <b>{ $app-set-control-add }</b>. Elle s’affiche désormais après le @ et sa première lettre.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-predict }.
    .rows = Les lignes { $app-set-predict-chips } et { $app-set-predict-domains }, avec le pointeur sur la seconde.
    .typed = La ligne d’une nouvelle fin d’adresse, remplie, et le bouton { $app-set-control-add } dessous.
    .more-name = Plus de mots à la fois ?
    .more = À la ligne <b>{ $app-set-predict-chips }</b>, cliquez sur +.

## Suggestions de mots. Ce qui est appris.
words-learns =
    .name = Ce qui est appris
    .words = { -app } apprend les mots et les adresses e-mail que vous tapez avec lui. Un nouveau mot est proposé quand il a servi plus d’une fois.
    .rows = Les lignes { $app-set-predict-on } et { $app-set-predict-learn } des paramètres, toutes deux activées.
    .never = Jamais dans un champ de mot de passe, ni les mots avec des chiffres, ni les adresses de sites web.
    .old = Un mot inutilisé depuis { $set-predict-forget_days } disparaît de lui-même.
    .here = Tout reste sur cet ordinateur, verrouillé : seul votre compte peut l’ouvrir.

## Suggestions de mots. La leçon : vider ce qui a été appris.
words-empty =
    .name = Repartir de zéro
    .what = Il oublie tous les mots et adresses.
    .one = Cliquez sur { $app-label-settings }, puis à gauche sur <b>{ $app-set-section-system }</b>.
    .two = Cliquez sur <b>{ $app-set-system-settings-folder }</b> : une fenêtre s’ouvre.
    .three = Cliquez sur <b>{ $app-set-system-quit }</b> : le clavier se ferme.
    .four = Cliquez-y sur le dossier « words », puis sur la corbeille en haut. Laissez le reste : vos copies et mots de passe.
    .five = Rouvrez { -app } depuis vos applications.
    .rows = Les lignes { $app-set-system-settings-folder } et { $app-set-system-quit }, avec le pointeur sur la première.

## Suggestions de mots. Ce qui marche et ce qui ne marche pas.
words-works =
    .web = Écrire un e-mail dans le navigateur
    .web-how = Tapez deux ou trois lettres, puis cliquez sur le mot.
    .form = Donner mon adresse e-mail sur un site
    .form-how = Tapez @@ et cliquez dessus.
    .two = Écrire en deux langues à la fois
    .two-how = Cliquez sur la touche de langue : les mots changent aussi.
    .game = Un jeu, ou l’écran d’un autre ordinateur
    .game-how = Des mots peuvent s’afficher, mais rien n’y est appris.
    .new = Emporter mes mots appris sur un nouvel ordinateur
    .new-how = Il les apprend de nouveau.

## Suggestions de mots. Questions, chacune avec sa réponse.
words-asks =
    .sent = Est-ce que mes textes sont envoyés ?
    .sent-so = Non. Rien ne quitte cet ordinateur.
    .none = Aucun mot ne s’affiche. Pourquoi ?
    .none-so = Champ de mot de passe, ou suggestions désactivées : voyez « <a name="pause">{ words-pause.name }</a> ».
    .fix = Corrige-t-il les fautes ? Met-il la majuscule ?
    .fix-so = Non, il finit et devine des mots. Pour une majuscule, cliquez d’abord sur <b>{ $app-label-shift }</b>.
    .accents = Dois-je taper les accents ?
    .accents-so = Non. « ecole » trouve « école ».
    .see = Puis-je voir tout ce qui est appris ?
    .see-so = Non, il n’y a pas de liste. Mais vous pouvez « <a name="forget">{ words-forget.name }</a> ».
## Apparence. Comment marche la fenêtre des paramètres.
look-how =
    .name = Comment ça marche
    .seen = La fenêtre des paramètres : la liste de ses pages à gauche, et les lignes de la page ouverte à droite.
    .how = Choisissez une page à gauche, puis changez ses lignes à droite. Tout compte aussitôt.
    .quick = Le clair, le sombre et la taille ont aussi leurs boutons dans <a name="bar">la barre</a> du clavier.

## Apparence. La leçon : ouvrir la fenêtre et changer une ligne.
look-open =
    .name = Ouvrir les paramètres
    .what = Les mêmes clics pour chaque réglage.
    .two = Cliquez sur une page de la liste, par exemple <b>{ $app-set-section-look }</b>.
    .three = Cliquez sur un choix, un interrupteur, − ou +.
    .shut-name = Rien à enregistrer :
    .shut = tout compte aussitôt. La croix en haut à droite ferme la fenêtre.

## Apparence. Où se cache une ligne.
look-where =
    .name = Trouver un réglage
    .more = Je ne vois pas ma ligne
    .more-how = La flèche droite sous les lignes tourne la page.
    .rare = Un réglage rare
    .rare-how = Cliquez sur { $app-set-control-advanced }, en haut à droite.
    .grey = Une ligne grise
    .grey-how = Elle attend un autre interrupteur, et le nomme.
    .order = L’ordre des raccourcis
    .order-how = Il est à la page <b>{ $app-set-section-keyboard }</b>. Voir « <a name="shortcuts">{ shortcuts-order.name }</a> ».
    .other = Les autres pages de la liste
    .other-how = Chacune a sa partie dans ce livre.
    .window = La fenêtre me gêne
    .window-how = Cliquez sur les points en haut, bougez le pointeur, cliquez encore.

## Apparence. La leçon : les trois looks, et une image de chacun, en clair et en sombre.
look-theme =
    .name = Choisir parmi trois thèmes
    .what = Le clavier et toutes ses fenêtres le portent.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur { $app-set-section-look }.
    .three = Cliquez sur une carte : tout change aussitôt.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-look }.
    .cards = Trois cartes. Chacune montre deux fois un petit clavier, en clair et en sombre.
    .native = { $app-theme-native } : calme, comme une partie de { -windows }.
    .et66 = { $app-theme-et66 } : ses couleurs disent le rôle des touches.
    .dolch = { $app-theme-dolch } : des touches comme sur un vrai clavier.
    .native-too = { $app-theme-native }, en sombre.
    .et66-too = { $app-theme-et66 }, en sombre.
    .dolch-too = { $app-theme-dolch }, en sombre.
    .native-light = Le clavier entier avec le thème { $app-theme-native }, en clair.
    .et66-light = Le clavier entier avec le thème { $app-theme-et66 }, en clair.
    .dolch-light = Le clavier entier avec le thème { $app-theme-dolch }, en clair.
    .native-dark = Le clavier entier avec le thème { $app-theme-native }, en sombre.
    .et66-dark = Le clavier entier avec le thème { $app-theme-et66 }, en sombre.
    .dolch-dark = Le clavier entier avec le thème { $app-theme-dolch }, en sombre.

## Apparence. La leçon : toutes les façons de changer la taille.
look-size =
    .name = Changer la taille
    .what = Quatre façons. Prenez celle qui vous plaît.
    .one = Cliquez sur { $app-size-s }, { $app-size-m } ou { $app-size-l } dans la barre : petit, moyen ou grand.
    .two = Pour de petits pas, cliquez sur la loupe − ou la loupe +.
    .three = Ou cliquez sur le coin rond, bougez le pointeur, et cliquez encore.
    .four = Ou ouvrez <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-keyboard }</b>, et cliquez sur − ou + à la ligne { $app-set-keyboard-size }.
    .five = La flèche ronde de { $app-set-keyboard-reset-size } ramène la première taille.
    .rows = La ligne { $app-set-keyboard-size } avec − et +, et dessous la ligne { $app-set-keyboard-reset-size } avec une flèche ronde.
    .good = { -app } garde la taille, même après un redémarrage.
    .far-name = Encore trop petit ?
    .far = Les paramètres vont plus loin que <b>{ $app-size-l }</b>.

## Apparence. La leçon : clair et sombre.
look-mode =
    .name = Clair ou sombre
    .what = Un clic dans la barre du clavier.
    .one = Cliquez sur la lune : tout devient sombre, et la lune devient un soleil.
    .two = Cliquez sur le soleil : tout redevient clair.
    .three = Pour laisser { -windows } décider : <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-look }</b>, { $app-set-look-mode }, { $app-set-look-mode-auto }.
    .row = La ligne { $app-set-look-mode } avec ses trois choix.
    .good = Au départ, { -app } suit { -windows }. Un clic sur la lune ou le soleil y met fin.

## Apparence. La leçon : les sons.
look-sounds =
    .name = Moins fort, plus fort, muet
    .what = Au départ, chaque touche fait un clic doux.
    .one = Ouvrez <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-sounds }</b>.
    .three = À la ligne <b>{ $app-set-sounds-sound-volume }</b>, cliquez sur − pour moins fort, sur + pour plus fort.
    .four = L’interrupteur de { $app-set-sounds-sound-key } coupe ou remet le clic des touches.
    .rows = La ligne { $app-set-sounds-sound-volume } avec − et +, et dessous la ligne { $app-set-sounds-sound-key } avec son interrupteur.
    .more-name = Les autres sons :
    .more = voir « <a name="sounds">{ mouse-sounds.name }</a> ».

## Apparence. La leçon : cacher des parties du clavier.
look-parts =
    .name = En cacher des parties
    .what = Gardez seulement ce qui vous sert.
    .one = Ouvrez <a name="open">{ $app-label-settings }</a>, puis <b>{ $app-set-section-keyboard }</b> à gauche.
    .next = Cliquez sur la flèche droite sous les lignes, puis sur { $app-set-keyboard-side }.
    .two = Désactivez une partie, comme { $app-set-parts-side }.
    .three = Elle disparaît. Le même interrupteur la ramène.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-keyboard }.
    .row = La ligne { $app-set-parts-side } avec son interrupteur.
    .narrow = Le clavier sans le bloc de droite.
    .careful = Avec ce bloc partent { $app-label-rclick }, { $app-label-grab } et les outils. Les paramètres s’ouvrent alors par l’icône à côté de l’heure.

## Apparence. La leçon : désactiver une fonction.
look-off =
    .name = Désactiver une fonction
    .what = Ce qui ne vous sert pas peut se reposer.
    .three = En haut, cliquez sur <b>{ $app-set-system-features }</b>.
    .four = Désactivez une fonction, ici <b>{ $app-module-mouse }</b>.
    .seen-name = Vous le voyez :
    .seen = ses touches sont grises : le pointeur dessus vous dit pourquoi. Seule { $app-label-clip } ne change pas, et n’ouvre plus rien.

## Apparence. Ce qui marche ou non.
look-works =
    .small = Les touches sont trop petites pour moi
    .small-how = Cliquez sur { $app-size-l } dans la barre.
    .room = Le clavier prend trop de place
    .room-how = <a name="parts">Cachez son bloc de droite</a>, ou réduisez sa taille.
    .lost = J’ai caché la touche des paramètres
    .lost-how = Cliquez sur l’icône à côté de l’heure, puis sur { $app-tray-settings }.
    .own = Mes propres couleurs, mes propres lettres
    .own-how = Il y a trois thèmes, chacun clair et sombre.
    .slow = L’image est lente ou abîmée
    .slow-how = <b>{ $app-set-section-look }</b>, <b>{ $app-set-control-advanced }</b>, { $app-set-look-software-drawing }. Puis quittez { -app } et rouvrez-le : voir « <a name="auto">{ start-auto.name }</a> ».

## Apparence. Des questions, chacune avec sa réponse.
look-asks =
    .save = Où est le bouton Enregistrer ?
    .save-so = Il n’y en a pas : tout compte aussitôt. Seul l’ordre des raccourcis en a un.
    .keys = Les paramètres ignorent mes touches ?
    .keys-so = Cette fenêtre marche avec des clics seulement.
    .all = Puis-je tout remettre comme au début ?
    .all-so = Pas en un clic. Seule la taille a sa ligne pour cela. Pour repartir de zéro, quittez { -app } et sortez « settings.toml » et « settings.previous.toml » de ce dossier.
    .kept = Où sont gardés mes réglages ?
    .kept-so = Sur cet ordinateur seulement : <b>{ $app-set-section-system }</b>, <b>{ $app-set-system-settings-folder }</b>.
    .take = Et sur un autre ordinateur ?
    .take-so = Oui. Ouvrez ce dossier sur les deux, quittez { -app } sur les deux, puis copiez le fichier « settings.toml » de l’un à l’autre.
## Historique du Presse-papiers. Son fonctionnement, avec son panneau de près.
copies-how =
    .name = Comment ça marche
    .seen = Le panneau au-dessus du clavier : ce que vous avez copié, une chose par ligne, avec la recherche en haut et les boutons en bas.
    .keep = Vos copies (textes, images, fichiers) restent { $set-clipboard-keep_days }, et toujours si vous les épinglez.
    .use = { $app-label-clip } les montre, la dernière en haut. Cliquez sur une ligne, puis sur <b>{ $app-clip-insert-one }</b>.

## Historique du Presse-papiers. La leçon : coller une copie plus ancienne.
copies-paste =
    .name = Coller une ancienne copie
    .what = Ce que vous avez copié avant est toujours là.
    .one = Cliquez où coller, puis sur { $app-label-clip }, la troisième touche du bord droit.
    .two = Cliquez sur la ligne voulue : elle reçoit un numéro, et rien n’est encore collé.
    .three = Cliquez sur { $app-clip-insert-one }, en bas à droite : c’est collé, et le panneau se ferme.
    .key = Le bord droit du clavier, avec le pointeur sur { $app-label-clip }, la touche au porte-bloc et à l’horloge.
    .row = Le bas du panneau : une ligne avec le numéro 1 et, dessous, { $app-clip-preview }, { $app-clip-pin }, { $app-clip-delete } et { $app-clip-insert-one }.
    .close-name = Pour le fermer sans coller.
    .close = Un autre clic sur { $app-label-clip } ferme le panneau.

## Historique du Presse-papiers. La leçon : plusieurs choses en une fois.
copies-several =
    .name = Coller plusieurs choses
    .what = Copiez d’abord tout, puis collez en une fois.
    .one = Cliquez là où tout doit aller, puis sur { $app-label-clip }.
    .two = Cliquez sur les lignes dans l’ordre voulu : elles reçoivent les numéros 1, 2, 3.
    .three = Cliquez sur { $app-clip-insert-one } : tout est collé, avec une ligne vide entre deux textes.
    .rows = Trois lignes avec les numéros 1, 2 et 3 et, dessous, { $app-clip-insert-one } avec leur nombre.
    .good = Un autre clic enlève le numéro.

## Historique du Presse-papiers. La leçon : retrouver une copie.
copies-find =
    .name = Retrouver une copie
    .what = Longue liste ? Utilisez les flèches à droite.
    .two = Cliquez sur quelques lettres du clavier : seules restent les lignes qui les contiennent.
    .three = Pour un seul genre, cliquez sur { $app-clip-filter-images } ou un autre mot au-dessus des lignes.
    .seen = Le haut du panneau : le début d’un mot dans la recherche, les genres en dessous, et deux lignes qui contiennent ces lettres.
    .careful = Écrire ailleurs ? Cliquez-y d’abord.

## Historique du Presse-papiers. La leçon : voir toute une copie. Ses deux premières étapes servent aussi à d’autres leçons.
copies-look =
    .name = Tout voir avant de coller
    .what = Une ligne ne montre que le début d’un long texte, et une image en tout petit.
    .one = Cliquez sur { $app-label-clip }.
    .two = Cliquez sur la ligne : un numéro s’affiche.
    .three = Cliquez sur { $app-clip-preview } : tout le texte ou la grande image s’affiche.
    .four = Cliquez sur { $app-clip-insert-one } pour coller, ou sur { $app-clip-back } pour revenir à la liste.

## Historique du Presse-papiers. La leçon : garder une copie.
copies-pin =
    .name = Garder une copie
    .what = Une copie épinglée reste, même après { $set-clipboard-keep_days }.
    .three = Cliquez sur { $app-clip-pin } : la ligne monte en haut et porte une petite punaise.
    .undo-name = Plus besoin ?
    .undo = Cliquez sur la ligne, puis sur { $app-clip-unpin }.
    .careful = Un fichier supprimé ne se colle plus.

## Historique du Presse-papiers. La leçon : supprimer une copie, et ce qui n’est jamais gardé.
copies-delete =
    .name = Supprimer une copie, ou tout
    .what = Retirez une seule copie, ou videz toute la liste.
    .three = Cliquez sur { $app-clip-delete } : elle disparaît aussitôt.
    .careful = Pas de question, et pas de retour. Une ligne épinglée disparaît aussi.
    .secret-name = Un mot de passe copié.
    .secret = { -app } ne garde jamais celui que son programme marque comme secret. Il ne peut pas reconnaître les autres : ils sont dans la liste, supprimez-les.
    .four = Pour tout supprimer, cliquez sur { $app-clip-delete-all }, en haut à droite du panneau.
    .five = Cliquez sur { $app-clip-yes }. Seules les lignes épinglées restent.
    .head = Le haut du panneau à droite, avec le pointeur sur { $app-clip-delete-all }.
    .ask = La question posée avant de tout supprimer, avec les boutons { $app-clip-no } et { $app-clip-yes }.
    .room-name = La place sur le disque.
    .room = La liste ne prend jamais plus de { $set-clipboard-max_mb }. Cela se change dans les paramètres, derrière { $app-set-control-advanced }.

## Historique du Presse-papiers. La leçon : combien de temps une copie reste.
copies-days =
    .name = Durée de conservation
    .what = Une copie reste { $set-clipboard-keep_days }, vidéo et son { $set-clipboard-media_days }.
    .two = Dans la fenêtre, cliquez à gauche sur { $app-set-section-clipboard }.
    .three = À la ligne { $app-set-clipboard-keep-days }, cliquez sur − pour moins de jours, sur + pour en remettre. La ligne suivante est pour la vidéo et le son.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-clipboard }.
    .row = La ligne { $app-set-clipboard-keep-days }, avec le nombre de jours entre − et +.

## Historique du Presse-papiers. La leçon : désactiver tout l’outil ou le réactiver.
copies-off =
    .name = Désactiver l’historique
    .what = Désactivé, il ne garde plus rien de nouveau, et { $app-label-clip } n’ouvre rien.
    .four = Cliquez sur l’interrupteur de la ligne { $app-module-clipboard }. Un autre clic le réactive.
    .careful = La liste reste enregistrée sur votre disque. Pour ne rien y laisser, <a name="clear">videz-la</a> d’abord.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur <b>{ $app-set-section-system }</b>.
    .three = En haut, cliquez sur <b>{ $app-set-system-features }</b>.

## Historique du Presse-papiers. Ce qui marche ou non.
copies-works =
    .before = Retrouver ce que j’ai copié avant la dernière copie
    .before-how = C’est juste sous la plus récente.
    .picture = Coller une image d’une page web
    .picture-how = Copiez-la, puis insérez-la comme un texte.
    .files = Coller des fichiers dans un autre dossier
    .files-how = Ouvrez d’abord le dossier. Ils sont copiés, pas déplacés.
    .restart = Tout retrouver après un redémarrage
    .restart-how = La liste est enregistrée sur votre disque.
    .gone = Coller un fichier que j’ai supprimé depuis
    .gone-how = { -app } garde son emplacement, pas le fichier.
    .other = Voir ma liste sur un autre ordinateur
    .other-how = Elle ne s’ouvre que sur cet ordinateur.

## Historique du Presse-papiers. Des questions, chacune avec sa réponse.
copies-asks =
    .who = Quelqu’un d’autre peut-il lire mes copies ?
    .who-so = Elles sont verrouillées pour votre compte sur cet ordinateur. Un programme lancé sous votre compte pourrait quand même les lire.
    .net = Quelque chose part-il sur Internet ?
    .net-so = Non. { -app } n’en envoie rien.
    .missing = Pourquoi une copie manque-t-elle ?
    .missing-so = Son programme l’a marquée comme secrète, elle était trop grosse, ou votre disque est presque plein.
    .own = Est-ce l’historique de { -windows } ?
    .own-so = Non, { -app } a le sien. { $app-key-win-windows }, puis V, sur ce clavier l’ouvre aussi.
    .how = Comment copier en cliquant seulement ?
    .how-so = Avec les petites touches à côté d’un texte sélectionné : voyez « <a name="selected">{ selected.name }</a> ».

## Texte sélectionné. Son fonctionnement, avec les petites touches de près.
selected-how =
    .name = Comment ça marche
    .seen = Une ligne de texte avec des mots sélectionnés et, dessous, les petites touches { $app-sel-copy }, { $app-sel-cut }, { $app-sel-paste } et { $app-sel-translate }.
    .come = Sélectionnez un texte dans presque tous les programmes : de petites touches s’affichent à côté, d’elles-mêmes.
    .do = Un clic sur une touche copie le texte, le coupe, met votre dernière copie à sa place ou le traduit.
    .go = Un clic ailleurs les fait disparaître.

## Texte sélectionné. La leçon : copier ou couper.
selected-copy =
    .name = Copier ou couper un texte
    .what = Les petites touches viennent au texte.
    .one = Sélectionnez un texte. Pour un seul mot, faites un double-clic.
    .two = Cliquez sur { $app-sel-copy } pour le copier, ou sur { $app-sel-cut } pour l’enlever de là.
    .three = La touche montre une coche et { $app-sel-done-copy } : c’est fait.
    .done = La touche { $app-sel-copy } juste après le clic, avec une coche et le mot { $app-sel-done-copy }.
    .long-name = Plus long ?
    .long = Voyez « <a name="text">{ mouse-text.name }</a> ».
    .terminal-name = Fenêtre de commandes.
    .terminal = Là, { $app-sel-copy } n’arrête rien, et { $app-sel-cut } manque.

## Texte sélectionné. La leçon : un texte à la place d’un autre.
selected-replace =
    .name = Remplacer un texte
    .what = Un texte copié prend la place d’un autre.
    .one = Sélectionnez le nouveau texte, et cliquez sur { $app-sel-copy }.
    .two = Sélectionnez l’ancien texte : les touches s’affichent là.
    .three = Cliquez sur { $app-sel-paste } : le nouveau texte est maintenant à sa place.
    .older-name = Copié il y a un moment ?
    .older = Les copies plus anciennes sont dans « { $app-clip-title } ».

## Texte sélectionné. La leçon : coller après un clic.
selected-paste =
    .name = Coller là où vous cliquez
    .what = Un clic dans un texte fait venir { $app-sel-paste }.
    .one = Copiez d’abord un texte : sa touche montre { $app-sel-done-copy }.
    .two = Cliquez dans votre texte, au bon endroit.
    .three = Cliquez sur { $app-sel-paste }.
    .caret = Une zone de texte avec le curseur après quelques mots et, dessous, { $app-sel-paste } seul.
    .good = La touche s’en va après { $set-selection-caret_s }, ou à la lettre suivante. Un autre clic dans le texte la fait revenir.

## Texte sélectionné. La leçon : traduire.
selected-translate =
    .name = Traduire un texte
    .what = Il faut Internet, mais pas de compte.
    .one = Sélectionnez le texte.
    .two = Cliquez sur { $app-sel-translate }.
    .three = La première fois, { -app } demande votre langue : cliquez dessus.
    .four = Votre navigateur s’ouvre avec la traduction.
    .ask = La question au-dessus du clavier, avec des langues au choix et { $app-button-later }.
    .careful = À ce clic, le texte part chez Google. Jamais avec un secret !

## Texte sélectionné. La leçon : la langue de la traduction.
selected-into =
    .name = Changer la langue de traduction
    .what = { $app-sel-translate } garde la langue choisie au début.
    .two = Dans la fenêtre, cliquez à gauche sur { $app-set-section-selection }.
    .three = Cliquez sur la flèche droite sous les lignes.
    .four = Cliquez sur { $app-set-selection-translate-to }, puis la langue.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-selection }.
    .good = Les flèches en bas montrent d’autres langues.

## Texte sélectionné. La leçon : moins de petites touches, ou aucune.
selected-fewer =
    .name = Moins de petites touches
    .what = Choisissez les petites touches qui s’affichent.
    .three = À { $app-set-selection-keys }, cliquez sur ce qui ne sert pas. Un autre clic le remet.
    .four = Aucune ? Cliquez sur l’interrupteur du haut.
    .row = La ligne { $app-set-selection-keys }, avec { $app-sel-copy }, { $app-sel-cut }, { $app-sel-paste } et { $app-sel-translate }.

## Texte sélectionné. La leçon : combien de temps reste la touche après un clic.
selected-time =
    .name = { $app-sel-paste } part trop vite ?
    .what = Au départ, la touche reste { $set-selection-caret_s } après votre clic.
    .three = À la ligne { $app-set-selection-caret-s }, cliquez sur + pour plus longtemps, sur − pour moins.
    .four = Pour vous en passer, cliquez sur l’interrupteur de la ligne { $app-set-selection-caret-paste }.
    .row = La ligne { $app-set-selection-caret-s }, avec la durée entre − et +.

## Texte sélectionné. Ce qui marche ou non.
selected-works =
    .every = Avoir les touches dans tous les programmes
    .every-how = Certains ne disent pas ce qui est sélectionné. Cliquez là sur { $app-label-shortcuts }.
    .web = Copier un mot d’une page web
    .web-how = Faites un double-clic, puis { $app-sel-copy }.
    .picture = Copier une image sur laquelle j’ai cliqué
    .picture-how = Les petites touches sont pour les textes.
    .long = Traduire une longue page
    .long-how = Un long texte est coupé : allez-y par morceaux.

## Texte sélectionné. Des questions, chacune avec sa réponse.
selected-asks =
    .none = J’ai sélectionné un texte, et rien ne vient. Pourquoi ?
    .none-so = Le programme ne dit pas ce qui est sélectionné, ou c’est un champ de mot de passe.
    .cut = Pourquoi { $app-sel-cut } manque-t-il ?
    .cut-so = Ce texte ne peut pas être changé, comme sur une page web.
    .read = { -app } lit-il ce que je sélectionne ?
    .read-so = Non, sauf si vous cliquez sur { $app-sel-translate }.
    .failed = Pourquoi la traduction ne s’ouvre-t-elle pas ?
    .failed-so = Le texte n’était plus sélectionné, ou vous avez tardé. Sélectionnez-le, puis cliquez sur { $app-sel-translate }.

## Remplissage rapide. Son fonctionnement, avec son panneau.
fill-how =
    .name = Comment ça marche
    .seen = Le panneau { $app-fill-title } : la ligne pour chercher, les sortes, et deux éléments avec leurs boutons.
    .keep = Enregistrez une chose une seule fois : un compte, une adresse, la clé de votre Wi-Fi.
    .use = Ensuite, un clic l’écrit là où vous écrivez. Elle ne passe jamais par le presse-papiers.
    .lock = Sur votre disque, tout est verrouillé par une clé que seul votre compte sur cet ordinateur possède.

## Remplissage rapide. La leçon : enregistrer un premier compte, sur deux pages.
fill-save =
    .name = Enregistrer un compte
    .what = Un compte, c’est un identifiant et son mot de passe. { -app } écrit ensuite les deux pour vous.
    .one = Cliquez sur { $app-label-fill }, dans la dernière rangée du bloc à côté des lettres.
    .two = Cliquez sur { $app-fill-new } en haut.
    .three = Cliquez sur { $app-fill-kind-login }.
    .four = Cliquez sur une ligne et tapez : un nom tout en haut du panneau, puis l’identifiant et le mot de passe.
    .five = Cliquez sur { $app-fill-save } : la page de l’élément s’affiche.
    .key = La dernière rangée du bloc à côté des lettres, avec le pointeur sur { $app-label-fill }, la touche avec une petite clé.
    .head = Le haut du panneau, avec { $app-fill-new } et { $app-fill-backup }.
    .form = Le formulaire d’un compte : des lignes pour l’identifiant et le mot de passe, avec { $app-fill-make } et { $app-fill-save } à droite.
    .other-name = Une adresse, ou votre Wi-Fi ?
    .other = Cela s’enregistre de la même façon, chaque sorte avec ses lignes.
    .good = Laissez vide ce qui ne vous sert pas.
    .line-name = Il manque une ligne ?
    .line = Cliquez sur { $app-fill-add-field }, puis sur son nom. { $app-fill-own-label } accepte tout.
    .careful = Vous avez cliqué dans un autre programme ? Cliquez de nouveau sur la ligne, sinon vos lettres vont là-bas.

## Remplissage rapide. La leçon : un nouveau mot de passe.
fill-make =
    .name = Un mot de passe solide
    .what = { -app } en invente un au hasard, de { $set-vault-make_chars } caractères, et le garde.
    .one = Cliquez sur { $app-label-fill }, <b>{ $app-fill-new }</b>, puis <b>{ $app-fill-kind-login }</b>. Dans le formulaire, cliquez sur { $app-fill-make }.
    .two = Cliquez sur { $app-fill-save } avant tout usage.
    .three = Sur le site, cliquez dans la case du nouveau mot de passe, puis sur { $app-fill-insert } à côté de <b>{ $app-fill-password }</b>.
    .have-name = Vous en avez un ?
    .have = Copiez-le, puis cliquez sur { $app-fill-paste } à la ligne du mot de passe (historique du presse-papiers activé).
    .careful = Cette copie reste là jusqu’à la suivante.

## Remplissage rapide. La leçon : insérer l’identifiant et le mot de passe.
fill-login =
    .name = Se connecter à un site
    .what = Un clic écrit l’identifiant et le mot de passe.
    .one = Cliquez là où va l’identifiant, puis sur { $app-label-fill }.
    .two = Dans sa ligne, cliquez sur { $app-fill-both }.
    .three = Validez vous-même sur le site.
    .row = La ligne d’un compte : son nom et, à droite, { $app-fill-password }, { $app-fill-both } et { $app-fill-open }.
    .two-name = Deux pages ?
    .two-pages = Sur la première, cliquez sur { $app-fill-user }, à gauche de { $app-fill-password }. Sur la seconde, cliquez dans la case, puis sur { $app-fill-password }.
    .careful = Il écrit là où est le curseur, sans vérifier le site. Regardez l’adresse vous-même.

## Remplissage rapide. La leçon : insérer une seule chose d’un élément.
fill-one =
    .name = Insérer une seule chose
    .what = Chaque chose a son propre bouton.
    .one = Cliquez là où elle doit aller, puis sur { $app-label-fill }.
    .two = Sur sa ligne, cliquez sur { $app-fill-open }.
    .three = À côté de ce qu’il vous faut, cliquez sur { $app-fill-insert }.
    .entry = La page d’un élément : chaque ligne avec son bouton { $app-fill-insert }, et { $app-fill-edit } en haut à droite.
    .show-name = Lire une chose masquée.
    .show = Cliquez sur { $app-fill-show }. Elle se cache quand vous quittez la page.

## Remplissage rapide. La leçon : retrouver un élément.
fill-find =
    .name = Retrouver un élément
    .what = Le dernier utilisé est en premier.
    .one = Cliquez sur { $app-label-fill }.
    .two = Cliquez en haut, et tapez un bout du nom.
    .three = Ou cliquez sur une sorte : elle seule reste.
    .seen = Le haut du panneau : la ligne de recherche, et les sortes en dessous.
    .labels-name = Tous les e-mails ?
    .labels = { $app-fill-filter-labels }, après les sortes, les montre.
    .careful = La recherche ne regarde pas ce qui est masqué.

## Remplissage rapide. La leçon : modifier ou supprimer un élément.
fill-change =
    .name = Modifier ou supprimer
    .what = Les deux commencent sur la page de l’élément.
    .three = Cliquez sur { $app-fill-edit } en haut.
    .four = Changez ce que vous voulez, puis cliquez sur { $app-fill-save }.
    .five = Ou cliquez sur { $app-fill-delete }, puis sur <b>{ $app-button-yes }</b>.
    .careful = Ce qui est supprimé ne revient pas, même par la sauvegarde.
    .one = Cliquez sur <b>{ $app-label-fill }</b>, puis sur { $app-fill-open } dans sa ligne.

## Remplissage rapide. La leçon : la sauvegarde, sur deux pages.
fill-safe =
    .name = Faire une sauvegarde
    .what = Pour le jour où l’ordinateur tombe en panne : un fichier verrouillé, ailleurs. Après le premier élément, { -app } le propose lui-même : cliquez sur <b>{ $app-button-yes }</b>.
    .two = Cliquez sur { $app-fill-backup } en haut.
    .three = Cliquez sur { $app-fill-pick } : le dossier d’un cloud, ou une clé USB.
    .four = Inventez un mot de passe pour elle, d’au moins { $set-vault-box_min_chars } caractères, et tapez-le.
    .five = Cliquez sur { $app-fill-done }.
    .places = Les emplacements trouvés sur l’ordinateur, chacun avec { $app-fill-pick }.
    .password = La ligne pour le mot de passe de la sauvegarde, avec { $app-fill-done } à droite.
    .cloud-name = OneDrive ou Google Drive ?
    .cloud = Choisissez son dossier : son programme envoie le fichier, illisible sans votre mot de passe.
    .other-name = Votre dossier n’y est pas ?
    .other = Cliquez sur { $app-fill-other-folder }, allez jusqu’à lui, puis cliquez sur { $app-fill-here }.
    .good = Désormais, chaque changement y est enregistré tout seul.
    .careful = Choisissez un long mot de passe, et notez-le sur papier. Sans lui, personne ne peut ouvrir la sauvegarde.

## Remplissage rapide. La leçon : le chemin vers la page de sauvegarde.
fill-see =
    .name = Voir votre sauvegarde
    .what = Elle montre où est votre sauvegarde, et si elle est à jour.
    .three = Sous chaque emplacement est écrit quand il a été mis à jour.
    .seen = La page de sauvegarde : deux emplacements et, sous chacun, sa dernière mise à jour.
    .wait = Pas à jour ?
    .wait-so = Avec { $app-fill-place-waiting }, l’emplacement n’est pas là. Branchez la clé USB : le reste suit.
    .more = Pour un deuxième emplacement, cliquez sur { $app-fill-add-place }. { $app-fill-remove } ne supprime pas son fichier.

## Remplissage rapide. La leçon : la même page depuis les paramètres.
fill-way =
    .name = La sauvegarde, par les paramètres
    .what = Un deuxième chemin vers sa page.
    .two = Dans la fenêtre qui s’ouvre, cliquez à gauche sur { $app-set-section-quickfill }.
    .three = Cliquez sur { $app-set-quickfill-backup }.
    .line = La liste à gauche de la fenêtre, avec le pointeur sur { $app-set-section-quickfill }.
    .row = La ligne { $app-set-quickfill-backup }, avec une flèche à son bout droit.
    .long-name = Mots de passe plus longs ?
    .long = La ligne suivante, { $app-set-quickfill-make-chars }, en décide.

## Remplissage rapide. La leçon : le mot de passe de la sauvegarde.
fill-secret =
    .name = Changer le mot de passe de sauvegarde
    .what = Il n’est pas nécessaire de savoir l’ancien : utile aussi si vous l’avez oublié.
    .three = Cliquez sur { $app-fill-change-password }.
    .four = Tapez le nouveau, puis cliquez sur <b>{ $app-fill-done }</b>.
    .ask-name = On vous demande si vous le savez ?
    .ask = Cliquez sur <b>{ $app-button-check }</b> et tapez-le. L’interrupteur { $app-fill-checks } arrête ces questions.
    .one = Cliquez sur <b>{ $app-label-fill }</b>, puis sur { $app-fill-backup } en haut.
    .foot = Deux boutons au bas de la page de sauvegarde : { $app-fill-change-password } et, à sa droite, { $app-fill-import }.

## Remplissage rapide. La leçon : tout retrouver sur un nouvel ordinateur.
fill-bring =
    .name = Tout retrouver
    .what = Sur un nouvel ordinateur, tout revient.
    .one = Installez-y le programme de votre cloud, ou branchez la clé USB. Puis cliquez sur { $app-label-fill }.
    .two = { -app } trouve la sauvegarde tout seul : cliquez sur { $app-fill-bring-back }.
    .three = Tapez le mot de passe de la sauvegarde, puis cliquez sur <b>{ $app-fill-done }</b>.
    .not-name = Rien n’est trouvé ?
    .not = Cliquez sur { $app-fill-backup }, puis sur { $app-fill-bring-back }, et allez au fichier « { -app } Backup ».

## Remplissage rapide. La leçon : les éléments d’un fichier KeePass.
fill-keepass =
    .name = { $app-fill-import }
    .what = KeePass garde aussi des mots de passe : { -app } reprend son fichier.
    .three = Cliquez sur { $app-fill-import }.
    .four = Allez jusqu’au fichier, et cliquez sur { $app-fill-pick }.
    .five = Tapez son mot de passe, puis cliquez sur <b>{ $app-fill-done }</b>.
    .top = La page où l’on choisit un emplacement pour la sauvegarde, avec { $app-fill-import } en haut à droite.
    .good = Une ligne dit combien d’éléments ont été repris, et combien laissés de côté.
    .careful = Un fichier qui demande aussi un fichier-clé ne s’ouvre pas.

## Remplissage rapide. La leçon : désactiver ou réactiver tout l’outil.
fill-off =
    .name = Désactiver ou réactiver l’outil
    .what = Une fois l’outil désactivé, { $app-label-fill } n’ouvre rien. Ce que vous avez enregistré reste sur votre disque.
    .four = Cliquez sur l’interrupteur de la ligne { $app-module-vault }. Un autre clic le réactive.

## Remplissage rapide. Ce qui marche ou non.
fill-works =
    .onedrive = Garder la sauvegarde dans OneDrive
    .onedrive-how = Choisissez son dossier dans la liste.
    .google = La garder dans Google Drive
    .google-how = Avec son programme sur l’ordinateur. Vérifiez l’arrivée du fichier sur son site.
    .shared = Avoir les mêmes éléments sur deux ordinateurs
    .shared-how = Apportez-les une fois. Puis choisissez un autre dossier de sauvegarde sur l’un des deux, sinon chacun écrase celle de l’autre.
    .browser = Reprendre les mots de passe de mon navigateur
    .browser-how = Seulement ceux de KeePass.
    .forgot = Ouvrir la sauvegarde sans son mot de passe
    .forgot-how = Tant que l’ordinateur marche, faites-en un <a name="secret">nouveau</a>. Après, c’est trop tard.

## Remplissage rapide. Des questions, chacune avec sa réponse.
fill-asks =
    .lock = Faut-il d’abord le déverrouiller ?
    .lock-so = Non. Il n’a ni mot de passe ni code à lui, et n’utilise pas { -windows } Hello.
    .who = Qui peut lire ce que j’ai enregistré ?
    .who-so = Toute personne devant votre session ouverte, et un programme malveillant dans votre compte. En partant, cliquez sur { $app-shortcut-lock-pc }.
    .disk = Et si quelqu’un prend mon disque ?
    .disk-so = Tout y est verrouillé. Mais si votre compte { -windows } n’a pas de mot de passe, il peut l’ouvrir, sauf si le disque lui-même est chiffré.
    .copy = Une copie du dossier de { -app } est-elle une sauvegarde ?
    .copy-so = Non. Elle ne s’ouvre que dans votre compte sur cet ordinateur. <a name="safe">Faites une sauvegarde</a>.
    .enter = Appuie-t-il sur Entrée pour moi ?
    .enter-so = Non, jamais. C’est vous qui envoyez.

## Capture. Comment ça marche, avec les deux moitiés de la barre en haut de l’écran, et la bulle dans laquelle attend le clavier.
snip-how =
    .how = Un clic sur { $app-label-snip } : l’écran se fige, un peu assombri, et cette barre s’affiche en haut.
    .pictures = <b>{ $app-snip-way-region }</b>, <b>{ $app-snip-way-window }</b>, <b>{ $app-snip-way-full }</b> : une image.
    .videos = Les deux touches au voyant rouge font une vidéo. Après elles viennent les réglages et <b>{ $app-snip-way-close }</b>.
    .bubble = Pendant ce temps, le clavier attend dans cette bulle. Cliquez dessus : il revient.
    .keep = Rien n’est gardé sans copie ni enregistrement.
    .left = La moitié gauche de la barre en haut de l’écran : { $app-snip-way-region }, qui est choisie, { $app-snip-way-window } et { $app-snip-way-full }.
    .right = La moitié droite de la barre : { $app-snip-way-video-region } et { $app-snip-way-video-full }, chacune avec un voyant rouge, puis une touche à deux curseurs et { $app-snip-way-close }, une croix.
    .round = Le clavier dans une bulle ronde avec l’icône de { -app }, et le pointeur dessus.

## Capture. La leçon : une partie de l’écran, copiée puis collée.
snip-part =
    .name = Une partie de l’écran
    .what = Deux clics suffisent, sans rien maintenir.
    .one = Cliquez sur { $app-label-snip }, la touche aux ciseaux : l’écran s’assombrit un peu.
    .two = Cliquez sur un coin de la partie voulue.
    .three = Cliquez sur le coin opposé.
    .four = Cliquez sur { $app-snip-strip-copy } : le clavier revient.
    .five = Cliquez dans le texte, { $app-label-shortcuts } et <b>{ $app-shortcut-paste }</b>.
    .key = Le bord droit du clavier, avec le pointeur sur { $app-label-snip }, la touche aux ciseaux.
    .frame = L’écran assombri. La partie choisie est claire, avec un bord en tirets, et dessous se trouvent { $app-snip-strip-copy }, { $app-snip-strip-edit }, { $app-snip-strip-save } et { $app-snip-strip-close }.
    .linux = Cela ne marche pas sur le bureau habituel d’Ubuntu : cliquez sur l’appareil photo de son menu, en haut à droite de l’écran.

## Capture. La leçon : une fenêtre, ou tout l’écran.
snip-window =
    .name = Fenêtre ou écran entier
    .what = Cliquez sur { $app-label-snip }, puis regardez la barre en haut.
    .one = Cliquez sur { $app-snip-way-window }.
    .two = Pointez la fenêtre voulue : un bord l’entoure. Cliquez dessus.
    .three = Ou cliquez sur { $app-snip-way-full }, puis n’importe où sur l’écran voulu.
    .four = Les petites touches s’affichent : copiez-la ou enregistrez-la.
    .frame-name = { $app-snip-way-region } mal placée ?
    .frame = Cliquez sur un petit carré de son bord, bougez, puis recliquez.
    .linux = { $app-snip-way-window } est grisé sur certains bureaux. Prenez-y <b>{ $app-snip-way-region }</b>.

## Capture. La leçon : enregistrer une image dans un fichier.
snip-save =
    .name = Enregistrer l’image
    .what = Pour l’envoyer, ou pour la revoir plus tard.
    .one = Prenez d’abord l’image.
    .two = Cliquez dessous sur { $app-snip-strip-save } : la fenêtre d’enregistrement habituelle s’ouvre.
    .three = Choisissez un autre endroit si vous voulez, puis cliquez là sur le bouton qui enregistre.
    .strip = Les petites touches sous une image : { $app-snip-strip-copy }, { $app-snip-strip-edit }, { $app-snip-strip-save } et { $app-snip-strip-close }.
    .where-name = Où va-t-elle ?
    .where = Au départ, dans un dossier de { -app }. « <a name="panel">{ snip-panel.name }</a> » le montre et permet d’en changer.
    .careful = Si vous supprimez { -app } avec vos données, ce dossier part aussi. Déplacez d’abord vos images.

## Capture. La leçon : la fenêtre où l’on dessine sur une image.
snip-draw =
    .name = Dessiner et écrire dessus
    .what = Montrez ce qui compte avant de l’envoyer.
    .one = Cliquez sur { $app-snip-strip-edit } sous votre image.
    .two = Cliquez sur un outil de la première rangée.
    .three = Dessous, prenez une couleur.
    .four = Dans l’image, cliquez au début, puis à la fin.
    .five = À droite, cliquez sur <b>{ $app-snip-strip-copy }</b> ou <b>{ $app-snip-strip-save }</b>. La croix en haut ferme la fenêtre.
    .editor = La fenêtre avec l’image : une rangée d’outils, dessous les couleurs, et sur l’image une flèche et les numéros 1 et 2.

## Capture. Ce que fait chaque outil de cette fenêtre. Les noms suivent l’ordre des outils.
snip-tools =
    .name = Ce que fait chaque outil
    .what = De gauche à droite, dans l’ordre.
    .one = { $app-snip-tool-crop }, { $app-snip-tool-pen }, { $app-snip-tool-highlighter }, { $app-snip-tool-box }
    .two = { $app-snip-tool-circle }, { $app-snip-tool-arrow }, { $app-snip-tool-line }, { $app-snip-tool-text }
    .three = { $app-snip-tool-cover }, { $app-snip-tool-steps }, { $app-snip-tool-eraser }, { $app-snip-edit-undo }
    .row = Quatre outils de la première rangée, en petites images.
    .shapes-name = { $app-snip-tool-box }, { $app-snip-tool-circle }, { $app-snip-tool-arrow }, { $app-snip-tool-line }.
    .shapes = Cliquez au début, bougez, cliquez à la fin.
    .pens-name = { $app-snip-tool-pen }, { $app-snip-tool-highlighter }.
    .pens = Cliquez, bougez, recliquez.
    .words-name = { $app-snip-tool-text }.
    .words = Cliquez, tapez, puis cliquez ailleurs.
    .steps-name = { $app-snip-tool-steps }.
    .steps = Chaque clic pose un numéro : 1, 2, 3.
    .eraser-name = { $app-snip-tool-eraser }.
    .eraser = Cliquez sur un dessin : il disparaît.
    .crop-name = { $app-snip-tool-crop }.
    .crop = Cliquez sur deux coins, puis sur { $app-snip-crop-ok } : seule cette partie reste.

## Capture. La leçon : cacher un nom ou un numéro.
snip-cover =
    .name = Cacher un nom
    .what = Ou un numéro. Prenez d’abord l’image.
    .one = Cliquez sur { $app-snip-strip-edit }, puis sur { $app-snip-tool-cover }, l’œil barré.
    .two = Cliquez sur un coin du nom, bougez, puis cliquez sur le coin opposé.
    .three = Vérifiez que rien n’en dépasse.
    .four = Cliquez sur <b>{ $app-snip-strip-copy }</b> ou <b>{ $app-snip-strip-save }</b> : le nom n’est pas dans cette image.
    .key = Des outils de la première rangée, avec l’œil barré en premier.
    .hidden = Une ligne d’une lettre dans l’image : un rectangle d’une seule couleur y couvre le nom.
    .careful = N’utilisez jamais <b>{ $app-snip-tool-highlighter }</b> pour cela : on lit au travers.
    .old-name = Déjà gardée ?
    .old = Supprimez le fichier, et la copie : « <a name="copies">{ copies-delete.name }</a> ». { -windows } en garde peut-être une : <b>{ $app-key-win-windows }</b>, puis V.

## Capture. La leçon : partir sans rien garder.
snip-close =
    .name = Arrêter sans rien garder
    .what = Vous pouvez partir à tout moment.
    .one = Rien de choisi ? Cliquez sur { $app-snip-way-close }, au bout de la barre.
    .two = Déjà choisi ? Cliquez dessous sur <b>{ $app-snip-strip-close }</b> : cette question s’affiche.
    .three = { $app-snip-ask-drop } la jette pour de bon.
    .four = { $app-snip-ask-back } ramène à l’image.
    .ask = La question posée avant de jeter une image, avec { $app-snip-ask-back }, { $app-snip-ask-drop } et { $app-snip-ask-save }.
    .end = Le bout de la barre en haut de l’écran : la touche aux deux curseurs et celle avec une croix.
    .bubble-name = Où est le clavier ?
    .bubble = Dans la petite bulle ronde. Cliquez dessus : il revient.

## Capture. La leçon : enregistrer une vidéo, sur deux pages.
snip-video =
    .name = Enregistrer une vidéo
    .what = Montrez comment on fait, avec votre voix si vous voulez.
    .one = Cliquez sur { $app-label-snip }, puis sur { $app-snip-way-video-region } ou { $app-snip-way-video-full }.
    .two = Choisissez la partie en deux clics, ou tout l’écran en un seul.
    .three = Cliquez sur { $app-snip-strip-mic } pour votre voix, et sur { $app-snip-strip-sound } pour ce que joue l’ordinateur.
    .four = Cliquez sur { $app-snip-strip-record } : après un compte à rebours, un bord rouge montre ce qui est filmé.
    .five = Cliquez sur { $app-snip-rec-stop } dans la petite barre quand vous avez fini.
    .strip = Les petites touches avant une vidéo : { $app-snip-strip-record }, { $app-snip-strip-mic }, { $app-snip-strip-sound } et { $app-snip-strip-close }.
    .bar = Une partie de l’écran avec un bord rouge. La petite barre au-dessus montre un point rouge, la durée, le micro, le haut-parleur, { $app-snip-rec-stop } et une croix.
    .more-name = Les autres signes de la barre.
    .more = Le micro et le haut-parleur coupent ou remettent le son pendant la vidéo. La croix jette la vidéo aussitôt.
    .careful = Dans un appel, demandez leur accord aux autres avant de les enregistrer.
    .long-name = Elle s’est arrêtée toute seule ?
    .long = Elle avait atteint la durée réglée dans le panneau de capture, ou le disque était presque plein. Ce qui est filmé est gardé.
    .linux = La vidéo n’y marche pas encore : ses deux touches sont grises.

## Capture. La leçon : ce qu’on peut faire d’une vidéo.
snip-play =
    .name = Voir, garder ou envoyer la vidéo
    .what = Après { $app-snip-rec-stop }, ces touches s’affichent.
    .one = Cliquez sur { $app-snip-strip-play } : elle s’ouvre dans votre lecteur vidéo.
    .two = Cliquez sur { $app-snip-strip-speed } : deux ou quatre fois plus rapide.
    .three = Cliquez sur { $app-snip-strip-save } pour en faire un fichier.
    .four = Ou cliquez sur { $app-snip-strip-copy }, puis collez-la dans une discussion ou un dossier.
    .strip = Les petites touches après une vidéo : sa durée, puis { $app-snip-strip-play }, { $app-snip-strip-speed }, { $app-snip-strip-copy }, { $app-snip-strip-save } et { $app-snip-strip-close }.
    .careful = <b>{ $app-snip-strip-copy }</b> ne garde la vidéo que { $set-snip-copied_days }. Enregistrez ce qui doit durer.

## Capture. La leçon : le panneau qui contient ses choix et montre les images enregistrées.
snip-panel =
    .name = Le panneau de capture
    .what = Le dossier de vos images, et tous les choix.
    .one = Cliquez sur { $app-label-snip }, puis sur la touche aux deux curseurs en haut.
    .two = Cliquez sur { $app-snip-panel-folder-open } pour voir vos images, ou pour les y supprimer.
    .three = Cliquez sur { $app-snip-panel-folder-change } pour un autre dossier.
    .four = { $app-snip-panel-keyboard-shown } laisse le clavier dans l’image.
    .seen = Le panneau de capture : en haut { $app-snip-panel-tab-capture } et { $app-snip-panel-tab-video }, dessous la ligne du clavier avec ses trois choix, et la ligne du dossier avec { $app-snip-panel-folder-change } et { $app-snip-panel-folder-open }.
    .other-name = Autre façon.
    .other = L’icône de { -app } à côté de l’heure, puis <b>{ $app-tray-snip }</b>.

## Capture. Ce qui marche ou non.
snip-works =
    .chat = Envoyer une partie de l’écran dans une discussion
    .chat-how = Cliquez sur <b>{ $app-snip-strip-copy }</b>, puis collez-la.
    .show = Montrer à quelqu’un où cliquer
    .show-how = { $app-snip-tool-arrow } et { $app-snip-tool-steps } sont là pour ça.
    .both = Enregistrer ma voix et le son de l’ordinateur
    .both-how = Cliquez sur <b>{ $app-snip-strip-mic }</b> et <b>{ $app-snip-strip-sound }</b>.
    .cut = Couper une vidéo, ou faire une pause
    .cut-how = Refaites-la, avec l’essentiel seulement.
    .long = Capturer une page plus longue que l’écran
    .long-how = Capturez une partie, <a name="scroll">faites défiler</a>, puis la suivante.
    .read = Extraire les mots d’une image
    .read-how = Copiez-les dans le programme lui-même.

## Capture. Des questions, chacune avec sa réponse.
snip-asks =
    .where = Où sont mes images ?
    .where-so = Là où vous les avez enregistrées. Sans choix de votre part, voyez « <a name="panel">{ snip-panel.name }</a> ».
    .early = J’ai fermé trop tôt. Est-elle perdue ?
    .early-so = Si vous l’aviez copiée, elle est dans « <a name="copies">{ copies.name }</a> ». Sinon, oui.
    .seen = Le clavier est-il dans mes images ?
    .seen-so = Non, sauf si vous choisissez { $app-snip-panel-keyboard-shown }.
    .sent = { -app } envoie-t-il mes images quelque part ?
    .sent-so = Non. Mais { -windows } envoie les images copiées à vos autres appareils, si vous y avez activé cela.
    .off = Comment désactiver cette touche ?
    .off-so = Faites comme dans « <a name="off">{ mouse-off.name }</a> », mais à la ligne <b>{ $app-module-snip }</b>.

## Dictée. Comment ça marche, avec sa touche et sa barre.
voice-how =
    .how = Cliquez sur { $app-label-mic }, parlez, puis recliquez. Vos mots s’écrivent là où clignote le trait fin.
    .bar = Cette barre s’affiche pendant que vous parlez. Le micro n’est ouvert que lorsque son point est rouge.
    .model = Un modèle change votre voix en mots. C’est un gros fichier à télécharger une seule fois ; ensuite, plus besoin d’internet.
    .after = Les mots viennent quand vous arrêtez, tous ensemble, dans la langue affichée par votre clavier.
    .key = Le bord droit du clavier, avec le pointeur sur { $app-label-mic }, la touche au micro.
    .listens = La barre de dictée : { $app-voice-cancel }, un point rouge, la langue, le modèle, une onde qui suit la voix, la durée, une touche à deux curseurs et { $app-voice-stop }, un carré.

## Dictée. La leçon : le premier modèle, de la touche au dossier.
voice-first =
    .name = Le premier modèle
    .what = { -app } n’en contient aucun, car ils sont gros.
    .one = Cliquez sur { $app-label-mic } : une barre dit qu’il n’y a pas encore de modèle.
    .two = Cliquez sur <b>{ $app-voice-download }</b> dans cette barre.
    .three = Cliquez sur { $app-voice-yes } pour ce dossier.
    .four = Attendez que la liste dise <b>{ $app-voice-mark-used }</b>.
    .five = Fermez-la et recliquez sur <b>{ $app-label-mic }</b>.
    .none = La barre sans modèle : une ligne qui le dit, puis { $app-voice-download } avec la taille.
    .ask = Le bas de la liste des modèles : la question de garder ou non les modèles dans le dossier indiqué, avec { $app-voice-yes }.
    .stop-name = Arrêté en chemin ?
    .stop = Ce qui est déjà téléchargé reste. Cliquez sur { $app-voice-resume } dans <a name="list">la liste</a>.

## Dictée. La leçon : une phrase, du clic au texte.
voice-say =
    .name = Dicter une phrase
    .what = Parlez dans la langue affichée par le clavier.
    .one = Cliquez là où les mots doivent aller.
    .two = Cliquez sur { $app-label-mic } et attendez le point rouge.
    .three = Parlez. L’onde bouge avec votre voix.
    .four = Cliquez sur { $app-voice-stop }, le carré au bout.
    .five = Vos mots s’écrivent, et la barre les montre.
    .typed = La barre avec les mots qu’elle a écrits.
    .careful = Relisez avant d’envoyer. Tout modèle se trompe parfois.
    .long-name = Vous parlez longtemps ?
    .long = Faites de petites pauses entre vos phrases.

## Dictée. La leçon : retirer les mots, ou arrêter avant qu’ils viennent.
voice-mend =
    .name = Revenir en arrière
    .what = Ces touches servent tant que la barre est là.
    .one = { $app-voice-undo } retire les mots, si vous n’avez rien tapé ni cliqué ailleurs depuis.
    .two = { $app-voice-copy } les garde pour un autre endroit.
    .three = Pendant que vous parlez, { $app-voice-cancel }, à gauche, arrête tout : rien ne s’écrit.
    .four = C’était une erreur ? Cliquez sur { $app-voice-anyway }.
    .keys = Le bout de la barre après les mots : { $app-voice-copy }, { $app-voice-undo }, une touche à deux curseurs et une croix.
    .gone-name = La barre a disparu ?
    .gone = Vos mots sont encore dans « <a name="history">{ voice-history.name }</a> ».
    .often-name = Des mots souvent faux ?
    .often = Voyez « <a name="best">{ voice-compare.name }</a> ».

## Dictée. La leçon : le panneau de ses choix, avec chaque clic du chemin.
voice-panel =
    .name = Le panneau de la dictée
    .what = Il contient tous les choix de la dictée.
    .one = Cliquez sur <b>{ $app-label-mic }</b> : la barre s’affiche.
    .two = Cliquez sur sa touche à deux curseurs : l’écoute s’arrête et rien ne s’écrit.
    .three = Cliquez sur une ligne pour ouvrir sa page.
    .four = Les flèches mènent à d’autres lignes.
    .home = Le panneau de la dictée avec ses lignes { $app-voice-models }, { $app-voice-cloud }, { $app-voice-device } et { $app-voice-compare }, et les flèches à droite.
    .other-name = Autre façon.
    .other = L’icône de { -app } à côté de l’heure, puis <b>{ $app-tray-voice }</b>.

## Dictée. La leçon : un autre modèle pour une langue.
voice-other =
    .name = Prendre un autre modèle
    .what = Chaque langue de votre clavier a le sien.
    .one = <a name="panel">Ouvrez le panneau</a>, puis cliquez sur { $app-voice-models }.
    .two = Cliquez sur un modèle : il est coché.
    .three = Il n’est pas encore là ? Cliquez sur { $app-voice-download } et attendez : l’autre bouton reste pâle jusque-là.
    .four = Cliquez sur { $app-voice-use }.
    .list = Deux modèles de la liste, chacun avec une case à cocher, son nom, sa taille et s’il est là. Le second est coché.
    .foot = Deux des boutons sous la liste : { $app-voice-download } et { $app-voice-use }.
    .which-name = Lequel ?
    .which = La ligne du haut nomme le modèle conseillé. Sur un vieil ordinateur, prenez-en un petit.

## Dictée. La leçon : le dossier des modèles, comment en changer, et comment refaire de la place.
voice-folder =
    .name = Où sont les modèles
    .what = Dans un dossier, celui de votre premier { $app-voice-yes }.
    .one = <a name="panel">Ouvrez le panneau</a>, <b>{ $app-voice-models }</b>, puis <b>{ $app-voice-chip-pc }</b> au-dessus de la liste. Le dossier est dessous.
    .two = Cliquez sur { $app-voice-open } pour le voir.
    .three = Cochez un modèle inutile, puis cliquez sur { $app-voice-delete-file } : il disparaît aussitôt, mais peut être retéléchargé.
    .line = La ligne sous la liste : le dossier des modèles, avec { $app-voice-open } au bout.
    .gone = Les boutons en dessous, avec { $app-voice-delete-file } en premier.
    .move-name = Un autre endroit ?
    .move = Déplacez-y les fichiers vous-même. Puis cliquez sur { $app-voice-change }, ouvrez ce dossier et cliquez sur { $app-voice-here }.
    .room-name = Quelle place ?
    .room = La taille suit le nom. { -app } propose d’abord le disque le plus libre.

## Dictée. La leçon : les textes déjà dictés.
voice-history =
    .name = Retrouver un texte dicté
    .what = Les textes restent, verrouillés ; pas la voix.
    .one = <a name="panel">Ouvrez le panneau</a>, puis { $app-voice-history }.
    .two = Cliquez sur un texte : il reçoit un numéro.
    .three = Cliquez sur { $app-voice-insert-one } : il s’écrit là où clignote le trait fin.
    .four = { $app-voice-pin } le garde. { $app-voice-delete } est immédiat.
    .rows = La fin de la liste : un texte avec le numéro 1, le jour et le modèle. Dessous { $app-voice-copy }, { $app-voice-pin } et, à droite, { $app-voice-insert-one }.
    .none-name = Ne rien garder ?
    .none = Dans « <a name="options">{ voice-options.name }</a> », étape 1, puis flèche du bas : désactivez { $app-voice-opt-history }. Ici, { $app-voice-delete-all } ne laisse que les textes épinglés.
    .missing-name = Un texte manque ?
    .missing = Rien n’est gardé pour un mot de passe, ni quand l’ordinateur, trop occupé, n’a pas dit de quel champ il s’agissait.

## Dictée. La leçon : les trois choix que l’on cherche le plus.
voice-options =
    .name = Trois choix utiles
    .what = Ils valent pour toutes les langues.
    .one = <a name="panel">Ouvrez le panneau</a>, cliquez sur la flèche du bas, puis sur { $app-voice-options }.
    .two = Activez { $app-voice-opt-silence-stop } : la dictée se termine quand vous ne dites plus rien.
    .three = { $app-voice-opt-done-ms } : changez-la avec − et +.
    .rows = Trois lignes de la page { $app-voice-options } : { $app-voice-opt-silence-stop } avec un interrupteur, { $app-voice-opt-silence-stop-s } et { $app-voice-opt-done-ms }, chacune avec − et +.
    .long-name = De longs textes ?
    .long = Cliquez encore deux fois sur la flèche du bas et choisissez { $app-voice-insert-paste } : c’est plus rapide. Ce que vous aviez copié revient ensuite.

## Dictée. La leçon : essayer les modèles avec sa propre voix.
voice-compare =
    .name = Trouver le meilleur modèle
    .what = Vous lisez, et chaque modèle écrit.
    .one = <a name="panel">Ouvrez le panneau</a>, puis cliquez sur { $app-voice-compare }.
    .two = Les modèles téléchargés sont cochés. Un clic en écarte un.
    .three = Cliquez sur { $app-voice-start }, lisez le texte à voix haute, puis cliquez sur <b>{ $app-voice-stop }</b>.
    .read = La fin de la page { $app-voice-compare } : des modèles cochés, et dessous, à droite, { $app-voice-start }.
    .careful = Un modèle cloud coché reçoit aussi votre voix. Une ligne vous prévient.
    .then-name = Et ensuite ?
    .then = Un tableau compte les mots faux de chacun. Cochez le meilleur et cliquez sur <b>{ $app-voice-use }</b>.

## Dictée. La leçon : un service cloud, sur deux pages.
voice-cloud =
    .name = Prendre un service cloud
    .what = Si vous voulez : au départ, c’est désactivé.
    .one = <a name="panel">Ouvrez le panneau</a>, cliquez sur { $app-voice-cloud } et activez { $app-cloud-switch }.
    .two = Cochez un service connu, pas { $app-cloud-custom }, puis cliquez sur { $app-cloud-on }.
    .three = Lisez les deux pages de sa fiche : où va votre voix, et le prix. Cliquez sur { $app-cloud-card-confirm }.
    .four = Créez une clé sur le site du service, copiez-la, cliquez sur { $app-cloud-key-paste }, puis sur { $app-cloud-key-test } s’il y est.
    .five = Cliquez deux fois sur la flèche en haut à gauche, puis sur <b>{ $app-voice-models }</b> et sur le nom du service au-dessus de la liste. Cochez un modèle et cliquez sur <b>{ $app-voice-use }</b>.
    .top = Le haut de la page { $app-voice-cloud } : l’interrupteur { $app-cloud-switch }, activé, et dessous un service.
    .foot = La fin de cette page : un service coché, et dessous, à droite, le bouton { $app-cloud-on }.
    .card = Le bas de la fiche d’un service, avec { $app-voice-cancel } et { $app-cloud-card-confirm }.
    .line = La page de la clé : une ligne qui ne montre que des points, puis { $app-cloud-key-paste }.
    .where-name = Où est la clé ?
    .where = <b>{ $app-voice-open }</b>, plus bas, mène au site du service. Il y faut un compte, parfois payant.
    .voice-name = Qu’est-ce qui part ?
    .voice = Votre voix, la langue et votre clé, à la fin de la dictée. Un petit nuage sur la barre vous le rappelle.
    .trains-name = Qu’en font-ils ?
    .trains = Certains entraînent leurs modèles avec, d’autres la gardent. La fiche le dit, avec sa date.
    .key-name = Et votre clé ?
    .key = Elle est verrouillée ici et jamais réaffichée. Copiez ensuite autre chose : elle est encore dans le presse-papiers.

## Dictée. La leçon : quitter le cloud.
voice-leave =
    .name = Quitter le cloud
    .what = Votre voix reste alors ici : { -app } ne passe jamais tout seul au cloud.
    .one = <a name="panel">Ouvrez le panneau</a>, <b>{ $app-voice-models }</b>, puis <b>{ $app-voice-chip-pc }</b> au-dessus de la liste. Cochez un modèle et cliquez sur <b>{ $app-voice-use }</b>.
    .two = Cliquez sur la flèche en haut à gauche, puis sur <b>{ $app-voice-cloud }</b>. Cochez le service et cliquez sur { $app-cloud-off }.
    .three = Ou désactivez-les tous avec <b>{ $app-cloud-switch }</b>.
    .key-name = Et votre clé ?
    .key = Elle reste verrouillée ici. Pour la supprimer, cochez le service et cliquez sur { $app-cloud-key-remove } avant de tout arrêter.
    .sent-name = Déjà envoyé ?
    .sent = Le service l’a peut-être encore, et la clé y marche. Supprimez-les sur son site.

## Dictée. La leçon : la carte graphique.
voice-card =
    .name = La carte graphique
    .what = Sous { -windows }, elle peut écrire plus vite que le processeur.
    .one = <a name="panel">Ouvrez le panneau</a>, puis cliquez sur { $app-voice-device }.
    .two = Cochez votre carte graphique d’un clic.
    .three = Cliquez sur { $app-voice-check } et attendez. La première fois est la plus longue.
    .four = Test réussi ? Cliquez sur { $app-voice-use-device }.
    .rows = La fin de la page { $app-voice-device } : une carte graphique cochée, dessous { $app-voice-check } et { $app-voice-use-device }.
    .auto-name = { $app-voice-auto }
    .auto = prend la carte tout seul dès qu’elle a réussi le test.
    .failed-name = Le test a échoué ?
    .failed = Sa ligne dit pourquoi.

## Dictée. Ce qui marche ou non.
voice-works =
    .net = Dicter sans internet
    .net-how = Dès qu’un modèle est sur votre ordinateur.
    .long = Parler plusieurs minutes
    .long-how = Faites de petites pauses.
    .password = Dicter dans un champ de mot de passe
    .password-how = Si la barre montre des points, rien n’est gardé. Pas de points ? Supprimez le texte dans « <a name="history">{ voice-history.name }</a> ».
    .mix = Deux langues dans une phrase
    .mix-how = Il écrit dans celle du clavier.
    .say = Dire « à la ligne » ou « efface ça »
    .say-how = Prenez les touches pour cela.
    .translate = Parler une langue, en écrire une autre
    .translate-how = Dictez d’abord, puis voyez « <a name="translate">{ selected-translate.name }</a> ».

## Dictée. Des questions, chacune avec sa réponse.
voice-asks =
    .net = Ma voix part-elle sur internet ?
    .net-so = Non, sauf si vous prenez un service cloud.
    .hears = M’entend-il tout le temps ?
    .hears-so = Non, seulement quand le point est rouge.
    .nothing = Il dit n’avoir rien entendu. Pourquoi ?
    .nothing-so = Vérifiez le micro. Sous { -windows } : Démarrer, Paramètres, Système, Son, Entrée.
    .slow = La première dictée est lente ?
    .slow-so = Le modèle se charge d’abord.
    .safe = Un mot de passe est-il à l’abri ?
    .safe-so = Si { -app } voit que c’en est un, rien n’est gardé ni envoyé au cloud. Un petit nuage sur la barre pendant que vous parlez ? Il ne l’a pas vu : cliquez sur { $app-voice-cancel }, et rien ne part.
    .off = Comment désactiver cette touche ?
    .off-so = Faites comme dans « <a name="off">{ mouse-off.name }</a> », mais à la ligne <b>{ $app-module-voice }</b>.

## En cas de problème. Comment l’application dit ce qui s’est passé, avec une de ses lignes de près.
wrong-how =
    .name = Il vous le dit lui-même
    .seen = Un petit texte au-dessus du clavier, à propos d’un outil qui s’est arrêté, avec les boutons { $app-button-retry } et { $app-button-ok }.
    .line = En cas de problème, un petit texte vient au-dessus du clavier. Vous pouvez continuer à écrire, et le lire quand vous voulez.
    .retry = { $app-button-retry } : l’outil arrêté repart. Tous les autres continuent.
    .ok = { $app-button-ok } : le texte s’en va. Si d’autres attendent derrière, le suivant vient.
    .mends = { -app } répare lui-même ses paramètres, et vous le dit.

## En cas de problème. La liste, selon ce qu’on voit.
wrong-list =
    .name = Que voyez-vous ?
    .tool = S’agit-il d’un seul outil, comme <a name="tool">{ voice.name }</a> ? Son chapitre dans ce livre finit par des questions et leurs réponses.

## En cas de problème. On ne voit pas le clavier.
wrong-gone =
    .name = Le clavier a disparu
    .bubble = Une bulle ronde attend dans un coin
    .bubble-how = Cliquez dessus : le clavier revient.
    .none = Je ne vois rien du tout
    .none-how = Cliquez sur son icône à côté de l’heure, puis sur <b>{ $app-tray-show }</b>, ou ouvrez-le depuis le menu Démarrer : « <a name="away">{ start-away.name }</a> ».
    .under = Il est sous le menu Démarrer
    .under-how = Il lui faut les pleins pouvoirs : « <a name="powers">{ start-powers.name }</a> ».
    .block = Son bloc de droite manque
    .block-how = Il est peut-être masqué : « <a name="parts">{ look-parts.name }</a> ».
    .place = Il me gêne, ou il est trop petit
    .place-how = « <a name="move">{ start-move.name }</a> », « <a name="size">{ look-size.name }</a> ».
    .start = Il ne vient pas au démarrage de l’ordinateur
    .start-how = « <a name="auto">{ start-auto.name }</a> ».

## En cas de problème. La leçon : les touches n’écrivent rien.
wrong-nothing =
    .name = Les clics n’écrivent rien
    .what = Les touches bougent, mais aucune lettre ne vient.
    .one = Cliquez là où le texte doit aller : un trait fin y clignote.
    .two = Cliquez sur une lettre : elle apparaît à ce trait.
    .three = Toujours rien ? Ouvrez le Bloc-notes depuis le menu Démarrer, et essayez là.
    .four = S’il écrit là, l’autre programme est en cause.
    .admin-name = Un programme en administrateur ?
    .admin = Il n’accepte les lettres qu’avec les <a name="powers">pleins pouvoirs</a>.
    .game-name = Un jeu, un téléphone à l’écran ?
    .game = Un tel programme veut parfois <a name="deaf">de vraies touches</a>.

## En cas de problème. De fausses lettres, et une touche grise.
wrong-letters =
    .name = Fausses lettres, touche grise
    .seen = Une touche grise avec le pointeur dessus, et une petite étiquette qui dit pourquoi elle est grise.
    .grey = Une touche grise est désactivée, ou n’a rien à faire. Avec le pointeur dessus, elle dit pourquoi.
    .on = L’activer
    .on-how = « <a name="off">{ look-off.name }</a> ».
    .other = Les lettres d’une autre langue
    .other-how = La longue touche dit la langue : « <a name="language">{ type-language.name }</a> ».
    .capitals = Seulement des majuscules
    .capitals-how = { $app-label-shift } ou { $app-label-caps } est allumée : cliquez dessus.
    .twice = Une lettre vient deux fois
    .twice-how = « <a name="hold">{ type-hold.name }</a> » : votre clic a duré.

## En cas de problème. Les touches de la souris, le pavé et le son.
wrong-mouse =
    .name = La souris ou le son
    .menu = Chaque long clic ouvre un menu
    .menu-how = { $app-label-rclick } est allumée. Cliquez dessus : elle s’éteint.
    .stuck = Quelque chose colle au pointeur
    .stuck-how = Vous l’avez pris avec { $app-label-grab }. Cliquez là où il doit aller.
    .pad = Le pavé rond ne fait rien bouger
    .pad-how = Posez d’abord le pointeur sur la page : « <a name="read">{ scroll-read.name }</a> ».
    .silent = Les touches ne font aucun son
    .silent-how = « <a name="sounds">{ look-sounds.name }</a> ». Le son de l’ordinateur compte aussi.
    .slow = L’image est lente ou abîmée
    .slow-how = { -app } peut dessiner <a name="slow">sans la carte graphique</a>.

## En cas de problème. Les rares lignes au-dessus du clavier qui demandent quelque chose.
wrong-banners =
    .name = Un texte au‑dessus du clavier
    .stopped = Un outil s’est arrêté après une erreur
    .stopped-how = Cliquez sur <b>{ $app-button-retry }</b>. S’il s’arrête encore : « <a name="still">{ wrong-still.name }</a> ».
    .keys = Des touches ne sont pas arrivées
    .keys-how = Relisez votre texte, et ajoutez ce qui manque.
    .simple = { -app } fonctionne de la manière simple
    .simple-how = Pas un défaut : « <a name="powers">{ start-powers.name }</a> ».
    .news = Il parle de nouvelles versions
    .news-how = « <a name="update">{ start-update.name }</a> ».
    .backup = Il parle d’une sauvegarde
    .backup-how = « <a name="safe">{ fill-safe.name }</a> », ou changez son mot de passe.
    .saved = Les paramètres ne sont pas enregistrés
    .saved-how = <a name="still">Quittez { -app }</a>, attendez un peu, rouvrez-le.

## En cas de problème. La leçon : quitter et relancer.
wrong-still =
    .name = Il ne répond plus
    .what = Quittez-le et rouvrez-le : ses données restent.
    .one = Cliquez sur son icône X à côté de l’heure.
    .two = Cliquez sur { $app-tray-quit }, en bas du menu.
    .three = Rouvrez-le depuis le menu Démarrer.
    .menu = Le menu de l’icône, avec le pointeur sur { $app-tray-quit }.
    .hang-name = Aucun menu, ou il reste après { $app-tray-quit } ?
    .hang = Rouvrez-le quand même et attendez un peu : un nouveau le remplace.
    .none-name = Pas d’icône ?
    .none = <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-system }</b>, <b>{ $app-set-system-quit }</b>.
    .stuck-name = Toujours pareil ?
    .stuck = Réessayez après une minute. Si rien ne change, redémarrez l’ordinateur : Démarrer, marche/arrêt, « Redémarrer ».

## En cas de problème. La leçon : écrire sans lui, et le réinstaller.
wrong-open =
    .name = Il ne s’ouvre pas du tout
    .what = { -windows } a son propre clavier à l’écran. Écrivez avec lui en attendant.
    .one = Redémarrez l’ordinateur, puis rouvrez { -app }.
    .two = Toujours rien ? Ouvrez les paramètres de { -windows } depuis le menu Démarrer.
    .three = Cliquez sur « Accessibilité » à gauche, puis sur « Clavier ». Il est plus bas : cliquez vers le bas de la fine barre, au bord de la fenêtre.
    .four = Activez « Clavier visuel » : il s’affiche aussitôt.
    .five = <a name="download">Téléchargez</a> { -app } de nouveau, et installez-le. Ce que vous avez enregistré reste, vos paramètres aussi.
    .lock-name = Sur l’écran de connexion,
    .lock = { -app } ne marche pas. Cliquez sur le bouton d’accessibilité, en bas à droite, puis sur le clavier visuel.

## En cas de problème. Ce que peuvent dire le navigateur, Windows et l’installateur.
wrong-installer =
    .name = L’installation s’arrête
    .edge = Le navigateur retient le fichier
    .edge-how = Dans Edge : les trois points à côté du fichier, puis « Conserver ». S’il redemande, affichez la suite et conservez-le quand même.
    .blue = { -windows } affiche un avertissement bleu
    .blue-how = Cliquez sur « Informations complémentaires », puis « Exécuter quand même ». Absent ? Voir « <a name="download">{ start-download.name }</a> ».
    .close = Il demande de fermer { -app }
    .close-how = Cliquez sur le bouton qui le ferme.
    .virus = Il parle d’un antivirus
    .virus-how = Relancez-le plus tard. Encore bloqué ? Autorisez-le dans les blocages de l’antivirus.
    .other = Il dit autre chose
    .other-how = Redémarrez l’ordinateur et relancez-le. Si cela n’aide pas, <a name="download">téléchargez-le</a> de nouveau.

## En cas de problème. La leçon : prévenir l’auteur.
wrong-tell =
    .name = Prévenir son auteur
    .what = Cela se fait sur GitHub, en anglais.
    .one = Ouvrez <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-system }</b>, <b>{ $app-set-system-about }</b>.
    .two = Notez votre version, en haut.
    .three = Cliquez sur { $app-set-system-problems }.
    .four = Pas dans la liste ? Connectez-vous (compte gratuit), puis « New issue », « Bug report » : dites ce que vous avez fait et ce qui arrive.
    .row = La ligne { $app-set-system-problems }, avec le pointeur sur son bouton.
    .careful = Tout le monde vous lit : pas de mot de passe, rien de privé.
    .safe-name = Un problème de sécurité ?
    .safe = Après « New issue », prenez « Report a security problem privately » : cette page dit comment.

## En cas de problème. Ce qui marche et ce qui ne marche pas.
wrong-works =
    .hands = Écrire dans une demande de mot de passe sur tout l’écran
    .hands-how = Seul le <a name="own">clavier de { -windows }</a> le peut : refusez la fenêtre, ouvrez-le (étapes 2 à 4), recommencez.
    .power = Garder mes affaires si l’ordinateur s’éteint
    .power-how = Ce que { -app } a enregistré reste entier. Votre texte dépend de son programme.
    .older = Revenir à une version plus ancienne
    .older-how = Enlevez d’abord la récente. L’ancienne peut ignorer certains réglages.
    .more = En savoir plus sur une erreur
    .more-how = { -app } tient un petit journal des erreurs, dans le dossier « logs », <a name="where">près de vos paramètres</a>.
    .help = Avoir de l’aide par téléphone ou par courriel
    .help-how = Il n’y a que la page sur GitHub.

## En cas de problème. Des questions, chacune avec sa réponse.
wrong-asks =
    .deleted = Le clavier a disparu. L’ai-je supprimé ?
    .deleted-so = Non. − et × le rangent seulement.
    .lose = Est-ce que je perds quelque chose en quittant ?
    .lose-so = Non. Copies, mots appris et éléments enregistrés sont de nouveau là.
    .report = Prévient-il son auteur quand quelque chose casse ?
    .report-so = Non, il n’envoie rien. Vous seul pouvez <a name="tell">le dire</a>.
    .diary = Ce que j’écris est-il dans le journal des erreurs ?
    .diary-so = Non, ni ce que vous copiez, ni vos mots de passe.
    .who = Qui me répond ?
    .who-so = La seule personne qui crée { -app }, sur la page de GitHub.

## À propos et vie privée. Comment l’application garde les choses pour elle.
about-how =
    .name = Comment ça marche
    .own = { -app } est un programme sur votre ordinateur, pas un service. Pas besoin de compte, et personne ne compte ce que vous faites.
    .folder = Ce qu’il garde pour vous est dans un seul dossier de votre compte. Copies, éléments enregistrés, mots appris et textes dictés y sont verrouillés ; les images et les vidéos, non.
    .net = Le clavier lui-même ne peut pas aller sur Internet. Un petit programme à côté le peut, mais seulement après votre oui ou votre clic.

## À propos et vie privée. Le chemin vers chaque leçon.
about-list =
    .name = Que voulez-vous savoir ?

## À propos et vie privée. La leçon : la page À propos des paramètres.
about-page =
    .name = Voir la version
    .what = Une page des paramètres dit qui a fait { -app }, et quelle version vous avez.
    .one = Ouvrez <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-system }</b>, puis { $app-set-system-about }, tout en bas.
    .two = Votre version est en haut. Pour <a name="update">une plus récente</a>, cliquez sur <b>{ $app-set-system-look-now }</b>.
    .three = { $app-set-system-maker } et { $app-set-system-website }, juste en dessous, ouvrent une page dans votre navigateur.
    .seen = Le haut de la page { $app-set-system-about } : l’icône, la version et { $app-set-system-look-now }, puis les lignes { $app-set-system-look } et { $app-set-system-maker }.

## À propos et vie privée. Tout ce que l’application envoie elle-même sur Internet, et après quel oui.
about-yes =
    .name = Ce qui sort de l’ordinateur
    .news = Voir s’il y a une nouvelle version
    .news-how = Après votre oui, aussitôt puis environ chaque semaine, ou au clic sur { $app-set-system-look-now }. GitHub voit votre adresse Internet.
    .model = Un modèle pour la dictée
    .model-how = Quand vous cliquez pour le télécharger. Hugging Face voit votre adresse Internet et le modèle choisi.
    .voice = Votre voix
    .voice-how = Seulement vers un service cloud que vous avez activé, à la fin d’une dictée, avec la langue et votre clé. Comparer ses modèles envoie aussi votre voix ; tester la clé n’envoie aucun son.
    .translate = Un texte à traduire
    .translate-how = Quand vous cliquez sur { $app-sel-translate }, il va chez Google, dans votre navigateur. La première fois, { -app } demande.

## À propos et vie privée. Ce qui part par le navigateur, par Windows ou par le programme d’un cloud.
about-click =
    .name = Ce qui peut encore en sortir
    .pages = Les pages web
    .pages-how = Votre clic les ouvre dans votre navigateur. Leur adresse ne dit rien de vous.
    .snip = Ce que vous copiez
    .snip-how = Si { -windows } partage son presse-papiers avec vos autres appareils, ou un bureau à distance avec un autre ordinateur, ils le reçoivent aussi.
    .cloud = Ce que vous mettez dans le dossier d’un cloud
    .cloud-how = Son programme l’envoie : une image, la sauvegarde verrouillée, ou toutes les données d’un { -app } sans installation.
    .else = Et le reste ?
    .else-how = Rien : ni mesure de ce que vous faites, ni rapport d’erreurs.

## À propos et vie privée. Comment tout garder sur l’ordinateur.
about-none =
    .name = Ne rien laisser sortir
    .news = Les nouvelles versions
    .news-how = Répondez { $app-button-no } au premier démarrage, ou désactivez-les dans <b>{ $app-set-system-about }</b>.
    .voice = La dictée
    .voice-how = Prenez un modèle sur votre ordinateur. Seul son téléchargement demande Internet, une fois.
    .translate = La traduction
    .translate-how = Enlevez la touche : « <a name="fewer">{ selected-fewer.name }</a> ».
    .backup = La sauvegarde
    .backup-how = Choisissez une clé USB : « <a name="safe">{ fill-safe.name }</a> ».
    .clip = Ce que vous copiez
    .clip-how = Laissez le partage désactivé dans les paramètres de { -windows } : « Système », puis « Presse-papiers ».

## À propos et vie privée. Où tout est gardé.
about-where =
    .name = Où sont vos affaires
    .way = Presque tout est dans un seul dossier. Les sauvegardes et les modèles de dictée sont là où vous les avez mis.
    .click = Dans <a name="open">{ $app-label-settings }</a>, <b>{ $app-set-section-system }</b>, cliquez sur { $app-set-system-settings-folder }.
    .rows = Les lignes { $app-set-system-settings-folder } et { $app-set-system-quit }, avec le pointeur sur la première.
    .locked = Verrouillé
    .locked-how = Copies, mots appris, { fill.name }, textes dictés : pour votre compte seul, sur cet ordinateur.
    .open = Lisible
    .open-how = Paramètres, images, vidéos, et le journal des erreurs, sans rien de ce que vous écrivez.

## À propos et vie privée. Comment supprimer chaque chose.
about-delete =
    .name = Supprimer vos affaires
    .copies = Ce que vous avez copié
    .copies-how = « <a name="copies">{ copies-delete.name }</a> ».
    .words = Les mots appris
    .words-how = « <a name="words">{ words-empty.name }</a> ».
    .fill = Les éléments enregistrés
    .fill-how = « <a name="fill">{ fill-change.name }</a> ».
    .voice = Les textes dictés
    .voice-how = « <a name="voice">{ voice-history.name }</a> ».
    .files = Les images et les vidéos
    .files-how = Supprimez-les dans leur dossier, comme tout fichier.
    .all = Tout à la fois
    .all-how = <a name="remove">Enlevez { -app }</a>, et dites que vos données peuvent partir.

## À propos et vie privée. La leçon : avant de donner l’ordinateur.
about-give =
    .name = Donner l’ordinateur
    .what = Emportez vos affaires, et n’en laissez aucune.
    .one = <a name="safe">Faites une sauvegarde</a> de { fill.name }, sur une clé USB.
    .two = Copiez les images et les vidéos à garder.
    .three = Les <a name="models">modèles de dictée</a> et les vieilles sauvegardes sont ailleurs : supprimez-les aussi, puis videz la corbeille.
    .four = <a name="remove">Enlevez { -app }</a>, et dites que vos données peuvent partir.
    .new-name = Sur votre nouvel ordinateur,
    .new = « <a name="bring">{ fill-bring.name }</a> » ramène les éléments enregistrés. Les copies, les mots appris et les paramètres ne déménagent pas.
    .careful = Les affaires des autres restent. Avant l’étape 4, chacun quitte { -app } dans son compte et vide le dossier de « <a name="where">{ about-where.name }</a> », puis la corbeille.

## À propos et vie privée. Ce que permet le contrat.
about-may =
    .name = Ce qui vous est permis
    .use = L’utiliser chez vous, à l’école, au travail
    .use-how = Sur autant d’ordinateurs que vous voulez, sans payer.
    .give = Le donner à d’autres
    .give-how = Le fichier tel que reçu, sans argent.
    .read = Voir comment il est fait
    .read-how = Chacun peut vérifier son code sur GitHub.
    .sell = Le vendre ou le louer
    .sell-how = Personne ne peut en tirer d’argent.
    .change = Le modifier, ou copier son code
    .change-how = Ce que son auteur a créé reste à lui ; les éléments d’autres ont leurs propres licences.
    .sure = Avoir une garantie
    .sure-how = Vous le recevez tel quel. L’accord que montre l’installateur dit tout cela en entier.

## À propos et vie privée. Les travaux sur lesquels l’application s’appuie.
about-thanks =
    .name = L’auteur, et merci
    .maker = { $maker } crée { -app }, grâce au travail de beaucoup d’autres. Merci !
    .build = Ses fenêtres et son code
    .build-how = Qt et Rust
    .signs = Les signes de ses touches
    .signs-how = Lucide
    .letters = Ses lettres, et les mots qu’il propose
    .letters-how = IBM Plex, Rubik, Noto ; wordfreq, Wikipédia, Tatoeba
    .ear = La dictée sur votre ordinateur
    .ear-how = transcribe-cpp, ggml et Silero
    .all = Tous les autres
    .all-how = Sur la page <b>{ $app-set-system-about }</b>, la flèche de droite sous les lignes mène à <b>{ $app-set-system-parts }</b> et { $app-set-system-licence }.

## À propos et vie privée. Ce qui marche et ce qui ne marche pas.
about-works =
    .net = Travailler sans Internet
    .net-how = Seul ce que dit « <a name="yes">{ about-yes.name }</a> » en a besoin.
    .people = Séparer mes affaires de celles des autres
    .people-how = Chaque compte de l’ordinateur a les siennes.
    .one = Partager un seul compte
    .one-how = Tous voient ce qui est enregistré. N’y gardez pas de mots de passe.
    .stolen = Les protéger dans un portable volé
    .stolen-how = Ce qui est verrouillé le reste, si votre compte { -windows } a un mot de passe.
    .near = Les cacher à qui est devant mon ordinateur ouvert
    .near-how = Verrouillez-le en partant : { $app-shortcut-lock-pc }.

## À propos et vie privée. Des questions, chacune avec sa réponse.
about-asks =
    .who = Qui sait que j’utilise { -app } ?
    .who-so = GitHub, et si vous vous en servez, Hugging Face ou un service cloud : ils voient votre adresse Internet et le nom { -app }. Le service cloud sait aussi à qui est la clé.
    .mic = Est-ce qu’il écoute tout le temps ?
    .mic-so = Non. Le micro ne s’ouvre qu’après votre clic, pour dicter ou pour une vidéo.
    .smart = Une intelligence artificielle me lit-elle ?
    .smart-so = Non. Les mots proposés viennent de listes sur votre ordinateur. Seule la dictée en utilise une.
    .button = Y a-t-il un bouton qui supprime tout ?
    .button-so = Non. Seule la désinstallation le fait, si vous le voulez.
    .code = Pourquoi son code est-il à lire, pas à prendre ?
    .code-so = Pour que chacun puisse vérifier ce qu’il fait.

## Systèmes. La liste, avec ce qui est partout pareil.
systems-list =
    .name = Qu’est-ce qui change ?
    .same = Ce livre montre { -windows } 11. Sous { -linux }, vous trouvez les mêmes touches, les mêmes panneaux et presque les mêmes paramètres. Ce chapitre dit ce qui change.

## Systèmes. Sur quel ordinateur il marche, et à quel point c’est sûr.
systems-which =
    .name = Marche-t-il sur mon ordinateur ?
    .windows = { -windows } 11
    .windows-how = Tout ce qui est dans ce livre, avec un processeur Intel ou AMD.
    .ten = { -windows } 10
    .ten-how = Personne ne l’a essayé.
    .linux = { -linux } depuis 2022, en général
    .linux-how = Ubuntu 22.04, Debian 12, Fedora 43, Arch à jour, ou plus récent, avec un processeur Intel ou AMD.
    .tried = { -linux } est-il bien essayé ?
    .tried-how = À la main sur Ubuntu, avec GNOME et avec KDE, les deux bureaux les plus connus, et seulement dans des ordinateurs virtuels.
    .mac = Mac
    .mac-how = Pas encore, et il n’y a pas de date.

## Systèmes. La leçon : le premier démarrage sous Linux, avec ses questions.
systems-first =
    .name = Démarrer sous { -linux }
    .what = Près du livre, cliquez sur la touche { -linux }, puis sur « { get.deb } » ou « { get.copy } ».
    .above = Dans « <a name="download">{ start-download.name }</a> », cliquez sur « { get.deb } », ou copiez la commande.
    .one = Ouvrez le menu des programmes, et cliquez sur { -app }.
    .two = Le bureau demande si { -app } peut écrire pour vous ? Dites oui, et laissez-le s’en souvenir.
    .three = Cliquez dans un texte, puis sur quelques lettres : elles apparaissent.
    .four = Cliquez sur { $app-label-rclick }. Si { -linux } demande votre mot de passe, donnez-le, et recliquez.
    .none-name = Aucune lettre ne vient ?
    .none = Cliquez sur une touche : la question revient.
    .hands-name = Pas de vrai clavier ?
    .hands = { -app } ne peut pas écrire dans cette fenêtre. Avant l’étape 4, activez le clavier de GNOME, dans ses réglages d’accessibilité.

## Systèmes. Ce que Linux n’a pas.
systems-less =
    .name = Ce que { -linux } n’a pas
    .video = Les vidéos de l’écran
    .video-how = { -app } ne peut pas y en enregistrer.
    .gnome = Les images de l’écran sur GNOME
    .gnome-how = GNOME, le bureau courant d’Ubuntu, ne laisse pas { -app } en prendre. Prenez son propre outil : le menu en haut à droite de l’écran, puis l’appareil photo.
    .window = L’image d’une seule fenêtre
    .window-how = Sur la plupart des bureaux récents, prenez une partie de l’écran. Le bureau demande une fois si { -app } le peut : dites oui.
    .pad = { $app-label-rclick } et { $app-label-grab } au pavé tactile
    .pad-how = Un pavé tactile ou un stylet seul ne suffit pas : prenez une souris.
    .card = La dictée avec la carte graphique
    .card-how = Le processeur travaille seul : c’est plus lent.

## Systèmes. Les touches qui agissent autrement.
systems-keys =
    .name = Des touches qui font autrement
    .letters = Une lettre que votre clavier n’a pas
    .letters-how = Sur la plupart des bureaux récents, un mot comme « cœur » ne vient pas. Une ligne dit pourquoi.
    .both = { $app-fill-both }, dans { fill.name }
    .both-how = Il peut s’arrêter après l’identifiant. Cliquez dans la case suivante, puis sur { $app-fill-password }.
    .beside = Les touches à côté du texte sélectionné
    .beside-how = Elles sont souvent juste au-dessus du clavier. { $app-sel-paste } ne vient que si <b>{ $app-label-rclick }</b> marche.
    .pad = Le pavé de défilement
    .pad-how = Il ne sait pas où finit une page : il continue jusqu’à votre arrêt, ou { $set-scroll-limit_s }.
    .switch = { $app-shortcut-switch-app }
    .switch-how = Elle va tout droit au dernier programme utilisé.

## Systèmes. Le bureau, une nouvelle version, et ses affaires.
systems-desktop =
    .name = Le bureau et vos affaires
    .icon = L’icône à côté de l’heure
    .icon-how = Sur GNOME, il faut parfois deux clics. Pas d’icône ? Ouvrez { -app } depuis le menu des programmes.
    .all = GNOME montre les fenêtres, sans clavier
    .all-how = Cliquez à côté d’elles : il revient.
    .menu = Un menu du clic droit est ouvert sur GNOME
    .menu-how = Aucune touche de { -app } ne répond tant qu’il est là. Cliquez à côté.
    .news = Une nouvelle version est installée
    .news-how = L’ancienne continue tant que vous ne la quittez pas.
    .stay = Vous avez enlevé { -app }
    .stay-how = Vos affaires restent dans le dossier de « <a name="where">{ about-where.name }</a> ». Ouvrez-le avant d’enlever { -app }, et supprimez-le après.

## Systèmes. Des questions, chacune avec sa réponse.
systems-asks =
    .which = Quel { -linux } est le choix le plus sûr ?
    .which-so = Ubuntu, avec GNOME ou KDE. Sur Debian, Fedora et Arch, un programme a vérifié que le clavier démarre, mais personne n’a écrit avec.
    .secret = { -app } voit-il le mot de passe de mon compte ?
    .secret-so = Non. { -linux } le demande, une fois, car { $app-label-rclick } et { $app-label-grab } lisent la souris.
    .safe = Mes affaires y sont-elles aussi protégées ?
    .safe-so = Oui, si vous ouvrez votre session avec un mot de passe. Si elle s’ouvre toute seule, qui prend le disque pourrait les lire.
    .move = Mes éléments enregistrés passent-ils de { -windows } à { -linux } ?
    .move-so = Ils devraient, avec une sauvegarde : « <a name="bring">{ fill-bring.name }</a> ». Personne ne l’a encore essayé à la main.

## Les lettres sur la touche de la langue, le nom des touches autour du livre et le mot écrit sur trois d’entre elles, puis
## la note qui dit comment tourner les pages, pour un livre ouvert et pour une page seule.
cap = FR
desk =
    .open = Ouvrir le livre
    .back = Page précédente
    .next = Page suivante
    .return = Retour à la page
    .windows = { -windows }
    .linux = { -linux }
    .lamp = Lampe du soir
    .lamp-word = Lampe
    .sound = Sons du papier et des touches
    .sound-word = Son
    .plain = Chercher et lire tout le livre sur une seule page
    .plain-word = Chercher
    .turn = Pour tourner les pages, cliquez sur la moitié droite ou gauche du livre.
    .turn-alone = Pour tourner les pages, cliquez sur la moitié droite ou gauche de la page.
    .book = Revenir au livre

## La page de lecture derrière la touche « Chercher » : sa barre, le champ, ce qu’il a trouvé, et le chemin d’une fiche vers le livre.
read =
    .contents = Sommaire
    .find = Chercher dans le livre
    .empty = Vider le champ
    .count = Pages trouvées :
    .none = Rien trouvé : essayez un autre mot.
    .here = Ouvrir dans le livre

## Les fiches des deux grandes touches, qui apportent le programme, et la même chose sur la page de lecture.
get =
    .installer = Télécharger l’installateur
    .portable = Télécharger le dossier ZIP
    .portable-for = Sans rien installer
    .deb = Télécharger pour Ubuntu et Debian
    .own = Pour cet ordinateur
    .phone = Ces fichiers sont pour un ordinateur, pas pour un téléphone ni une tablette.
    .need = Pour { -windows } 11, avec un processeur Intel ou AMD.
    .from = Prenez-le seulement ici ou sur <a name="github">notre page GitHub</a>.
    .warns = { -windows } peut afficher un avertissement bleu : cliquez sur « Informations complémentaires », puis sur « Exécuter quand même ». Voir « <a name="download">{ start-download.name }</a> ».
    .open = Ouvrez le fichier, puis cliquez sur « Installer ». Si aucune fenêtre ne vient, prenez plutôt la commande.
    .accept = En l’installant ou en l’utilisant, vous acceptez le <a name="agreement">contrat d’utilisation</a>.
    .need-linux = Pour la plupart des systèmes { -linux } depuis 2022, avec un processeur Intel ou AMD.
    .other = Pour les autres, comme Fedora : copiez cette commande, collez-la dans le programme « Terminal », et appuyez sur Entrée.
    .then = Lisez ensuite « <a name="first">{ systems-first.name }</a> ».
    .copy = Copier
    .copied = Copié
    .copy-winget = Copier la commande pour winget
    .refused = Le navigateur ne l’a pas permis.
    .whole = Montrer toute la commande, pour la sélectionner
    .mark = Un clic sélectionne toute la commande.
    .winget = Ou copiez cette commande pour winget. Une nouvelle version y arrive quelques jours après ce site.
    .support = Nous soutenir
    .close = Ranger la fiche

## La fin du texte simple : ce que disent les auteurs des lettres et des signes, en anglais seulement.
notices =
    .name = Licences des lettres et des signes
    .what = D’autres ont créé les lettres et les signes de ce livre. Les textes ci-dessous sont les leurs, en anglais, et doivent les accompagner.
