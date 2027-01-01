# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Deutsch

## Common

common-cancel = Abbrechen
common-close = Schließen
common-more = Mehr
overlay-keep-shown = Steuerelemente angedockt lassen
overlay-auto-hide = Steuerelemente über dem Bild schweben lassen

## Calls

action-call = Anrufen
action-mute = Stummschalten
action-unmute = Ton einschalten
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Hier nimmt kein Computer Anrufe an
call-calling = Anruf läuft…
call-ringing = Klingelt…
call-incoming = Ruft dich an
call-incoming-soon = Ein Anruf kommt…
call-in-call = Im Gespräch
call-accept = Annehmen
call-decline = Ablehnen
call-hang-up = Auflegen
call-camera = Kamera
call-camera-off = Kamera aus
call-preview-switch = Mich beim Klingeln sehen und hören lassen
call-previewing = Man sieht und hört dich
call-preview-incoming = Man sieht und hört dich erst, wenn du annimmst
call-interrupted = Verbindung unterbrochen…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Dein Mikrofon erreicht den Anruf nicht: { $error }
call-speakers-error = Der Anruf erreicht deine Lautsprecher nicht: { $error }
call-microphone-silent = Dein Mikrofon ist stumm. Prüfe, ob es eingeschaltet und aufgedreht ist.
avb-pipewire-alsa = Installiere pipewire-alsa, damit AVB-Streams Mikrofon und Lautsprecher des Soundservers nutzen können.
call-ended = Anruf beendet
call-declined = Abgelehnt
call-busy = Besetzt, versuch es später noch einmal
call-no-answer = Keine Antwort
call-unreachable = Nicht erreichbar
call-unavailable = Nimmt keine Anrufe an
call-missed = Verpasster Anruf
call-hung-up = Aufgelegt
call-lost = Die Verbindung ist abgebrochen

## Settings

settings-title = Einstellungen
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Allgemein
settings-tab-sound = Ton
settings-tab-network = Netzwerk
settings-tab-internet = Internet
settings-tab-appearance = Erscheinungsbild
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (Entwicklungsversion, { $build })
settings-avb-interface = AVB-Schnittstelle
settings-avb-off = Aus
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (nur Auflisten: keine PTP-Uhr)
settings-avb-off-mac = { $interface } (nur Auflisten: AVB ist aus)
settings-avb-calls = Videoanrufe
settings-avb-calls-note = Ruf die anderen Computer in diesem Netzwerk an, auf denen Anrufe in foon eingeschaltet sind, und nimm ihre Anrufe an. foon öffnet sich, wenn ein Anruf klingelt. Anrufe übertragen Kamera und Ton beider Seiten. Ohne Kopfhörer hört sich die andere Seite womöglich selbst.
settings-avb-calls-note-mac = Ruf die anderen Computer in diesem Netzwerk an, auf denen Anrufe in foon eingeschaltet sind, und nimm ihre Anrufe an. Solange Anrufe eingeschaltet sind, startet foon bei der Anmeldung und bleibt ohne Fenster geöffnet, damit es klingelt, wenn ein Anruf kommt. Anrufe übertragen Kamera und Ton beider Seiten. Ohne Kopfhörer hört sich die andere Seite womöglich selbst.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } sendet Stille: { $error }
settings-avb-audio-error-input = { $stream } wird nirgends wiedergegeben: { $error }
settings-avb-call-name = Name bei Anrufen
settings-avb-call-name-note = So listen andere Computer diesen hier. Leer bleibt es der Name dieses Computers, { $name }.
settings-call-name-note-phone = So sehen dich andere in Anrufen. Leer bleibt es der Name dieses Telefons, { $name }.
avb-could-not-start = { $interface } konnte nicht verwendet werden: { $error }
avb-not-installed = Nicht verfügbar. Installiere { $packages } von foon.run, um die Computer in diesem Netzwerk anzurufen.

## foon's own

app-name = foon
usage-help =
    Aufruf: foon [OPTION]

    Videoanrufe mit den anderen Computern in diesem AVB-Netzwerk. Anrufe
    lassen das laufende foon klingeln; läuft foon noch nicht, wird es
    gestartet.

    Optionen:
      -h, --help        Diese Hilfe anzeigen
      -V, --version     Die Version anzeigen
          --interfaces  Die kabelgebundenen Schnittstellen anzeigen und ob foon
                        darauf Anrufe annehmen kann
