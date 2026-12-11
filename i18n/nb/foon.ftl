# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Norsk bokmål

## Common

common-cancel = Avbryt
common-close = Lukk
common-more = Mer
overlay-keep-shown = Fest kontrollene
overlay-auto-hide = La kontrollene sveve over bildet

## Calls

action-call = Ring
action-mute = Slå av lyden
action-unmute = Slå på lyden
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Ingen datamaskiner her tar imot anrop
call-calling = Ringer…
call-ringing = Det ringer…
call-incoming = Ringer deg
call-in-call = I en samtale
call-accept = Svar
call-decline = Avvis
call-hang-up = Legg på
call-camera = Kamera
call-camera-off = Kamera av
call-interrupted = Forbindelsen er ustabil…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Mikrofonen din når ikke fram til anropet: { $error }
call-speakers-error = Anropet når ikke fram til høyttalerne dine: { $error }
call-microphone-silent = Mikrofonen din er stille. Sjekk at den er på og skrudd opp.
avb-pipewire-alsa = Installer pipewire-alsa, så AVB-strømmer kan bruke lydtjenerens mikrofon og høyttalere.
call-ended = Samtalen er avsluttet
call-declined = Avvist
call-busy = Opptatt, prøv igjen senere
call-no-answer = Ikke svar
call-unreachable = Kunne ikke nås
call-unavailable = Tar ikke imot anrop
call-missed = Tapt anrop
call-hung-up = La på
call-lost = Forbindelsen ble brutt

## Settings

settings-title = Innstillinger
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (utviklerversjon, { $build })
settings-avb-interface = AVB-grensesnitt
settings-avb-off = Av
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (bare visning: ingen PTP-klokke)
settings-avb-off-mac = { $interface } (bare visning: AVB er av)
settings-avb-calls = Videosamtaler
settings-avb-calls-note = Ring de andre datamaskinene på dette nettverket som har anrop slått på i foon, og ta imot anropene deres. foon åpnes når et anrop ringer. Samtaler bærer kamera og lyd fra begge sider. Uten hodetelefoner kan den andre siden høre seg selv.
settings-avb-calls-note-mac = Ring de andre datamaskinene på dette nettverket som har anrop slått på i foon, og ta imot anropene deres. Så lenge anrop er slått på, starter foon ved pålogging og holder seg åpen uten vindu, så den ringer når et anrop kommer. Samtaler bærer kamera og lyd fra begge sider. Uten hodetelefoner kan den andre siden høre seg selv.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } sender stillhet: { $error }
settings-avb-audio-error-input = { $stream } spilles ikke av noe sted: { $error }
settings-avb-call-name = Navn i samtaler
settings-avb-call-name-note = Navnet andre datamaskiner ser denne under. Tomt blir det datamaskinens navn, { $name }.
avb-could-not-start = Kunne ikke bruke { $interface }: { $error }

## foon's own

app-name = foon
