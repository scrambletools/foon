# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Français

## Common

common-cancel = Annuler
common-close = Fermer
common-more = Plus
overlay-keep-shown = Garder les commandes ancrées
overlay-auto-hide = Faire flotter les commandes sur l’image

## Calls

action-call = Appeler
action-mute = Couper le son
action-unmute = Rétablir le son
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Aucun ordinateur ici ne prend les appels
call-calling = Appel en cours…
call-ringing = Sonnerie…
call-incoming = Vous appelle
call-incoming-soon = Un appel arrive…
call-in-call = En appel
call-accept = Accepter
call-decline = Refuser
call-hang-up = Raccrocher
call-camera = Caméra
call-camera-off = Caméra désactivée
call-preview-switch = Me laisser voir et entendre pendant la sonnerie
call-previewing = On vous voit et on vous entend
call-preview-incoming = On ne vous voit ni ne vous entend tant que vous n’avez pas accepté
call-interrupted = Connexion interrompue…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Votre micro n’arrive pas jusqu’à l’appel : { $error }
call-speakers-error = L’appel n’arrive pas jusqu’à vos haut-parleurs : { $error }
call-microphone-silent = Votre micro est silencieux. Vérifiez qu’il est allumé et que son volume est monté.
avb-pipewire-alsa = Installez pipewire-alsa pour que les flux AVB puissent utiliser le micro et les haut-parleurs du serveur de son.
call-ended = Appel terminé
call-declined = Refusé
call-busy = Occupé, réessayez plus tard
call-no-answer = Pas de réponse
call-unreachable = Injoignable
call-unavailable = Ne prend pas les appels
call-missed = Appel manqué
call-hung-up = A raccroché
call-lost = La connexion a été perdue

## Settings

settings-title = Réglages
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Général
settings-tab-sound = Son
settings-tab-network = Réseau
settings-tab-internet = Internet
settings-tab-appearance = Apparence
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (version de développement, { $build })
settings-avb-interface = Interface AVB
settings-avb-off = Désactivée
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (liste seulement : pas d’horloge PTP)
settings-avb-off-mac = { $interface } (liste seulement : AVB désactivé)
settings-avb-calls = Appels vidéo
settings-avb-calls-note = Appelez les autres ordinateurs de ce réseau dont les appels sont activés dans foon, et prenez leurs appels. foon s’ouvre quand un appel sonne. Les appels transmettent la caméra et le son de chaque côté. Sans casque, l’autre côté peut s’entendre lui-même.
settings-avb-calls-note-mac = Appelez les autres ordinateurs de ce réseau dont les appels sont activés dans foon, et prenez leurs appels. Tant que les appels sont activés, foon démarre à l’ouverture de session et reste ouvert sans fenêtre, pour sonner quand un appel arrive. Les appels transmettent la caméra et le son de chaque côté. Sans casque, l’autre côté peut s’entendre lui-même.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } envoie du silence : { $error }
settings-avb-audio-error-input = { $stream } n’est lu nulle part : { $error }
settings-avb-call-name = Nom dans les appels
settings-avb-call-name-note = Le nom sous lequel les autres ordinateurs voient celui-ci. Vide, c’est le nom de cet ordinateur, { $name }.
settings-call-name-note-phone = Le nom que les autres voient dans les appels. Vide, c’est le nom de ce téléphone, { $name }.
avb-could-not-start = Impossible d’utiliser { $interface } : { $error }
avb-not-installed = Indisponible. Pour appeler les ordinateurs de ce réseau, installez { $packages } depuis foon.run.

## foon's own

app-name = foon
usage-help =
    Utilisation : foon [OPTION]

    Appels vidéo avec les autres ordinateurs de ce réseau AVB. Les appels
    font sonner foon s’il est déjà lancé ; sinon, foon démarre.

    Options :
      -h, --help        Afficher cette aide
      -V, --version     Afficher la version
          --interfaces  Afficher les interfaces filaires, et si foon peut y
                        prendre des appels
