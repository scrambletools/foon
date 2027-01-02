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
call-incoming-soon = Hívás érkezik…
call-in-call = Hívásban
call-accept = Fogadás
call-decline = Elutasítás
call-hang-up = Bontás
call-camera = Kamera
call-camera-off = Kamera kikapcsolva
call-preview-switch = Hadd lássanak és halljanak, amíg cseng
call-previewing = Látnak és hallanak téged
call-preview-incoming = Amíg nem fogadod a hívást, nem látnak és nem hallanak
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Általános
settings-tab-sound = Hang
settings-tab-network = Hálózat
settings-tab-internet = Internet
settings-tab-appearance = Megjelenés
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
settings-call-name-note-phone = Ezen a néven látnak mások a hívásokban. Üresen a telefon neve, { $name }.
avb-could-not-start = A(z) { $interface } csatoló nem használható: { $error }
avb-not-installed = Nem érhető el. A hálózat számítógépeinek hívásához telepítsd a foon.run oldalról: { $packages }.

## foon's own

app-name = foon
usage-help =
    Használat: foon [KAPCSOLÓ]

    Videohívások a többi számítógéppel ezen az AVB-hálózaton. A hívások a
    futó foon-ban csengenek; a foon szükség esetén elindul.

    Kapcsolók:
      -h, --help        A súgó megjelenítése
      -V, --version     A verzió megjelenítése
          --interfaces  A vezetékes csatolók megjelenítése, és hogy a foon
                        fogadhat-e rajtuk hívásokat
