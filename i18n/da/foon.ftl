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
call-incoming-soon = Der er et opkald på vej…
call-in-call = I et opkald
call-accept = Besvar
call-decline = Afvis
call-hang-up = Læg på
call-camera = Kamera
call-camera-off = Kamera slukket
call-preview-switch = Lad dem se og høre mig, mens det ringer
call-previewing = De kan se og høre dig
call-preview-incoming = De kan ikke se eller høre dig, før du besvarer opkaldet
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Generelt
settings-tab-sound = Lyd
settings-tab-network = Netværk
settings-tab-internet = Internet
settings-tab-appearance = Udseende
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
settings-call-name-note-phone = Det navn andre ser dig under i opkald. Tomt er det telefonens navn, { $name }.
avb-could-not-start = { $interface } kunne ikke bruges: { $error }
avb-not-installed = Ikke tilgængelig. Installer { $packages } fra foon.run for at ringe til computerne på dette netværk.

## foon's own

app-name = foon
usage-help =
    Brug: foon [TILVALG]

    Videoopkald med de andre computere på dette AVB-netværk. Opkald ringer
    på den kørende foon, som starter, hvis det er nødvendigt.

    Tilvalg:
      -h, --help        Vis denne hjælp
      -V, --version     Vis versionen
          --interfaces  Vis de kablede grænseflader, og om foon kan tage
                        imod opkald på dem