settings-call-interface-note = Le port filaire sur lequel foon trouve les autres ordinateurs. Les appels ont besoin d’un port doté d’une horloge matérielle PTP, comme celui d’une Intel I210.
settings-call-interface-note-mac = Le port filaire sur lequel foon trouve les autres ordinateurs. Les appels passent par l’entité AVB propre à ce Mac, qui nécessite qu’AVB soit activé pour le port dans le navigateur de périphériques réseau de Configuration audio et MIDI.
home-title = Appels
mirror-title = Vérifier votre apparence
mirror-none = Aucune caméra trouvée.
mirror-error = Impossible d’ouvrir la caméra : { $error }
home-calls-off = Les appels sont désactivés. Activez-les dans les Réglages pour appeler les autres ordinateurs d’ici et prendre leurs appels.
home-no-interface = Choisissez dans les Réglages le port filaire sur lequel se trouvent les autres ordinateurs.
settings-tray = Icône dans la zone de notification
settings-tray-note = foon reste dans la zone de notification quand sa fenêtre se ferme, si bien que les appels sonnent toujours. Son menu ouvre foon et appelle les autres ordinateurs.
settings-tray-mac = Élément de la barre des menus
settings-tray-note-mac = foon reste dans la barre des menus quand sa fenêtre se ferme, si bien que les appels sonnent toujours. Son menu ouvre foon et appelle les autres ordinateurs.
settings-update-held = La mise à jour attend la fin de l’appel.
tray-open = Ouvrir foon
tray-call = Appeler { $name }
tray-quit = Quitter foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = À propos de foon
menu-settings = Réglages…
menu-services = Services
menu-hide = Masquer foon
menu-hide-others = Masquer les autres
menu-show-all = Tout afficher
menu-edit = Édition
menu-cut = Couper
menu-copy = Copier
menu-paste = Coller
menu-select-all = Tout sélectionner
menu-window = Fenêtre
menu-minimize = Placer dans le Dock
menu-zoom = Réduire/agrandir
menu-front = Tout ramener au premier plan
settings-camera = Caméra
settings-camera-note = La caméra qu’envoient les appels. avb-endpointd l’envoie depuis l’entité AVB de cet ordinateur.
settings-camera-none = avb-endpointd ne liste aucune caméra sur ce port, si bien que les appels n’envoient pas d’image.
settings-camera-note-mac = La caméra qu’envoient les appels, que foon encode et envoie depuis l’entité AVB propre à ce Mac.
settings-camera-none-mac = Aucune caméra trouvée, si bien que les appels n’envoient pas d’image.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Sur ce réseau
home-internet-section = Par Internet
home-link-field = Collez un lien d’appel
home-link-unreadable = Ce n’est pas un lien d’appel foon.
home-links-note = Créez un lien d’appel et envoyez-le aux personnes que vous voulez entendre. Toute personne qui l’a peut appeler cet ordinateur jusqu’à ce qu’il expire ou que vous le retiriez.
home-links-note-phone = Créez un lien d’appel et envoyez-le aux personnes que vous voulez entendre. Toute personne qui l’a peut vous appeler jusqu’à ce qu’il expire ou que vous le retiriez.
home-link-make = Créer un lien
home-link-lasting-hour = Pour une heure
home-link-lasting-day = Pour un jour
home-link-lasting-week = Pour une semaine
home-link-lasting-always = Jusqu’au retrait
home-link-copy = Copier le lien
home-link-copied = Copié
home-link-withdraw = Retirer le lien
home-link-previews = Voir et entendre l’appelant avant de répondre
home-computer-previews = Voir et entendre l’appelant avant de répondre
home-link-ends-minutes = { $count ->
    [1] Expire dans une minute
    [one] Expire dans { $count } minute
   *[other] Expire dans { $count } minutes
}
home-link-ends-hours = { $count ->
    [1] Expire dans une heure
    [one] Expire dans { $count } heure
   *[other] Expire dans { $count } heures
}
home-link-ends-days = { $count ->
    [1] Expire dans un jour
    [one] Expire dans { $count } jour
   *[other] Expire dans { $count } jours
}
home-mailbox-connecting = Connexion au service d’appel…
home-mailbox-down = Impossible de joindre le service d’appel, si bien que vos liens ne peuvent pas sonner ici. Nouvelle tentative…
home-too-many-links = Vous avez autant de liens que vous pouvez en créer. Retirez-en un d’abord.
# $error is the system's own words, often in English.
internet-could-not-start = Les appels par Internet n’ont pas pu démarrer : { $error }
call-camera-none = Aucune caméra trouvée, si bien que l’appel n’envoie pas d’image.
call-camera-error = Votre caméra n’arrive pas jusqu’à l’appel : { $error }
settings-internet-calls = Appels par Internet
settings-internet-calls-note = Appelez et prenez des appels avec des liens d’appel, par Internet, via le service d’appel de foon.
settings-ring-while-closed = Sonner quand foon est fermé
settings-ring-while-closed-note = Le service de notifications de Google réveille votre téléphone quand quelqu’un appelle. Il ne sait ni qui appelle, ni avec quel lien.
settings-ring-while-closed-note-apple = Le service de notifications d’Apple réveille votre téléphone quand quelqu’un appelle. Il ne sait ni qui appelle, ni avec quel lien.
settings-ring-while-closed-note-computer = Le service de notifications de Google réveille votre ordinateur quand quelqu’un appelle. Il ne sait ni qui appelle, ni avec quel lien.
settings-internet-camera = Caméra pour les appels par Internet
settings-internet-camera-none = Aucune caméra trouvée, si bien que les appels par Internet n’envoient pas d’image.
settings-quality = Qualité des appels par Internet
settings-quality-note = Une qualité plus basse consomme moins de données dans les deux sens. Pendant un appel, elle ne change que ce que vous envoyez.
settings-quality-full = Pleine résolution de la caméra
settings-quality-medium = Moyenne (jusqu’à 720p)
settings-quality-saver = Économiser les données
settings-internet-microphone = Micro pour les appels par Internet
settings-internet-service = Service d’appel
settings-internet-service-note = Le service via lequel sonnent vos liens d’appel, celui de foon ou un service que vous hébergez. Les appels ne sonnent qu’entre des ordinateurs qui indiquent le même.
settings-microphone-default = Celui par défaut du système
settings-ring-tone = Sonnerie
# The ring tones' names.
settings-ring-tone-chime = Carillon
settings-ring-tone-bell = Cloche
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bips
settings-ring-tone-soft = Douce
settings-ring-play = Écouter la sonnerie
settings-ring-volume = Volume de la sonnerie
settings-ring-volume-note = Le volume auquel sonnent les appels.
settings-speaker = Haut-parleur
settings-speaker-note = Où sonnent les appels, et où vous entendez l’autre côté dans les appels par Internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Encode les images de votre caméra quand cet ordinateur n’a pas d’encodeur vidéo matériel. foon le télécharge depuis Cisco quand vous l’activez.
settings-openh264-downloading = Téléchargement d’OpenH264 depuis Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Impossible de télécharger OpenH264 : { $error }
settings-appearance = Apparence
settings-appearance-system = Suivre le système
settings-appearance-light = Clair
settings-appearance-dark = Sombre
settings-colors = Couleurs
settings-system-accent = Utiliser la couleur d’accentuation du système
settings-omarchy-note = Les couleurs sont dérivées de la couleur d’accentuation de « { $theme } ».
settings-system-accent-note = Les couleurs sont dérivées de la couleur d’accentuation du système.
settings-system-accent-none = Le système n’a pas de couleur d’accentuation, foon utilise donc celle choisie ci-dessous.
settings-accent-chosen-note = Les couleurs sont dérivées de la couleur choisie ci-dessous.
settings-controls = Commandes
settings-overlay = Commandes flottantes
settings-overlay-note = Les boutons de l’appel flottent au-dessus de l’image et s’escamotent tant que le pointeur est immobile ou hors de la fenêtre. Désactivé, ils restent dans une barre en bas.
settings-overlay-delay = Masquer après
settings-overlay-delay-note = Le temps pendant lequel le pointeur reste immobile sur un appel avant que ses boutons s’escamotent.
settings-seconds = { $seconds } s
settings-transparency = Transparence
settings-transparency-note = La part de l’image visible à travers les commandes flottantes.
settings-percent = { $percent } %
settings-corner-radius = Arrondi des angles
settings-corner-radius-note = Pour les zones de dialogue et les commandes flottantes.
settings-pixels = { $pixels } px
settings-animations = Animations
settings-animations-note = Barres et panneaux qui glissent, zones de dialogue qui s’agrandissent et boutons élastiques.
settings-animations-reduced = Désactivées tant que le système demande de réduire les animations.
