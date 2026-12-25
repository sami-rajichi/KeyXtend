### Textes français des services cloud de la dictée (P11, ADR-0047), chargés dans le même paquet que fr.ftl.
### Les formes du pluriel se choisissent selon $form, ou selon le $<nom>-form d’une information ; [0] est le nombre 0.

## Dans l’ordre : la page Services cloud et ses boutons, la fiche d’un service, ses informations par groupe et identifiant
## (remplies avec les chiffres de la table des services), les montants, la page de la clé, la barre et ses notes,
## l’avertissement de Comparer, puis le bandeau cloud de la page Modèles. $https est le début de toute adresse saisie.
## Chaque avertissement a sa marque courte sur la ligne du service : warn-mark-, puis l’identifiant de l’information.
cloud =
    .sub = Votre propre clé · aucun son ne part avant la fin de la dictée
    .switch = Utiliser les services cloud
    .off-line = Services cloud désactivés : aucun n’est proposé, rien n’est envoyé.
    .free = Gratuit : { $free }
    .custom = Adresse personnalisée
    .custom-short = Personnalisé
    .custom-line = Une adresse HTTPS, un modèle et une clé à saisir
    .home = Activés · { $ready }
    .ready = { $form ->
        [0] Aucun service prêt
        [one] { $count } service prêt
       *[other] { $count } services prêts
    }
    .on = Activer
    .off = Désactiver
    .facts = Informations
    .lines = Clé et modèle
    .card-sub = À lire avant d’activer
    .card-on = Activé le { $date }
    .card-where = Où va votre voix
    .card-trains = Entraînement
    .card-keeps = Conservation
    .card-free = Quota gratuit
    .card-light = Usage léger · { $hours }
    .card-heavy = Usage intensif · { $hours }
    .card-bills = Facturation minimale
    .card-rule = Conditions d’utilisation
    .card-hours = { $form ->
        [one] { $count } heure par mois
       *[other] { $count } heures par mois
    }
    .card-read-on = Informations relevées le { $date }.
    .card-old = Elles datent peut-être ; vérifiez la page du service.
    .card-read-old = { cloud.card-read-on } { cloud.card-old }
    .card-link = Ouvrir { $site }
    .card-confirm = Confirmer
    .card-ask = Votre voix part vers { $name } à la fin de la dictée, avec votre propre clé, la langue et le nom du modèle ; rien ne part pendant que vous parlez. La dictée se termine à votre clic, à sa durée maximale, ou après un silence si vous l’avez choisi.
    .card-custom = l’adresse que vous saisissez
    .card-untested = Non testé : pas encore vérifié avec une vraie clé.
    .fact-where-us = États-Unis
    .fact-where-typed = L’adresse que vous saisissez
    .fact-where-eu = Union européenne
    .fact-where-unstated = Non précisé sur ses pages
    .fact-where-host = Dépend de l’hébergeur qui sert le modèle
    .fact-trains-never = Non utilisée pour l’entraînement
    .fact-trains-unknown = Inconnu ; cela dépend du service
    .fact-trains-host = Dépend de l’hébergeur qui sert le modèle
    .fact-trains-default = Utilisée pour l’entraînement par défaut
    .fact-trains-free-allowance = Utilisée pour l’entraînement tant que vous utilisez { -cloud-free-use }
    .fact-keeps-logs = Rien par défaut, mais les requêtes peuvent être gardées jusqu’à { $days-form ->
        [one] { $days } jour
       *[other] { $days } jours
    } pour contrôle ; ce réglage du compte l’empêche : { $switch }
    .fact-keeps-unknown = Inconnu ; cela dépend du service
    .fact-keeps-none = Rien
    .fact-keeps-host = Dépend de l’hébergeur ; un réglage, activé d’emblée, n’envoie qu’aux hébergeurs qui ne gardent rien
    .fact-keeps-history = Votre historique, par défaut ; ne rien garder est réservé aux offres Enterprise
    .fact-keeps-paid-limited = Au { -cloud-paid-tier } : vos requêtes, pendant un temps limité pour détecter les abus
    .fact-keeps-unstated = { cloud.fact-where-unstated }
    .fact-keeps-eu-opted-out = Votre voix et le texte, dans l’UE, pour une durée non précisée ; ne rien garder est réservé aux offres payantes, si vous avez refusé l’entraînement
    .fact-free-daily = { $hours-form ->
        [one] { $hours } heure
       *[other] { $hours } heures
    } ou { $requests-form ->
        [one] { $requests } requête
       *[other] { $requests } requêtes
    } par jour, au premier des deux atteint
    .fact-free-unknown = Inconnu ; cela dépend du service
    .fact-free-small = Un petit quota pour les nouveaux comptes
    .fact-free-minutes-month = À partir de { $minutes } { $minutes-form ->
        [one] minute
       *[other] minutes
    } par mois ; ses pages diffèrent
    .fact-free-no-card = Sans carte bancaire
    .fact-free-credit = { $credit } de crédit sans expiration, sans carte ; sa page ne dit pas s’il couvre la dictée
    .fact-price-free-or = Gratuit dans la limite du quota gratuit, sinon de { $low } à { $high } selon le modèle
    .fact-price-unknown = Inconnu ; cela dépend du service
    .fact-price-plain = { $price }
    .fact-price-paid-range = De { $low } à { $high } selon le modèle au { -cloud-paid-tier }
    .fact-price-range-fee = De { $low } à { $high } selon le modèle, plus { $fee } % de frais sur le crédit
    .fact-warn-trains = { -cloud-trains } Pour arrêter cela, désactivez ce réglage : { $switch }
    .fact-warn-trains-profile = { -cloud-trains } Pour arrêter cela, désactivez ce réglage dans le menu de votre profil : { $switch }
    .warn-mark-trains = Entraînement activé
    .warn-mark-trains-profile = { cloud.warn-mark-trains }
    .fact-warn-free-allowance = Tant que vous utilisez { -cloud-free-use }, Google utilise votre voix pour améliorer ses produits, et des relecteurs humains peuvent lire ce que vous dites.
    .warn-mark-free-allowance = Entraînement avec { -cloud-free-use }
    .fact-bills-least = Au moins { $seconds-form ->
        [one] { $seconds } seconde
       *[other] { $seconds } secondes
    } par requête ; les morceaux courts coûtent donc plus cher
    .fact-rule-non-commercial = Sans abonnement payant, usage non commercial uniquement, avec mention de la source en cas de partage
    .fact-rule-eea-paid-18 = Usage payant seulement dans l’EEE, en Suisse et au Royaume-Uni ; utilisateurs de 18 ans ou plus
    .money-usd = { $amount } $
    .money = { $amount } { $code }
    .key-line = Clé
    .key-hint = Tapez ou collez votre clé
    .key-sealed = La clé est chiffrée sur ce PC et jamais affichée.
    .key-link = Créer une clé sur { $site }
    .key-paste = Coller
    .key-test = Tester
    .key-remove = Retirer la clé
    .key-testing = Test en cours…
    .key-ok = La clé fonctionne
    .key-bad = Clé refusée. Vérifiez-la sur la page du service.
    .key-admin = C’est une clé de gestion, qui ne sert pas à la dictée. Créez une clé d’API sur la page du service.
    .key-failed = Aucune réponse sur la clé. Vérifiez le réseau et testez de nouveau.
    .key-unfit = Ce texte ne peut pas être envoyé comme clé ; rien n’a donc été gardé.
    .key-no-test = Pas de test possible ici : la première dictée testera la clé.
    .key-busy = Le presse-papiers n’a pas répondu. Réessayez « Coller ».
    .address-line = Adresse
    .address-hint = L’adresse de votre service, par exemple { $https }example.com/v1/audio/transcriptions
    .address-hint-own = L’adresse HTTPS de votre propre ressource chez ce service
    .address-https = L’adresse doit utiliser HTTPS, par exemple { $https }example.com
    .address-host = L’adresse doit contenir un nom d’hôte, pas une adresse IP.
    .address-port = Le port de l’adresse n’est pas valide.
    .address-domain = L’adresse doit appartenir au domaine du service.
    .address-long = L’adresse est trop longue.
    .address-path = L’adresse contient un caractère non autorisé, comme un espace.
    .model-line = Autre modèle
    .model-hint = L’identifiant du modèle, sur la page du service
    .model-refused = Cet identifiant de modèle est trop long ou contient un caractère non autorisé.
    .line-save = Enregistrer
    .line-save-key = Enregistrer la clé
    .line-save-address = Enregistrer l’adresse
    .line-save-model = Enregistrer le modèle
    .line-paste-key = Coller la clé
    .line-paste-address = Coller l’adresse
    .line-paste-model = Coller le modèle
    .paste-empty = Le presse-papiers ne contient aucun texte.
    .keep-nothing = Seulement des hébergeurs qui ne gardent rien
    .on-bar = Votre voix partira vers { $name } à la fin de la dictée
    .on-device = { $name } transcrit ce que vous dites
    .use-local = Utiliser le modèle local
    .send-warning = Comparer enverra votre voix à { $names } à la fin de l’enregistrement.
    .note-net = Le service n’a pas répondu. Vérifiez le réseau et réessayez.
    .note-key = Le service a refusé la clé. Vérifiez-la sur la page de la clé.
    .note-credit = Le compte n’a plus de crédit.
    .note-account = Le service demande une étape sur son site, comme une vérification, un moyen de paiement ou un plafond de dépenses.
    .note-region = Le service n’est pas proposé dans votre pays ou votre région.
    .note-allowance = Le quota gratuit est épuisé pour l’instant.
    .note-allowance-at = Le quota gratuit est épuisé. Il se renouvelle à { $at }.
    .note-allowance-on = Le quota gratuit est épuisé. Il se renouvelle le { $date } à { $at }.
    .note-rate = Trop de requêtes. Patientez un instant et réessayez.
    .note-too-big = L’enregistrement était trop gros pour le service.
    .note-language = Le service n’écrit pas en { $lang }.
    .note-empty = Le service n’a renvoyé aucun texte.
    .note-strange = La réponse ne venait pas du service, peut-être une page de connexion. Vérifiez le réseau.
    .note-terms = Les conditions du service ont changé. Confirmez de nouveau ses informations pour envoyer.
    .note-off = Le service est désactivé ; rien n’a été envoyé.
    .note-moved = La langue n’utilise plus ce service ; rien n’a été envoyé.
    .note-no-local = Ce qui est dicté dans ce champ de mot de passe ne part pas vers le cloud, et aucun modèle local n’est prêt.
    .note-unseen = Le système n’a pas indiqué quel champ est actif : rien n’a été envoyé. Réessayez.
    .note-fault = La partie cloud s’est arrêtée après une erreur. Réessayez.
    .note-keep-nothing = Aucun hébergeur ne s’engage à ne rien garder.
    .model = Dans le cloud, avec votre clé
    .band-none-on = Aucun service cloud n’est encore activé.

# La première phrase de chaque avertissement d’entraînement, le commun comme celui propre à un service.
-cloud-trains = Entraîne ses modèles sur votre voix par défaut.
# Le seul nom du quota gratuit dans le texte courant ; un titre, un début de phrase et « du quota gratuit » l’écrivent en entier.
-cloud-free-use = le quota gratuit
# Le seul nom du niveau payant, comme les pages de Google le nomment, sans article, dans les lignes sur l’usage payant.
-cloud-paid-tier = niveau payant
