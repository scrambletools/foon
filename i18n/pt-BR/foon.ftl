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
call-incoming-soon = Uma chamada está chegando…
call-in-call = Em chamada
call-accept = Atender
call-decline = Recusar
call-hang-up = Desligar
call-camera = Câmera
call-camera-off = Câmera desligada
call-preview-switch = Deixar que me vejam e ouçam enquanto toca
call-previewing = Podem ver e ouvir você
call-preview-incoming = Não podem ver nem ouvir você até você atender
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Geral
settings-tab-sound = Som
settings-tab-network = Rede
settings-tab-internet = Internet
settings-tab-appearance = Aparência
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
settings-call-name-note-phone = Como os outros veem você nas chamadas. Se ficar vazio, é o nome deste celular, { $name }.
avb-could-not-start = Não foi possível usar { $interface }: { $error }
avb-not-installed = Indisponível. Para ligar para os computadores desta rede, instale { $packages } em foon.run.

## foon's own

app-name = foon
usage-help =
    Uso: foon [OPÇÃO]

    Chamadas de vídeo com os outros computadores desta rede AVB. As chamadas
    tocam no foon em execução, que é iniciado se necessário.

    Opções:
      -h, --help        Mostra esta ajuda
      -V, --version     Mostra a versão
          --interfaces  Mostra as interfaces com fio e se o foon pode
                        receber chamadas nelas
