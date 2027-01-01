# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Română

## Common

common-cancel = Anulează
common-close = Închide
common-more = Mai multe
overlay-keep-shown = Păstrează comenzile fixate
overlay-auto-hide = Lasă comenzile să plutească deasupra imaginii

## Calls

action-call = Apelează
action-mute = Dezactivează sunetul
action-unmute = Activează sunetul
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Niciun computer de aici nu primește apeluri
call-calling = Se apelează…
call-ringing = Sună…
call-incoming = Te sună
call-incoming-soon = Se primește un apel…
call-in-call = În apel
call-accept = Răspunde
call-decline = Respinge
call-hang-up = Închide
call-camera = Cameră
call-camera-off = Cameră oprită
call-preview-switch = Lasă-i să mă vadă și să mă audă cât sună
call-previewing = Te pot vedea și auzi
call-preview-incoming = Nu te pot vedea sau auzi până nu răspunzi
call-interrupted = Conexiune întreruptă…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Microfonul tău nu ajunge în apel: { $error }
call-speakers-error = Apelul nu ajunge la difuzoarele tale: { $error }
call-microphone-silent = Microfonul tău e silențios. Verifică dacă este pornit și dat mai tare.
avb-pipewire-alsa = Instalează pipewire-alsa ca fluxurile AVB să poată folosi microfonul și difuzoarele serverului de sunet.
call-ended = Apel încheiat
call-declined = Respins
call-busy = Ocupat, încearcă mai târziu
call-no-answer = Niciun răspuns
call-unreachable = Nu a putut fi contactat
call-unavailable = Nu primește apeluri
call-missed = Apel pierdut
call-hung-up = A închis
call-lost = Conexiunea s-a pierdut

## Settings

settings-title = Configurări
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = General
settings-tab-sound = Sunet
settings-tab-network = Rețea
settings-tab-internet = Internet
settings-tab-appearance = Aspect
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versiune de dezvoltare, { $build })
settings-avb-interface = Interfață AVB
settings-avb-off = Dezactivat
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (doar listare: fără ceas PTP)
settings-avb-off-mac = { $interface } (doar listare: AVB este dezactivat)
settings-avb-calls = Apeluri video
settings-avb-calls-note = Apelează celelalte calculatoare din această rețea care au apelurile pornite în foon și răspunde la apelurile lor. foon se deschide când sună un apel. Apelurile transmit camera și sunetul fiecărei părți. Fără căști, cealaltă parte se poate auzi pe sine.
settings-avb-calls-note-mac = Apelează celelalte calculatoare din această rețea care au apelurile pornite în foon și răspunde la apelurile lor. Cât timp apelurile sunt pornite, foon pornește la autentificare și rămâne deschis fără fereastră, ca să sune când vine un apel. Apelurile transmit camera și sunetul fiecărei părți. Fără căști, cealaltă parte se poate auzi pe sine.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } trimite liniște: { $error }
settings-avb-audio-error-input = { $stream } nu se redă nicăieri: { $error }
settings-avb-call-name = Nume în apeluri
settings-avb-call-name-note = Numele sub care celelalte computere îl văd pe acesta. Gol, este numele acestui computer, { $name }.
settings-call-name-note-phone = Numele sub care te văd ceilalți în apeluri. Gol, este numele acestui telefon, { $name }.
avb-could-not-start = Nu s-a putut folosi { $interface }: { $error }
avb-not-installed = Indisponibil. Ca să apelezi computerele din această rețea, instalează { $packages } de pe foon.run.

## foon's own

app-name = foon
usage-help =
    Utilizare: foon [OPȚIUNE]

    Apeluri video cu celelalte computere din această rețea AVB. Apelurile
    sună la instanța foon care rulează, pornită la nevoie.

    Opțiuni:
      -h, --help        Afișează acest ajutor
      -V, --version     Afișează versiunea
          --interfaces  Afișează interfețele cu fir și dacă foon poate
                        primi apeluri pe ele
