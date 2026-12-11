# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Suomi

## Common

common-cancel = Peruuta
common-close = Sulje
common-more = Lisää
overlay-keep-shown = Kiinnitä säätimet
overlay-auto-hide = Kelluta säätimiä kuvan päällä

## Calls

action-call = Soita
action-mute = Mykistä
action-unmute = Poista mykistys
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Mikään tietokone täällä ei ota puheluita vastaan
call-calling = Soitetaan…
call-ringing = Hälyttää…
call-incoming = Soittaa sinulle
call-in-call = Puhelussa
call-accept = Vastaa
call-decline = Hylkää
call-hang-up = Lopeta puhelu
call-camera = Kamera
call-camera-off = Kamera pois päältä
call-interrupted = Yhteydessä on katkos…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Mikrofonisi ääni ei kulje puheluun: { $error }
call-speakers-error = Puhelun ääni ei kulje kaiuttimiisi: { $error }
call-microphone-silent = Mikrofonisi on hiljaa. Tarkista, että se on päällä ja äänenvoimakkuus ylhäällä.
avb-pipewire-alsa = Asenna pipewire-alsa, jotta AVB-virrat voivat käyttää äänipalvelimen mikrofonia ja kaiuttimia.
call-ended = Puhelu päättyi
call-declined = Hylätty
call-busy = Varattu, yritä myöhemmin uudelleen
call-no-answer = Ei vastausta
call-unreachable = Ei tavoitettu
call-unavailable = Ei ota puheluita vastaan
call-missed = Vastaamaton puhelu
call-hung-up = Lopetti puhelun
call-lost = Yhteys katkesi

## Settings

settings-title = Asetukset
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (kehitysversio, { $build })
settings-avb-interface = AVB-liitäntä
settings-avb-off = Pois
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (vain selaus: ei PTP-kelloa)
settings-avb-off-mac = { $interface } (vain selaus: AVB on pois päältä)
settings-avb-calls = Videopuhelut
settings-avb-calls-note = Soita tämän verkon muille tietokoneille, joissa puhelut ovat päällä foonssa, ja vastaa niiden puheluihin. foon avautuu, kun puhelu hälyttää. Puhelut välittävät kummankin puolen kameran ja äänen. Ilman kuulokkeita toinen puoli voi kuulla itsensä.
settings-avb-calls-note-mac = Soita tämän verkon muille tietokoneille, joissa puhelut ovat päällä foonssa, ja vastaa niiden puheluihin. Kun puhelut ovat päällä, foon käynnistyy kirjautuessa ja pysyy auki ilman ikkunaa, joten se hälyttää, kun puhelu tulee. Puhelut välittävät kummankin puolen kameran ja äänen. Ilman kuulokkeita toinen puoli voi kuulla itsensä.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } lähettää hiljaisuutta: { $error }
settings-avb-audio-error-input = { $stream } ei soi missään: { $error }
settings-avb-call-name = Nimi puheluissa
settings-avb-call-name-note = Nimi, jolla muut tietokoneet näkevät tämän. Tyhjänä se on tämän tietokoneen nimi, { $name }.
avb-could-not-start = Liitännän { $interface } käyttäminen epäonnistui: { $error }

## foon's own

app-name = foon