settings-call-interface-note = A porta com fio em que o foon encontra os outros computadores. As chamadas precisam de uma porta com relógio de hardware PTP, como o de uma Intel I210.
settings-call-interface-note-mac = A porta com fio em que o foon encontra os outros computadores. As chamadas passam pela própria entidade AVB deste Mac, que precisa do AVB ativado para a porta no Navegador de Dispositivos de Rede do app Configuração de Áudio e MIDI.
home-title = Chamadas
mirror-title = Veja como você está
mirror-none = Nenhuma câmera encontrada.
mirror-error = Não foi possível abrir a câmera: { $error }
home-calls-off = As chamadas estão desativadas. Ative-as em Ajustes para ligar para os outros computadores daqui e atender as chamadas deles.
home-no-interface = Escolha em Ajustes a porta com fio em que os outros computadores estão.
settings-tray = Ícone na bandeja
settings-tray-note = O foon continua na bandeja quando a janela é fechada, então as chamadas continuam tocando. O menu dele abre o foon e liga para os outros computadores.
settings-tray-mac = Item na barra de menus
settings-tray-note-mac = O foon continua na barra de menus quando a janela é fechada, então as chamadas continuam tocando. O menu dele abre o foon e liga para os outros computadores.
settings-update-held = A atualização espera a chamada terminar.
tray-open = Abrir foon
tray-call = Ligar para { $name }
tray-quit = Encerrar foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Sobre o foon
menu-settings = Ajustes…
menu-services = Serviços
menu-hide = Ocultar foon
menu-hide-others = Ocultar Outros
menu-show-all = Mostrar Tudo
menu-edit = Editar
menu-cut = Recortar
menu-copy = Copiar
menu-paste = Colar
menu-select-all = Selecionar Tudo
menu-window = Janela
menu-minimize = Minimizar
menu-zoom = Zoom
menu-front = Trazer Todas para a Frente
settings-camera = Câmera
settings-camera-note = A câmera que as chamadas enviam. O avb-endpointd a envia pela entidade AVB deste computador.
settings-camera-none = O avb-endpointd não lista nenhuma câmera nesta porta, então as chamadas não enviam imagem.
settings-camera-note-mac = A câmera que as chamadas enviam, que o foon codifica e envia pela própria entidade AVB deste Mac.
settings-camera-none-mac = Nenhuma câmera encontrada, então as chamadas não enviam imagem.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Nesta rede
home-internet-section = Pela internet
home-link-field = Cole um link de chamada
home-link-unreadable = Isso não é um link de chamada do foon.
home-links-note = Crie um link de chamada e envie a quem você quiser que ligue para você. Qualquer pessoa com ele pode ligar para este computador até ele expirar ou você revogá-lo.
home-links-note-phone = Crie um link de chamada e envie a quem você quiser que ligue para você. Qualquer pessoa com ele pode ligar para você até ele expirar ou você revogá-lo.
home-link-make = Criar link
home-link-lasting-hour = Por uma hora
home-link-lasting-day = Por um dia
home-link-lasting-week = Por uma semana
home-link-lasting-always = Até ser revogado
home-link-copy = Copiar link
home-link-copied = Copiado
home-link-withdraw = Revogar link
home-link-previews = Ver e ouvir quem liga antes de atender
home-computer-previews = Ver e ouvir quem liga antes de atender
home-link-ends-minutes = { $count ->
    [one] Expira em { $count } minuto
   *[other] Expira em { $count } minutos
}
home-link-ends-hours = { $count ->
    [one] Expira em { $count } hora
   *[other] Expira em { $count } horas
}
home-link-ends-days = { $count ->
    [one] Expira em { $count } dia
   *[other] Expira em { $count } dias
}
home-mailbox-connecting = Conectando ao serviço de chamadas…
home-mailbox-down = Não foi possível acessar o serviço de chamadas, então os seus links não podem tocar aqui. Tentando de novo…
home-too-many-links = Você já tem o máximo de links que pode criar. Revogue um primeiro.
# $error is the system's own words, often in English.
internet-could-not-start = Não foi possível iniciar as chamadas pela internet: { $error }
call-camera-none = Nenhuma câmera encontrada, então a chamada não envia imagem.
call-camera-error = Sua câmera não está chegando à chamada: { $error }
settings-internet-calls = Chamadas pela internet
settings-internet-calls-note = Faça e receba chamadas com links de chamada pela internet, através do serviço de chamadas do foon.
settings-ring-while-closed = Tocar com o foon fechado
settings-ring-while-closed-note = O serviço de notificações do Google acorda seu telefone quando alguém liga. Ele não sabe quem está ligando nem com qual link.
settings-ring-while-closed-note-apple = O serviço de notificações da Apple acorda seu telefone quando alguém liga. Ele não sabe quem está ligando nem com qual link.
settings-ring-while-closed-note-computer = O serviço de notificações do Google acorda seu computador quando alguém liga. Ele não sabe quem está ligando nem com qual link.
settings-internet-camera = Câmera das chamadas pela internet
settings-internet-camera-none = Nenhuma câmera encontrada, então as chamadas pela internet não enviam imagem.
settings-quality = Qualidade das chamadas pela internet
settings-quality-note = Uma qualidade menor usa menos dados nos dois sentidos. Em uma chamada em andamento, muda só o que você envia.
settings-quality-full = Resolução total da câmera
settings-quality-medium = Média (até 720p)
settings-quality-saver = Economizar dados
settings-internet-microphone = Microfone das chamadas pela internet
settings-internet-service = Serviço de chamadas
settings-internet-service-note = O serviço pelo qual os seus links de chamada tocam, o do foon ou um que você executa. As chamadas só tocam entre computadores que indicam o mesmo.
settings-microphone-default = O padrão do sistema
settings-ring-tone = Toque
# The ring tones' names.
settings-ring-tone-chime = Carrilhão
settings-ring-tone-bell = Campainha
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bipes
settings-ring-tone-soft = Suave
settings-ring-play = Ouvir o toque
settings-ring-volume = Volume do toque
settings-ring-volume-note = Quão alto as chamadas tocam.
settings-speaker = Alto-falante
settings-speaker-note = Onde as chamadas tocam e onde você ouve o outro lado nas chamadas pela internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codifica a imagem da sua câmera quando este computador não tem codificador de vídeo por hardware. O foon o baixa da Cisco quando você o ativa.
settings-openh264-downloading = Baixando o OpenH264 da Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Não foi possível baixar o OpenH264: { $error }
settings-appearance = Aparência
settings-appearance-system = Seguir o sistema
settings-appearance-light = Claro
settings-appearance-dark = Escuro
settings-colors = Cores
settings-system-accent = Usar a cor de destaque do sistema
settings-omarchy-note = As cores são criadas a partir da cor de destaque de “{ $theme }”.
settings-system-accent-note = As cores são criadas a partir da cor de destaque do sistema.
settings-system-accent-none = O sistema não tem cor de destaque, então o foon usa a cor escolhida abaixo.
settings-accent-chosen-note = As cores são criadas a partir da cor escolhida abaixo.
settings-controls = Controles
settings-overlay = Controles flutuantes
settings-overlay-note = Os botões da chamada flutuam sobre a imagem e se recolhem enquanto o ponteiro está parado ou fora da janela. Desativado, eles ficam em uma barra na parte de baixo.
settings-overlay-delay = Ocultar após
settings-overlay-delay-note = Quanto tempo o ponteiro fica parado sobre uma chamada antes que os botões dela se recolham.
settings-seconds = { $seconds } s
settings-transparency = Transparência
settings-transparency-note = Quanto da imagem aparece através dos controles flutuantes.
settings-percent = { $percent }%
settings-corner-radius = Raio dos cantos
settings-corner-radius-note = Para diálogos e os controles flutuantes.
settings-pixels = { $pixels } px
settings-animations = Animações
settings-animations-note = Barras e painéis deslizantes, diálogos que crescem e botões com efeito de mola.
settings-animations-reduced = Desativadas enquanto o sistema pedir movimento reduzido.
