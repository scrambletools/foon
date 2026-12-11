# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Português (Portugal)

## Common

common-cancel = Cancelar
common-close = Fechar
common-more = Mais
overlay-keep-shown = Manter os controlos fixos
overlay-auto-hide = Deixar os controlos a flutuar sobre a imagem

## Calls

action-call = Ligar
action-mute = Desativar som
action-unmute = Ativar som
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Nenhum computador aqui aceita chamadas
call-calling = A ligar…
call-ringing = A tocar…
call-incoming = Está a ligar-lhe
call-in-call = Em chamada
call-accept = Atender
call-decline = Recusar
call-hang-up = Desligar
call-camera = Câmara
call-camera-off = Câmara desligada
call-interrupted = Ligação instável…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = O seu microfone não está a chegar à chamada: { $error }
call-speakers-error = A chamada não está a chegar aos seus altifalantes: { $error }
call-microphone-silent = O microfone está em silêncio. Verifique se está ligado e com o volume alto.
avb-pipewire-alsa = Instale o pipewire-alsa para que os fluxos AVB possam usar o microfone e os altifalantes do servidor de som.
call-ended = Chamada terminada
call-declined = Recusada
call-busy = Ocupado, tente mais tarde
call-no-answer = Sem resposta
call-unreachable = Não foi possível contactar
call-unavailable = Não aceita chamadas
call-missed = Chamada perdida
call-hung-up = Desligou
call-lost = A ligação perdeu-se

## Settings

settings-title = Definições
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versão de desenvolvimento, { $build })
settings-avb-interface = Interface AVB
settings-avb-off = Desativada
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (só lista: sem relógio PTP)
settings-avb-off-mac = { $interface } (só lista: AVB desativado)
settings-avb-calls = Videochamadas
settings-avb-calls-note = Ligue para os outros computadores desta rede que têm as chamadas ativadas no foon e atenda as chamadas deles. O foon abre quando uma chamada toca. As chamadas levam a câmara e o som de cada lado. Sem auscultadores, o outro lado pode ouvir-se a si próprio.
settings-avb-calls-note-mac = Ligue para os outros computadores desta rede que têm as chamadas ativadas no foon e atenda as chamadas deles. Enquanto as chamadas estão ativadas, o foon abre ao iniciar a sessão e fica aberto sem janela, para tocar quando chega uma chamada. As chamadas levam a câmara e o som de cada lado. Sem auscultadores, o outro lado pode ouvir-se a si próprio.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } envia silêncio: { $error }
settings-avb-audio-error-input = { $stream } não é reproduzido em lado nenhum: { $error }
settings-avb-call-name = Nome nas chamadas
settings-avb-call-name-note = Como os outros computadores veem este. Se ficar vazio, é o nome deste computador, { $name }.
avb-could-not-start = Não foi possível utilizar { $interface }: { $error }

## foon's own

app-name = foon
