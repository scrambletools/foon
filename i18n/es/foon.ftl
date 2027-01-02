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
call-incoming-soon = Está entrando una llamada…
call-in-call = En una llamada
call-accept = Aceptar
call-decline = Rechazar
call-hang-up = Colgar
call-camera = Cámara
call-camera-off = Cámara apagada
call-preview-switch = Dejar que me vean y oigan mientras suena
call-previewing = Te pueden ver y oír
call-preview-incoming = No pueden verte ni oírte hasta que aceptes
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = General
settings-tab-sound = Sonido
settings-tab-network = Red
settings-tab-internet = Internet
settings-tab-appearance = Apariencia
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
settings-call-name-note-phone = El nombre que ven los demás en las llamadas. Si lo dejas vacío, es el nombre de este teléfono, { $name }.
avb-could-not-start = No se ha podido usar { $interface }: { $error }
avb-not-installed = No disponible. Para llamar a los ordenadores de esta red, instala { $packages } desde foon.run.

## foon's own

app-name = foon
usage-help =
    Uso: foon [OPCIÓN]

    Videollamadas con los demás ordenadores de esta red AVB. Las llamadas
    hacen sonar el foon en ejecución, que se inicia si hace falta.

    Opciones:
      -h, --help        Mostrar esta ayuda
      -V, --version     Mostrar la versión
          --interfaces  Mostrar las interfaces cableadas y si foon puede
                        aceptar llamadas en ellas
