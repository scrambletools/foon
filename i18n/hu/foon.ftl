# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Magyar

## Common

common-cancel = Mégse
common-close = Bezárás
common-more = Továbbiak
overlay-keep-shown = A vezérlők rögzítése
overlay-auto-hide = Lebegő vezérlők a kép fölött

## Calls

action-call = Hívás
action-mute = Némítás
action-unmute = Némítás feloldása
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Itt egy számítógép sem fogad hívásokat
call-calling = Hívás folyamatban…
call-ringing = Kicseng…
call-incoming = Hív téged
call-in-call = Hívásban
call-accept = Fogadás
call-decline = Elutasítás
call-hang-up = Bontás
call-camera = Kamera
call-camera-off = Kamera kikapcsolva
call-interrupted = Akadozik a kapcsolat…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = A mikrofonod hangja nem jut el a hívásba: { $error }
call-speakers-error = A hívás hangja nem jut el a hangszóróidhoz: { $error }
call-microphone-silent = A mikrofonod néma. Ellenőrizd, hogy be van-e kapcsolva, és fel van-e hangosítva.
avb-pipewire-alsa = Telepítsd a pipewire-alsa csomagot, hogy az AVB-adatfolyamok használhassák a hangkiszolgáló mikrofonját és hangszóróit.
call-ended = A hívás véget ért
call-declined = Elutasítva
call-busy = Foglalt, próbáld később
call-no-answer = Nincs válasz
call-unreachable = Nem érhető el
call-unavailable = Nem fogad hívásokat
call-missed = Nem fogadott hívás
call-hung-up = Bontotta a hívást
call-lost = Megszakadt a kapcsolat

## Settings

settings-title = Beállítások
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (fejlesztői változat, { $build })
settings-avb-interface = AVB-csatoló
settings-avb-off = Ki
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (csak listázás: nincs PTP-óra)
settings-avb-off-mac = { $interface } (csak listázás: az AVB ki van kapcsolva)
settings-avb-calls = Videohívások
settings-avb-calls-note = Hívd a hálózat többi számítógépét, amelyeken a foon-ban be vannak kapcsolva a hívások, és fogadd a hívásaikat. A foon megnyílik, amikor hívás érkezik. A hívások mindkét oldal kameráját és hangját viszik. Fejhallgató nélkül a másik oldal hallhatja saját magát.
settings-avb-calls-note-mac = Hívd a hálózat többi számítógépét, amelyeken a foon-ban be vannak kapcsolva a hívások, és fogadd a hívásaikat. Amíg a hívások be vannak kapcsolva, a foon bejelentkezéskor elindul, és ablak nélkül nyitva marad, így megszólal, amikor hívás érkezik. A hívások mindkét oldal kameráját és hangját viszik. Fejhallgató nélkül a másik oldal hallhatja saját magát.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } csendet küld: { $error }
settings-avb-audio-error-input = { $stream } sehol sem szól: { $error }
settings-avb-call-name = Név a hívásokban
settings-avb-call-name-note = Ezen a néven látják ezt a gépet a többiek. Üresen a számítógép neve, { $name }.
avb-could-not-start = A(z) { $interface } csatoló nem használható: { $error }

## foon's own

app-name = foon
