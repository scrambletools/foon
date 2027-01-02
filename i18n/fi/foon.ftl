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
call-incoming-soon = Puhelu on tulossa…
call-in-call = Puhelussa
call-accept = Vastaa
call-decline = Hylkää
call-hang-up = Lopeta puhelu
call-camera = Kamera
call-camera-off = Kamera pois päältä
call-preview-switch = Anna heidän nähdä ja kuulla minut, kun puhelin soi
call-previewing = He näkevät ja kuulevat sinut
call-preview-incoming = He eivät näe eivätkä kuule sinua ennen kuin vastaat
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Yleiset
settings-tab-sound = Ääni
settings-tab-network = Verkko
settings-tab-internet = Internet
settings-tab-appearance = Ulkoasu
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (kehitysversio, { $build })
settings-avb-interface = AVB-liitäntä
settings-avb-off = Pois
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (vain selaus: ei PTP-kelloa)
settings-avb-off-mac = { $interface } (vain selaus: AVB on pois päältä)
settings-avb-calls = Videopuhelut
settings-avb-calls-note = Soita tämän verkon muille tietokoneille, joissa puhelut ovat päällä foonissa, ja vastaa niiden puheluihin. foon avautuu, kun puhelu hälyttää. Puhelut välittävät kummankin puolen kameran ja äänen. Ilman kuulokkeita toinen puoli voi kuulla itsensä.
settings-avb-calls-note-mac = Soita tämän verkon muille tietokoneille, joissa puhelut ovat päällä foonissa, ja vastaa niiden puheluihin. Kun puhelut ovat päällä, foon käynnistyy kirjautuessa ja pysyy auki ilman ikkunaa, joten se hälyttää, kun puhelu tulee. Puhelut välittävät kummankin puolen kameran ja äänen. Ilman kuulokkeita toinen puoli voi kuulla itsensä.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } lähettää hiljaisuutta: { $error }
settings-avb-audio-error-input = { $stream } ei soi missään: { $error }
settings-avb-call-name = Nimi puheluissa
settings-avb-call-name-note = Nimi, jolla muut tietokoneet näkevät tämän. Tyhjänä se on tämän tietokoneen nimi, { $name }.
settings-call-name-note-phone = Nimi, jolla muut näkevät sinut puheluissa. Tyhjänä se on tämän puhelimen nimi, { $name }.
avb-could-not-start = Liitännän { $interface } käyttäminen epäonnistui: { $error }
avb-not-installed = Ei käytettävissä. Jos haluat soittaa tämän verkon tietokoneille, asenna { $packages } osoitteesta foon.run.

## foon's own

app-name = foon
usage-help =
    Käyttö: foon [VALITSIN]

    Videopuhelut tämän AVB-verkon muiden tietokoneiden kanssa. Puhelut
    hälyttävät käynnissä olevassa foonissa, joka käynnistyy tarvittaessa.

    Valitsimet:
      -h, --help        Näytä tämä ohje
      -V, --version     Näytä versio
          --interfaces  Näytä langalliset liitännät ja se, voiko foon
                        ottaa niissä puheluita vastaan
