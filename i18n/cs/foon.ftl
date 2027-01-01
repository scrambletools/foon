# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Čeština

## Common

common-cancel = Zrušit
common-close = Zavřít
common-more = Další
overlay-keep-shown = Ukotvit ovládací prvky
overlay-auto-hide = Zobrazovat ovládací prvky nad obrazem

## Calls

action-call = Zavolat
action-mute = Ztlumit
action-unmute = Zrušit ztlumení
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Žádný počítač tady nepřijímá hovory
call-calling = Volá se…
call-ringing = Vyzvání…
call-incoming = Volá vám
call-incoming-soon = Přichází hovor…
call-in-call = V hovoru
call-accept = Přijmout
call-decline = Odmítnout
call-hang-up = Zavěsit
call-camera = Kamera
call-camera-off = Kamera vypnutá
call-preview-switch = Ať mě během vyzvánění vidí a slyší
call-previewing = Vidí a slyší vás
call-preview-incoming = Nevidí ani neslyší vás, dokud hovor nepřijmete
call-interrupted = Spojení vypadává…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Váš mikrofon se do hovoru nedostane: { $error }
call-speakers-error = Hovor se do vašich reproduktorů nedostane: { $error }
call-microphone-silent = Mikrofon je potichu. Zkontrolujte, že je zapnutý a zesílený.
avb-pipewire-alsa = Nainstalujte pipewire-alsa, aby proudy AVB mohly používat mikrofon a reproduktory zvukového serveru.
call-ended = Hovor skončil
call-declined = Odmítnuto
call-busy = Obsazeno, zkuste to později
call-no-answer = Bez odpovědi
call-unreachable = Nepodařilo se spojit
call-unavailable = Nepřijímá hovory
call-missed = Zmeškaný hovor
call-hung-up = Zavěsil(a)
call-lost = Spojení se přerušilo

## Settings

settings-title = Nastavení
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Obecné
settings-tab-sound = Zvuk
settings-tab-network = Síť
settings-tab-internet = Internet
settings-tab-appearance = Vzhled
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (vývojové sestavení, { $build })
settings-avb-interface = Rozhraní AVB
settings-avb-off = Vypnuto
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (jen výpis: bez hodin PTP)
settings-avb-off-mac = { $interface } (jen výpis: AVB je vypnuté)
settings-avb-calls = Videohovory
settings-avb-calls-note = Volejte ostatním počítačům v této síti, které mají v foon zapnuté hovory, a přijímejte jejich hovory. foon se otevře, když hovor vyzvání. Hovory přenášejí kameru a zvuk obou stran. Bez sluchátek může druhá strana slyšet sama sebe.
settings-avb-calls-note-mac = Volejte ostatním počítačům v této síti, které mají v foon zapnuté hovory, a přijímejte jejich hovory. Dokud jsou hovory zapnuté, foon se spustí při přihlášení a zůstane otevřený bez okna, takže zazvoní, když přijde hovor. Hovory přenášejí kameru a zvuk obou stran. Bez sluchátek může druhá strana slyšet sama sebe.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } posílá ticho: { $error }
settings-avb-audio-error-input = { $stream } nehraje nikde: { $error }
settings-avb-call-name = Jméno v hovorech
settings-avb-call-name-note = Pod tímto jménem vidí tento počítač ostatní. Prázdné znamená jméno tohoto počítače, { $name }.
settings-call-name-note-phone = Pod tímto jménem vás ostatní vidí při hovorech. Prázdné znamená jméno tohoto telefonu, { $name }.
avb-could-not-start = Rozhraní { $interface } se nepodařilo použít: { $error }
avb-not-installed = Nedostupné. Chcete-li volat počítačům v této síti, nainstalujte { $packages } z foon.run.

## foon's own

app-name = foon
usage-help =
    Použití: foon [MOŽNOST]

    Videohovory s ostatními počítači v této síti AVB. Hovory zvoní na
    spuštěném foon, který se v případě potřeby spustí.

    Možnosti:
      -h, --help        Zobrazí tuto nápovědu
      -V, --version     Zobrazí verzi
          --interfaces  Zobrazí kabelová síťová rozhraní a to, zda na nich
                        foon může přijímat hovory
