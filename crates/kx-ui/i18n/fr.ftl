### Textes français (ADR-0017), avec les termes de Windows ; une clé absente vient de l’anglais.
### Une espace insécable précède les deux-points, le point-virgule, le point d’exclamation et le point d’interrogation.

## Le nom du produit, écrit une fois et repris par les textes ci-dessous.
-app = KeyXtend

## Touches nommées, par identifiant de board.toml, la touche Page suivante des raccourcis et la page que les lecteurs d’écran annoncent après elle ($page sur $pages), puis .empty pour une touche qui ne tape rien : le nom des info-bulles et des lecteurs d’écran.
## Un nom finissant par -windows, -macos ou -linux est propre à ce système et passe avant le nom simple (ADR-0065).
key =
    .esc = Échap
    .bksp = Retour arrière
    .tab = Tabulation
    .del = Supprimer
    .caps = Verrouillage des majuscules
    .enter = Entrée
    .shift = Maj
    .rshift = Maj droite
    .up = Flèche haut
    .menu = Touche Menu
    .ctrl = Ctrl
    .ctrl-macos = Contrôle
    .win-windows = Touche Windows
    .win-macos = Commande
    .win-linux = Touche Super
    .alt = Alt
    .alt-macos = Option
    .lang = Langue
    .space = Espace
    .altgr = Alt Gr
    .left = Flèche gauche
    .down = Flèche bas
    .right = Flèche droite
    .rclick = Clic droit par appui long
    .grab = Saisir : glisser-déposer, sélectionner du texte
    .shortcuts = Raccourcis
    .mic = Dictée
    .clip = Historique du Presse-papiers
    .snip = Capture d’écran
    .fill = Remplissage rapide
    .settings = Paramètres
    .power = Marche/Arrêt
    .dpad = Pavé de défilement
    .layer-next = Page suivante
    .layer-page = Page { $page } sur { $pages }
    .empty = Touche vide

## Le mot court sur une touche sans icône, comme sur les claviers français ; celui d’un système finit par son nom.
label =
    .esc = Échap
    .esc-macos = esc
    .bksp = Retour arrière
    .tab = Tab
    .del = Suppr
    .caps = Verr. Maj
    .enter = Entrée
    .shift = Maj
    .rshift = Maj
    .up = Haut
    .menu = Menu
    .ctrl = Ctrl
    .ctrl-macos = ctrl
    .win-windows = Win
    .win-macos = cmd
    .win-linux = Super
    .alt = Alt
    .alt-macos = alt
    .altgr = Alt Gr
    .altgr-macos = AltGr
    .left = Gauche
    .down = Bas
    .right = Droite
    .rclick = Clic droit
    .grab = Saisir
    .shortcuts = Raccourcis
    .mic = Dictée
    .clip = Presse-papiers
    .snip = Capture
    .fill = Remplir
    .settings = Paramètres
    .power = Marche/Arrêt

## Ce qu’une touche dit après son nom. .keys est l’info-bulle d’un raccourci, son $name puis les $keys qu’il envoie.
tip =
    .keys = { $name } ({ $keys })
    .later = Disponible dans une version ultérieure
    .one-lang = Une seule langue de clavier est installée
    .mouse-off = L’aide à la souris est désactivée
    .scroll-off = Le pavé de défilement est désactivé
    .no-shortcuts = Aucun raccourci n’est choisi
    .power-off = La touche Marche/Arrêt est désactivée
    .fill-off = Le remplissage rapide est désactivé
    .voice-off = La dictée est désactivée
    .snip-off = La capture d’écran est désactivée
    .rclick = Maintenez l’appui sans bouger pour faire un clic droit ; les clics brefs restent normaux
    .grab = Appuyez pour saisir, déplacez, puis cliquez pour déposer

