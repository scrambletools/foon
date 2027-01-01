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
call-incoming-soon = Arriba una trucada…
call-in-call = En una trucada
call-accept = Accepta
call-decline = Rebutja
call-hang-up = Penja
call-camera = Càmera
call-camera-off = Càmera apagada
call-preview-switch = Deixa que em vegin i em sentin mentre sona
call-previewing = Et poden veure i sentir
call-preview-incoming = No et poden veure ni sentir fins que acceptis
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = General
settings-tab-sound = So
settings-tab-network = Xarxa
settings-tab-internet = Internet
settings-tab-appearance = Aparença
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
settings-call-name-note-phone = El nom que veuen els altres a les trucades. Si el deixes buit, és el nom d’aquest telèfon, { $name }.
avb-could-not-start = No s'ha pogut utilitzar { $interface }: { $error }
avb-not-installed = No disponible. Per trucar als ordinadors d’aquesta xarxa, instal·la { $packages } des de foon.run.

## foon's own

app-name = foon
usage-help =
    Ús: foon [OPCIÓ]

    Videotrucades amb els altres ordinadors d’aquesta xarxa AVB. Les
    trucades fan sonar el foon en execució, que s’inicia si cal.

    Opcions:
      -h, --help        Mostra aquesta ajuda
      -V, --version     Mostra la versió
          --interfaces  Mostra les interfícies amb cable, i si el foon hi
                        pot acceptar trucades
