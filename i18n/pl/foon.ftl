# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Polski

## Common

common-cancel = Anuluj
common-close = Zamknij
common-more = Więcej
overlay-keep-shown = Przypnij elementy sterujące
overlay-auto-hide = Wyświetlaj elementy sterujące nad obrazem

## Calls

action-call = Zadzwoń
action-mute = Wycisz
action-unmute = Wyłącz wyciszenie
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Żaden komputer tutaj nie odbiera połączeń
call-calling = Łączenie…
call-ringing = Dzwoni…
call-incoming = Dzwoni do ciebie
call-incoming-soon = Nadchodzi połączenie…
call-in-call = W rozmowie
call-accept = Odbierz
call-decline = Odrzuć
call-hang-up = Rozłącz
call-camera = Kamera
call-camera-off = Kamera wyłączona
call-preview-switch = Pozwól widzieć i słyszeć mnie podczas dzwonienia
call-previewing = Widzą cię i słyszą
call-preview-incoming = Nie widzą cię ani nie słyszą, dopóki nie odbierzesz
call-interrupted = Połączenie przerwane…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Dźwięk z mikrofonu nie dociera do połączenia: { $error }
call-speakers-error = Dźwięk połączenia nie dociera do głośników: { $error }
call-microphone-silent = Mikrofon jest wyciszony. Sprawdź, czy jest włączony i ma podgłośnioną głośność.
avb-pipewire-alsa = Zainstaluj pipewire-alsa, aby strumienie AVB mogły używać mikrofonu i głośników serwera dźwięku.
call-ended = Połączenie zakończone
call-declined = Odrzucono
call-busy = Zajęte, spróbuj później
call-no-answer = Brak odpowiedzi
call-unreachable = Nie udało się połączyć
call-unavailable = Nie odbiera połączeń
call-missed = Nieodebrane połączenie
call-hung-up = Rozłączono
call-lost = Połączenie zostało utracone

## Settings

settings-title = Ustawienia
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Ogólne
settings-tab-sound = Dźwięk
settings-tab-network = Sieć
settings-tab-internet = Internet
settings-tab-appearance = Wygląd
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (wersja deweloperska, { $build })
settings-avb-interface = Interfejs AVB
settings-avb-off = Wyłączony
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (tylko wykrywanie: brak zegara PTP)
settings-avb-off-mac = { $interface } (tylko wykrywanie: AVB jest wyłączone)
settings-avb-calls = Rozmowy wideo
settings-avb-calls-note = Dzwoń do innych komputerów w tej sieci, które mają włączone połączenia w foon, i odbieraj ich połączenia. foon otwiera się, gdy dzwoni połączenie. Rozmowy przenoszą kamerę i dźwięk obu stron. Bez słuchawek druga strona może słyszeć samą siebie.
settings-avb-calls-note-mac = Dzwoń do innych komputerów w tej sieci, które mają włączone połączenia w foon, i odbieraj ich połączenia. Dopóki połączenia są włączone, foon uruchamia się przy logowaniu i pozostaje otwarte bez okna, aby dzwonić, gdy przychodzi połączenie. Rozmowy przenoszą kamerę i dźwięk obu stron. Bez słuchawek druga strona może słyszeć samą siebie.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } wysyła ciszę: { $error }
settings-avb-audio-error-input = { $stream } nie jest nigdzie odtwarzany: { $error }
settings-avb-call-name = Nazwa w rozmowach
settings-avb-call-name-note = Pod tą nazwą inne komputery widzą ten. Puste oznacza nazwę tego komputera, { $name }.
settings-call-name-note-phone = Pod tą nazwą widzą cię inni w rozmowach. Puste oznacza nazwę tego telefonu, { $name }.
avb-could-not-start = Nie można użyć interfejsu { $interface }: { $error }
avb-not-installed = Niedostępne. Aby dzwonić do komputerów w tej sieci, zainstaluj { $packages } z foon.run.

## foon's own

app-name = foon
usage-help =
    Użycie: foon [OPCJA]

    Rozmowy wideo z innymi komputerami w tej sieci AVB. Połączenia dzwonią
    na działającym foon, który w razie potrzeby się uruchomi.

    Opcje:
      -h, --help        Pokaż tę pomoc
      -V, --version     Pokaż wersję
          --interfaces  Pokaż interfejsy przewodowe i to, czy foon może
                        odbierać na nich połączenia