## Le nom des raccourcis pour les info-bulles et les lecteurs d’écran, par identifiant.
shortcut =
    .copy = Copier
    .paste = Coller
    .cut = Couper
    .copy-term = Copier (terminal)
    .paste-term = Coller (terminal)
    .select-all = Sélectionner tout
    .undo = Annuler
    .redo = Rétablir
    .copy-all = Copier tout
    .cut-all = Couper tout
    .delete-all = Supprimer tout
    .find = Rechercher
    .save = Enregistrer
    .print = Imprimer
    .emoji = Emoji
    .switch-app = Basculer entre les applications
    .show-desktop = Afficher le Bureau
    .file-explorer = Explorateur de fichiers
    .lock-pc = Verrouiller le PC
    .task-manager = Gestionnaire des tâches
    .file-explorer-linux = Gestionnaire de fichiers
    .lock-pc-linux = Verrouiller l’écran
    .task-manager-linux = Moniteur système
    .file-explorer-macos = Finder
    .lock-pc-macos = Verrouiller l’écran
    .task-manager-macos = Moniteur d’activité
    .close-window = Fermer la fenêtre
    .new-tab = Nouvel onglet
    .close-tab = Fermer l’onglet
    .reopen-tab = Rouvrir l’onglet fermé
    .refresh = Actualiser
    .zoom-in = Zoom avant
    .zoom-out = Zoom arrière
    .f1 = F1
    .f2 = F2
    .f3 = F3
    .f4 = F4
    .f5 = F5
    .f6 = F6
    .f7 = F7
    .f8 = F8
    .f9 = F9
    .f10 = F10
    .f11 = F11
    .f12 = F12

## Les touches que nomme l’info-bulle d’un raccourci quand aucune étiquette ne le fait, comme sur les claviers. Lettres, chiffres et F1 à F24 s’écrivent tels quels.
keyname =
    .period = .
    .numplus = Num +
    .numminus = Num -
    .space = Espace
    .insert = Inser

## L’info-bulle d’un raccourci, ce qui relie les touches pressées ensemble, puis ce qui relie ses étapes.
combo =
    .join = +
    .then = {", "}

## Les signes arabes par leur nom, que disent les lecteurs d’écran ; .join relie ceux tapés ensemble.
mark =
    .fathatan = Tanwin fatha
    .dammatan = Tanwin damma
    .kasratan = Tanwin kasra
    .fatha = Fatha
    .damma = Damma
    .kasra = Kasra
    .shadda = Chadda
    .sukun = Soukoun
    .join = {" avec "}

## Boutons de la barre du haut, coin de redimensionnement et bulle, par identifiant [bar] d’icons.toml.
bar =
    .grip = Déplacer le clavier : cliquez, déplacez, cliquez
    .mode = Passer en mode sombre
    .mode_on = Passer en mode clair
    .smaller = Plus petit
    .bigger = Plus grand
    .minimise = Réduire en bulle
    .close = Masquer le clavier
    .corner = Redimensionner : cliquez, déplacez, cliquez
    .bubble = Afficher le clavier

## Les tailles prédéfinies de la barre du haut, dans l’ordre de [keyboard] presets : la lettre de chaque bouton, puis son nom.
size =
    .s = P
    .m = M
    .l = G
sizename =
    .s = Petit
    .m = Moyen
    .l = Grand

## L’info-bulle d’un bouton de taille : son nom, puis la taille qu’il donne ou la taille actuelle.
size-tip = { $name } · { $size }

## Les flèches du pavé directionnel et son bouton Arrêt, par identifiant [dpad] d’icons.toml.
dpad =
    .up = Défiler vers le haut
    .right = Défiler vers la droite
    .left = Défiler vers la gauche
    .down = Défiler vers le bas
    .stop = Arrêter le défilement

## La barre de suggestions : le nom d’une suggestion pour les lecteurs d’écran ($word est son texte), aussi en mode
## d’oubli. Puis les suggestions Autres adresses et Annuler, le nom de la barre vide et la note d’un champ de mot
## de passe.
chip =
    .name = Suggestion : { $word }
    .forget-name = Oublier : { $word }
    .more = Autres adresses e-mail
    .undo = Annuler
    .none = Aucune suggestion
    .locked = Mot de passe : ni suggéré ni retenu

## Le nom du menu des suggestions, tel que son bouton le dit et au fil d’une phrase.
-words-menu = Menu des suggestions
-words-menu-inline = menu des suggestions

