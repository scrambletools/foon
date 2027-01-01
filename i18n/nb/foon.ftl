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
call-incoming-soon = Et anrop er på vei…
call-in-call = I en samtale
call-accept = Svar
call-decline = Avvis
call-hang-up = Legg på
call-camera = Kamera
call-camera-off = Kamera av
call-preview-switch = La dem se og høre meg mens det ringer
call-previewing = De kan se og høre deg
call-preview-incoming = De kan ikke se eller høre deg før du svarer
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Generelt
settings-tab-sound = Lyd
settings-tab-network = Nettverk
settings-tab-internet = Internett
settings-tab-appearance = Utseende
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
settings-call-name-note-phone = Navnet andre ser i samtaler. Tomt blir det telefonens navn, { $name }.
avb-could-not-start = Kunne ikke bruke { $interface }: { $error }
avb-not-installed = Ikke tilgjengelig. Installer { $packages } fra foon.run for å ringe datamaskinene på dette nettverket.

## foon's own

app-name = foon
usage-help =
    Bruk: foon [VALG]

    Videosamtaler med de andre datamaskinene på dette AVB-nettverket.
    Anrop ringer i foon-instansen som kjører, og foon startes ved behov.

    Valg:
      -h, --help        Vis denne hjelpen
      -V, --version     Vis versjonen
          --interfaces  Vis de kablede grensesnittene, og om foon kan ta
                        imot anrop på dem
