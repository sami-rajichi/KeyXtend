### Noms et aides français des lignes de la fenêtre Paramètres (P13), section par section, chargés dans le même paquet
### que fr.ftl ; les trois fichiers ont les mêmes clés, nommées comme le dit le fichier de la fenêtre.

## Apparence.
set-look-theme = Thème
    .hint = L’apparence du clavier et de ses fenêtres.
    .native-line = Se fond dans le système
    .et66-line = La couleur indique la fonction
    .dolch-line = De vraies touches à presser
set-look-mode = Clair ou sombre
    .hint = Suivre le système reprend le réglage du système.
    .light = { mode.light }
    .dark = { mode.dark }
    .auto = Suivre le système
    .aside = Le bouton soleil et lune de la barre du haut du clavier bascule aussi entre clair et sombre.
set-look-software-drawing = Affichage sans carte graphique
    .hint = Pour un ordinateur lent ou une carte en panne, sans ombres douces. Ce réglage ne s’applique qu’au prochain démarrage de { -app }.

## Sons et effets.
set-sounds-sound-volume = Volume des sons
    .hint = Le volume des sons de { -app }.
set-sounds-sound-key = Son des touches
    .hint = Un léger clic à chaque appui.
set-sounds-sound-rclick = Son du clic droit
    .hint = Un son quand un appui long fait un clic droit.
set-sounds-sound-pick = Son de saisie
    .hint = Un son quand Saisir prend un élément.
set-sounds-sound-drop = Son de dépôt
    .hint = Un son quand Saisir le dépose.
set-sounds-hold-ring = Anneau d’appui long
    .hint = L’anneau qui se resserre vers le pointeur pendant un appui long.
set-sounds-mode-badge = Badge de mode
    .hint = L’étiquette près du pointeur : Clic droit, Saisir, vitesse.
set-sounds-tips = Info-bulles des boutons
    .hint = Un nom court s’affiche quand le pointeur reste sur un bouton.

## Clavier.
set-keyboard-size = Taille
    .hint = La poignée d’angle, −/+ et { size.s } { size.m } { size.l } changent tous cette même taille.
set-keyboard-reset-size = Réinitialiser la taille
    .hint = Remet le clavier à sa taille de départ.
set-keyboard-repeat-delay-ms = Délai avant répétition
    .hint = Le temps qu’une touche maintenue attend avant de se répéter.
set-keyboard-repeat-every-ms = Vitesse de répétition
    .hint = Le temps entre deux répétitions ; plus bas, c’est plus rapide.
set-keyboard-bubble-corner = Coin de la bulle
    .hint = L’endroit où attend le clavier réduit.
    .left = En bas à gauche
    .right = En bas à droite
set-keyboard-shortcut-pages = Organiser les raccourcis
    .hint = Choisissez les raccourcis qui passent en premier.
set-keyboard-side = Éléments du clavier
    .hint = Afficher ou masquer des boutons et le bloc latéral.
set-keyboard-key-apps = Applications qui demandent de vraies frappes
    .hint = Celles qui ignorent le texte tapé, comme scrcpy.
set-keyboard-erase-gap-ms = Pause entre les retours arrière rapides
    .hint = Laisse aux applications lentes le temps de suivre.

## Langues.
set-languages-lang-key = Style de la touche de langue
    .hint = Comment la touche affiche et change la langue.
    .carousel = { langkey.carousel }
    .cycle = { langkey.cycle }
    .list = { langkey.list }
    .carousel-line = Cliquez à droite pour la langue suivante, à gauche pour revenir.
    .cycle-line = Chaque clic passe à la langue suivante.
    .list-line = Un clic ouvre la liste des langues.

## Aide à la souris.
set-mouse-hold-ms = Durée d’appui
    .hint = Le temps qu’un appui reste immobile avant que l’appui long agisse.

## Pavé de défilement.
set-scroll-slow = Vitesse lente
    .hint = La vitesse après le premier clic.
set-scroll-fast = Vitesse rapide
    .hint = La vitesse après le deuxième clic ; toujours plus rapide que la lente.
set-scroll-limit-s = Arrêter après
    .hint = Le défilement s’arrête seul après ce délai.
set-scroll-stop-at-end = Arrêter à la fin
    .hint = Le défilement s’arrête en fin de page.
set-scroll-stop-on-press = Arrêter au clic
    .hint = Un clic hors des fenêtres de { -app } arrête le défilement quand l’aide à la souris est activée.

## Prédiction de mots.
set-predict-on = Suggestions de mots
    .hint = Des suggestions au-dessus des touches complètent le mot tapé.