## Le menu des suggestions : son bouton, ses lignes et leurs libellés courts, et le bouton Annuler qui quitte le
## mode d’oubli ou ferme la liste des adresses.
words =
    .menu = { -words-menu }
    .forget = Oublier un mot
    .forget-short = Oublier
    .cancel = Annuler
    .pause = Mettre l’apprentissage en pause
    .pause-short = Pause
    .resume = Reprendre l’apprentissage
    .resume-short = Reprendre
    .off = Désactiver les suggestions
    .off-short = Désactiver
    .on = Activer les suggestions
    .on-short = Activer

## Clair, sombre ou comme le système, par valeur de [ui] mode.
mode =
    .light = Clair
    .dark = Sombre
    .auto = Automatique

## Titres des fenêtres, que les lecteurs d’écran annoncent.
window =
    .keyboard = Clavier { -app }
    .bubble = Clavier { -app } (réduit)
    .notice = Notification de { -app }
    .menu = Menu de { -app }
    .list = Langues du clavier
    .tip = Info-bulle de { -app }
    .pointer = Aide au pointeur
    .outline = Contour de défilement
    .clip = Historique du Presse-papiers { -app }
    .fill = Remplissage rapide de { -app }
    .voice = Barre de dictée de { -app }
    .voice-panel = Réglages de la dictée de { -app }
    .snip-panel = Réglages de la capture d’écran de { -app }
    .snip-screen = Écran figé de { -app }
    .snip-bar = Barre de capture de { -app }
    .snip-hint = Conseil de capture de { -app }
    .snip-strip = Actions de la capture de { -app }
    .snip-count = Compte à rebours de { -app }
    .snip-record = Barre d’enregistrement de { -app }
    .snip-edge = Bord d’enregistrement de { -app }
    .snip-editor = Éditeur de capture de { -app }
    .snip-ask = Question de la capture de { -app }
    .shadow = Ombre d’une fenêtre de { -app }
    .settings = Paramètres de { -app }

## Ce que les lecteurs d’écran annoncent pour le voile qui termine un déplacement ou un redimensionnement.
catch = Cliquez pour terminer le déplacement ou le redimensionnement

## Le badge de mode près du pointeur : son mot pendant que Saisir maintient un appui, la vitesse du pavé de défilement,
## et ce qui sépare ses parties pour les lecteurs d’écran.
badge =
    .holding = Saisi
    .slow = lent
    .fast = rapide
    .join = {", "}

## Les lignes du menu de la zone de notification ; Dictée ouvre le panneau de la dictée, Capture d’écran celui de la capture et Paramètres sa fenêtre.
tray =
    .show = Afficher le clavier
    .voice = Dictée
    .quit = Quitter
    .snip = Capture d’écran
    .settings = Paramètres

## Boutons d’une notification.
button =
    .retry = Réessayer
    .ok = OK
    .yes = Oui
    .no = Non
    .check = Vérifier
    .later = Plus tard
    .quit = Quitter
    .open-page = Ouvrir la page
    .close = Fermer
    .got-it = J’ai compris
    .no-more = Ne plus afficher

## Le bandeau des notifications : combien d’autres attendent derrière celle qu’il montre.
## Les formes du pluriel se choisissent selon $form, qui est $more lu par les règles CLDR ; $more vaut au moins 1.
banner =
    .more = { $form ->
        [one] { $more } autre notification
       *[other] { $more } autres notifications
    }

## Listes paginées : les boutons de page, et le numéro de page entre eux.
page =
    .back = Page précédente
    .on = Page suivante
    .of = { $at } sur { $count }