settings-call-interface-note = Kabelový port, na kterém foon hledá ostatní počítače. Hovory potřebují port s hardwarovými hodinami PTP, například port karty Intel I210.
settings-call-interface-note-mac = Kabelový port, na kterém foon hledá ostatní počítače. Hovory jdou přes vlastní entitu AVB tohoto Macu, a proto musí mít port zapnuté AVB v prohlížeči síťových zařízení v aplikaci Nastavení audio MIDI.
home-title = Hovory
mirror-title = Podívejte se, jak vypadáte
mirror-none = Nebyla nalezena žádná kamera.
mirror-error = Kameru se nepodařilo otevřít: { $error }
home-calls-off = Hovory jsou vypnuté. Zapněte je v Nastavení, abyste mohli volat ostatním počítačům tady a přijímat jejich hovory.
home-no-interface = V Nastavení zvolte kabelový port, na kterém jsou ostatní počítače.
settings-tray = Ikona v oznamovací oblasti
settings-tray-note = foon po zavření okna zůstane v oznamovací oblasti, takže hovory stále zvoní. Z jeho nabídky lze otevřít foon a volat ostatním počítačům.
settings-tray-mac = Položka v řádku nabídek
settings-tray-note-mac = foon po zavření okna zůstane v řádku nabídek, takže hovory stále zvoní. Z jeho nabídky lze otevřít foon a volat ostatním počítačům.
settings-update-held = Aktualizace počká, až hovor skončí.
tray-open = Otevřít foon
tray-call = Zavolat { $name }
tray-quit = Ukončit foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = O aplikaci foon
menu-settings = Nastavení…
menu-services = Služby
menu-hide = Skrýt foon
menu-hide-others = Skrýt ostatní
menu-show-all = Zobrazit vše
menu-edit = Úpravy
menu-cut = Vyjmout
menu-copy = Kopírovat
menu-paste = Vložit
menu-select-all = Vybrat vše
menu-window = Okno
menu-minimize = Minimalizovat
menu-zoom = Zvětšit/zmenšit
menu-front = Přenést vše do popředí
settings-camera = Kamera
settings-camera-note = Kamera, kterou hovory posílají. avb-endpointd ji posílá z entity AVB tohoto počítače.
settings-camera-none = avb-endpointd na tomto portu neuvádí žádnou kameru, takže hovory neposílají obraz.
settings-camera-note-mac = Kamera, kterou hovory posílají; foon ji kóduje a posílá z vlastní entity AVB tohoto Macu.
settings-camera-none-mac = Nebyla nalezena žádná kamera, takže hovory neposílají obraz.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = V této síti
home-internet-section = Přes internet
home-link-field = Vložte odkaz na hovor
home-link-unreadable = Toto není odkaz na hovor foon.
home-links-note = Vytvořte odkaz na hovor a pošlete ho tomu, kdo se vám má ozvat. Kdokoli, kdo ho má, může tomuto počítači volat, dokud platnost odkazu neskončí nebo ho neodvoláte.
home-links-note-phone = Vytvořte odkaz na hovor a pošlete ho tomu, kdo se vám má ozvat. Kdokoli, kdo ho má, vám může volat, dokud platnost odkazu neskončí nebo ho neodvoláte.
home-link-make = Vytvořit odkaz
home-link-lasting-hour = Na hodinu
home-link-lasting-day = Na den
home-link-lasting-week = Na týden
home-link-lasting-always = Do odvolání
home-link-copy = Kopírovat odkaz
home-link-copied = Zkopírováno
home-link-withdraw = Odvolat odkaz
home-link-previews = Vidět a slyšet volajícího před přijetím hovoru
home-computer-previews = Vidět a slyšet volajícího před přijetím hovoru
home-link-ends-minutes = { $count ->
    [one] Končí za minutu
    [few] Končí za { $count } minuty
    [many] Končí za { $count } minuty
   *[other] Končí za { $count } minut
}
home-link-ends-hours = { $count ->
    [one] Končí za hodinu
    [few] Končí za { $count } hodiny
    [many] Končí za { $count } hodiny
   *[other] Končí za { $count } hodin
}
home-link-ends-days = { $count ->
    [one] Končí za den
    [few] Končí za { $count } dny
    [many] Končí za { $count } dne
   *[other] Končí za { $count } dní
}
home-mailbox-connecting = Navazuje se spojení se službou hovorů…
home-mailbox-down = Ke službě hovorů se nelze připojit, takže vaše odkazy tady nemohou zvonit. Zkouší se to znovu…
home-too-many-links = Máte už tolik odkazů, kolik lze vytvořit. Nejdřív jeden odvolejte.
# $error is the system's own words, often in English.
internet-could-not-start = Internetové hovory se nepodařilo spustit: { $error }
call-camera-none = Nebyla nalezena žádná kamera, takže hovor neposílá obraz.
call-camera-error = Vaše kamera se do hovoru nedostane: { $error }
settings-internet-calls = Internetové hovory
settings-internet-calls-note = Volejte a přijímejte hovory přes internet pomocí odkazů na hovor, prostřednictvím služby hovorů foon.
settings-ring-while-closed = Vyzvánět, i když je foon zavřený
settings-ring-while-closed-note = Když někdo volá, telefon probudí služba oznámení od Googlu. Nedozví se, kdo volá ani přes jaký odkaz.
settings-ring-while-closed-note-apple = Když někdo volá, telefon probudí služba oznámení od Applu. Nedozví se, kdo volá ani přes jaký odkaz.
settings-ring-while-closed-note-computer = Když někdo volá, počítač probudí služba oznámení od Googlu. Nedozví se, kdo volá ani přes jaký odkaz.
settings-internet-camera = Kamera pro internetové hovory
settings-internet-camera-none = Nebyla nalezena žádná kamera, takže internetové hovory neposílají obraz.
settings-quality = Kvalita internetových hovorů
settings-quality-note = Nižší kvalita spotřebuje méně dat v obou směrech. V probíhajícím hovoru změní jen to, co odesíláte.
settings-quality-full = Plné rozlišení kamery
settings-quality-medium = Střední (nejvýše 720p)
settings-quality-saver = Úspora dat
settings-internet-microphone = Mikrofon pro internetové hovory
settings-internet-service = Služba hovorů
settings-internet-service-note = Služba, přes kterou zvoní vaše odkazy na hovor, buď služba foon, nebo ta, kterou provozujete vy. Hovory zvoní jen mezi počítači, které uvádějí stejnou službu.
settings-microphone-default = Výchozí mikrofon systému
settings-ring-tone = Vyzváněcí tón
# The ring tones' names.
settings-ring-tone-chime = Zvonkohra
settings-ring-tone-bell = Zvonek
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Pípání
settings-ring-tone-soft = Jemný
settings-ring-play = Přehrát vyzváněcí tón
settings-ring-volume = Hlasitost vyzvánění
settings-ring-volume-note = Jak hlasitě hovory zvoní.
settings-speaker = Reproduktor
settings-speaker-note = Kde hovory zvoní a kde v internetových hovorech slyšíte druhou stranu.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Kóduje obraz z vaší kamery, když tento počítač nemá hardwarový kodér videa. foon ho stáhne od Cisco, když ho zapnete.
settings-openh264-downloading = Stahuje se OpenH264 od Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 se nepodařilo stáhnout: { $error }
settings-appearance = Vzhled
settings-appearance-system = Podle systému
settings-appearance-light = Světlý
settings-appearance-dark = Tmavý
settings-colors = Barvy
settings-system-accent = Použít zvýrazňující barvu systému
settings-omarchy-note = Barvy vycházejí ze zvýrazňující barvy motivu „{ $theme }“.
settings-system-accent-note = Barvy vycházejí ze zvýrazňující barvy systému.
settings-system-accent-none = Systém nemá žádnou zvýrazňující barvu, proto foon používá barvu vybranou níže.
settings-accent-chosen-note = Barvy vycházejí z barvy vybrané níže.
settings-controls = Ovládací prvky
settings-overlay = Plovoucí ovládací prvky
settings-overlay-note = Tlačítka hovoru se vznášejí nad obrazem a zasunou se, když se ukazatel nehýbe nebo je mimo okno. Když je to vypnuté, zůstávají v liště dole.
settings-overlay-delay = Skrýt po
settings-overlay-delay-note = Jak dlouho musí ukazatel nehybně zůstat nad hovorem, než se jeho tlačítka zasunou.
settings-seconds = { $seconds } s
settings-transparency = Průhlednost
settings-transparency-note = Nakolik obraz prosvítá plovoucími ovládacími prvky.
settings-percent = { $percent } %
settings-corner-radius = Zaoblení rohů
settings-corner-radius-note = Pro dialogy a plovoucí ovládací prvky.
settings-pixels = { $pixels } px
settings-animations = Animace
settings-animations-note = Vysouvací lišty a panely, zvětšující se dialogy a pružná tlačítka.
settings-animations-reduced = Vypnuto, dokud systém požaduje omezení pohybu.