settings-call-interface-note = El puerto cableado en el que foon encuentra los demás ordenadores. Las llamadas necesitan un puerto con un reloj de hardware PTP, como el de una Intel I210.
settings-call-interface-note-mac = El puerto cableado en el que foon encuentra los demás ordenadores. Las llamadas pasan por la propia entidad AVB de este Mac, que necesita AVB activado para el puerto en el explorador de dispositivos de red de Configuración de Audio MIDI.
home-title = Llamadas
mirror-title = Comprueba cómo te ves
mirror-none = No se ha encontrado ninguna cámara.
mirror-error = No se ha podido abrir la cámara: { $error }
home-calls-off = Las llamadas están desactivadas. Actívalas en Ajustes para llamar a los demás ordenadores de aquí y recibir sus llamadas.
home-no-interface = Elige en Ajustes el puerto cableado en el que están los demás ordenadores.
settings-tray = Icono en la bandeja del sistema
settings-tray-note = foon sigue en la bandeja del sistema cuando se cierra su ventana, así que las llamadas siguen sonando. Su menú abre foon y llama a los demás ordenadores.
settings-tray-mac = Elemento de la barra de menús
settings-tray-note-mac = foon sigue en la barra de menús cuando se cierra su ventana, así que las llamadas siguen sonando. Su menú abre foon y llama a los demás ordenadores.
settings-update-held = La actualización espera a que termine la llamada.
tray-open = Abrir foon
tray-call = Llamar a { $name }
tray-quit = Salir de foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Acerca de foon
menu-settings = Ajustes…
menu-services = Servicios
menu-hide = Ocultar foon
menu-hide-others = Ocultar otros
menu-show-all = Mostrar todo
menu-edit = Edición
menu-cut = Cortar
menu-copy = Copiar
menu-paste = Pegar
menu-select-all = Seleccionar todo
menu-window = Ventana
menu-minimize = Minimizar
menu-zoom = Zoom
menu-front = Traer todo al frente
settings-camera = Cámara
settings-camera-note = La cámara que envían las llamadas. avb-endpointd la envía desde la entidad AVB de este ordenador.
settings-camera-none = avb-endpointd no muestra ninguna cámara en este puerto, así que las llamadas no envían imagen.
settings-camera-note-mac = La cámara que envían las llamadas, que foon codifica y envía desde la propia entidad AVB de este Mac.
settings-camera-none-mac = No se ha encontrado ninguna cámara, así que las llamadas no envían imagen.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = En esta red
home-internet-section = Por internet
home-link-field = Pega un enlace de llamada
home-link-unreadable = Eso no es un enlace de llamada de foon.
home-links-note = Crea un enlace de llamada y envíalo a quien quieras que te llame. Cualquiera que lo tenga puede llamar a este ordenador hasta que caduque o lo retires.
home-links-note-phone = Crea un enlace de llamada y envíalo a quien quieras que te llame. Cualquiera que lo tenga puede llamarte hasta que caduque o lo retires.
home-link-make = Crear un enlace
home-link-lasting-hour = Durante una hora
home-link-lasting-day = Durante un día
home-link-lasting-week = Durante una semana
home-link-lasting-always = Hasta retirarlo
home-link-copy = Copiar enlace
home-link-copied = Copiado
home-link-withdraw = Retirar enlace
home-link-previews = Ver y oír a quien llama antes de contestar
home-computer-previews = Ver y oír a quien llama antes de contestar
home-link-ends-minutes = { $count ->
    [one] Caduca en un minuto
   *[other] Caduca en { $count } minutos
}
home-link-ends-hours = { $count ->
    [one] Caduca en una hora
   *[other] Caduca en { $count } horas
}
home-link-ends-days = { $count ->
    [one] Caduca en un día
   *[other] Caduca en { $count } días
}
home-mailbox-connecting = Conectando con el servicio de llamadas…
home-mailbox-down = No se puede conectar con el servicio de llamadas, así que tus enlaces no pueden sonar aquí. Volviendo a intentarlo…
home-too-many-links = Ya tienes todos los enlaces que puedes crear. Retira uno primero.
# $error is the system's own words, often in English.
internet-could-not-start = No se han podido iniciar las llamadas por internet: { $error }
call-camera-none = No se ha encontrado ninguna cámara, así que la llamada no envía imagen.
call-camera-error = Tu cámara no llega a la llamada: { $error }
settings-internet-calls = Llamadas por internet
settings-internet-calls-note = Llama y recibe llamadas con enlaces de llamada, por internet, a través del servicio de llamadas de foon.
settings-ring-while-closed = Sonar con foon cerrado
settings-ring-while-closed-note = El servicio de notificaciones de Google despierta tu teléfono cuando alguien llama. No sabe quién llama ni con qué enlace.
settings-ring-while-closed-note-apple = El servicio de notificaciones de Apple despierta tu teléfono cuando alguien llama. No sabe quién llama ni con qué enlace.
settings-ring-while-closed-note-computer = El servicio de notificaciones de Google despierta tu ordenador cuando alguien llama. No sabe quién llama ni con qué enlace.
settings-internet-camera = Cámara para las llamadas por internet
settings-internet-camera-none = No se ha encontrado ninguna cámara, así que las llamadas por internet no envían imagen.
settings-quality = Calidad de las llamadas por internet
settings-quality-note = Una calidad más baja gasta menos datos en ambos sentidos. En una llamada en curso, solo cambia lo que envías.
settings-quality-full = Resolución completa de la cámara
settings-quality-medium = Media (hasta 720p)
settings-quality-saver = Ahorrar datos
settings-internet-microphone = Micrófono para las llamadas por internet
settings-internet-service = Servicio de llamadas
settings-internet-service-note = El servicio a través del que suenan tus enlaces de llamada, el de foon o uno que ejecutes tú. Las llamadas solo suenan entre ordenadores que indican el mismo.
settings-microphone-default = El predeterminado del sistema
settings-ring-tone = Tono de llamada
# The ring tones' names.
settings-ring-tone-chime = Carillón
settings-ring-tone-bell = Campana
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Pitidos
settings-ring-tone-soft = Suave
settings-ring-play = Reproducir el tono de llamada
settings-ring-volume = Volumen del tono
settings-ring-volume-note = Lo fuerte que suenan las llamadas.
settings-speaker = Altavoz
settings-speaker-note = Dónde suenan las llamadas y dónde oyes al otro lado en las llamadas por internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codifica las imágenes de tu cámara cuando este ordenador no tiene codificador de vídeo por hardware. foon lo descarga de Cisco cuando lo activas.
settings-openh264-downloading = Descargando OpenH264 de Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = No se ha podido descargar OpenH264: { $error }
settings-appearance = Apariencia
settings-appearance-system = Seguir el sistema
settings-appearance-light = Claro
settings-appearance-dark = Oscuro
settings-colors = Colores
settings-system-accent = Usar el color de acento del sistema
settings-omarchy-note = Los colores se crean a partir del color de acento de “{ $theme }”.
settings-system-accent-note = Los colores se crean a partir del color de acento del sistema.
settings-system-accent-none = El sistema no tiene color de acento, así que foon usa el elegido abajo.
settings-accent-chosen-note = Los colores se crean a partir del color elegido abajo.
settings-controls = Controles
settings-overlay = Controles flotantes
settings-overlay-note = Los botones de la llamada flotan sobre la imagen y se ocultan deslizándose mientras el puntero está quieto o fuera de la ventana. Desactivado, quedan en una barra en la parte inferior.
settings-overlay-delay = Ocultar tras
settings-overlay-delay-note = Cuánto tiempo debe estar quieto el puntero sobre una llamada antes de que sus botones se oculten.
settings-seconds = { $seconds } s
settings-transparency = Transparencia
settings-transparency-note = Cuánto se ve la imagen a través de los controles flotantes.
settings-percent = { $percent }%
settings-corner-radius = Radio de las esquinas
settings-corner-radius-note = Para los diálogos y los controles flotantes.
settings-pixels = { $pixels } px
settings-animations = Animaciones
settings-animations-note = Barras y paneles que se deslizan, diálogos que crecen y botones con rebote.
settings-animations-reduced = Desactivadas mientras el sistema pida reducir el movimiento.