## Notifications, par clé de kx-module-api. $module est un nom de module, $keys une liste de paramètres, $lang un nom de langue, $app le nom d’une autre application, $site le nom d’un site de traduction et $version les numéros d’une version.
notice =
    .settings-reset = Certains paramètres de « { $module } » n’étaient pas valides et ont repris leur valeur par défaut : { $keys }.
    .settings-restored = Le fichier de paramètres était endommagé ; sa dernière copie valide a été restaurée.
    .settings-defaults = Aucun fichier de paramètres n’était utilisable ; les paramètres par défaut sont utilisés.
    .settings-newer = Les paramètres de « { $module } » viennent d’une version plus récente. Ils sont conservés et les valeurs par défaut sont utilisées pour l’instant.
    .settings-unsaved = Impossible d’enregistrer les paramètres ; les modifications ne dureront que jusqu’à la fermeture du clavier.
    .settings-locked = Un autre programme utilise le fichier de paramètres. Les paramètres par défaut sont utilisés et rien n’est enregistré.
    .module-failed = La partie « { $module } » s’est arrêtée après une erreur. Tout le reste fonctionne toujours.
    .module-locked = La partie « { $module } » est arrêtée pour l’instant, car cet ordinateur n’a pas déverrouillé ses données enregistrées. Tout le reste fonctionne toujours.
    .keys-not-sent = Certaines touches ne sont pas parvenues à l’application au premier plan. Vérifiez le texte saisi.
    .word-no-key = Cette disposition de clavier n’a pas de touche pour une lettre de ce mot : il n’a pas été saisi.
    .lang-not-switched = L’application au premier plan n’a pas pu changer de langue.
    .mouse-hook-failed = L’aide à la souris n’a pas pu démarrer, car le système a refusé qu’elle surveille la souris. Appuyez de nouveau sur la touche.
    .mouse-hook-setup = L’aide à la souris demande un réglage unique du système. Saisissez le mot de passe de session de cet ordinateur dans la fenêtre qui s’est ouverte, puis appuyez de nouveau sur la touche.
    .mouse-none = L’aide à la souris n’a trouvé aucune souris, et un pavé tactile seul ne suffit pas. Connectez une souris, puis appuyez de nouveau sur la touche.
    .mouse-reset = L’aide à la souris a rencontré une erreur ; ses modes ont donc été désactivés. Appuyez sur une touche de mode pour la relancer.
    .mouse-stopped = L’aide à la souris s’est arrêtée après une erreur. Redémarrez { -app } pour l’utiliser de nouveau.
    .scroll-point = Pointez sur ce que vous voulez faire défiler, puis appuyez sur une flèche.
    .scroll-none = Rien à faire défiler ici.
    .scroll-end = Déjà à la fin.
    .scroll-failed = Le pavé de défilement a rencontré une erreur. Appuyez sur une flèche pour réessayer.
    .scroll-stopped = Le pavé de défilement s’est arrêté après une erreur. Redémarrez { -app } pour l’utiliser de nouveau.
    .power-failed = La fenêtre Marche/Arrêt du système n’a pas pu s’ouvrir.
    .power-stopped = La touche Marche/Arrêt s’est arrêtée après une erreur. Redémarrez { -app } pour l’utiliser de nouveau.
    .words-damaged = Le fichier des mots appris était endommagé : l’apprentissage repart de zéro.
    .words-missing = La liste de mots pour { $lang } est introuvable : les suggestions viennent seulement des mots que vous tapez.
    .words-locked = Les mots appris n’ont pas pu être déverrouillés : rien de ce qui est appris n’est enregistré cette fois.
    .clip-damaged = Une partie de l’historique du Presse-papiers était endommagée ; ces éléments ont été supprimés.
    .clip-locked = L’historique du Presse-papiers n’a pas pu être déverrouillé : les copies ne sont pas conservées cette fois.
    .voice-texts-damaged = Une partie de l’historique de la dictée était endommagée ; ces textes ont été supprimés.
    .voice-numbers-damaged = Une partie des mesures de la dictée était endommagée ; les tests de carte, comparaisons de modèles ou compteurs d’utilisation concernés repartent de zéro.
    .voice-locked = L’historique de la dictée n’a pas pu être ouvert : les textes ne sont pas conservés cette fois.
    .voice-unsaved = L’historique de la dictée n’a pas pu être enregistré. Un nouvel essai aura lieu au prochain changement.
    .hidden-run-windows = { -app } a été lancé depuis { $app }, où Windows cache ce que { -app } enregistre : rien n’est donc enregistré cette fois. Quittez { -app }, puis relancez-le depuis le menu Démarrer.
    .hidden-copy = Une copie cachée des données de { -app } se trouve dans le dossier de { $app }. Voulez-vous la supprimer définitivement ?
    .hidden-copy-failed = La copie cachée dans le dossier de { $app } n’a pas pu être supprimée. { -app } vous posera de nouveau la question la prochaine fois.
    .vault-damaged = Les éléments enregistrés dans le Remplissage rapide étaient endommagés ; ils ont été mis de côté. Vous pouvez les restaurer depuis votre sauvegarde.
    .vault-check = Vous souvenez-vous toujours du mot de passe de sauvegarde du Remplissage rapide ?
    .vault-offer = Protéger vos éléments du Remplissage rapide par une sauvegarde verrouillée ?
    .vault-backup-damaged = Les paramètres de sauvegarde du Remplissage rapide étaient endommagés ; configurez de nouveau la sauvegarde.
    .translate-ask = Traduire ouvre { $site } dans votre navigateur et lui envoie le texte sélectionné.
    .translate-failed = La page de traduction ne s’est pas ouverte.
    .news-ask = { -app } peut-il rechercher de nouvelles versions ? Une fois par semaine, ou plus tôt si le dernier essai a échoué, il lit un petit fichier sur sa page GitHub ; GitHub voit alors l’adresse IP de cet ordinateur, comme pour toute page web. Rien n’est téléchargé ni installé.
    .news-newer = { -app } { $version } est disponible. Vous le trouverez sur sa page de téléchargement.
    .news-newest = Vous avez la version la plus récente de { -app }.
    .news-unreached = { -app } n’a pas pu lire sa page et ne sait donc pas si une nouvelle version est disponible. Vérifiez la connexion Internet, puis réessayez.
    .news-page-failed = La page de téléchargement ne s’est pas ouverte dans votre navigateur.
    .scale-waits = L’échelle de l’affichage a changé, et { -app } n’adopte la nouvelle qu’à son démarrage : quittez { -app }, puis relancez-le depuis vos applications.
    .simple-installed-windows = { -app } fonctionne de la manière simple : il reste sous le menu Démarrer et ne peut rien saisir dans les applications lancées en tant qu’administrateur. Pour changer cela, relancez l’installation et choisissez « Oui, les pleins pouvoirs ».
    .simple-portable-windows = La version portable de { -app } reste sous le menu Démarrer et ne peut rien saisir dans les applications lancées en tant qu’administrateur. Pour changer cela, installez { -app } et choisissez « Oui, les pleins pouvoirs ».

