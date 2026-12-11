# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Dansk

## Common

common-cancel = Annuller
common-close = Luk
common-more = Mere
overlay-keep-shown = Fastgør betjeningsknapperne
overlay-auto-hide = Lad betjeningsknapperne svæve over billedet

## Calls

action-call = Ring op
action-mute = Slå lyd fra
action-unmute = Slå lyd til
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Ingen computere her tager imod opkald
call-calling = Ringer op…
call-ringing = Ringer…
call-incoming = Ringer til dig
call-in-call = I et opkald
call-accept = Besvar
call-decline = Afvis
call-hang-up = Læg på
call-camera = Kamera
call-camera-off = Kamera slukket
call-interrupted = Forbindelsen er ustabil…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Din mikrofon når ikke frem til opkaldet: { $error }
call-speakers-error = Opkaldet når ikke frem til dine højttalere: { $error }
call-microphone-silent = Din mikrofon er tavs. Tjek, at den er tændt og skruet op.
avb-pipewire-alsa = Installer pipewire-alsa, så AVB-streams kan bruge lydserverens mikrofon og højttalere.
call-ended = Opkald afsluttet
call-declined = Afvist
call-busy = Optaget, prøv igen senere
call-no-answer = Intet svar
call-unreachable = Kunne ikke nås
call-unavailable = Tager ikke imod opkald
call-missed = Ubesvaret opkald
call-hung-up = Lagde på
call-lost = Forbindelsen blev afbrudt

## Settings

settings-title = Indstillinger
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (udviklingsversion, { $build })
settings-avb-interface = AVB-grænseflade
settings-avb-off = Fra
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (kun visning: intet PTP-ur)
settings-avb-off-mac = { $interface } (kun visning: AVB er slået fra)
settings-avb-calls = Videoopkald
settings-avb-calls-note = Ring til de andre computere på dette netværk, der har opkald slået til i foon, og tag imod deres opkald. foon åbner, når et opkald ringer. Opkald bærer begge siders kamera og lyd. Uden hovedtelefoner kan den anden side høre sig selv.
settings-avb-calls-note-mac = Ring til de andre computere på dette netværk, der har opkald slået til i foon, og tag imod deres opkald. Mens opkald er slået til, starter foon ved login og forbliver åben uden vindue, så det ringer, når et opkald kommer. Opkald bærer begge siders kamera og lyd. Uden hovedtelefoner kan den anden side høre sig selv.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } sender stilhed: { $error }
settings-avb-audio-error-input = { $stream } afspilles ingen steder: { $error }
settings-avb-call-name = Navn i opkald
settings-avb-call-name-note = Det navn andre computere ser denne under. Tomt er det computerens navn, { $name }.
avb-could-not-start = { $interface } kunne ikke bruges: { $error }

## foon's own

app-name = foon