settings-call-interface-note = El port amb cable on el foon troba els altres ordinadors. Les trucades necessiten un port amb un rellotge PTP de maquinari, com el d’una Intel I210.
settings-call-interface-note-mac = El port amb cable on el foon troba els altres ordinadors. Les trucades passen per l’entitat AVB pròpia d’aquest Mac, que necessita l’AVB activat per al port a l’explorador de dispositius de xarxa de la Configuració d’Àudio MIDI.
home-title = Trucades
mirror-title = Comprova com et veus
mirror-none = No s’ha trobat cap càmera.
mirror-error = No s’ha pogut obrir la càmera: { $error }
home-calls-off = Les trucades estan desactivades. Activa-les a Configuració per trucar als altres ordinadors d’aquí i respondre les seves trucades.
home-no-interface = Tria a Configuració el port amb cable on són els altres ordinadors.
settings-tray = Icona a la safata del sistema
settings-tray-note = El foon queda a la safata del sistema quan se’n tanca la finestra, de manera que les trucades continuen sonant. El seu menú obre el foon i truca als altres ordinadors.
settings-tray-mac = Element de la barra de menús
settings-tray-note-mac = El foon queda a la barra de menús quan se’n tanca la finestra, de manera que les trucades continuen sonant. El seu menú obre el foon i truca als altres ordinadors.
settings-update-held = L’actualització espera que acabi la trucada.
tray-open = Obre el foon
tray-call = Truca a { $name }
tray-quit = Surt del foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Quant al foon
menu-settings = Configuració…
menu-services = Serveis
menu-hide = Amaga el foon
menu-hide-others = Amaga els altres
menu-show-all = Mostra-ho tot
menu-edit = Edició
menu-cut = Retalla
menu-copy = Copia
menu-paste = Enganxa
menu-select-all = Selecciona-ho tot
menu-window = Finestra
menu-minimize = Minimitza
menu-zoom = Redimensiona
menu-front = Porta-ho tot al davant
settings-camera = Càmera
settings-camera-note = La càmera que envien les trucades. L’avb-endpointd l’envia des de l’entitat AVB d’aquest ordinador.
settings-camera-none = L’avb-endpointd no llista cap càmera en aquest port, de manera que les trucades no envien imatge.
settings-camera-note-mac = La càmera que envien les trucades, que el foon codifica i envia des de l’entitat AVB pròpia d’aquest Mac.
settings-camera-none-mac = No s’ha trobat cap càmera, de manera que les trucades no envien imatge.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = En aquesta xarxa
home-internet-section = Per internet
home-link-field = Enganxa un enllaç de trucada
home-link-unreadable = Això no és un enllaç de trucada del foon.
home-links-note = Crea un enllaç de trucada i envia’l a qui vulguis que et truqui. Qualsevol que el tingui pot trucar a aquest ordinador fins que caduqui o el retiris.
home-links-note-phone = Crea un enllaç de trucada i envia’l a qui vulguis que et truqui. Qualsevol que el tingui et pot trucar fins que caduqui o el retiris.
home-link-make = Crea un enllaç
home-link-lasting-hour = Durant una hora
home-link-lasting-day = Durant un dia
home-link-lasting-week = Durant una setmana
home-link-lasting-always = Fins que es retiri
home-link-copy = Copia l’enllaç
home-link-copied = Copiat
home-link-withdraw = Retira l’enllaç
home-link-previews = Veure i sentir qui truca abans de respondre
home-computer-previews = Veure i sentir qui truca abans de respondre
home-link-ends-minutes = { $count ->
    [one] Caduca d’aquí a un minut
   *[other] Caduca d’aquí a { $count } minuts
}
home-link-ends-hours = { $count ->
    [one] Caduca d’aquí a una hora
   *[other] Caduca d’aquí a { $count } hores
}
home-link-ends-days = { $count ->
    [one] Caduca d’aquí a un dia
   *[other] Caduca d’aquí a { $count } dies
}
home-mailbox-connecting = Connectant amb el servei de trucades…
home-mailbox-down = No es pot connectar amb el servei de trucades, de manera que els teus enllaços no poden sonar aquí. Tornant-ho a provar…
home-too-many-links = Ja tens tots els enllaços que pots crear. Primer retira’n un.
# $error is the system's own words, often in English.
internet-could-not-start = No s’han pogut iniciar les trucades per internet: { $error }
call-camera-none = No s’ha trobat cap càmera, de manera que la trucada no envia imatge.
call-camera-error = La teva càmera no arriba a la trucada: { $error }
settings-internet-calls = Trucades per internet
settings-internet-calls-note = Truca i respon trucades amb enllaços de trucada, per internet, a través del servei de trucades del foon.
settings-ring-while-closed = Sona amb el foon tancat
settings-ring-while-closed-note = El servei de notificacions de Google desperta el telèfon quan algú truca. No sap qui truca ni amb quin enllaç.
settings-ring-while-closed-note-apple = El servei de notificacions d’Apple desperta el telèfon quan algú truca. No sap qui truca ni amb quin enllaç.
settings-ring-while-closed-note-computer = El servei de notificacions de Google desperta l’ordinador quan algú truca. No sap qui truca ni amb quin enllaç.
settings-internet-camera = Càmera de les trucades per internet
settings-internet-camera-none = No s’ha trobat cap càmera, de manera que les trucades per internet no envien imatge.
settings-quality = Qualitat de les trucades per internet
settings-quality-note = Una qualitat més baixa gasta menys dades en tots dos sentits. Durant una trucada, només canvia el que envieu.
settings-quality-full = Resolució completa de la càmera
settings-quality-medium = Mitjana (fins a 720p)
settings-quality-saver = Estalvi de dades
settings-internet-microphone = Micròfon de les trucades per internet
settings-internet-service = Servei de trucades
settings-internet-service-note = El servei a través del qual sonen els teus enllaços de trucada, el del foon o un que gestionis tu. Les trucades només sonen entre ordinadors que indiquen el mateix.
settings-microphone-default = El predeterminat del sistema
settings-ring-tone = To de trucada
# The ring tones' names.
settings-ring-tone-chime = Carilló
settings-ring-tone-bell = Campana
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bips
settings-ring-tone-soft = Suau
settings-ring-play = Reprodueix el to de trucada
settings-ring-volume = Volum del to
settings-ring-volume-note = Com de fort sonen les trucades.
settings-speaker = Altaveu
settings-speaker-note = On sonen les trucades, i on sents l’altra banda a les trucades per internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codifica les imatges de la càmera quan aquest ordinador no té codificador de vídeo de maquinari. El foon el baixa de Cisco quan l’actives.
settings-openh264-downloading = Baixant l’OpenH264 de Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = No s’ha pogut baixar l’OpenH264: { $error }
settings-appearance = Aparença
settings-appearance-system = Segueix el sistema
settings-appearance-light = Clar
settings-appearance-dark = Fosc
settings-colors = Colors
settings-system-accent = Utilitza el color d'accent del sistema
settings-omarchy-note = Els colors es creen a partir de l'accent de «{ $theme }».
settings-system-accent-note = Els colors es creen a partir del color d'accent del sistema.
settings-system-accent-none = El sistema no té cap color d'accent, de manera que el foon utilitza el que s'ha triat a continuació.
settings-accent-chosen-note = Els colors es creen a partir del color triat a continuació.
settings-controls = Controls
settings-overlay = Controls flotants
settings-overlay-note = Els botons de la trucada suren sobre la imatge i s'amaguen mentre el punter està quiet o és fora de la finestra. Desactivat, es queden en una barra a la part inferior.
settings-overlay-delay = Amaga després de
settings-overlay-delay-note = Quant de temps ha d'estar quiet el punter sobre una trucada perquè els seus botons s'amaguin.
settings-seconds = { $seconds } s
settings-transparency = Transparència
settings-transparency-note = Quanta part de la imatge es veu a través dels controls flotants.
settings-percent = { $percent } %
settings-corner-radius = Radi de les cantonades
settings-corner-radius-note = Per als diàlegs i els controls flotants.
settings-pixels = { $pixels } px
settings-animations = Animacions
settings-animations-note = Barres i panells que llisquen, diàlegs que creixen i botons elàstics.
settings-animations-reduced = Desactivades mentre el sistema demani moviment reduït.
