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
call-in-call = V hovoru
call-accept = Přijmout
call-decline = Odmítnout
call-hang-up = Zavěsit
call-camera = Kamera
call-camera-off = Kamera vypnutá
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
avb-could-not-start = Rozhraní { $interface } se nepodařilo použít: { $error }

## foon's own

app-name = foon