set-predict-learn = Apprendre mes mots
    .hint = Les nouveaux mots tapés sont proposés plus tard. Ils restent sur cet ordinateur.
set-predict-chips = Nombre de suggestions
    .hint = Combien de suggestions s’affichent à la fois.
set-predict-domains = Terminaisons d’adresse e-mail
    .hint = Proposées après @, comme gmail.com.
set-predict-min-uses = Utilisations avant suggestion
    .hint = Un nouveau mot doit d’abord être tapé ce nombre de fois.
set-predict-forget-days = Oublier les mots inutilisés après
    .hint = Les mots appris non tapés depuis ce délai sont retirés.
set-predict-context-words = Mots pris en compte
    .hint = Combien de mots précédents guident la suggestion suivante.
set-predict-max-emails = Adresses e-mail gardées au maximum
    .hint = Les adresses tapées retenues pour les suggestions.
set-predict-min-start = Lettres avant une adresse
    .hint = Les lettres à taper avant qu’une adresse soit proposée.

## Historique du Presse-papiers.
set-clipboard-keep-days = Conserver les copies
    .hint = Ce que vous copiez quitte l’historique après ce délai, sauf si vous l’épinglez ; vos fichiers restent à leur place.
set-clipboard-media-days = Conserver les fichiers vidéo et audio
    .hint = Une fois copiés, ils peuvent quitter l’historique plus tôt, sauf s’ils sont épinglés ; les fichiers eux-mêmes restent.
set-clipboard-max-entries = Éléments au maximum
    .hint = Les plus anciens non épinglés partent en premier.
set-clipboard-history-key = Le raccourci du Presse-papiers du système ouvre l’historique de { -app }
    .hint = Les touches viennent de la table du système.
set-clipboard-max-mb = Espace disque maximal
    .hint = L’historique ne dépasse jamais cette taille.
set-clipboard-min-free-mb = Espace à laisser libre
    .hint = Rien de nouveau n’est gardé quand le disque est aussi plein.
set-clipboard-max-entry-mb = Élément le plus gros
    .hint = Les copies plus grosses ne sont pas gardées.
set-clipboard-clear-follow-s = Suivre l’effacement d’une application
    .hint = Si l’application où vous avez copié vide le Presse-papiers dans ce délai, la copie est supprimée aussitôt.
set-clipboard-join-breaks = Sauts de ligne entre éléments joints
    .hint = Utilisés quand plusieurs éléments sont collés ensemble.
set-clipboard-join-rule = Ligne de séparation
    .hint = Une ligne placée entre les éléments joints, après les sauts de ligne.
    .none = Aucune
    .dashes = Tirets ({ $mark })
    .stars = Étoiles ({ $mark })
set-clipboard-title-chars = Longueur du titre des lignes
    .hint = Les caractères affichés dans le titre d’une ligne.
set-clipboard-preview-chars = Longueur de l’aperçu
    .hint = Les caractères qu’affiche l’aperçu d’un texte.
set-clipboard-thumb-px = Taille des miniatures
    .hint = La taille des images gardées pour la liste.

## Remplissage rapide.
set-quickfill-backup = Page de sauvegarde
    .hint = Ouvre la même page de sauvegarde que le Remplissage rapide.
set-quickfill-make-chars = Longueur des mots de passe créés
    .hint = Les caractères de chaque mot de passe créé.
set-quickfill-check-days = Vérification du mot de passe de sauvegarde
    .hint = Après ces délais, le Remplissage rapide demande si vous vous en souvenez encore ; chaque bonne réponse mène au délai suivant.
set-quickfill-later-h = Me le rappeler après
    .hint = Si vous choisissez Plus tard, le rappel revient après ce délai.
set-quickfill-box-min-chars = Mot de passe de sauvegarde le plus court
    .hint = Le nombre minimal de caractères.
set-quickfill-tab-gap-ms = Pause entre les champs
    .hint = Le temps entre le remplissage d’un champ et le suivant.
set-quickfill-max-entries = Entrées au maximum
    .hint = Les entrées que le Remplissage rapide peut garder.
set-quickfill-max-fields = Champs par entrée au maximum
    .hint = Les champs qu’une entrée peut contenir.
set-quickfill-field-chars = Champ le plus long
    .hint = Les caractères qu’un champ peut contenir.

## Aide à la sélection.
set-selection-on = Aide à la sélection
    .hint = Des touches apparaissent à côté du texte sélectionné.
set-selection-keys = Touches du bandeau
    .hint = Choisissez les touches qu’affiche le bandeau.
    .copy = { sel.copy }
    .cut = { sel.cut }
    .paste = { sel.paste }
    .translate = { sel.translate }
