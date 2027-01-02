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
call-incoming-soon = Está a chegar uma chamada…
call-in-call = Em chamada
call-accept = Atender
call-decline = Recusar
call-hang-up = Desligar
call-camera = Câmara
call-camera-off = Câmara desligada
call-preview-switch = Deixar que me vejam e ouçam enquanto toca
call-previewing = A outra pessoa vê a sua câmara e ouve o seu microfone
call-preview-incoming = A outra pessoa não vê a sua câmara nem ouve o seu microfone até atender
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Geral
settings-tab-sound = Som
settings-tab-network = Rede
settings-tab-internet = Internet
settings-tab-appearance = Aspeto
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
settings-call-name-note-phone = O nome que os outros veem nas chamadas. Se ficar vazio, é o nome deste telemóvel, { $name }.
avb-could-not-start = Não foi possível utilizar { $interface }: { $error }
avb-not-installed = Indisponível. Para ligar para os computadores desta rede, instale { $packages } a partir de foon.run.

## foon's own

app-name = foon
usage-help =
    Utilização: foon [OPÇÃO]

    Videochamadas com os outros computadores desta rede AVB. As chamadas
    tocam no foon em execução, que é iniciado se for preciso.

    Opções:
      -h, --help        Mostra esta ajuda
      -V, --version     Mostra a versão
          --interfaces  Mostra as interfaces com fios e se o foon pode
                        receber chamadas nelas
