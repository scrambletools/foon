# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Svenska

## Common

common-cancel = Avbryt
common-close = Stäng
common-more = Mer
overlay-keep-shown = Fäst kontrollerna
overlay-auto-hide = Låt kontrollerna sväva över bilden

## Calls

action-call = Ring
action-mute = Ljud av
action-unmute = Ljud på
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Inga datorer här tar emot samtal
call-calling = Ringer…
call-ringing = Det ringer…
call-incoming = Ringer dig
call-in-call = I ett samtal
call-accept = Svara
call-decline = Avvisa
call-hang-up = Lägg på
call-camera = Kamera
call-camera-off = Kameran är av
call-interrupted = Anslutningen är instabil…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Din mikrofon når inte fram till samtalet: { $error }
call-speakers-error = Samtalet når inte fram till dina högtalare: { $error }
call-microphone-silent = Din mikrofon är tyst. Kontrollera att den är på och uppskruvad.
avb-pipewire-alsa = Installera pipewire-alsa så att AVB-strömmar kan använda ljudserverns mikrofon och högtalare.
call-ended = Samtalet avslutat
call-declined = Avvisat
call-busy = Upptaget, försök igen senare
call-no-answer = Inget svar
call-unreachable = Gick inte att nå
call-unavailable = Tar inte emot samtal
call-missed = Missat samtal
call-hung-up = Lade på
call-lost = Anslutningen bröts

## Settings

settings-title = Inställningar
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (utvecklingsversion, { $build })
settings-avb-interface = AVB-gränssnitt
settings-avb-off = Av
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (bara visning: ingen PTP-klocka)
settings-avb-off-mac = { $interface } (bara visning: AVB är av)
settings-avb-calls = Videosamtal
settings-avb-calls-note = Ring de andra datorerna i det här nätverket som har samtal påslagna i foon, och ta emot deras samtal. foon öppnas när ett samtal ringer. Samtal bär båda sidors kamera och ljud. Utan hörlurar kan den andra sidan höra sig själv.
settings-avb-calls-note-mac = Ring de andra datorerna i det här nätverket som har samtal påslagna i foon, och ta emot deras samtal. Så länge samtal är påslagna startar foon vid inloggning och förblir öppet utan fönster, så att det ringer när ett samtal kommer. Samtal bär båda sidors kamera och ljud. Utan hörlurar kan den andra sidan höra sig själv.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } skickar tystnad: { $error }
settings-avb-audio-error-input = { $stream } spelas inte upp någonstans: { $error }
settings-avb-call-name = Namn i samtal
settings-avb-call-name-note = Namnet andra datorer ser den här under. Tomt blir det datorns namn, { $name }.
avb-could-not-start = Det gick inte att använda { $interface }: { $error }

## foon's own

app-name = foon
