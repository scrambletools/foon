# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Română

## Common

common-cancel = Anulează
common-close = Închide
common-more = Mai multe
overlay-keep-shown = Păstrează comenzile fixate
overlay-auto-hide = Lasă comenzile să plutească deasupra imaginii

## Calls

action-call = Apelează
action-mute = Dezactivează sunetul
action-unmute = Activează sunetul
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Niciun calculator de aici nu primește apeluri
call-calling = Se apelează…
call-ringing = Sună…
call-incoming = Te sună
call-in-call = În apel
call-accept = Răspunde
call-decline = Respinge
call-hang-up = Închide
call-camera = Cameră
call-camera-off = Cameră oprită
call-interrupted = Conexiune întreruptă…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Microfonul tău nu ajunge în apel: { $error }
call-speakers-error = Apelul nu ajunge la difuzoarele tale: { $error }
call-microphone-silent = Microfonul tău e silențios. Verifică dacă este pornit și dat mai tare.
avb-pipewire-alsa = Instalează pipewire-alsa ca fluxurile AVB să poată folosi microfonul și difuzoarele serverului de sunet.
call-ended = Apel încheiat
call-declined = Respins
call-busy = Ocupat, încearcă mai târziu
call-no-answer = Niciun răspuns
call-unreachable = Nu a putut fi contactat
call-unavailable = Nu primește apeluri
call-missed = Apel pierdut
call-hung-up = A închis
call-lost = Conexiunea s-a pierdut

## Settings

settings-title = Configurări
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versiune de dezvoltare, { $build })
settings-avb-interface = Interfață AVB
settings-avb-off = Dezactivat
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (doar listare: fără ceas PTP)
settings-avb-off-mac = { $interface } (doar listare: AVB este dezactivat)
settings-avb-calls = Apeluri video
settings-avb-calls-note = Apelează celelalte calculatoare din această rețea care au apelurile pornite în foon și răspunde la apelurile lor. foon se deschide când sună un apel. Apelurile transmit camera și sunetul fiecărei părți. Fără căști, cealaltă parte se poate auzi pe sine.
settings-avb-calls-note-mac = Apelează celelalte calculatoare din această rețea care au apelurile pornite în foon și răspunde la apelurile lor. Cât timp apelurile sunt pornite, foon pornește la autentificare și rămâne deschis fără fereastră, ca să sune când vine un apel. Apelurile transmit camera și sunetul fiecărei părți. Fără căști, cealaltă parte se poate auzi pe sine.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } trimite liniște: { $error }
settings-avb-audio-error-input = { $stream } nu se redă nicăieri: { $error }
settings-avb-call-name = Nume în apeluri
settings-avb-call-name-note = Numele sub care celelalte calculatoare îl văd pe acesta. Gol, este numele acestui calculator, { $name }.
avb-could-not-start = Nu s-a putut folosi { $interface }: { $error }

## foon's own

app-name = foon
