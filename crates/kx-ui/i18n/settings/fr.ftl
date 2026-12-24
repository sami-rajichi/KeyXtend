### Textes français de la fenêtre Paramètres (P13), chargés dans la même collection que fr.ftl ; les trois fichiers ont les mêmes clés.
### Le nom d’une ligne est `set-<section>-<clé>`, son aide `.hint`, la note sous elle `.aside`, chaque choix ou option
### par son identifiant, et la ligne d’une carte par son identifiant et `-line`.

## Les sections, par identifiant, dans l’ordre de la barre.
set-section =
    .look = Apparence
    .sounds = Sons et effets
    .keyboard = Clavier
    .languages = Langues
    .mouse = Aide à la souris
    .scroll = Pavé de défilement
    .predict = Prédiction de mots
    .clipboard = Presse-papiers
    .quickfill = Remplissage rapide
    .selection = Aide à la sélection
    .voice = Dictée
    .snip = Capture d’écran
    .system = Fonctions et système

## Les commandes : les boutons d’une page, les mots d’un interrupteur, les boutons d’un compteur pour les lecteurs, et les actions des sous-pages.
set-control =
    .advanced = Avancé
    .back = Retour
    .on = Activé
    .off = Désactivé
    .custom = Personnalisé
    .never = Jamais
    .minus = Diminuer « { $row } »
    .plus = Augmenter « { $row } »
    .previous = Choix précédent pour « { $row } »
    .next = Choix suivant pour « { $row } »
    .save-order = Enregistrer l’ordre ({ $count })
    .clear = Effacer
    .add = Ajouter
    .add-n = Ajouter ({ $count })
    .remove = Retirer
    .remove-item = Retirer : { $name }
    .cancel = Annuler

## Organiser les raccourcis : la ligne au-dessus des tuiles, la ligne une fois enregistré, et une tuile cochée pour les lecteurs avec son numéro.
set-arrange =
    .line = Cliquez sur vos raccourcis préférés dans l’ordre voulu. Ils passent en premier ; les autres gardent leur ordre après eux.
    .saved = Enregistré ; le clavier affiche le nouvel ordre.
    .ticked = { $name } { $number }

## Éléments du clavier : chaque interrupteur et son aide, l’aide du bloc latéral masqué, la note de l’aperçu, sa place pour les suggestions, et les mots d’exemple de ses suggestions, séparés par des espaces.
set-parts =
    .sizes = Boutons de taille
    .sizes-hint = La loupe −/+ et { size.s } { size.m } { size.l }.
    .mode = Bouton clair/sombre
    .mode-hint = Le soleil et la lune de la barre du haut.
    .word-menu = Bouton des actions sur les mots
    .word-menu-hint = Le masquer cache aussi le { -words-menu-inline } et libère de la place pour d’autres suggestions.
    .side = Bloc latéral
    .side-hint = Le bloc des touches souris.
    .side-off = Sans le bloc latéral, les paramètres s’ouvrent depuis la zone de notification.
    .note = La poignée de déplacement, Réduire, Fermer et la poignée d’angle restent toujours.
    .room = { $form ->
        [one] Place pour { $count } suggestion
       *[other] Place pour { $count } suggestions
    }
    .words = le et merci bonjour à bientôt oui

## Les sous-pages qui listent des éléments : les applications qui demandent de vraies frappes, les applications
## ouvertes, les terminaisons d’adresse e-mail avec leur nombre et la ligne tapée, et l’étiquette des langues du clavier
## sur les lignes de Traduire en.
set-lists =
    .yours = Votre clavier
    .apps-line = Dans ces applications, les lettres partent comme de vraies frappes, et non comme du texte.
    .apps-none = Aucune application. Ajoutez-en une qui ignore le texte tapé.
    .apps-open = Applications ouvertes
    .apps-pick = Cliquez sur les applications à ajouter, puis sur Ajouter.
    .apps-added = Déjà ajoutée
    .apps-closed = Aucune autre application n’est ouverte.
    .endings = { $count } { $form ->
        [one] terminaison
       *[other] terminaisons
    } sur { $most }
    .ending-new = Nouvelle terminaison
    .ending-at = @
    .ending-type = Tapez-la avec le clavier { -app }.
    .ending-ok = Ressemble à nom.com