settings-call-interface-note = Port przewodowy, przez który foon znajduje inne komputery. Połączenia wymagają portu ze sprzętowym zegarem PTP, takim jak w Intel I210.
settings-call-interface-note-mac = Port przewodowy, przez który foon znajduje inne komputery. Połączenia idą przez własną jednostkę AVB tego Maca, więc port musi mieć włączone AVB w przeglądarce urządzeń sieciowych w aplikacji Konfigurator MIDI Audio.
home-title = Rozmowy
mirror-title = Sprawdź, jak wyglądasz
mirror-none = Nie znaleziono kamery.
mirror-error = Nie udało się otworzyć kamery: { $error }
home-calls-off = Połączenia są wyłączone. Włącz je w ustawieniach, aby dzwonić do innych komputerów tutaj i odbierać ich połączenia.
home-no-interface = Wybierz w ustawieniach port przewodowy, do którego podłączone są inne komputery.
settings-tray = Ikona w zasobniku
settings-tray-note = foon pozostaje w zasobniku po zamknięciu okna, więc połączenia nadal dzwonią. Jego menu otwiera foon i dzwoni do innych komputerów.
settings-tray-mac = Ikona na pasku menu
settings-tray-note-mac = foon pozostaje na pasku menu po zamknięciu okna, więc połączenia nadal dzwonią. Jego menu otwiera foon i dzwoni do innych komputerów.
settings-update-held = Aktualizacja poczeka, aż rozmowa się skończy.
tray-open = Otwórz foon
tray-call = Zadzwoń do { $name }
tray-quit = Zakończ foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = O aplikacji foon
menu-settings = Ustawienia…
menu-services = Usługi
menu-hide = Ukryj foon
menu-hide-others = Ukryj pozostałe
menu-show-all = Pokaż wszystko
menu-edit = Edycja
menu-cut = Wytnij
menu-copy = Kopiuj
menu-paste = Wklej
menu-select-all = Zaznacz wszystko
menu-window = Okno
menu-minimize = Minimalizuj
menu-zoom = Zmień rozmiar
menu-front = Przenieś wszystko na wierzch
settings-camera = Kamera
settings-camera-note = Kamera, którą wysyłają rozmowy. avb-endpointd wysyła ją z jednostki AVB tego komputera.
settings-camera-none = avb-endpointd nie zgłasza żadnej kamery na tym porcie, więc rozmowy nie wysyłają obrazu.
settings-camera-note-mac = Kamera, którą wysyłają rozmowy; foon koduje jej obraz i wysyła go z własnej jednostki AVB tego Maca.
settings-camera-none-mac = Nie znaleziono kamery, więc rozmowy nie wysyłają obrazu.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = W tej sieci
home-internet-section = Przez internet
home-link-field = Wklej link do połączenia
home-link-unreadable = To nie jest link do połączenia foon.
home-links-note = Utwórz link do połączenia i wyślij go tym, od których chcesz odbierać połączenia. Każdy, kto go ma, może zadzwonić na ten komputer, dopóki link nie wygaśnie lub go nie wycofasz.
home-links-note-phone = Utwórz link do połączenia i wyślij go tym, od których chcesz odbierać połączenia. Każdy, kto go ma, może do ciebie zadzwonić, dopóki link nie wygaśnie lub go nie wycofasz.
home-link-make = Utwórz link
home-link-lasting-hour = Na godzinę
home-link-lasting-day = Na dzień
home-link-lasting-week = Na tydzień
home-link-lasting-always = Do wycofania
home-link-copy = Kopiuj link
home-link-copied = Skopiowano
home-link-withdraw = Wycofaj link
home-link-previews = Zobacz i usłysz dzwoniącego przed odebraniem
home-computer-previews = Zobacz i usłysz dzwoniącego przed odebraniem
home-link-ends-minutes = { $count ->
    [one] Wygasa za minutę
    [few] Wygasa za { $count } minuty
    [many] Wygasa za { $count } minut
   *[other] Wygasa za { $count } minuty
}
home-link-ends-hours = { $count ->
    [one] Wygasa za godzinę
    [few] Wygasa za { $count } godziny
    [many] Wygasa za { $count } godzin
   *[other] Wygasa za { $count } godziny
}
home-link-ends-days = { $count ->
    [one] Wygasa za dzień
    [few] Wygasa za { $count } dni
    [many] Wygasa za { $count } dni
   *[other] Wygasa za { $count } dnia
}
home-mailbox-connecting = Łączenie z usługą połączeń…
home-mailbox-down = Nie można połączyć się z usługą połączeń, więc twoje linki nie mogą tu dzwonić. Ponowna próba…
home-too-many-links = Masz już tyle linków, ile można utworzyć. Najpierw wycofaj jeden.
# $error is the system's own words, often in English.
internet-could-not-start = Nie udało się uruchomić połączeń internetowych: { $error }
call-camera-none = Nie znaleziono kamery, więc rozmowa nie wysyła obrazu.
call-camera-error = Obraz z kamery nie dociera do połączenia: { $error }
settings-internet-calls = Połączenia internetowe
settings-internet-calls-note = Dzwoń i odbieraj połączenia przez internet za pomocą linków do połączeń, za pośrednictwem usługi połączeń foon.
settings-ring-while-closed = Dzwoń, gdy foon jest zamknięty
settings-ring-while-closed-note = Gdy ktoś dzwoni, usługa powiadomień Google wybudza telefon. Nie wie, kto dzwoni ani przez który link.
settings-ring-while-closed-note-apple = Gdy ktoś dzwoni, usługa powiadomień Apple wybudza telefon. Nie wie, kto dzwoni ani przez który link.
settings-ring-while-closed-note-computer = Gdy ktoś dzwoni, usługa powiadomień Google wybudza komputer. Nie wie, kto dzwoni ani przez który link.
settings-internet-camera = Kamera do połączeń internetowych
settings-internet-camera-none = Nie znaleziono kamery, więc połączenia internetowe nie wysyłają obrazu.
settings-quality = Jakość połączeń internetowych
settings-quality-note = Niższa jakość zużywa mniej danych w obie strony. W trwającym połączeniu zmienia tylko to, co wysyłasz.
settings-quality-full = Pełna rozdzielczość kamery
settings-quality-medium = Średnia (do 720p)
settings-quality-saver = Oszczędzanie danych
settings-internet-microphone = Mikrofon do połączeń internetowych
settings-internet-service = Usługa połączeń
settings-internet-service-note = Usługa, przez którą dzwonią twoje linki do połączeń: usługa foon albo uruchomiona przez ciebie. Połączenia dzwonią tylko między komputerami, które wskazują tę samą.
settings-microphone-default = Domyślny systemowy
settings-ring-tone = Dźwięk dzwonka
# The ring tones' names.
settings-ring-tone-chime = Kurant
settings-ring-tone-bell = Dzwonek
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Pikanie
settings-ring-tone-soft = Łagodny
settings-ring-play = Odtwórz dźwięk dzwonka
settings-ring-volume = Głośność dzwonka
settings-ring-volume-note = Jak głośno dzwonią połączenia.
settings-speaker = Głośnik
settings-speaker-note = Gdzie dzwonią połączenia i gdzie słyszysz drugą stronę w połączeniach internetowych.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Koduje obraz z twojej kamery, gdy ten komputer nie ma sprzętowego kodera wideo. foon pobiera go od Cisco, gdy go włączysz.
settings-openh264-downloading = Pobieranie OpenH264 od Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Nie udało się pobrać OpenH264: { $error }
settings-appearance = Wygląd
settings-appearance-system = Systemowy
settings-appearance-light = Jasny
settings-appearance-dark = Ciemny
settings-colors = Kolory
settings-system-accent = Użyj koloru akcentu systemu
settings-omarchy-note = Kolory są tworzone na podstawie akcentu motywu „{ $theme }”.
settings-system-accent-note = Kolory są tworzone na podstawie koloru akcentu systemu.
settings-system-accent-none = System nie ma koloru akcentu, więc foon używa koloru wybranego poniżej.
settings-accent-chosen-note = Kolory są tworzone na podstawie koloru wybranego poniżej.
settings-controls = Elementy sterujące
settings-overlay = Pływające elementy sterujące
settings-overlay-note = Przyciski rozmowy unoszą się nad obrazem i chowają się, gdy wskaźnik się nie porusza lub jest poza oknem. Po wyłączeniu zostają na pasku na dole.
settings-overlay-delay = Ukryj po
settings-overlay-delay-note = Jak długo wskaźnik musi pozostać nieruchomo nad rozmową, zanim jej przyciski się schowają.
settings-seconds = { $seconds } s
settings-transparency = Przezroczystość
settings-transparency-note = Na ile obraz prześwituje przez pływające elementy sterujące.
settings-percent = { $percent }%
settings-corner-radius = Promień narożników
settings-corner-radius-note = Dla okien dialogowych i pływających elementów sterujących.
settings-pixels = { $pixels } px
settings-animations = Animacje
settings-animations-note = Wysuwane paski i panele, rozwijane okna dialogowe i sprężyste przyciski.
settings-animations-reduced = Wyłączone, gdy system prosi o ograniczenie ruchu.