settings-call-interface-note = Portul cu fir pe care foon găsește celelalte computere. Apelurile au nevoie de un port cu ceas hardware PTP, cum este cel al unui Intel I210.
settings-call-interface-note-mac = Portul cu fir pe care foon găsește celelalte computere. Apelurile trec prin entitatea AVB proprie a acestui Mac, care are nevoie de AVB activat pentru port în browserul dispozitivelor de rețea din Configurare audio MIDI.
home-title = Apeluri
mirror-title = Verifică cum arăți
mirror-none = Nu s-a găsit nicio cameră.
mirror-error = Camera nu a putut fi deschisă: { $error }
home-calls-off = Apelurile sunt oprite. Pornește-le în Configurări ca să apelezi celelalte computere de aici și să răspunzi la apelurile lor.
home-no-interface = Alege în Configurări portul cu fir pe care sunt celelalte computere.
settings-tray = Pictogramă în zona de notificare
settings-tray-note = foon rămâne în zona de notificare când i se închide fereastra, așa că apelurile tot sună. Meniul lui deschide foon și apelează celelalte computere.
settings-tray-mac = Element în bara de meniu
settings-tray-note-mac = foon rămâne în bara de meniu când i se închide fereastra, așa că apelurile tot sună. Meniul lui deschide foon și apelează celelalte computere.
settings-update-held = Actualizarea așteaptă până se termină apelul.
tray-open = Deschide foon
tray-call = Apelează { $name }
tray-quit = Ieși din foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Despre foon
menu-settings = Configurări…
menu-services = Servicii
menu-hide = Ascunde foon
menu-hide-others = Ascunde-le pe celelalte
menu-show-all = Afișează-le pe toate
menu-edit = Editare
menu-cut = Taie
menu-copy = Copiază
menu-paste = Lipește
menu-select-all = Selectează tot
menu-window = Fereastră
menu-minimize = Minimizează
menu-zoom = Redimensionează
menu-front = Adu-le pe toate în față
settings-camera = Cameră
settings-camera-note = Camera pe care o trimit apelurile. avb-endpointd o trimite din entitatea AVB a acestui computer.
settings-camera-none = avb-endpointd nu listează nicio cameră pe acest port, așa că apelurile nu trimit imagine.
settings-camera-note-mac = Camera pe care o trimit apelurile, pe care foon o codifică și o trimite din entitatea AVB proprie a acestui Mac.
settings-camera-none-mac = Nu s-a găsit nicio cameră, așa că apelurile nu trimit imagine.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = În această rețea
home-internet-section = Prin internet
home-link-field = Lipește un link de apel
home-link-unreadable = Acesta nu este un link de apel foon.
home-links-note = Creează un link de apel și trimite-l cui vrei să te sune. Oricine îl are poate suna acest computer până când expiră sau îl revoci.
home-links-note-phone = Creează un link de apel și trimite-l cui vrei să te sune. Oricine îl are te poate suna până când expiră sau îl revoci.
home-link-make = Creează un link
home-link-lasting-hour = Pentru o oră
home-link-lasting-day = Pentru o zi
home-link-lasting-week = Pentru o săptămână
home-link-lasting-always = Până la revocare
home-link-copy = Copiază linkul
home-link-copied = Copiat
home-link-withdraw = Revocă linkul
home-link-previews = Vezi și auzi cine sună înainte să răspunzi
home-computer-previews = Vezi și auzi cine sună înainte să răspunzi
home-link-ends-minutes = { $count ->
    [one] Expiră într-un minut
    [few] Expiră în { $count } minute
   *[other] Expiră în { $count } de minute
}
home-link-ends-hours = { $count ->
    [one] Expiră într-o oră
    [few] Expiră în { $count } ore
   *[other] Expiră în { $count } de ore
}
home-link-ends-days = { $count ->
    [one] Expiră într-o zi
    [few] Expiră în { $count } zile
   *[other] Expiră în { $count } de zile
}
home-mailbox-connecting = Se conectează la serviciul de apeluri…
home-mailbox-down = Serviciul de apeluri nu poate fi contactat, așa că linkurile tale nu pot suna aici. Se reîncearcă…
home-too-many-links = Ai deja toate linkurile pe care le poți crea. Revocă mai întâi unul.
# $error is the system's own words, often in English.
internet-could-not-start = Apelurile prin internet nu au putut porni: { $error }
call-camera-none = Nu s-a găsit nicio cameră, așa că apelul nu trimite imagine.
call-camera-error = Camera ta nu ajunge în apel: { $error }
settings-internet-calls = Apeluri prin internet
settings-internet-calls-note = Apelează și primește apeluri cu linkuri de apel, pe internet, prin serviciul de apeluri al foon.
settings-ring-while-closed = Sună când foon este închis
settings-ring-while-closed-note = Serviciul de notificări Google îți trezește telefonul când te sună cineva. Nu află cine sună sau cu ce link.
settings-ring-while-closed-note-apple = Serviciul de notificări Apple îți trezește telefonul când te sună cineva. Nu află cine sună sau cu ce link.
settings-ring-while-closed-note-computer = Serviciul de notificări Google îți trezește computerul când te sună cineva. Nu află cine sună sau cu ce link.
settings-internet-camera = Cameră pentru apelurile prin internet
settings-internet-camera-none = Nu s-a găsit nicio cameră, așa că apelurile prin internet nu trimit imagine.
settings-quality = Calitatea apelurilor prin internet
settings-quality-note = O calitate mai scăzută consumă mai puține date în ambele sensuri. Într-un apel în curs, schimbă doar ce trimiteți.
settings-quality-full = Rezoluția completă a camerei
settings-quality-medium = Medie (până la 720p)
settings-quality-saver = Economisire de date
settings-internet-microphone = Microfon pentru apelurile prin internet
settings-internet-service = Serviciu de apeluri
settings-internet-service-note = Serviciul prin care sună linkurile tale de apel, cel al foon sau unul pe care îl rulezi tu. Apelurile sună doar între computere care indică același serviciu.
settings-microphone-default = Microfonul implicit al sistemului
settings-ring-tone = Ton de apel
# The ring tones' names.
settings-ring-tone-chime = Clinchet
settings-ring-tone-bell = Clopoțel
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bipuri
settings-ring-tone-soft = Blând
settings-ring-play = Redă tonul de apel
settings-ring-volume = Volumul soneriei
settings-ring-volume-note = Cât de tare sună apelurile.
settings-speaker = Difuzor
settings-speaker-note = Unde sună apelurile și unde auzi cealaltă parte în apelurile prin internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codifică imaginile camerei tale când acest computer nu are encoder video hardware. foon îl descarcă de la Cisco când îl activezi.
settings-openh264-downloading = Se descarcă OpenH264 de la Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Nu s-a putut descărca OpenH264: { $error }
settings-appearance = Aspect
settings-appearance-system = Urmează sistemul
settings-appearance-light = Luminos
settings-appearance-dark = Întunecat
settings-colors = Culori
settings-system-accent = Folosește culoarea de accent a sistemului
settings-omarchy-note = Culorile sunt create din culoarea de accent a temei „{ $theme }”.
settings-system-accent-note = Culorile sunt create din culoarea de accent a sistemului.
settings-system-accent-none = Sistemul nu are o culoare de accent, așa că foon o folosește pe cea aleasă mai jos.
settings-accent-chosen-note = Culorile sunt create din culoarea aleasă mai jos.
settings-controls = Comenzi
settings-overlay = Comenzi plutitoare
settings-overlay-note = Butoanele apelului plutesc deasupra imaginii și se retrag cât timp indicatorul stă nemișcat sau este în afara ferestrei. Dezactivat, rămân într-o bară în partea de jos.
settings-overlay-delay = Ascunde după
settings-overlay-delay-note = Cât timp stă indicatorul nemișcat deasupra unui apel înainte ca butoanele lui să se retragă.
settings-seconds = { $seconds } s
settings-transparency = Transparență
settings-transparency-note = Cât din imagine se vede prin comenzile plutitoare.
settings-percent = { $percent }%
settings-corner-radius = Raza colțurilor
settings-corner-radius-note = Pentru dialoguri și comenzile plutitoare.
settings-pixels = { $pixels } px
settings-animations = Animații
settings-animations-note = Bare și panouri care glisează, dialoguri care cresc și butoane elastice.
settings-animations-reduced = Dezactivate cât timp sistemul cere mișcare redusă.
