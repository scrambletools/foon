# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Català

## Common

common-cancel = Cancel·la
common-close = Tanca
common-more = Més
overlay-keep-shown = Mantén els controls fixos
overlay-auto-hide = Fes flotar els controls sobre la imatge

## Calls

action-call = Truca
action-mute = Silencia
action-unmute = Activa el so
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Cap ordinador d’aquí accepta trucades
call-calling = Trucant…
call-ringing = Sonant…
call-incoming = T’està trucant
call-in-call = En una trucada
call-accept = Accepta
call-decline = Rebutja
call-hang-up = Penja
call-camera = Càmera
call-camera-off = Càmera apagada
call-interrupted = La connexió s’ha interromput…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = El teu micròfon no arriba a la trucada: { $error }
call-speakers-error = La trucada no arriba als teus altaveus: { $error }
call-microphone-silent = El micròfon no capta res. Comprova que estigui encès i amb el volum alt.
avb-pipewire-alsa = Instal·la pipewire-alsa perquè els fluxos AVB puguin fer servir el micròfon i els altaveus del servidor de so.
call-ended = Trucada acabada
call-declined = Rebutjada
call-busy = Ocupat, torna-ho a provar més tard
call-no-answer = Sense resposta
call-unreachable = No s’ha pogut contactar
call-unavailable = No accepta trucades
call-missed = Trucada perduda
call-hung-up = Ha penjat
call-lost = S’ha perdut la connexió

## Settings

settings-title = Configuració
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versió de desenvolupament, { $build })
settings-avb-interface = Interfície AVB
settings-avb-off = Desactivada
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (només visualització: sense rellotge PTP)
settings-avb-off-mac = { $interface } (només visualització: l'AVB està desactivat)
settings-avb-calls = Videotrucades
settings-avb-calls-note = Truca als altres ordinadors d’aquesta xarxa que tenen les trucades activades a foon, i respon les seves trucades. foon s’obre quan sona una trucada. Les trucades porten la càmera i el so de cada banda. Sense auriculars, l’altra banda es pot sentir a si mateixa.
settings-avb-calls-note-mac = Truca als altres ordinadors d’aquesta xarxa que tenen les trucades activades a foon, i respon les seves trucades. Mentre les trucades estan activades, foon s’inicia en iniciar la sessió i queda obert sense cap finestra, de manera que sona quan arriba una trucada. Les trucades porten la càmera i el so de cada banda. Sense auriculars, l’altra banda es pot sentir a si mateixa.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } envia silenci: { $error }
settings-avb-audio-error-input = { $stream } no sona enlloc: { $error }
settings-avb-call-name = Nom a les trucades
settings-avb-call-name-note = Com veuen aquest ordinador els altres. Si el deixes buit, és el nom d’aquest ordinador, { $name }.
avb-could-not-start = No s'ha pogut utilitzar { $interface }: { $error }

## foon's own

app-name = foon
