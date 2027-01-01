# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Nederlands

## Common

common-cancel = Annuleren
common-close = Sluiten
common-more = Meer
overlay-keep-shown = Bediening vastzetten
overlay-auto-hide = Bediening over het beeld laten zweven

## Calls

action-call = Bellen
action-mute = Geluid uit
action-unmute = Geluid aan
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Geen computer hier neemt gesprekken aan
call-calling = Bellen…
call-ringing = Gaat over…
call-incoming = Belt je
call-incoming-soon = Er komt een gesprek binnen…
call-in-call = In gesprek
call-accept = Opnemen
call-decline = Weigeren
call-hang-up = Ophangen
call-camera = Camera
call-camera-off = Camera uit
call-preview-switch = Laat ze me zien en horen terwijl het overgaat
call-previewing = Ze kunnen je zien en horen
call-preview-incoming = Ze kunnen je pas zien en horen als je opneemt
call-interrupted = Verbinding onderbroken…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Je microfoon komt niet in het gesprek: { $error }
call-speakers-error = Het gesprek komt niet uit je luidsprekers: { $error }
call-microphone-silent = Je microfoon is stil. Controleer of hij aanstaat en het volume omhoog staat.
avb-pipewire-alsa = Installeer pipewire-alsa, zodat AVB-streams de microfoon en luidsprekers van de geluidsserver kunnen gebruiken.
call-ended = Gesprek beëindigd
call-declined = Geweigerd
call-busy = In gesprek, probeer het later nog eens
call-no-answer = Geen antwoord
call-unreachable = Niet bereikbaar
call-unavailable = Neemt geen gesprekken aan
call-missed = Gemiste oproep
call-hung-up = Opgehangen
call-lost = De verbinding is verbroken

## Settings

settings-title = Instellingen
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Algemeen
settings-tab-sound = Geluid
settings-tab-network = Netwerk
settings-tab-internet = Internet
settings-tab-appearance = Weergave
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (ontwikkelversie, { $build })
settings-avb-interface = AVB-interface
settings-avb-off = Uit
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (alleen bekijken: geen PTP-klok)
settings-avb-off-mac = { $interface } (alleen bekijken: AVB staat uit)
settings-avb-calls = Videogesprekken
settings-avb-calls-note = Bel de andere computers in dit netwerk waarop gesprekken in foon aanstaan, en neem hun gesprekken aan. foon opent zodra er een gesprek binnenkomt. Gesprekken dragen de camera en het geluid van beide kanten. Zonder koptelefoon hoort de andere kant zichzelf misschien.
settings-avb-calls-note-mac = Bel de andere computers in dit netwerk waarop gesprekken in foon aanstaan, en neem hun gesprekken aan. Zolang gesprekken aanstaan, start foon bij het inloggen en blijft het zonder venster open, zodat het overgaat als er een gesprek binnenkomt. Gesprekken dragen de camera en het geluid van beide kanten. Zonder koptelefoon hoort de andere kant zichzelf misschien.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } stuurt stilte: { $error }
settings-avb-audio-error-input = { $stream } speelt nergens af: { $error }
settings-avb-call-name = Naam in gesprekken
settings-avb-call-name-note = Hoe andere computers deze zien. Leeg is het de naam van deze computer, { $name }.
settings-call-name-note-phone = De naam die anderen in gesprekken zien. Leeg is het de naam van deze telefoon, { $name }.
avb-could-not-start = Kan { $interface } niet gebruiken: { $error }
avb-not-installed = Niet beschikbaar. Installeer { $packages } via foon.run om de computers op dit netwerk te bellen.

## foon's own

app-name = foon
usage-help =
    Gebruik: foon [OPTIE]

    Videogesprekken met de andere computers op dit AVB-netwerk. Gesprekken
    laten foon overgaan als het al draait; anders wordt foon eerst gestart.

    Opties:
      -h, --help        Deze hulp tonen
      -V, --version     De versie tonen
          --interfaces  De bekabelde interfaces tonen, en of foon er
                        gesprekken op kan aannemen