settings-call-interface-note = Der kabelgebundene Port, an dem foon die anderen Computer findet. Anrufe brauchen einen Port mit einer PTP-Hardwareuhr, etwa der eines Intel I210.
settings-call-interface-note-mac = Der kabelgebundene Port, an dem foon die anderen Computer findet. Anrufe laufen über die eigene AVB-Entität dieses Mac. Dafür muss AVB für den Port in der Netzwerkgeräteübersicht von Audio-MIDI-Setup eingeschaltet sein.
home-title = Anrufe
mirror-title = Prüfen, wie du aussiehst
mirror-none = Keine Kamera gefunden.
mirror-error = Die Kamera konnte nicht geöffnet werden: { $error }
home-calls-off = Anrufe sind ausgeschaltet. Schalte sie in den Einstellungen ein, um die anderen Computer hier anzurufen und ihre Anrufe anzunehmen.
home-no-interface = Wähle in den Einstellungen den kabelgebundenen Port, an dem die anderen Computer angeschlossen sind.
settings-tray = Symbol im Infobereich
settings-tray-note = foon bleibt im Infobereich, wenn sein Fenster geschlossen wird, sodass Anrufe weiter klingeln. Sein Menü öffnet foon und ruft die anderen Computer an.
settings-tray-mac = Symbol in der Menüleiste
settings-tray-note-mac = foon bleibt in der Menüleiste, wenn sein Fenster geschlossen wird, sodass Anrufe weiter klingeln. Sein Menü öffnet foon und ruft die anderen Computer an.
settings-update-held = Das Update wartet, bis der Anruf beendet ist.
tray-open = foon öffnen
tray-call = { $name } anrufen
tray-quit = foon beenden
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Über foon
menu-settings = Einstellungen …
menu-services = Dienste
menu-hide = foon ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-edit = Bearbeiten
menu-cut = Ausschneiden
menu-copy = Kopieren
menu-paste = Einsetzen
menu-select-all = Alles auswählen
menu-window = Fenster
menu-minimize = Im Dock ablegen
menu-zoom = Zoomen
menu-front = Alle nach vorne bringen
settings-camera = Kamera
settings-camera-note = Die Kamera, die Anrufe senden. avb-endpointd sendet sie von der AVB-Entität dieses Computers.
settings-camera-none = avb-endpointd listet an diesem Port keine Kamera auf, daher senden Anrufe kein Bild.
settings-camera-note-mac = Die Kamera, die Anrufe senden. foon codiert sie und sendet sie von der eigenen AVB-Entität dieses Mac.
settings-camera-none-mac = Keine Kamera gefunden, daher senden Anrufe kein Bild.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = In diesem Netzwerk
home-internet-section = Über das Internet
home-link-field = Anruflink einfügen
home-link-unreadable = Das ist kein Anruflink von foon.
home-links-note = Erstelle einen Anruflink und sende ihn an alle, von denen du hören möchtest. Wer ihn hat, kann diesen Computer anrufen, bis der Link abläuft oder du ihn zurückziehst.
home-links-note-phone = Erstelle einen Anruflink und sende ihn an alle, von denen du hören möchtest. Wer ihn hat, kann dich anrufen, bis der Link abläuft oder du ihn zurückziehst.
home-link-make = Link erstellen
home-link-lasting-hour = Für eine Stunde
home-link-lasting-day = Für einen Tag
home-link-lasting-week = Für eine Woche
home-link-lasting-always = Bis zum Zurückziehen
home-link-copy = Link kopieren
home-link-copied = Kopiert
home-link-withdraw = Link zurückziehen
home-link-previews = Anrufer vor dem Annehmen sehen und hören
home-computer-previews = Anrufer vor dem Annehmen sehen und hören
home-link-ends-minutes = { $count ->
    [one] Läuft in einer Minute ab
   *[other] Läuft in { $count } Minuten ab
}
home-link-ends-hours = { $count ->
    [one] Läuft in einer Stunde ab
   *[other] Läuft in { $count } Stunden ab
}
home-link-ends-days = { $count ->
    [one] Läuft in einem Tag ab
   *[other] Läuft in { $count } Tagen ab
}
home-mailbox-connecting = Verbindung zum Anrufdienst wird hergestellt…
home-mailbox-down = Der Anrufdienst ist nicht erreichbar, daher können deine Links hier nicht klingeln. Erneuter Versuch…
home-too-many-links = Du hast so viele Links, wie du erstellen kannst. Zieh zuerst einen zurück.
# $error is the system's own words, often in English.
internet-could-not-start = Internetanrufe konnten nicht gestartet werden: { $error }
call-camera-none = Keine Kamera gefunden, daher sendet der Anruf kein Bild.
call-camera-error = Deine Kamera erreicht den Anruf nicht: { $error }
settings-internet-calls = Internetanrufe
settings-internet-calls-note = Ruf über das Internet mit Anruflinks an und nimm Anrufe an, vermittelt durch den Anrufdienst von foon.
settings-ring-while-closed = Klingeln, wenn foon geschlossen ist
settings-ring-while-closed-note = Der Push-Dienst von Google weckt dein Telefon, wenn jemand anruft. Er erfährt nicht, wer anruft oder über welchen Link.
settings-ring-while-closed-note-apple = Der Push-Dienst von Apple weckt dein Telefon, wenn jemand anruft. Er erfährt nicht, wer anruft oder über welchen Link.
settings-ring-while-closed-note-computer = Der Push-Dienst von Google weckt deinen Computer, wenn jemand anruft. Er erfährt nicht, wer anruft oder über welchen Link.
settings-internet-camera = Kamera für Internetanrufe
settings-internet-camera-none = Keine Kamera gefunden, daher senden Internetanrufe kein Bild.
settings-quality = Qualität von Internetanrufen
settings-quality-note = Niedrigere Qualität verbraucht weniger Daten, in beiden Richtungen. In einem laufenden Anruf ändert sie nur, was Sie senden.
settings-quality-full = Volle Kameraauflösung
settings-quality-medium = Mittel (bis 720p)
settings-quality-saver = Daten sparen
settings-internet-microphone = Mikrofon für Internetanrufe
settings-internet-service = Anrufdienst
settings-internet-service-note = Der Dienst, über den deine Anruflinks klingeln, der von foon oder einer, den du selbst betreibst. Anrufe klingeln nur zwischen Computern, die denselben angeben.
settings-microphone-default = Systemstandard
settings-ring-tone = Klingelton
# The ring tones' names.
settings-ring-tone-chime = Glockenspiel
settings-ring-tone-bell = Klingel
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Pieptöne
settings-ring-tone-soft = Sanft
settings-ring-play = Klingelton abspielen
settings-ring-volume = Klingellautstärke
settings-ring-volume-note = Wie laut Anrufe klingeln.
settings-speaker = Lautsprecher
settings-speaker-note = Wo Anrufe klingeln und wo du bei Internetanrufen die andere Seite hörst.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codiert die Bilder deiner Kamera, wenn dieser Computer keinen Hardware-Videoencoder hat. foon lädt es von Cisco herunter, wenn du es einschaltest.
settings-openh264-downloading = OpenH264 wird von Cisco heruntergeladen…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 konnte nicht heruntergeladen werden: { $error }
settings-appearance = Erscheinungsbild
settings-appearance-system = Wie im System
settings-appearance-light = Hell
settings-appearance-dark = Dunkel
settings-colors = Farben
settings-system-accent = Akzentfarbe des Systems verwenden
settings-omarchy-note = Die Farben werden aus der Akzentfarbe von „{ $theme }“ abgeleitet.
settings-system-accent-note = Die Farben werden aus der Akzentfarbe des Systems abgeleitet.
settings-system-accent-none = Das System hat keine Akzentfarbe, daher verwendet foon die unten gewählte.
settings-accent-chosen-note = Die Farben werden aus der unten gewählten Farbe abgeleitet.
settings-controls = Steuerelemente
settings-overlay = Schwebende Steuerelemente
settings-overlay-note = Die Steuerelemente des Gesprächs schweben über dem Bild und gleiten weg, solange der Zeiger ruht oder außerhalb des Fensters ist. Ausgeschaltet bleiben sie in einer Leiste am unteren Rand.
settings-overlay-delay = Ausblenden nach
settings-overlay-delay-note = Wie lange der Zeiger über einem Gespräch ruht, bevor dessen Steuerelemente weggleiten.
settings-seconds = { $seconds } s
settings-transparency = Transparenz
settings-transparency-note = Wie viel vom Bild durch die schwebenden Steuerelemente scheint.
settings-percent = { $percent } %
settings-corner-radius = Eckenradius
settings-corner-radius-note = Für Dialoge und die schwebenden Steuerelemente.
settings-pixels = { $pixels } px
settings-animations = Animationen
settings-animations-note = Gleitende Leisten und Bereiche, wachsende Dialoge und federnde Schaltflächen.
settings-animations-reduced = Aus, solange im System „Bewegung reduzieren“ aktiv ist.