settings-call-interface-note = Langallinen portti, jonka kautta foon löytää muut tietokoneet. Puhelut tarvitsevat portin, jossa on PTP-laitteistokello, kuten Intel I210:ssä.
settings-call-interface-note-mac = Langallinen portti, jonka kautta foon löytää muut tietokoneet. Puhelut kulkevat tämän Macin oman AVB-entiteetin kautta, ja sitä varten portille on otettava AVB käyttöön Ääni- ja MIDI-asetusten verkkolaiteselaimessa.
home-title = Puhelut
mirror-title = Katso, miltä näytät
mirror-none = Kameraa ei löytynyt.
mirror-error = Kameraa ei voitu avata: { $error }
home-calls-off = Puhelut ovat pois päältä. Ota ne käyttöön Asetuksissa, niin voit soittaa täällä oleville muille tietokoneille ja vastata niiden puheluihin.
home-no-interface = Valitse Asetuksissa langallinen portti, jossa muut tietokoneet ovat.
settings-tray = Ilmaisinalueen kuvake
settings-tray-note = foon pysyy ilmaisinalueella, kun sen ikkuna suljetaan, joten puhelut hälyttävät edelleen. Sen valikko avaa foonin ja soittaa muille tietokoneille.
settings-tray-mac = Valikkorivin kohde
settings-tray-note-mac = foon pysyy valikkorivillä, kun sen ikkuna suljetaan, joten puhelut hälyttävät edelleen. Sen valikko avaa foonin ja soittaa muille tietokoneille.
settings-update-held = Päivitys odottaa, kunnes puhelu päättyy.
tray-open = Avaa foon
tray-call = Soita: { $name }
tray-quit = Lopeta foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Tietoja: foon
menu-settings = Asetukset…
menu-services = Palvelut
menu-hide = Kätke foon
menu-hide-others = Kätke muut
menu-show-all = Näytä kaikki
menu-edit = Muokkaa
menu-cut = Leikkaa
menu-copy = Kopioi
menu-paste = Sijoita
menu-select-all = Valitse kaikki
menu-window = Ikkuna
menu-minimize = Pienennä
menu-zoom = Zoomaa
menu-front = Tuo kaikki eteen
settings-camera = Kamera
settings-camera-note = Kamera, jonka puhelut lähettävät. avb-endpointd lähettää sen tämän tietokoneen AVB-entiteetistä.
settings-camera-none = avb-endpointd ei luettele tässä portissa yhtään kameraa, joten puhelut eivät lähetä kuvaa.
settings-camera-note-mac = Kamera, jonka puhelut lähettävät. foon koodaa sen kuvan ja lähettää sen tämän Macin omasta AVB-entiteetistä.
settings-camera-none-mac = Kameraa ei löytynyt, joten puhelut eivät lähetä kuvaa.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Tässä verkossa
home-internet-section = Internetin kautta
home-link-field = Liitä puhelulinkki
home-link-unreadable = Tämä ei ole foonin puhelulinkki.
home-links-note = Luo puhelulinkki ja lähetä se niille, joiden haluat voivan soittaa sinulle. Kuka tahansa, jolla linkki on, voi soittaa tähän tietokoneeseen, kunnes linkki päättyy tai perut sen.
home-links-note-phone = Luo puhelulinkki ja lähetä se niille, joiden haluat voivan soittaa sinulle. Kuka tahansa, jolla linkki on, voi soittaa sinulle, kunnes linkki päättyy tai perut sen.
home-link-make = Luo linkki
home-link-lasting-hour = Tunniksi
home-link-lasting-day = Päiväksi
home-link-lasting-week = Viikoksi
home-link-lasting-always = Kunnes perutaan
home-link-copy = Kopioi linkki
home-link-copied = Kopioitu
home-link-withdraw = Peru linkki
home-link-previews = Näe ja kuule soittaja ennen kuin vastaat
home-computer-previews = Näe ja kuule soittaja ennen kuin vastaat
home-link-ends-minutes = { $count ->
    [one] Päättyy minuutin kuluttua
   *[other] Päättyy { $count } minuutin kuluttua
}
home-link-ends-hours = { $count ->
    [one] Päättyy tunnin kuluttua
   *[other] Päättyy { $count } tunnin kuluttua
}
home-link-ends-days = { $count ->
    [one] Päättyy päivän kuluttua
   *[other] Päättyy { $count } päivän kuluttua
}
home-mailbox-connecting = Yhdistetään puhelupalveluun…
home-mailbox-down = Puhelupalvelua ei tavoiteta, joten linkkisi eivät voi hälyttää täällä. Yritetään uudelleen…
home-too-many-links = Sinulla on jo enimmäismäärä linkkejä. Peru ensin yksi niistä.
# $error is the system's own words, often in English.
internet-could-not-start = Internetpuheluiden käynnistäminen epäonnistui: { $error }
call-camera-none = Kameraa ei löytynyt, joten puhelu ei lähetä kuvaa.
call-camera-error = Kamerasi kuva ei kulje puheluun: { $error }
settings-internet-calls = Internetpuhelut
settings-internet-calls-note = Soita ja ota vastaan puheluita puhelulinkeillä internetin kautta foonin puhelupalvelun välityksellä.
settings-ring-while-closed = Soi, kun foon on suljettu
settings-ring-while-closed-note = Googlen push-palvelu herättää puhelimesi, kun joku soittaa. Se ei saa tietää, kuka soittaa tai millä linkillä.
settings-ring-while-closed-note-apple = Applen push-palvelu herättää puhelimesi, kun joku soittaa. Se ei saa tietää, kuka soittaa tai millä linkillä.
settings-ring-while-closed-note-computer = Googlen push-palvelu herättää tietokoneesi, kun joku soittaa. Se ei saa tietää, kuka soittaa tai millä linkillä.
settings-internet-camera = Internetpuheluiden kamera
settings-internet-camera-none = Kameraa ei löytynyt, joten internetpuhelut eivät lähetä kuvaa.
settings-quality = Internetpuheluiden laatu
settings-quality-note = Heikompi laatu kuluttaa vähemmän dataa molempiin suuntiin. Puhelun aikana se muuttaa vain sitä, mitä lähetät.
settings-quality-full = Kameran täysi tarkkuus
settings-quality-medium = Keskitaso (enintään 720p)
settings-quality-saver = Säästä dataa
settings-internet-microphone = Internetpuheluiden mikrofoni
settings-internet-service = Puhelupalvelu
settings-internet-service-note = Palvelu, jonka kautta puhelulinkkisi hälyttävät: foonin oma tai itse ylläpitämäsi. Puhelut hälyttävät vain tietokoneiden välillä, joissa on määritetty sama palvelu.
settings-microphone-default = Järjestelmän oletus
settings-ring-tone = Soittoääni
# The ring tones' names.
settings-ring-tone-chime = Kellopeli
settings-ring-tone-bell = Kello
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Piippaus
settings-ring-tone-soft = Pehmeä
settings-ring-play = Toista soittoääni
settings-ring-volume = Soittoäänen voimakkuus
settings-ring-volume-note = Kuinka kovaa puhelut hälyttävät.
settings-speaker = Kaiutin
settings-speaker-note = Missä puhelut hälyttävät ja missä kuulet toisen puolen internetpuheluissa.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Koodaa kamerasi kuvan, kun tässä tietokoneessa ei ole laitteistopohjaista videokooderia. foon lataa sen Ciscolta, kun otat sen käyttöön.
settings-openh264-downloading = Ladataan OpenH264:ää Ciscolta…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264:n lataaminen epäonnistui: { $error }
settings-appearance = Ulkoasu
settings-appearance-system = Seuraa järjestelmää
settings-appearance-light = Vaalea
settings-appearance-dark = Tumma
settings-colors = Värit
settings-system-accent = Käytä järjestelmän korostusväriä
settings-omarchy-note = Värit muodostetaan teeman ”{ $theme }” korostusväristä.
settings-system-accent-note = Värit muodostetaan järjestelmän korostusväristä.
settings-system-accent-none = Järjestelmässä ei ole korostusväriä, joten foon käyttää alla valittua.
settings-accent-chosen-note = Värit muodostetaan alla valitusta väristä.
settings-controls = Säätimet
settings-overlay = Kelluvat säätimet
settings-overlay-note = Puhelun painikkeet kelluvat kuvan päällä ja liukuvat pois, kun osoitin on paikallaan tai ikkunan ulkopuolella. Pois päältä ne pysyvät palkissa ikkunan alareunassa.
settings-overlay-delay = Piilotusviive
settings-overlay-delay-note = Kuinka kauan osoitin on paikallaan puhelun päällä, ennen kuin sen painikkeet liukuvat pois.
settings-seconds = { $seconds } s
settings-transparency = Läpinäkyvyys
settings-transparency-note = Kuinka paljon kuvasta näkyy kelluvien säätimien läpi.
settings-percent = { $percent } %
settings-corner-radius = Kulmien pyöristys
settings-corner-radius-note = Valintaikkunoille ja kelluville säätimille.
settings-pixels = { $pixels } px
settings-animations = Animaatiot
settings-animations-note = Liukuvat palkit ja paneelit, kasvavat valintaikkunat ja joustavat painikkeet.
settings-animations-reduced = Pois käytöstä, kun järjestelmä pyytää vähentämään liikettä.