settings-call-interface-note = De bekabelde poort waarop foon de andere computers vindt. Gesprekken hebben een poort met een PTP-hardwareklok nodig, zoals die van een Intel I210.
settings-call-interface-note-mac = De bekabelde poort waarop foon de andere computers vindt. Gesprekken lopen via de eigen AVB-entiteit van deze Mac, en daarvoor moet AVB voor de poort aanstaan in de netwerkapparaatkiezer van Audio/MIDI-configuratie.
home-title = Gesprekken
mirror-title = Bekijk hoe je eruitziet
mirror-none = Geen camera gevonden.
mirror-error = Kan de camera niet openen: { $error }
home-calls-off = Gesprekken staan uit. Zet ze aan in Instellingen om de andere computers hier te bellen en hun gesprekken aan te nemen.
home-no-interface = Kies in Instellingen de bekabelde poort waarop de andere computers zitten.
settings-tray = Pictogram in systeemvak
settings-tray-note = foon blijft in het systeemvak als het venster sluit, zodat gesprekken nog steeds overgaan. Het menu opent foon en belt de andere computers.
settings-tray-mac = Pictogram in menubalk
settings-tray-note-mac = foon blijft in de menubalk als het venster sluit, zodat gesprekken nog steeds overgaan. Het menu opent foon en belt de andere computers.
settings-update-held = De update wacht tot het gesprek is afgelopen.
tray-open = Open foon
tray-call = Bel { $name }
tray-quit = Stop foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Over foon
menu-settings = Instellingen…
menu-services = Voorzieningen
menu-hide = Verberg foon
menu-hide-others = Verberg andere
menu-show-all = Toon alles
menu-edit = Wijzig
menu-cut = Knip
menu-copy = Kopieer
menu-paste = Plak
menu-select-all = Selecteer alles
menu-window = Venster
menu-minimize = Minimaliseer
menu-zoom = Zoom
menu-front = Breng alles naar voren
settings-camera = Camera
settings-camera-note = De camera die gesprekken versturen. avb-endpointd verstuurt hem vanaf de AVB-entiteit van deze computer.
settings-camera-none = avb-endpointd toont geen camera op deze poort, dus gesprekken versturen geen beeld.
settings-camera-note-mac = De camera die gesprekken versturen. foon codeert hem en verstuurt hem vanaf de eigen AVB-entiteit van deze Mac.
settings-camera-none-mac = Geen camera gevonden, dus gesprekken versturen geen beeld.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Op dit netwerk
home-internet-section = Via internet
home-link-field = Plak een gesprekslink
home-link-unreadable = Dat is geen gesprekslink van foon.
home-links-note = Maak een gesprekslink en stuur die naar iedereen van wie je wilt horen. Iedereen met de link kan deze computer bellen tot hij afloopt of je hem intrekt.
home-links-note-phone = Maak een gesprekslink en stuur die naar iedereen van wie je wilt horen. Iedereen met de link kan je bellen tot hij afloopt of je hem intrekt.
home-link-make = Link maken
home-link-lasting-hour = Voor een uur
home-link-lasting-day = Voor een dag
home-link-lasting-week = Voor een week
home-link-lasting-always = Tot je hem intrekt
home-link-copy = Link kopiëren
home-link-copied = Gekopieerd
home-link-withdraw = Link intrekken
home-link-previews = Bellers zien en horen voordat je opneemt
home-computer-previews = Bellers zien en horen voordat je opneemt
home-link-ends-minutes = { $count ->
    [one] Loopt over een minuut af
   *[other] Loopt over { $count } minuten af
}
home-link-ends-hours = { $count ->
    [one] Loopt over een uur af
   *[other] Loopt over { $count } uur af
}
home-link-ends-days = { $count ->
    [one] Loopt over een dag af
   *[other] Loopt over { $count } dagen af
}
home-mailbox-connecting = Verbinden met de gespreksdienst…
home-mailbox-down = De gespreksdienst is niet bereikbaar, dus je links kunnen hier niet overgaan. Wordt opnieuw geprobeerd…
home-too-many-links = Je hebt zoveel links als je kunt maken. Trek er eerst een in.
# $error is the system's own words, often in English.
internet-could-not-start = Internetgesprekken konden niet starten: { $error }
call-camera-none = Geen camera gevonden, dus het gesprek verstuurt geen beeld.
call-camera-error = Je camera komt niet in het gesprek: { $error }
settings-internet-calls = Internetgesprekken
settings-internet-calls-note = Bel en neem gesprekken aan met gesprekslinks, over internet, via de gespreksdienst van foon.
settings-ring-while-closed = Overgaan als foon gesloten is
settings-ring-while-closed-note = De pushdienst van Google wekt je telefoon als iemand belt. Die krijgt niet te horen wie er belt of met welke link.
settings-ring-while-closed-note-apple = De pushdienst van Apple wekt je telefoon als iemand belt. Die krijgt niet te horen wie er belt of met welke link.
settings-ring-while-closed-note-computer = De pushdienst van Google wekt je computer als iemand belt. Die krijgt niet te horen wie er belt of met welke link.
settings-internet-camera = Camera voor internetgesprekken
settings-internet-camera-none = Geen camera gevonden, dus internetgesprekken versturen geen beeld.
settings-quality = Kwaliteit van internetgesprekken
settings-quality-note = Een lagere kwaliteit verbruikt minder data, in beide richtingen. Tijdens een gesprek verandert alleen wat je verstuurt.
settings-quality-full = Volledige cameraresolutie
settings-quality-medium = Gemiddeld (tot 720p)
settings-quality-saver = Data besparen
settings-internet-microphone = Microfoon voor internetgesprekken
settings-internet-service = Gespreksdienst
settings-internet-service-note = De dienst waarlangs je gesprekslinks overgaan, die van foon of een die je zelf draait. Gesprekken gaan alleen over tussen computers die dezelfde opgeven.
settings-microphone-default = Standaard van het systeem
settings-ring-tone = Beltoon
# The ring tones' names.
settings-ring-tone-chime = Klokkenspel
settings-ring-tone-bell = Bel
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Piepjes
settings-ring-tone-soft = Zacht
settings-ring-play = Beltoon afspelen
settings-ring-volume = Belvolume
settings-ring-volume-note = Hoe hard gesprekken overgaan.
settings-speaker = Luidspreker
settings-speaker-note = Waar gesprekken overgaan en waar je de ander hoort bij internetgesprekken.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codeert het beeld van je camera als deze computer geen hardwarematige video-encoder heeft. foon downloadt het bij Cisco wanneer je het aanzet.
settings-openh264-downloading = OpenH264 wordt gedownload bij Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 kon niet worden gedownload: { $error }
settings-appearance = Weergave
settings-appearance-system = Systeem volgen
settings-appearance-light = Licht
settings-appearance-dark = Donker
settings-colors = Kleuren
settings-system-accent = Accentkleur van het systeem gebruiken
settings-omarchy-note = De kleuren zijn afgeleid van het accent van ‘{ $theme }’.
settings-system-accent-note = De kleuren zijn afgeleid van de accentkleur van het systeem.
settings-system-accent-none = Het systeem heeft geen accentkleur, dus foon gebruikt de hieronder gekozen kleur.
settings-accent-chosen-note = De kleuren zijn afgeleid van de hieronder gekozen kleur.
settings-controls = Bediening
settings-overlay = Zwevende bediening
settings-overlay-note = De knoppen van een gesprek zweven boven het beeld en schuiven weg zolang de aanwijzer stilstaat of buiten het venster is. Uitgeschakeld blijven ze in een balk onderaan.
settings-overlay-delay = Verbergen na
settings-overlay-delay-note = Hoe lang de aanwijzer stil boven een gesprek staat voordat de knoppen wegschuiven.
settings-seconds = { $seconds } s
settings-transparency = Transparantie
settings-transparency-note = Hoeveel van het beeld door de zwevende bediening schijnt.
settings-percent = { $percent }%
settings-corner-radius = Hoekradius
settings-corner-radius-note = Voor dialoogvensters en de zwevende bediening.
settings-pixels = { $pixels } px
settings-animations = Animaties
settings-animations-note = Schuivende balken en panelen, groeiende dialoogvensters en verende knoppen.
settings-animations-reduced = Uit zolang het systeem om minder beweging vraagt.