settings-call-interface-note = Den kablede porten foon finner de andre datamaskinene på. Samtaler trenger en port med en PTP-maskinvareklokke, som den i en Intel I210.
settings-call-interface-note-mac = Den kablede porten foon finner de andre datamaskinene på. Samtaler går gjennom denne Macens egen AVB-entitet, som krever at AVB er slått på for porten i vinduet Nettverksenheter i Lyd- og MIDI-oppsett.
home-title = Samtaler
mirror-title = Se hvordan du ser ut
mirror-none = Fant ikke noe kamera.
mirror-error = Kunne ikke åpne kameraet: { $error }
home-calls-off = Anrop er slått av. Slå dem på i Innstillinger for å ringe de andre datamaskinene her og ta imot anropene deres.
home-no-interface = Velg i Innstillinger den kablede porten de andre datamaskinene er på.
settings-tray = Ikon i systemstatusfeltet
settings-tray-note = foon blir i systemstatusfeltet når vinduet lukkes, så anrop fortsatt ringer. Menyen åpner foon og ringer de andre datamaskinene.
settings-tray-mac = Ikon i menylinjen
settings-tray-note-mac = foon blir i menylinjen når vinduet lukkes, så anrop fortsatt ringer. Menyen åpner foon og ringer de andre datamaskinene.
settings-update-held = Oppdateringen venter til samtalen er ferdig.
tray-open = Åpne foon
tray-call = Ring { $name }
tray-quit = Avslutt foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Om foon
menu-settings = Innstillinger…
menu-services = Tjenester
menu-hide = Skjul foon
menu-hide-others = Skjul andre
menu-show-all = Vis alle
menu-edit = Rediger
menu-cut = Klipp ut
menu-copy = Kopier
menu-paste = Lim inn
menu-select-all = Marker alt
menu-window = Vindu
menu-minimize = Minimer
menu-zoom = Zoom
menu-front = Legg alle fremst
settings-camera = Kamera
settings-camera-note = Kameraet samtaler sender. avb-endpointd sender det fra denne datamaskinens AVB-entitet.
settings-camera-none = avb-endpointd viser ikke noe kamera på denne porten, så samtaler sender ikke noe bilde.
settings-camera-note-mac = Kameraet samtaler sender. foon koder det og sender det fra denne Macens egen AVB-entitet.
settings-camera-none-mac = Fant ikke noe kamera, så samtaler sender ikke noe bilde.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = På dette nettverket
home-internet-section = Over internett
home-link-field = Lim inn en anropslenke
home-link-unreadable = Det er ikke en anropslenke fra foon.
home-links-note = Lag en anropslenke og send den til dem du vil høre fra. Alle som har den, kan ringe denne datamaskinen til den utløper eller du trekker den tilbake.
home-links-note-phone = Lag en anropslenke og send den til dem du vil høre fra. Alle som har den, kan ringe deg til den utløper eller du trekker den tilbake.
home-link-make = Lag lenke
home-link-lasting-hour = I en time
home-link-lasting-day = I et døgn
home-link-lasting-week = I en uke
home-link-lasting-always = Til den trekkes tilbake
home-link-copy = Kopier lenke
home-link-copied = Kopiert
home-link-withdraw = Trekk tilbake lenke
home-link-previews = Se og hør den som ringer før du svarer
home-computer-previews = Se og hør den som ringer før du svarer
home-link-ends-minutes = { $count ->
    [one] Utløper om et minutt
   *[other] Utløper om { $count } minutter
}
home-link-ends-hours = { $count ->
    [one] Utløper om en time
   *[other] Utløper om { $count } timer
}
home-link-ends-days = { $count ->
    [one] Utløper om en dag
   *[other] Utløper om { $count } dager
}
home-mailbox-connecting = Kobler til anropstjenesten…
home-mailbox-down = Når ikke anropstjenesten, så lenkene dine kan ikke ringe her. Prøver igjen…
home-too-many-links = Du har så mange lenker som du kan lage. Trekk tilbake en først.
# $error is the system's own words, often in English.
internet-could-not-start = Internettsamtaler kunne ikke starte: { $error }
call-camera-none = Fant ikke noe kamera, så samtalen sender ikke noe bilde.
call-camera-error = Kameraet ditt når ikke fram til anropet: { $error }
settings-internet-calls = Internettsamtaler
settings-internet-calls-note = Ring og ta imot anrop med anropslenker, over internett, gjennom foons anropstjeneste.
settings-ring-while-closed = Ring når foon er lukket
settings-ring-while-closed-note = Googles push-tjeneste vekker telefonen når noen ringer. Den får ikke vite hvem som ringer, eller med hvilken lenke.
settings-ring-while-closed-note-apple = Apples push-tjeneste vekker telefonen når noen ringer. Den får ikke vite hvem som ringer, eller med hvilken lenke.
settings-ring-while-closed-note-computer = Googles push-tjeneste vekker datamaskinen når noen ringer. Den får ikke vite hvem som ringer, eller med hvilken lenke.
settings-internet-camera = Kamera for internettsamtaler
settings-internet-camera-none = Fant ikke noe kamera, så internettsamtaler sender ikke noe bilde.
settings-quality = Kvalitet på internettsamtaler
settings-quality-note = Lavere kvalitet bruker mindre data begge veier. I en pågående samtale endrer den bare det du sender.
settings-quality-full = Kameraets fulle oppløsning
settings-quality-medium = Middels (opptil 720p)
settings-quality-saver = Spar data
settings-internet-microphone = Mikrofon for internettsamtaler
settings-internet-service = Anropstjeneste
settings-internet-service-note = Tjenesten anropslenkene dine ringer gjennom, foons egen eller en du kjører selv. Anrop ringer bare mellom datamaskiner som angir den samme.
settings-microphone-default = Systemets standard
settings-ring-tone = Ringetone
# The ring tones' names.
settings-ring-tone-chime = Klokkespill
settings-ring-tone-bell = Ringeklokke
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Pip
settings-ring-tone-soft = Myk
settings-ring-play = Spill av ringetonen
settings-ring-volume = Ringevolum
settings-ring-volume-note = Hvor høyt anrop ringer.
settings-speaker = Høyttaler
settings-speaker-note = Hvor anrop ringer, og hvor du hører den andre siden i internettsamtaler.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Koder bildene fra kameraet ditt når denne datamaskinen ikke har noen maskinvarebasert videokoder. foon laster det ned fra Cisco når du slår det på.
settings-openh264-downloading = Laster ned OpenH264 fra Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Kunne ikke laste ned OpenH264: { $error }
settings-appearance = Utseende
settings-appearance-system = Følg systemet
settings-appearance-light = Lys
settings-appearance-dark = Mørk
settings-colors = Farger
settings-system-accent = Bruk aksentfargen fra systemet
settings-omarchy-note = Fargene bygger på aksentfargen i «{ $theme }».
settings-system-accent-note = Fargene bygger på systemets aksentfarge.
settings-system-accent-none = Systemet har ingen aksentfarge, så foon bruker den som er valgt nedenfor.
settings-accent-chosen-note = Fargene bygger på fargen som er valgt nedenfor.
settings-controls = Kontroller
settings-overlay = Svevende kontroller
settings-overlay-note = Knappene i en samtale svever over bildet og glir bort mens pekeren hviler eller er utenfor vinduet. Når det er av, blir de liggende i en linje nederst.
settings-overlay-delay = Skjul etter
settings-overlay-delay-note = Hvor lenge pekeren hviler over en samtale før knappene glir bort.
settings-seconds = { $seconds } s
settings-transparency = Gjennomsiktighet
settings-transparency-note = Hvor mye av bildet som synes gjennom de svevende kontrollene.
settings-percent = { $percent } %
settings-corner-radius = Hjørneradius
settings-corner-radius-note = For dialogbokser og de svevende kontrollene.
settings-pixels = { $pixels } px
settings-animations = Animasjoner
settings-animations-note = Glidende linjer og paneler, voksende dialogbokser og fjærende knapper.
settings-animations-reduced = Av så lenge systemet ber om redusert bevegelse.
