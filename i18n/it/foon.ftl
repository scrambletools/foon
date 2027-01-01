# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Italiano

## Common

common-cancel = Annulla
common-close = Chiudi
common-more = Altro
overlay-keep-shown = Mantieni i controlli ancorati
overlay-auto-hide = Fai fluttuare i controlli sopra l'immagine

## Calls

action-call = Chiama
action-mute = Disattiva audio
action-unmute = Riattiva audio
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Nessun computer qui accetta chiamate
call-calling = Chiamata in corso…
call-ringing = Squilla…
call-incoming = Ti sta chiamando
call-incoming-soon = Chiamata in arrivo…
call-in-call = In chiamata
call-accept = Accetta
call-decline = Rifiuta
call-hang-up = Riaggancia
call-camera = Videocamera
call-camera-off = Videocamera spenta
call-preview-switch = Fammi vedere e sentire mentre squilla
call-previewing = Ti vedono e ti sentono
call-preview-incoming = Non ti vedono né ti sentono finché non accetti
call-interrupted = Connessione interrotta…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Il tuo microfono non arriva alla chiamata: { $error }
call-speakers-error = La chiamata non arriva ai tuoi altoparlanti: { $error }
call-microphone-silent = Il microfono è muto. Controlla che sia acceso e che il volume sia alzato.
avb-pipewire-alsa = Installa pipewire-alsa perché i flussi AVB possano usare il microfono e gli altoparlanti del server audio.
call-ended = Chiamata terminata
call-declined = Rifiutata
call-busy = Occupato, riprova più tardi
call-no-answer = Nessuna risposta
call-unreachable = Non raggiungibile
call-unavailable = Non accetta chiamate
call-missed = Chiamata persa
call-hung-up = Ha riagganciato
call-lost = La connessione si è persa

## Settings

settings-title = Impostazioni
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Generali
settings-tab-sound = Audio
settings-tab-network = Rete
settings-tab-internet = Internet
settings-tab-appearance = Aspetto
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versione di sviluppo, { $build })
settings-avb-interface = Interfaccia AVB
settings-avb-off = Disattivata
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (solo elenco: nessun clock PTP)
settings-avb-off-mac = { $interface } (solo elenco: AVB disattivato)
settings-avb-calls = Videochiamate
settings-avb-calls-note = Chiama gli altri computer di questa rete che hanno le chiamate attive in foon e rispondi alle loro chiamate. foon si apre quando squilla una chiamata. Le chiamate portano la videocamera e l’audio di ogni lato. Senza cuffie, l’altro lato potrebbe sentire sé stesso.
settings-avb-calls-note-mac = Chiama gli altri computer di questa rete che hanno le chiamate attive in foon e rispondi alle loro chiamate. Finché le chiamate sono attive, foon si avvia all’accesso e resta aperto senza finestre, così squilla quando arriva una chiamata. Le chiamate portano la videocamera e l’audio di ogni lato. Senza cuffie, l’altro lato potrebbe sentire sé stesso.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } invia silenzio: { $error }
settings-avb-audio-error-input = { $stream } non viene riprodotto da nessuna parte: { $error }
settings-avb-call-name = Nome nelle chiamate
settings-avb-call-name-note = Il nome con cui gli altri computer vedono questo. Se vuoto, è il nome di questo computer, { $name }.
settings-call-name-note-phone = Il nome che gli altri vedono nelle chiamate. Se vuoto, è il nome di questo telefono, { $name }.
avb-could-not-start = Impossibile usare { $interface }: { $error }
avb-not-installed = Non disponibile. Per chiamare i computer di questa rete, installa { $packages } da foon.run.

## foon's own

app-name = foon
usage-help =
    Uso: foon [OPZIONE]

    Videochiamate con gli altri computer di questa rete AVB. Le chiamate
    fanno squillare foon in esecuzione, che si avvia se necessario.

    Opzioni:
      -h, --help        Mostra questo aiuto
      -V, --version     Mostra la versione
          --interfaces  Mostra le interfacce cablate e se foon può
                        accettare chiamate su ciascuna