## Le message du système quand { -app } ne peut pas démarrer ; aucune de nos fenêtres ne peut alors s’afficher.
start =
    .failed-windows = { -app } n’a pas pu démarrer. Pour écrire maintenant, activez le Clavier visuel de Windows : Paramètres, Accessibilité (Options d’ergonomie sous Windows 10), Clavier.

## Noms des modules, par identifiant ; un identifiant absent s’affiche tel quel.
module =
    .kernel = { -app }
    .clipboard = Historique du Presse-papiers
    .keyboard = Clavier
    .layouts = Dispositions de clavier
    .mouse = Aide à la souris
    .news = Recherche de nouvelles versions
    .power = Touche Marche/Arrêt
    .predict = Suggestions de mots
    .scroll = Pavé de défilement
    .selection = Aide à la sélection
    .snip = Capture d’écran
    .ui = Apparence
    .vault = Remplissage rapide
    .voice = Dictée

## Les présentations de la touche de langue, par valeur de [keyboard] lang_key.
langkey =
    .carousel = Carrousel
    .cycle = Cycle
    .list = Liste

## La barre d’espace : la langue, puis la disposition.
lang =
    .space = { $lang } · { $layout }

## Noms des thèmes, par identifiant de thème (tokens/themes/*.toml de kx-theme) : les noms de modèles restent, les mots courants sont traduits.
theme =
    .native = Natif adaptatif
    .et66 = ET66
    .dolch = Dolch moderne

## Listes : ce qui sépare deux éléments, la fin d’une liste qui en omet $more, et une liste qui n’en nomme aucun.
## Les formes du pluriel se choisissent selon $form, c’est-à-dire $more tel que le lisent les règles CLDR ; $more vaut au moins 1.
## Dans une phrase, list.and-join sépare les éléments d’une liste et list.and précède le dernier, selon les modèles de listes CLDR.
list =
    .join = {", "}
    .and-join = {", "}
    .and = {" et "}
    .more = { $list } et { $form ->
        [one] { $more } autre
       *[other] { $more } autres
    }
    .count = { $form ->
        [one] { $more } paramètre
       *[other] { $more } paramètres
    }
