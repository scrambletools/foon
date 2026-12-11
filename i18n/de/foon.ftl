# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Deutsch

## Common

common-cancel = Abbrechen
common-close = Schließen
common-more = Mehr
overlay-keep-shown = Steuerelemente angedockt lassen
overlay-auto-hide = Steuerelemente über dem Bild schweben lassen

## Calls

action-call = Anrufen
action-mute = Stummschalten
action-unmute = Ton einschalten
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Hier nimmt kein Computer Anrufe an
call-calling = Anruf läuft…
call-ringing = Klingelt…
call-incoming = Ruft dich an
call-in-call = Im Gespräch
call-accept = Annehmen
call-decline = Ablehnen
call-hang-up = Auflegen
call-camera = Kamera
call-camera-off = Kamera aus
call-interrupted = Verbindung unterbrochen…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Dein Mikrofon erreicht den Anruf nicht: { $error }
call-speakers-error = Der Anruf erreicht deine Lautsprecher nicht: { $error }
call-microphone-silent = Dein Mikrofon ist stumm. Prüfe, ob es eingeschaltet und aufgedreht ist.
avb-pipewire-alsa = Installiere pipewire-alsa, damit AVB-Streams Mikrofon und Lautsprecher des Soundservers nutzen können.
call-ended = Anruf beendet
call-declined = Abgelehnt
call-busy = Besetzt, versuch es später noch einmal
call-no-answer = Keine Antwort
call-unreachable = Nicht erreichbar
call-unavailable = Nimmt keine Anrufe an
call-missed = Verpasster Anruf
call-hung-up = Aufgelegt
call-lost = Die Verbindung ist abgebrochen

## Settings

settings-title = Einstellungen
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (Entwicklungsversion, { $build })
settings-avb-interface = AVB-Schnittstelle
settings-avb-off = Aus
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (nur Auflisten: keine PTP-Uhr)
settings-avb-off-mac = { $interface } (nur Auflisten: AVB ist aus)
settings-avb-calls = Videoanrufe
settings-avb-calls-note = Ruf die anderen Computer in diesem Netzwerk an, auf denen Anrufe in foon eingeschaltet sind, und nimm ihre Anrufe an. foon öffnet sich, wenn ein Anruf klingelt. Anrufe übertragen Kamera und Ton beider Seiten. Ohne Kopfhörer hört sich die andere Seite womöglich selbst.
settings-avb-calls-note-mac = Ruf die anderen Computer in diesem Netzwerk an, auf denen Anrufe in foon eingeschaltet sind, und nimm ihre Anrufe an. Solange Anrufe eingeschaltet sind, startet foon bei der Anmeldung und bleibt ohne Fenster geöffnet, damit es klingelt, wenn ein Anruf kommt. Anrufe übertragen Kamera und Ton beider Seiten. Ohne Kopfhörer hört sich die andere Seite womöglich selbst.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } sendet Stille: { $error }
settings-avb-audio-error-input = { $stream } wird nirgends wiedergegeben: { $error }
settings-avb-call-name = Name bei Anrufen
settings-avb-call-name-note = So listen andere Computer diesen hier. Leer bleibt es der Name dieses Computers, { $name }.
avb-could-not-start = { $interface } konnte nicht verwendet werden: { $error }

## foon's own

app-name = foon