set-selection-caret-paste = Coller au curseur
    .hint = Une touche Coller apparaît là où vous cliquez dans un texte.
set-selection-caret-s = Coller au curseur reste affiché
    .hint = Puis la touche se masque d’elle-même.
set-selection-minimised = Aussi quand le clavier est réduit
    .hint = Le bandeau apparaît même quand le clavier est une bulle.
set-selection-translate-to = Traduire en
    .hint = La langue dans laquelle Traduire ouvre le texte.
set-selection-translate-site = Site de traduction
    .hint = Traduire ouvre ce site dans votre navigateur.

## Dictée.
set-voice-on = Dictée
    .hint = Parlez, et { -app } tape les mots.
set-voice-voice-panel = Ouvrir le panneau de la dictée
    .hint = Son propre panneau garde les modèles, l’appareil, le cloud et les options.
set-voice-ask-ms = Attente du service de dictée
    .hint = Le temps d’attente de sa réponse.
set-voice-load-s = Attente du chargement du modèle
    .hint = Le temps qu’un modèle vocal peut mettre à se charger.
set-voice-warm-s = Attente de la mise en route
    .hint = Le temps que peut prendre la première utilisation.
set-voice-net-wait-s = Attente de la réponse du cloud
    .hint = Le temps d’attente d’un service cloud.
set-voice-net-tries = Essais vers le cloud
    .hint = Les essais avant qu’une demande au cloud abandonne.
set-voice-piece-s = Longueur des morceaux
    .hint = Un modèle sur ce PC transcrit une longue dictée en morceaux de cette durée.
set-voice-pad-ms = Marge autour des morceaux
    .hint = Le son gardé avant et après chaque morceau.
set-voice-history-join = Liaison des éléments de l’historique
    .hint = Placée entre les textes dictés joints depuis l’historique.
    .space = Une espace
    .none = Aucune

## Capture d’écran.
set-snip-snip-panel = Ouvrir le panneau de la capture
    .hint = Son propre panneau garde les réglages de la capture.
set-snip-copied-days = Conserver les vidéos copiées
    .hint = Une vidéo de l’écran que vous avez copiée sans l’enregistrer est supprimée après ce délai.
set-snip-min-free-mb = Espace à laisser libre
    .hint = L’enregistrement s’arrête avant que le disque soit aussi plein.
set-snip-undo-max = Étapes d’annulation de l’éditeur
    .hint = Combien d’étapes Annuler peut défaire.
set-snip-frame-min-px = Côté minimal d’une zone
    .hint = Une zone plus petite compte comme un clic, pas une capture.

## Fonctions et système.
set-system-sign-in = Démarrer à l’ouverture de session
    .hint = { -app } s’ouvre tout seul quand vous ouvrez votre session.
set-system-look = Nouvelles versions
    .hint = Chaque semaine, ou après un échec. Ne télécharge rien.
set-system-look-now = Rechercher maintenant
    .hint = Cherche une fois une version plus récente et vous donne le résultat.
set-system-features = Activer ou désactiver des fonctions
    .hint = Activez ou désactivez des fonctions entières.
set-system-settings-folder = Ouvrir mon dossier de paramètres
    .hint = Vos paramètres et journaux, dans le gestionnaire de fichiers.
set-system-quit = Quitter { -app }
    .hint = Ferme le clavier et tous ses panneaux. Rouvrez { -app } depuis vos applications.
set-system-about = À propos de { -app }
    .hint = La version, l’auteur, la licence et le site web.
set-system-maker = Créé par { $maker }
    .hint = { $address }
set-system-website = Site web
    .hint = { $address }
set-system-problems = Signaler un problème
    .hint = Voyez les problèmes connus ou ajoutez le vôtre, sur GitHub.
set-system-licence = Licence
    .hint = Gratuit, et vous pouvez le partager sans le modifier. Le vendre ou copier son code est interdit.
set-system-parts = Éléments créés par d’autres
    .hint = Les logiciels, polices et icônes que { -app } utilise, avec leurs licences.
set-system-log-level = Détail du journal
    .hint = Ce que le journal enregistre. Jamais le texte tapé.
    .error = Erreur
    .warn = Avertissement
    .info = Info
    .debug = Débogage
    .trace = Trace
set-system-log-max-mb = Taille du journal
    .hint = Les lignes plus anciennes partent au-delà de cette taille.
set-system-simple-note = Notification de la manière simple
    .hint = Indique à chaque démarrage que { -app } fonctionne sans les pleins pouvoirs, et comment les ajouter.
