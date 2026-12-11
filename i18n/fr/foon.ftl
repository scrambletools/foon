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
call-in-call = En appel
call-accept = Accepter
call-decline = Refuser
call-hang-up = Raccrocher
call-camera = Caméra
call-camera-off = Caméra désactivée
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
avb-could-not-start = Impossible d’utiliser { $interface } : { $error }

## foon's own

app-name = foon