settings-call-interface-note = A vezetékes port, amelyen a foon megtalálja a többi számítógépet. A hívásokhoz a portnak PTP-hardverórára van szüksége, például egy Intel I210-esére.
settings-call-interface-note-mac = A vezetékes port, amelyen a foon megtalálja a többi számítógépet. A hívások e Mac saját AVB-entitásán keresztül zajlanak, ezért a porton be kell kapcsolni az AVB-t az Audio MIDI beállító alkalmazás Hálózatieszközök-böngészőjében.
home-title = Hívások
mirror-title = Nézd meg, hogy nézel ki
mirror-none = Nem található kamera.
mirror-error = Nem sikerült megnyitni a kamerát: { $error }
home-calls-off = A hívások ki vannak kapcsolva. Kapcsold be őket a Beállításokban, hogy hívhasd az itteni többi számítógépet, és fogadhasd a hívásaikat.
home-no-interface = A Beállításokban válaszd ki azt a vezetékes portot, amelyen a többi számítógép van.
settings-tray = Tálcaikon
settings-tray-note = A foon az ablaka bezárása után is a tálcán marad, így a hívások továbbra is csengenek. A menüjéből megnyitható a foon, és felhívható a többi számítógép.
settings-tray-mac = Menüsorelem
settings-tray-note-mac = A foon az ablaka bezárása után is a menüsorban marad, így a hívások továbbra is csengenek. A menüjéből megnyitható a foon, és felhívható a többi számítógép.
settings-update-held = A frissítés megvárja a hívás végét.
tray-open = foon megnyitása
tray-call = { $name } hívása
tray-quit = Kilépés a foon alkalmazásból
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = A foon névjegye
menu-settings = Beállítások…
menu-services = Szolgáltatások
menu-hide = foon elrejtése
menu-hide-others = Többi elrejtése
menu-show-all = Az összes megjelenítése
menu-edit = Szerkesztés
menu-cut = Kivágás
menu-copy = Másolás
menu-paste = Beillesztés
menu-select-all = Az összes kijelölése
menu-window = Ablak
menu-minimize = Kis méret
menu-zoom = Nagyítás/kicsinyítés
menu-front = Az összes előtérbe hozása
settings-camera = Kamera
settings-camera-note = A kamera, amelyet a hívások küldenek. Az avb-endpointd e számítógép AVB-entitásáról küldi.
settings-camera-none = Az avb-endpointd ezen a porton nem listáz kamerát, így a hívások nem küldenek képet.
settings-camera-note-mac = A kamera, amelyet a hívások küldenek; a foon kódolja, és e Mac saját AVB-entitásáról küldi.
settings-camera-none-mac = Nem található kamera, így a hívások nem küldenek képet.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Ezen a hálózaton
home-internet-section = Interneten keresztül
home-link-field = Hívási link beillesztése
home-link-unreadable = Ez nem foon hívási link.
home-links-note = Hozz létre egy hívási linket, és küldd el annak, akitől hívást vársz. Bárki, akinél megvan, felhívhatja ezt a számítógépet, amíg a link le nem jár, vagy vissza nem vonod.
home-links-note-phone = Hozz létre egy hívási linket, és küldd el annak, akitől hívást vársz. Bárki, akinél megvan, felhívhat téged, amíg a link le nem jár, vagy vissza nem vonod.
home-link-make = Link létrehozása
home-link-lasting-hour = Egy órára
home-link-lasting-day = Egy napra
home-link-lasting-week = Egy hétre
home-link-lasting-always = Visszavonásig
home-link-copy = Link másolása
home-link-copied = Másolva
home-link-withdraw = Link visszavonása
home-link-previews = Lásd és halld a hívót, mielőtt fogadod
home-computer-previews = Lásd és halld a hívót, mielőtt fogadod
home-link-ends-minutes = { $count ->
    [one] Egy perc múlva lejár
   *[other] { $count } perc múlva lejár
}
home-link-ends-hours = { $count ->
    [one] Egy óra múlva lejár
   *[other] { $count } óra múlva lejár
}
home-link-ends-days = { $count ->
    [one] Egy nap múlva lejár
   *[other] { $count } nap múlva lejár
}
home-mailbox-connecting = Kapcsolódás a hívásszolgáltatáshoz…
home-mailbox-down = A hívásszolgáltatás nem érhető el, így a linkjeid nem csengethetnek itt. Újrapróbálkozás…
home-too-many-links = Már annyi linked van, amennyit csak létrehozhatsz. Előbb vonj vissza egyet.
# $error is the system's own words, often in English.
internet-could-not-start = Az internetes hívásokat nem sikerült elindítani: { $error }
call-camera-none = Nem található kamera, így a hívás nem küld képet.
call-camera-error = A kamerád képe nem jut el a hívásba: { $error }
settings-internet-calls = Internetes hívások
settings-internet-calls-note = Hívj másokat, és fogadj hívásokat hívási linkekkel az interneten keresztül, a foon hívásszolgáltatásán át.
settings-ring-while-closed = Csörgés akkor is, ha a foon be van zárva
settings-ring-while-closed-note = Ha valaki hív, a Google értesítési szolgáltatása felébreszti a telefonodat. Azt nem tudja meg, hogy ki hív, és azt sem, melyik linkkel.
settings-ring-while-closed-note-apple = Ha valaki hív, az Apple értesítési szolgáltatása felébreszti a telefonodat. Azt nem tudja meg, hogy ki hív, és azt sem, melyik linkkel.
settings-ring-while-closed-note-computer = Ha valaki hív, a Google értesítési szolgáltatása felébreszti a számítógépedet. Azt nem tudja meg, hogy ki hív, és azt sem, melyik linkkel.
settings-internet-camera = Kamera az internetes hívásokhoz
settings-internet-camera-none = Nem található kamera, így az internetes hívások nem küldenek képet.
settings-quality = Az internetes hívások minősége
settings-quality-note = A gyengébb minőség mindkét irányban kevesebb adatot használ. Folyamatban lévő hívásban csak azt módosítja, amit Ön küld.
settings-quality-full = A kamera teljes felbontása
settings-quality-medium = Közepes (legfeljebb 720p)
settings-quality-saver = Adattakarékos
settings-internet-microphone = Mikrofon az internetes hívásokhoz
settings-internet-service = Hívásszolgáltatás
settings-internet-service-note = A szolgáltatás, amelyen keresztül a hívási linkjeid csengetnek: a foon saját szolgáltatása vagy egy általad futtatott. Hívás csak olyan számítógépek között cseng, amelyeken ugyanaz a szolgáltatás van megadva.
settings-microphone-default = A rendszer alapértelmezett mikrofonja
settings-ring-tone = Csengőhang
# The ring tones' names.
settings-ring-tone-chime = Csilingelés
settings-ring-tone-bell = Csengő
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Pittyegés
settings-ring-tone-soft = Lágy
settings-ring-play = A csengőhang lejátszása
settings-ring-volume = Csengetés hangereje
settings-ring-volume-note = Milyen hangosan csengenek a hívások.
settings-speaker = Hangszóró
settings-speaker-note = Hol csengenek a hívások, és hol hallod a másik felet az internetes hívásokban.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Kódolja a kamerád képét, ha ennek a számítógépnek nincs hardveres videokódolója. A foon letölti a Ciscótól, amikor bekapcsolod.
settings-openh264-downloading = Az OpenH264 letöltése a Ciscótól…
# $error is the system's own words, often in English.
settings-openh264-failed = Nem sikerült letölteni az OpenH264-et: { $error }
settings-appearance = Megjelenés
settings-appearance-system = A rendszer szerint
settings-appearance-light = Világos
settings-appearance-dark = Sötét
settings-colors = Színek
settings-system-accent = A rendszer kiemelőszínének használata
settings-omarchy-note = A színek az Omarchy-téma („{ $theme }”) kiemelőszínéből készülnek.
settings-system-accent-note = A színek a rendszer kiemelőszínéből készülnek.
settings-system-accent-none = A rendszernek nincs kiemelőszíne, ezért a foon az alább kiválasztott színt használja.
settings-accent-chosen-note = A színek az alább kiválasztott színből készülnek.
settings-controls = Vezérlők
settings-overlay = Lebegő vezérlők
settings-overlay-note = A hívás gombjai a kép fölött lebegnek, és eltűnnek, amíg a mutató nem mozdul, vagy az ablakon kívül van. Kikapcsolva egy sávban maradnak az ablak alján.
settings-overlay-delay = Elrejtés késleltetése
settings-overlay-delay-note = Mennyi ideig kell a mutatónak mozdulatlanul állnia a hívás fölött, mielőtt a gombjai eltűnnek.
settings-seconds = { $seconds } mp
settings-transparency = Átlátszóság
settings-transparency-note = Mennyire látszik át a kép a lebegő vezérlőkön.
settings-percent = { $percent }%
settings-corner-radius = Sarkok lekerekítése
settings-corner-radius-note = A párbeszédpanelekhez és a lebegő vezérlőkhöz.
settings-pixels = { $pixels } px
settings-animations = Animációk
settings-animations-note = Becsúszó sávok és panelek, kinyíló párbeszédpanelek és rugalmas gombok.
settings-animations-reduced = Kikapcsolva, amíg a rendszer csökkentett mozgást kér.
