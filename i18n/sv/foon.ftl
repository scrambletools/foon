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
call-incoming-soon = Ett samtal är på väg…
call-in-call = I ett samtal
call-accept = Svara
call-decline = Avvisa
call-hang-up = Lägg på
call-camera = Kamera
call-camera-off = Kameran är av
call-preview-switch = Låt dem se och höra mig medan det ringer
call-previewing = De kan se och höra dig
call-preview-incoming = De kan inte se eller höra dig förrän du svarar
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Allmänt
settings-tab-sound = Ljud
settings-tab-network = Nätverk
settings-tab-internet = Internet
settings-tab-appearance = Utseende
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
settings-call-name-note-phone = Namnet andra ser i samtal. Tomt blir det telefonens namn, { $name }.
avb-could-not-start = Det gick inte att använda { $interface }: { $error }
avb-not-installed = Inte tillgängligt. Installera { $packages } från foon.run för att ringa datorerna i det här nätverket.

## foon's own

app-name = foon
usage-help =
    Användning: foon [ALTERNATIV]

    Videosamtal med de andra datorerna i det här AVB-nätverket. Samtal
    ringer i den foon-instans som körs, och foon startas vid behov.

    Alternativ:
      -h, --help        Visa den här hjälpen
      -V, --version     Visa versionen
          --interfaces  Visa de trådbundna gränssnitten och om foon kan ta
                        emot samtal på dem
