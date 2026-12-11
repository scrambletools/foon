# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Italiano

## Common

common-cancel = Annulla
common-close = Chiudi
common-more = Altro
overlay-keep-shown = Mantieni i controlli ancorati
overlay-auto-hide = Fai fluttuare i controlli sopra l'immagine

## Calls

action-call = Chiama
action-mute = Disattiva audio
action-unmute = Riattiva audio
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Nessun computer qui accetta chiamate
call-calling = Chiamata in corso…
call-ringing = Squilla…
call-incoming = Ti sta chiamando
call-in-call = In chiamata
call-accept = Accetta
call-decline = Rifiuta
call-hang-up = Riaggancia
call-camera = Videocamera
call-camera-off = Videocamera spenta
call-interrupted = Connessione interrotta…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Il tuo microfono non arriva alla chiamata: { $error }
call-speakers-error = La chiamata non arriva ai tuoi altoparlanti: { $error }
call-microphone-silent = Il microfono è muto. Controlla che sia acceso e che il volume sia alzato.
avb-pipewire-alsa = Installa pipewire-alsa perché i flussi AVB possano usare il microfono e gli altoparlanti del server audio.
call-ended = Chiamata terminata
call-declined = Rifiutata
call-busy = Occupato, riprova più tardi
call-no-answer = Nessuna risposta
call-unreachable = Non raggiungibile
call-unavailable = Non accetta chiamate
call-missed = Chiamata persa
call-hung-up = Ha riagganciato
call-lost = La connessione si è persa

## Settings

settings-title = Impostazioni
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versione di sviluppo, { $build })
settings-avb-interface = Interfaccia AVB
settings-avb-off = Disattivata
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (solo elenco: nessun clock PTP)
settings-avb-off-mac = { $interface } (solo elenco: AVB disattivato)
settings-avb-calls = Videochiamate
settings-avb-calls-note = Chiama gli altri computer di questa rete che hanno le chiamate attive in foon e rispondi alle loro chiamate. foon si apre quando squilla una chiamata. Le chiamate portano la videocamera e l’audio di ogni lato. Senza cuffie, l’altro lato potrebbe sentire sé stesso.
settings-avb-calls-note-mac = Chiama gli altri computer di questa rete che hanno le chiamate attive in foon e rispondi alle loro chiamate. Finché le chiamate sono attive, foon si avvia all’accesso e resta aperto senza finestre, così squilla quando arriva una chiamata. Le chiamate portano la videocamera e l’audio di ogni lato. Senza cuffie, l’altro lato potrebbe sentire sé stesso.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } invia silenzio: { $error }
settings-avb-audio-error-input = { $stream } non viene riprodotto da nessuna parte: { $error }
settings-avb-call-name = Nome nelle chiamate
settings-avb-call-name-note = Il nome con cui gli altri computer vedono questo. Se vuoto, è il nome di questo computer, { $name }.
avb-could-not-start = Impossibile usare { $interface }: { $error }

## foon's own

app-name = foon