## Activer ou désactiver des fonctions : l’indication de chaque fonction, par l’identifiant de son module.
set-feature =
    .mouse = Clic droit et Saisir par appui long.
    .scroll = Défiler avec les flèches.
    .predict = Les suggestions au-dessus des touches.
    .clipboard = Tout ce que vous copiez, gardé pour plus tard.
    .vault = Adresses, mots de passe et coordonnées enregistrés.
    .selection = Des touches à côté du texte sélectionné.
    .voice = Parler pour écrire.
    .snip = Captures et enregistrements de l’écran.
    .power = La touche Marche/Arrêt : veille, redémarrage, arrêt.
    .news = Vous prévient quand une version plus récente est disponible.

## L’en-tête de la fenêtre : sa ligne avant le nom de la section, Réduire, Fermer et la poignée.
set-window =
    .header = Paramètres · { $section }
    .minimise = Réduire
    .close = Fermer
    .grip = Déplacer la fenêtre : cliquez, déplacez, cliquez

## L’exemple de raccourci avant un interrupteur : les mots avant ses touches, ce qui relie les touches que les lecteurs
## d’écran annoncent, et ce qu’ils annoncent : ces mots, un deux-points, puis les touches.
set-chord =
    .lead = Par exemple
    .join = {" + "}
    .said = { $lead } : { $keys }

## Les notes : celle du pied de page, d’une section plus récente, celle qu’une touche affiche, d’une valeur refusée ou liée, les refus d’une liste, l’état d’une fonction et un dossier qui ne s’est pas ouvert.
set-note =
    .applies = Les modifications s’appliquent tout de suite.
    .newer = Enregistrés par une version plus récente de { -app } : lecture seule.
    .click-only = Tout se fait au clic : flèches, Entrée et Échap sont sans effet ici.
    .refused = Inchangé : cette valeur a été refusée.
    .sign-in-off = Désactivé dans les applications au démarrage du bureau. Réactivez-le là-bas.
    .sign-in-off-windows = Désactivé dans le système. Pour l’activer : Paramètres, Applications, Démarrage.
    .sign-in-off-macos = Désactivé dans le système. Pour l’activer : Réglages Système, Général, Ouverture.
    .sign-in-refused = Le système n’a pas laissé { -app } vérifier ou changer ce réglage.
    .above = Reste au-dessus de « { $row } »
    .below = Reste en dessous de « { $row } »
    .under = S’active avec « { $row } ».
    .listed = Déjà dans la liste
    .invalid-ending = Une terminaison ressemble à nom.com
    .full = La liste contient { $count } éléments au maximum.
    .left-out = { $form ->
        [one] Une application n’a pas pu être ajoutée : { $name }
       *[other] { $count } applications n’ont pas pu être ajoutées, dont { $name }
    }
    .left-full = { $picks }. { $full }
    .kept-off = Laissée désactivée cette fois, car rien n’est enregistré.
    .failed = Elle n’a pas pu démarrer.
    .blocked = Elle ne peut pas démarrer dans cette version.
    .waits = En attente de « { $module } »
    .waits-off = En attente de la fonction « { $module } », qui est désactivée. Activez-la d’abord.
    .switch-refused = Inchangée : son activation ou sa désactivation a été refusée.
    .starting = Démarrage de « { $module } »…
    .looking = Recherche en cours…
    .folder = Le dossier { $folder } ne s’est pas ouvert.

## À propos : la version, ou qu’elle n’est pas encore publiée, cette ligne avec ce que fait Rechercher maintenant, la note
## du pied de page, et une page que le navigateur n’a pas ouverte, comme les lecteurs l’entendent sur sa ligne et comme le
## pied de page le dit.
set-about =
    .version = Version { $version }
    .unreleased = Version de développement { $version }
    .said = { $version } · { $note }
    .browser = Ouverture dans votre navigateur.
    .missed = { $address } ne s’est pas ouvert dans le navigateur.
    .failed = La page ne s’est pas ouverte.

## Les unités d’une valeur, par les noms d’unité de la page, et une plage de sa plus petite à sa plus grande valeur.
set-unit =
    .seconds = { $count } s
    .minutes = { $count } min
    .hours = { $count } h
    .days = { $form ->
        [one] { $count } jour
       *[other] { $count } jours
    }
    .ms = { $count } ms
    .percent = { $count } %
    .pixels = { $count } px
    .mb = { $count } Mo
    .gb = { $count } Go
    .words = { $form ->
        [one] { $count } mot
       *[other] { $count } mots
    }
    .texts = { $form ->
        [one] { $count } texte
       *[other] { $count } textes
    }
    .range = { $low } – { $high }
