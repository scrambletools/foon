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
call-in-call = W rozmowie
call-accept = Odbierz
call-decline = Odrzuć
call-hang-up = Rozłącz
call-camera = Kamera
call-camera-off = Kamera wyłączona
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
avb-could-not-start = Nie można użyć interfejsu { $interface }: { $error }

## foon's own

app-name = foon