settings-call-interface-note = Den trådbundna port som foon hittar de andra datorerna på. Samtal behöver en port med en PTP-hårdvaruklocka, som den i en Intel I210.
settings-call-interface-note-mac = Den trådbundna port som foon hittar de andra datorerna på. Samtal går via den här Macens egen AVB-entitet, som kräver att AVB är påslaget för porten i nätverksenhetbläddraren i Ljud-/MIDI-inställningar.
home-title = Samtal
mirror-title = Se hur du ser ut
mirror-none = Ingen kamera hittades.
mirror-error = Det gick inte att öppna kameran: { $error }
home-calls-off = Samtal är avstängda. Slå på dem i Inställningar för att ringa de andra datorerna här och ta emot deras samtal.
home-no-interface = Välj i Inställningar den trådbundna port som de andra datorerna finns på.
settings-tray = Ikon i systemfältet
settings-tray-note = foon stannar i systemfältet när fönstret stängs, så samtal ringer ändå. Dess meny öppnar foon och ringer de andra datorerna.
settings-tray-mac = Objekt i menyraden
settings-tray-note-mac = foon stannar i menyraden när fönstret stängs, så samtal ringer ändå. Dess meny öppnar foon och ringer de andra datorerna.
settings-update-held = Uppdateringen väntar tills samtalet är slut.
tray-open = Öppna foon
tray-call = Ring { $name }
tray-quit = Avsluta foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Om foon
menu-settings = Inställningar…
menu-services = Tjänster
menu-hide = Göm foon
menu-hide-others = Göm övriga
menu-show-all = Visa alla
menu-edit = Redigera
menu-cut = Klipp ut
menu-copy = Kopiera
menu-paste = Klistra in
menu-select-all = Markera allt
menu-window = Fönster
menu-minimize = Minimera
menu-zoom = Zooma
menu-front = Lägg alla överst
settings-camera = Kamera
settings-camera-note = Kameran som samtal skickar. avb-endpointd skickar den från den här datorns AVB-entitet.
settings-camera-none = avb-endpointd listar ingen kamera på den här porten, så samtal skickar ingen bild.
settings-camera-note-mac = Kameran som samtal skickar. foon kodar den och skickar den från den här Macens egen AVB-entitet.
settings-camera-none-mac = Ingen kamera hittades, så samtal skickar ingen bild.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = I det här nätverket
home-internet-section = Över internet
home-link-field = Klistra in en samtalslänk
home-link-unreadable = Det är inte en samtalslänk för foon.
home-links-note = Skapa en samtalslänk och skicka den till den som du vill ska höra av sig. Alla som har den kan ringa den här datorn tills den upphör eller du återkallar den.
home-links-note-phone = Skapa en samtalslänk och skicka den till den som du vill ska höra av sig. Alla som har den kan ringa dig tills den upphör eller du återkallar den.
home-link-make = Skapa länk
home-link-lasting-hour = I en timme
home-link-lasting-day = I ett dygn
home-link-lasting-week = I en vecka
home-link-lasting-always = Tills den återkallas
home-link-copy = Kopiera länk
home-link-copied = Kopierad
home-link-withdraw = Återkalla länk
home-link-previews = Se och hör den som ringer innan du svarar
home-computer-previews = Se och hör den som ringer innan du svarar
home-link-ends-minutes = { $count ->
    [one] Upphör om en minut
   *[other] Upphör om { $count } minuter
}
home-link-ends-hours = { $count ->
    [one] Upphör om en timme
   *[other] Upphör om { $count } timmar
}
home-link-ends-days = { $count ->
    [one] Upphör om en dag
   *[other] Upphör om { $count } dagar
}
home-mailbox-connecting = Ansluter till samtalstjänsten…
home-mailbox-down = Når inte samtalstjänsten, så dina länkar kan inte ringa här. Försöker igen…
home-too-many-links = Du har så många länkar som du kan skapa. Återkalla en först.
# $error is the system's own words, often in English.
internet-could-not-start = Internetsamtal kunde inte starta: { $error }
call-camera-none = Ingen kamera hittades, så samtalet skickar ingen bild.
call-camera-error = Din kamera når inte fram till samtalet: { $error }
settings-internet-calls = Internetsamtal
settings-internet-calls-note = Ring och ta emot samtal med samtalslänkar, över internet, via foons samtalstjänst.
settings-ring-while-closed = Ring när foon är stängt
settings-ring-while-closed-note = Googles pushtjänst väcker telefonen när någon ringer. Den får inte veta vem som ringer eller med vilken länk.
settings-ring-while-closed-note-apple = Apples pushtjänst väcker telefonen när någon ringer. Den får inte veta vem som ringer eller med vilken länk.
settings-ring-while-closed-note-computer = Googles pushtjänst väcker datorn när någon ringer. Den får inte veta vem som ringer eller med vilken länk.
settings-internet-camera = Kamera för internetsamtal
settings-internet-camera-none = Ingen kamera hittades, så internetsamtal skickar ingen bild.
settings-quality = Kvalitet på internetsamtal
settings-quality-note = Lägre kvalitet använder mindre data åt båda hållen. Under ett pågående samtal ändras bara det du skickar.
settings-quality-full = Kamerans fulla upplösning
settings-quality-medium = Medel (upp till 720p)
settings-quality-saver = Spara data
settings-internet-microphone = Mikrofon för internetsamtal
settings-internet-service = Samtalstjänst
settings-internet-service-note = Tjänsten som dina samtalslänkar ringer via, foons egen eller en som du kör. Samtal ringer bara mellan datorer som anger samma tjänst.
settings-microphone-default = Systemets standard
settings-ring-tone = Ringsignal
# The ring tones' names.
settings-ring-tone-chime = Klang
settings-ring-tone-bell = Ringklocka
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Pip
settings-ring-tone-soft = Mjuk
settings-ring-play = Spela upp ringsignalen
settings-ring-volume = Ringvolym
settings-ring-volume-note = Hur högt samtal ringer.
settings-speaker = Högtalare
settings-speaker-note = Där samtal ringer och där du hör den andra sidan i internetsamtal.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Kodar din kameras bilder när den här datorn saknar hårdvarukodare för video. foon hämtar det från Cisco när du slår på det.
settings-openh264-downloading = Hämtar OpenH264 från Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Det gick inte att hämta OpenH264: { $error }
settings-appearance = Utseende
settings-appearance-system = Följ systemet
settings-appearance-light = Ljust
settings-appearance-dark = Mörkt
settings-colors = Färger
settings-system-accent = Använd systemets accentfärg
settings-omarchy-note = Färgerna bygger på accentfärgen i ”{ $theme }”.
settings-system-accent-note = Färgerna bygger på systemets accentfärg.
settings-system-accent-none = Systemet har ingen accentfärg, så foon använder den som är vald nedan.
settings-accent-chosen-note = Färgerna bygger på färgen som är vald nedan.
settings-controls = Kontroller
settings-overlay = Svävande kontroller
settings-overlay-note = Samtalets knappar svävar över bilden och glider undan medan pekaren vilar eller är utanför fönstret. Avstängt stannar de i ett fält längst ned.
settings-overlay-delay = Göm efter
settings-overlay-delay-note = Hur länge pekaren vilar över ett samtal innan dess knappar glider undan.
settings-seconds = { $seconds } s
settings-transparency = Genomskinlighet
settings-transparency-note = Hur mycket av bilden som syns genom de svävande kontrollerna.
settings-percent = { $percent } %
settings-corner-radius = Hörnradie
settings-corner-radius-note = För dialogrutor och de svävande kontrollerna.
settings-pixels = { $pixels } px
settings-animations = Animeringar
settings-animations-note = Glidande fält och paneler, växande dialogrutor och fjädrande knappar.
settings-animations-reduced = Av så länge systemet begär minskad rörelse.
