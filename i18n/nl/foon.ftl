# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Nederlands

## Common

common-cancel = Annuleren
common-close = Sluiten
common-more = Meer
overlay-keep-shown = Bediening vastzetten
overlay-auto-hide = Bediening over het beeld laten zweven

## Calls

action-call = Bellen
action-mute = Geluid uit
action-unmute = Geluid aan
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Geen computer hier neemt gesprekken aan
call-calling = Bellen…
call-ringing = Gaat over…
call-incoming = Belt je
call-in-call = In gesprek
call-accept = Opnemen
call-decline = Weigeren
call-hang-up = Ophangen
call-camera = Camera
call-camera-off = Camera uit
call-interrupted = Verbinding onderbroken…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Je microfoon komt niet in het gesprek: { $error }
call-speakers-error = Het gesprek komt niet uit je luidsprekers: { $error }
call-microphone-silent = Je microfoon is stil. Controleer of hij aanstaat en het volume omhoog staat.
avb-pipewire-alsa = Installeer pipewire-alsa, zodat AVB-streams de microfoon en luidsprekers van de geluidsserver kunnen gebruiken.
call-ended = Gesprek beëindigd
call-declined = Geweigerd
call-busy = In gesprek, probeer het later nog eens
call-no-answer = Geen antwoord
call-unreachable = Niet bereikbaar
call-unavailable = Neemt geen gesprekken aan
call-missed = Gemiste oproep
call-hung-up = Opgehangen
call-lost = De verbinding is verbroken

## Settings

settings-title = Instellingen
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (ontwikkelversie, { $build })
settings-avb-interface = AVB-interface
settings-avb-off = Uit
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (alleen bekijken: geen PTP-klok)
settings-avb-off-mac = { $interface } (alleen bekijken: AVB staat uit)
settings-avb-calls = Videogesprekken
settings-avb-calls-note = Bel de andere computers in dit netwerk waarop gesprekken in foon aanstaan, en neem hun gesprekken aan. foon opent zodra er een gesprek binnenkomt. Gesprekken dragen de camera en het geluid van beide kanten. Zonder koptelefoon hoort de andere kant zichzelf misschien.
settings-avb-calls-note-mac = Bel de andere computers in dit netwerk waarop gesprekken in foon aanstaan, en neem hun gesprekken aan. Zolang gesprekken aanstaan, start foon bij het inloggen en blijft het zonder venster open, zodat het overgaat als er een gesprek binnenkomt. Gesprekken dragen de camera en het geluid van beide kanten. Zonder koptelefoon hoort de andere kant zichzelf misschien.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } stuurt stilte: { $error }
settings-avb-audio-error-input = { $stream } speelt nergens af: { $error }
settings-avb-call-name = Naam in gesprekken
settings-avb-call-name-note = Hoe andere computers deze zien. Leeg is het de naam van deze computer, { $name }.
avb-could-not-start = Kan { $interface } niet gebruiken: { $error }

## foon's own

app-name = foon
