# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Español

## Common

common-cancel = Cancelar
common-close = Cerrar
common-more = Más
overlay-keep-shown = Mantener los controles fijos
overlay-auto-hide = Hacer flotar los controles sobre la imagen

## Calls

action-call = Llamar
action-mute = Silenciar
action-unmute = Activar sonido
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Ningún ordenador de aquí acepta llamadas
call-calling = Llamando…
call-ringing = Sonando…
call-incoming = Te está llamando
call-in-call = En una llamada
call-accept = Aceptar
call-decline = Rechazar
call-hang-up = Colgar
call-camera = Cámara
call-camera-off = Cámara apagada
call-interrupted = Conexión interrumpida…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Tu micrófono no llega a la llamada: { $error }
call-speakers-error = La llamada no llega a tus altavoces: { $error }
call-microphone-silent = Tu micrófono está en silencio. Comprueba que esté encendido y con el volumen subido.
avb-pipewire-alsa = Instala pipewire-alsa para que los flujos AVB puedan usar el micrófono y los altavoces del servidor de sonido.
call-ended = Llamada terminada
call-declined = Rechazada
call-busy = Ocupado, inténtalo más tarde
call-no-answer = Sin respuesta
call-unreachable = No se pudo contactar
call-unavailable = No acepta llamadas
call-missed = Llamada perdida
call-hung-up = Colgó
call-lost = Se perdió la conexión

## Settings

settings-title = Ajustes
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versión de desarrollo, { $build })
settings-avb-interface = Interfaz AVB
settings-avb-off = Desactivada
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (solo lista: sin reloj PTP)
settings-avb-off-mac = { $interface } (solo lista: AVB desactivado)
settings-avb-calls = Videollamadas
settings-avb-calls-note = Llama a los demás ordenadores de esta red que tengan las llamadas activadas en foon, y recibe sus llamadas. foon se abre cuando suena una llamada. Las llamadas llevan la cámara y el sonido de cada lado. Sin auriculares, el otro lado puede oírse a sí mismo.
settings-avb-calls-note-mac = Llama a los demás ordenadores de esta red que tengan las llamadas activadas en foon, y recibe sus llamadas. Mientras las llamadas están activadas, foon se inicia al iniciar sesión y sigue abierto sin ninguna ventana, para que suene cuando llegue una llamada. Las llamadas llevan la cámara y el sonido de cada lado. Sin auriculares, el otro lado puede oírse a sí mismo.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } envía silencio: { $error }
settings-avb-audio-error-input = { $stream } no suena en ningún sitio: { $error }
settings-avb-call-name = Nombre en las llamadas
settings-avb-call-name-note = Cómo ven este ordenador los demás. Si lo dejas vacío, es el nombre de este ordenador, { $name }.
avb-could-not-start = No se ha podido usar { $interface }: { $error }

## foon's own

app-name = foon