settings-call-interface-note = Den kablede port, foon finder de andre computere på. Opkald kræver en port med et PTP-hardwareur, som det i en Intel I210.
settings-call-interface-note-mac = Den kablede port, foon finder de andre computere på. Opkald går gennem denne Macs egen AVB-entitet, som kræver, at AVB er slået til for porten i netværksenhedsbrowseren i appen Indstil lyd og MIDI.
home-title = Opkald
mirror-title = Se, hvordan du ser ud
mirror-none = Intet kamera fundet.
mirror-error = Kameraet kunne ikke åbnes: { $error }
home-calls-off = Opkald er slået fra. Slå dem til i Indstillinger for at ringe til de andre computere her og tage imod deres opkald.
home-no-interface = Vælg den kablede port, de andre computere er på, i Indstillinger.
settings-tray = Ikon i systembakken
settings-tray-note = foon bliver i systembakken, når vinduet lukkes, så opkald stadig ringer. Dens menu åbner foon og ringer til de andre computere.
settings-tray-mac = Ikon i menulinjen
settings-tray-note-mac = foon bliver i menulinjen, når vinduet lukkes, så opkald stadig ringer. Dens menu åbner foon og ringer til de andre computere.
settings-update-held = Opdateringen venter, til opkaldet er slut.
tray-open = Åbn foon
tray-call = Ring til { $name }
tray-quit = Slut foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Om foon
menu-settings = Indstillinger…
menu-services = Tjenester
menu-hide = Skjul foon
menu-hide-others = Skjul andre
menu-show-all = Vis alle
menu-edit = Rediger
menu-cut = Klip
menu-copy = Kopier
menu-paste = Indsæt
menu-select-all = Vælg alt
menu-window = Vindue
menu-minimize = Minimer
menu-zoom = Zoom
menu-front = Anbring alle forrest
settings-camera = Kamera
settings-camera-note = Det kamera, opkald sender. avb-endpointd sender det fra denne computers AVB-entitet.
settings-camera-none = avb-endpointd viser intet kamera på denne port, så opkald sender intet billede.
settings-camera-note-mac = Det kamera, opkald sender. foon koder det og sender det fra denne Macs egen AVB-entitet.
settings-camera-none-mac = Intet kamera fundet, så opkald sender intet billede.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = På dette netværk
home-internet-section = Over internettet
home-link-field = Indsæt et opkaldslink
home-link-unreadable = Det er ikke et opkaldslink til foon.
home-links-note = Opret et opkaldslink, og send det til dem, du gerne vil høre fra. Alle, der har det, kan ringe til denne computer, indtil det udløber, eller du tilbagekalder det.
home-links-note-phone = Opret et opkaldslink, og send det til dem, du gerne vil høre fra. Alle, der har det, kan ringe til dig, indtil det udløber, eller du tilbagekalder det.
home-link-make = Opret link
home-link-lasting-hour = I en time
home-link-lasting-day = I et døgn
home-link-lasting-week = I en uge
home-link-lasting-always = Indtil det tilbagekaldes
home-link-copy = Kopier link
home-link-copied = Kopieret
home-link-withdraw = Tilbagekald link
home-link-previews = Se og hør den, der ringer, før du svarer
home-computer-previews = Se og hør den, der ringer, før du svarer
home-link-ends-minutes = { $count ->
    [one] Udløber om et minut
   *[other] Udløber om { $count } minutter
}
home-link-ends-hours = { $count ->
    [one] Udløber om en time
   *[other] Udløber om { $count } timer
}
home-link-ends-days = { $count ->
    [one] Udløber om en dag
   *[other] Udløber om { $count } dage
}
home-mailbox-connecting = Opretter forbindelse til opkaldstjenesten…
home-mailbox-down = Kan ikke nå opkaldstjenesten, så dine links kan ikke ringe her. Prøver igen…
home-too-many-links = Du har så mange links, som du kan oprette. Tilbagekald et først.
# $error is the system's own words, often in English.
internet-could-not-start = Internetopkald kunne ikke starte: { $error }
call-camera-none = Intet kamera fundet, så opkaldet sender intet billede.
call-camera-error = Dit kamera når ikke frem til opkaldet: { $error }
settings-internet-calls = Internetopkald
settings-internet-calls-note = Ring op og tag imod opkald med opkaldslinks over internettet gennem foons opkaldstjeneste.
settings-ring-while-closed = Ring, når foon er lukket
settings-ring-while-closed-note = Googles push-tjeneste vækker telefonen, når nogen ringer. Den får ikke at vide, hvem der ringer, eller med hvilket link.
settings-ring-while-closed-note-apple = Apples push-tjeneste vækker telefonen, når nogen ringer. Den får ikke at vide, hvem der ringer, eller med hvilket link.
settings-ring-while-closed-note-computer = Googles push-tjeneste vækker computeren, når nogen ringer. Den får ikke at vide, hvem der ringer, eller med hvilket link.
settings-internet-camera = Kamera til internetopkald
settings-internet-camera-none = Intet kamera fundet, så internetopkald sender intet billede.
settings-quality = Kvalitet af internetopkald
settings-quality-note = Lavere kvalitet bruger mindre data i begge retninger. Under et opkald ændrer den kun det, du sender.
settings-quality-full = Kameraets fulde opløsning
settings-quality-medium = Mellem (op til 720p)
settings-quality-saver = Spar data
settings-internet-microphone = Mikrofon til internetopkald
settings-internet-service = Opkaldstjeneste
settings-internet-service-note = Den tjeneste, dine opkaldslinks ringer via, foons egen eller en, du selv kører. Opkald ringer kun mellem computere, der angiver den samme.
settings-microphone-default = Systemets standard
settings-ring-tone = Ringetone
# The ring tones' names.
settings-ring-tone-chime = Klokkespil
settings-ring-tone-bell = Klokke
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bip
settings-ring-tone-soft = Blød
settings-ring-play = Afspil ringetonen
settings-ring-volume = Ringestyrke
settings-ring-volume-note = Hvor højt opkald ringer.
settings-speaker = Højttaler
settings-speaker-note = Hvor opkald ringer, og hvor du hører den anden side i internetopkald.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Koder dit kameras billeder, når denne computer ikke har en hardwarevideokoder. foon henter det fra Cisco, når du slår det til.
settings-openh264-downloading = Henter OpenH264 fra Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 kunne ikke hentes: { $error }
settings-appearance = Udseende
settings-appearance-system = Følg systemet
settings-appearance-light = Lys
settings-appearance-dark = Mørk
settings-colors = Farver
settings-system-accent = Brug systemets accentfarve
settings-omarchy-note = Farverne er dannet ud fra accentfarven i “{ $theme }”.
settings-system-accent-note = Farverne er dannet ud fra systemets accentfarve.
settings-system-accent-none = Systemet har ingen accentfarve, så foon bruger den, der er valgt nedenfor.
settings-accent-chosen-note = Farverne er dannet ud fra den farve, der er valgt nedenfor.
settings-controls = Betjening
settings-overlay = Svævende betjening
settings-overlay-note = Opkaldets knapper svæver over billedet og glider væk, mens markøren hviler eller er uden for vinduet. Når det er slået fra, bliver de i en bjælke nederst.
settings-overlay-delay = Skjul efter
settings-overlay-delay-note = Hvor længe markøren hviler over et opkald, før dets knapper glider væk.
settings-seconds = { $seconds } s
settings-transparency = Gennemsigtighed
settings-transparency-note = Hvor meget af billedet der skinner igennem de svævende betjeningsknapper.
settings-percent = { $percent }%
settings-corner-radius = Hjørneradius
settings-corner-radius-note = Til dialoger og de svævende betjeningsknapper.
settings-pixels = { $pixels } px
settings-animations = Animationer
settings-animations-note = Glidende linjer og paneler, voksende dialoger og fjedrende knapper.
settings-animations-reduced = Slået fra, mens systemet beder om reduceret bevægelse.