settings-call-interface-note = A porta com fios em que o foon encontra os outros computadores. As chamadas precisam de uma porta com um relógio de hardware PTP, como o de uma Intel I210.
settings-call-interface-note-mac = A porta com fios em que o foon encontra os outros computadores. As chamadas passam pela própria entidade AVB deste Mac, que precisa de ter o AVB ativado para a porta no Navegador de dispositivos em rede da aplicação Configuração de Áudio MIDI.
home-title = Chamadas
mirror-title = Veja como está
mirror-none = Nenhuma câmara encontrada.
mirror-error = Não foi possível abrir a câmara: { $error }
home-calls-off = As chamadas estão desativadas. Ative-as nas Definições para ligar para os outros computadores daqui e atender as chamadas deles.
home-no-interface = Escolha nas Definições a porta com fios em que estão os outros computadores.
settings-tray = Ícone na área de notificação
settings-tray-note = O foon fica na área de notificação quando a janela é fechada, por isso as chamadas continuam a tocar. O seu menu abre o foon e liga para os outros computadores.
settings-tray-mac = Item na barra de menus
settings-tray-note-mac = O foon fica na barra de menus quando a janela é fechada, por isso as chamadas continuam a tocar. O seu menu abre o foon e liga para os outros computadores.
settings-update-held = A atualização aguarda que a chamada termine.
tray-open = Abrir o foon
tray-call = Ligar para { $name }
tray-quit = Sair do foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Acerca do foon
menu-settings = Definições…
menu-services = Serviços
menu-hide = Ocultar foon
menu-hide-others = Ocultar outros
menu-show-all = Mostrar tudo
menu-edit = Edição
menu-cut = Cortar
menu-copy = Copiar
menu-paste = Colar
menu-select-all = Selecionar tudo
menu-window = Janela
menu-minimize = Minimizar
menu-zoom = Redimensionar
menu-front = Passar tudo para a frente
settings-camera = Câmara
settings-camera-note = A câmara que as chamadas enviam. O avb-endpointd envia-a a partir da entidade AVB deste computador.
settings-camera-none = O avb-endpointd não lista nenhuma câmara nesta porta, por isso as chamadas não enviam imagem.
settings-camera-note-mac = A câmara que as chamadas enviam, que o foon codifica e envia a partir da própria entidade AVB deste Mac.
settings-camera-none-mac = Nenhuma câmara encontrada, por isso as chamadas não enviam imagem.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Nesta rede
home-internet-section = Pela Internet
home-link-field = Cole um link de chamada
home-link-unreadable = Isto não é um link de chamada do foon.
home-links-note = Crie um link de chamada e envie-o a quem quiser que lhe ligue. Qualquer pessoa que o tenha pode ligar para este computador até ele expirar ou até o revogar.
home-links-note-phone = Crie um link de chamada e envie-o a quem quiser que lhe ligue. Qualquer pessoa que o tenha pode ligar-lhe até ele expirar ou até o revogar.
home-link-make = Criar link
home-link-lasting-hour = Durante uma hora
home-link-lasting-day = Durante um dia
home-link-lasting-week = Durante uma semana
home-link-lasting-always = Até ser revogado
home-link-copy = Copiar link
home-link-copied = Copiado
home-link-withdraw = Revogar link
home-link-previews = Ver e ouvir quem liga antes de atender
home-computer-previews = Ver e ouvir quem liga antes de atender
home-link-ends-minutes = { $count ->
    [one] Expira dentro de um minuto
   *[other] Expira dentro de { $count } minutos
}
home-link-ends-hours = { $count ->
    [one] Expira dentro de uma hora
   *[other] Expira dentro de { $count } horas
}
home-link-ends-days = { $count ->
    [one] Expira dentro de um dia
   *[other] Expira dentro de { $count } dias
}
home-mailbox-connecting = A estabelecer ligação ao serviço de chamadas…
home-mailbox-down = Não é possível chegar ao serviço de chamadas, por isso os seus links não podem tocar aqui. A tentar novamente…
home-too-many-links = Já tem o máximo de links que pode criar. Revogue um primeiro.
# $error is the system's own words, often in English.
internet-could-not-start = Não foi possível iniciar as chamadas pela Internet: { $error }
call-camera-none = Nenhuma câmara encontrada, por isso a chamada não envia imagem.
call-camera-error = A sua câmara não está a chegar à chamada: { $error }
settings-internet-calls = Chamadas pela Internet
settings-internet-calls-note = Faça e receba chamadas com links de chamada pela Internet, através do serviço de chamadas do foon.
settings-ring-while-closed = Tocar com o foon fechado
settings-ring-while-closed-note = O serviço de notificações da Google acorda o seu telemóvel quando alguém liga. Não sabe quem liga nem com que link.
settings-ring-while-closed-note-apple = O serviço de notificações da Apple acorda o seu telemóvel quando alguém liga. Não sabe quem liga nem com que link.
settings-ring-while-closed-note-computer = O serviço de notificações da Google acorda o seu computador quando alguém liga. Não sabe quem liga nem com que link.
settings-internet-camera = Câmara das chamadas pela Internet
settings-internet-camera-none = Nenhuma câmara encontrada, por isso as chamadas pela Internet não enviam imagem.
settings-quality = Qualidade das chamadas pela Internet
settings-quality-note = Uma qualidade mais baixa usa menos dados nos dois sentidos. Numa chamada em curso, muda apenas o que envia.
settings-quality-full = Resolução total da câmara
settings-quality-medium = Média (até 720p)
settings-quality-saver = Poupar dados
settings-internet-microphone = Microfone das chamadas pela Internet
settings-internet-service = Serviço de chamadas
settings-internet-service-note = O serviço através do qual os seus links de chamada tocam, o do foon ou um que execute. As chamadas só tocam entre computadores que indiquem o mesmo.
settings-microphone-default = O predefinido do sistema
settings-ring-tone = Toque
# The ring tones' names.
settings-ring-tone-chime = Carrilhão
settings-ring-tone-bell = Campainha
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bipes
settings-ring-tone-soft = Suave
settings-ring-play = Reproduzir o toque
settings-ring-volume = Volume do toque
settings-ring-volume-note = Quão alto tocam as chamadas.
settings-speaker = Altifalante
settings-speaker-note = Onde as chamadas tocam e onde ouve o outro lado nas chamadas pela Internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codifica a imagem da sua câmara quando este computador não tem codificador de vídeo por hardware. O foon transfere-o da Cisco quando o ativar.
settings-openh264-downloading = A transferir o OpenH264 da Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Não foi possível transferir o OpenH264: { $error }
settings-appearance = Aspeto
settings-appearance-system = Seguir o sistema
settings-appearance-light = Claro
settings-appearance-dark = Escuro
settings-colors = Cores
settings-system-accent = Utilizar a cor de destaque do sistema
settings-omarchy-note = As cores são criadas a partir da cor de destaque de «{ $theme }».
settings-system-accent-note = As cores são criadas a partir da cor de destaque do sistema.
settings-system-accent-none = O sistema não tem cor de destaque, pelo que o foon utiliza a cor escolhida abaixo.
settings-accent-chosen-note = As cores são criadas a partir da cor escolhida abaixo.
settings-controls = Controlos
settings-overlay = Controlos flutuantes
settings-overlay-note = Os botões da chamada flutuam sobre a imagem e recolhem-se enquanto o ponteiro está parado ou fora da janela. Desativado, ficam numa barra na parte inferior.
settings-overlay-delay = Ocultar após
settings-overlay-delay-note = Quanto tempo o ponteiro fica parado sobre uma chamada antes de os botões dela se recolherem.
settings-seconds = { $seconds } s
settings-transparency = Transparência
settings-transparency-note = Quanto da imagem se vê através dos controlos flutuantes.
settings-percent = { $percent }%
settings-corner-radius = Raio dos cantos
settings-corner-radius-note = Para caixas de diálogo e os controlos flutuantes.
settings-pixels = { $pixels } px
settings-animations = Animações
settings-animations-note = Barras e painéis deslizantes, caixas de diálogo que crescem e botões com efeito de mola.
settings-animations-reduced = Desativadas enquanto o sistema pedir movimento reduzido.