settings-call-interface-note = La porta cablata su cui foon trova gli altri computer. Le chiamate richiedono una porta con un clock hardware PTP, come quella di una Intel I210.
settings-call-interface-note-mac = La porta cablata su cui foon trova gli altri computer. Le chiamate passano per l’entità AVB propria di questo Mac, che richiede AVB attivato per la porta nel browser dispositivi di rete di Configurazione MIDI Audio.
home-title = Chiamate
mirror-title = Controlla il tuo aspetto
mirror-none = Nessuna videocamera trovata.
mirror-error = Impossibile aprire la videocamera: { $error }
home-calls-off = Le chiamate sono disattivate. Attivale nelle Impostazioni per chiamare gli altri computer di qui e rispondere alle loro chiamate.
home-no-interface = Scegli nelle Impostazioni la porta cablata su cui si trovano gli altri computer.
settings-tray = Icona nell’area di notifica
settings-tray-note = foon resta nell’area di notifica quando la sua finestra si chiude, così le chiamate squillano comunque. Il suo menu apre foon e chiama gli altri computer.
settings-tray-mac = Elemento nella barra dei menu
settings-tray-note-mac = foon resta nella barra dei menu quando la sua finestra si chiude, così le chiamate squillano comunque. Il suo menu apre foon e chiama gli altri computer.
settings-update-held = L’aggiornamento attende la fine della chiamata.
tray-open = Apri foon
tray-call = Chiama { $name }
tray-quit = Esci da foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Informazioni su foon
menu-settings = Impostazioni…
menu-services = Servizi
menu-hide = Nascondi foon
menu-hide-others = Nascondi altre
menu-show-all = Mostra tutte
menu-edit = Modifica
menu-cut = Taglia
menu-copy = Copia
menu-paste = Incolla
menu-select-all = Seleziona tutto
menu-window = Finestra
menu-minimize = Contrai
menu-zoom = Zoom
menu-front = Porta tutto in primo piano
settings-camera = Videocamera
settings-camera-note = La videocamera che inviano le chiamate. avb-endpointd la invia dall’entità AVB di questo computer.
settings-camera-none = avb-endpointd non elenca nessuna videocamera su questa porta, quindi le chiamate non inviano immagini.
settings-camera-note-mac = La videocamera che inviano le chiamate, che foon codifica e invia dall’entità AVB propria di questo Mac.
settings-camera-none-mac = Nessuna videocamera trovata, quindi le chiamate non inviano immagini.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Su questa rete
home-internet-section = Via Internet
home-link-field = Incolla un link di chiamata
home-link-unreadable = Questo non è un link di chiamata di foon.
home-links-note = Crea un link di chiamata e invialo a chi vuoi che ti chiami. Chiunque lo abbia può chiamare questo computer finché non scade o non lo revochi.
home-links-note-phone = Crea un link di chiamata e invialo a chi vuoi che ti chiami. Chiunque lo abbia può chiamarti finché non scade o non lo revochi.
home-link-make = Crea un link
home-link-lasting-hour = Per un’ora
home-link-lasting-day = Per un giorno
home-link-lasting-week = Per una settimana
home-link-lasting-always = Fino alla revoca
home-link-copy = Copia link
home-link-copied = Copiato
home-link-withdraw = Revoca link
home-link-previews = Vedi e senti chi chiama prima di rispondere
home-computer-previews = Vedi e senti chi chiama prima di rispondere
home-link-ends-minutes = { $count ->
    [one] Scade tra un minuto
   *[other] Scade tra { $count } minuti
}
home-link-ends-hours = { $count ->
    [one] Scade tra un’ora
   *[other] Scade tra { $count } ore
}
home-link-ends-days = { $count ->
    [one] Scade tra un giorno
   *[other] Scade tra { $count } giorni
}
home-mailbox-connecting = Connessione al servizio di chiamata…
home-mailbox-down = Impossibile raggiungere il servizio di chiamata, quindi i tuoi link non possono squillare qui. Nuovo tentativo…
home-too-many-links = Hai già tutti i link che puoi creare. Prima revocane uno.
# $error is the system's own words, often in English.
internet-could-not-start = Impossibile avviare le chiamate via Internet: { $error }
call-camera-none = Nessuna videocamera trovata, quindi la chiamata non invia immagini.
call-camera-error = La tua videocamera non arriva alla chiamata: { $error }
settings-internet-calls = Chiamate via Internet
settings-internet-calls-note = Chiama e rispondi alle chiamate con i link di chiamata, via Internet, tramite il servizio di chiamata di foon.
settings-ring-while-closed = Squilla quando foon è chiuso
settings-ring-while-closed-note = Il servizio push di Google risveglia il telefono quando qualcuno chiama. Non sa chi chiama né con quale link.
settings-ring-while-closed-note-apple = Il servizio push di Apple risveglia il telefono quando qualcuno chiama. Non sa chi chiama né con quale link.
settings-ring-while-closed-note-computer = Il servizio push di Google risveglia il computer quando qualcuno chiama. Non sa chi chiama né con quale link.
settings-internet-camera = Videocamera per le chiamate via Internet
settings-internet-camera-none = Nessuna videocamera trovata, quindi le chiamate via Internet non inviano immagini.
settings-quality = Qualità delle chiamate via Internet
settings-quality-note = Una qualità più bassa consuma meno dati in entrambe le direzioni. In una chiamata in corso cambia solo ciò che invii.
settings-quality-full = Piena risoluzione della videocamera
settings-quality-medium = Media (fino a 720p)
settings-quality-saver = Risparmia dati
settings-internet-microphone = Microfono per le chiamate via Internet
settings-internet-service = Servizio di chiamata
settings-internet-service-note = Il servizio tramite cui squillano i tuoi link di chiamata: quello di foon o uno che gestisci tu. Le chiamate squillano solo tra computer che indicano lo stesso servizio.
settings-microphone-default = Quello predefinito di sistema
settings-ring-tone = Suoneria
# The ring tones' names.
settings-ring-tone-chime = Rintocco
settings-ring-tone-bell = Campanello
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bip
settings-ring-tone-soft = Delicata
settings-ring-play = Riproduci la suoneria
settings-ring-volume = Volume suoneria
settings-ring-volume-note = Quanto forte squillano le chiamate.
settings-speaker = Altoparlante
settings-speaker-note = Dove squillano le chiamate e dove senti l’altra persona nelle chiamate via Internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codifica le immagini della tua videocamera quando questo computer non ha un encoder video hardware. foon lo scarica da Cisco quando lo attivi.
settings-openh264-downloading = Download di OpenH264 da Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Impossibile scaricare OpenH264: { $error }
settings-appearance = Aspetto
settings-appearance-system = Segui il sistema
settings-appearance-light = Chiaro
settings-appearance-dark = Scuro
settings-colors = Colori
settings-system-accent = Usa il colore principale del sistema
settings-omarchy-note = I colori derivano dal colore principale di “{ $theme }”.
settings-system-accent-note = I colori derivano dal colore principale del sistema.
settings-system-accent-none = Il sistema non ha un colore principale, quindi foon usa quello scelto qui sotto.
settings-accent-chosen-note = I colori derivano dal colore scelto qui sotto.
settings-controls = Controlli
settings-overlay = Controlli fluttuanti
settings-overlay-note = I pulsanti della chiamata fluttuano sopra l'immagine e scivolano via mentre il puntatore è fermo o fuori dalla finestra. Se disattivato, restano in una barra in basso.
settings-overlay-delay = Nascondi dopo
settings-overlay-delay-note = Quanto deve restare fermo il puntatore su una chiamata prima che i suoi pulsanti scivolino via.
settings-seconds = { $seconds } s
settings-transparency = Trasparenza
settings-transparency-note = Quanto dell'immagine si vede attraverso i controlli fluttuanti.
settings-percent = { $percent }%
settings-corner-radius = Raggio degli angoli
settings-corner-radius-note = Per le finestre di dialogo e i controlli fluttuanti.
settings-pixels = { $pixels } px
settings-animations = Animazioni
settings-animations-note = Barre e pannelli che scorrono, finestre che si espandono e pulsanti elastici.
settings-animations-reduced = Disattivate finché il sistema richiede di ridurre il movimento.
