# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Português (Brasil)

## Common

common-cancel = Cancelar
common-close = Fechar
common-more = Mais
overlay-keep-shown = Manter os controles fixos
overlay-auto-hide = Deixar os controles flutuando sobre a imagem

## Calls

action-call = Ligar
action-mute = Silenciar
action-unmute = Ativar som
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Nenhum computador aqui aceita chamadas
call-calling = Chamando…
call-ringing = Tocando…
call-incoming = Está ligando para você
call-in-call = Em chamada
call-accept = Atender
call-decline = Recusar
call-hang-up = Desligar
call-camera = Câmera
call-camera-off = Câmera desligada
call-interrupted = Conexão instável…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Seu microfone não está chegando à chamada: { $error }
call-speakers-error = A chamada não está chegando aos seus alto-falantes: { $error }
call-microphone-silent = Seu microfone está mudo. Verifique se ele está ligado e com o volume alto.
avb-pipewire-alsa = Instale o pipewire-alsa para que os fluxos AVB possam usar o microfone e os alto-falantes do servidor de som.
call-ended = Chamada encerrada
call-declined = Recusada
call-busy = Ocupado, tente mais tarde
call-no-answer = Sem resposta
call-unreachable = Não foi possível contatar
call-unavailable = Não aceita chamadas
call-missed = Chamada perdida
call-hung-up = Desligou
call-lost = A conexão caiu

## Settings

settings-title = Ajustes
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versão de desenvolvimento, { $build })
settings-avb-interface = Interface AVB
settings-avb-off = Desativada
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (só lista: sem relógio PTP)
settings-avb-off-mac = { $interface } (só lista: AVB desativado)
settings-avb-calls = Chamadas de vídeo
settings-avb-calls-note = Ligue para os outros computadores desta rede que têm as chamadas ativadas no foon e atenda as chamadas deles. O foon abre quando uma chamada toca. As chamadas levam a câmera e o som de cada lado. Sem fones de ouvido, o outro lado pode ouvir a si mesmo.
settings-avb-calls-note-mac = Ligue para os outros computadores desta rede que têm as chamadas ativadas no foon e atenda as chamadas deles. Enquanto as chamadas estão ativadas, o foon abre ao iniciar a sessão e fica aberto sem janela, para tocar quando chega uma chamada. As chamadas levam a câmera e o som de cada lado. Sem fones de ouvido, o outro lado pode ouvir a si mesmo.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } envia silêncio: { $error }
settings-avb-audio-error-input = { $stream } não toca em lugar nenhum: { $error }
settings-avb-call-name = Nome nas chamadas
settings-avb-call-name-note = Como os outros computadores veem este. Se ficar vazio, é o nome deste computador, { $name }.
avb-could-not-start = Não foi possível usar { $interface }: { $error }

## foon's own

app-name = foon
