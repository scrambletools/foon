# foon's interface text in English, the source for every other language.
#
# Each line is `key = text`. Keys stay the same in every language; only the
# text after `=` is translated. `{ $name }` is a value foon fills in; keep
# it, and move it where the language needs it.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = English (US)

## Common

common-cancel = Cancel
common-close = Close
common-more = More
overlay-keep-shown = Keep controls docked
overlay-auto-hide = Float controls over the picture

## Calls

action-call = Call
action-mute = Mute
action-unmute = Unmute
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = No computers here take calls
call-calling = Calling…
call-ringing = Ringing…
call-incoming = Calling you
call-incoming-soon = A call is coming…
call-in-call = In a call
call-accept = Accept
call-decline = Decline
call-hang-up = Hang up
call-camera = Camera
call-camera-off = Camera off
call-preview-switch = Let them see and hear me while it rings
call-previewing = They can see and hear you
call-preview-incoming = They can’t see or hear you until you accept
# In a call, while the other side has gone unheard a few seconds;
# unheard for longer, the call is lost.
call-interrupted = Connection interrupted…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Your microphone isn’t reaching the call: { $error }
call-speakers-error = The call isn’t reaching your speakers: { $error }
# In a call, not muted: the microphone sends only silence, as one
# turned all the way down or muted by the system does.
call-microphone-silent = Your microphone is silent. Check that it’s on and turned up.
avb-pipewire-alsa = Install pipewire-alsa so AVB streams can use the sound server’s microphone and speakers.
call-ended = Call ended
call-declined = Declined
call-busy = Busy, try again later
call-no-answer = No answer
call-unreachable = Couldn’t be reached
call-unavailable = Doesn’t take calls
call-missed = Missed call
call-hung-up = Hung up
call-lost = The connection was lost

## Settings

settings-title = Settings
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = General
settings-tab-sound = Sound
settings-tab-network = Network
settings-tab-internet = Internet
settings-tab-appearance = Appearance
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (dev build, { $build })
settings-avb-interface = AVB interface
settings-avb-off = Off
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (lists only: no PTP clock)
settings-avb-off-mac = { $interface } (lists only: AVB is off)
settings-avb-calls = Video calls
settings-avb-calls-note = Call the other computers on this network that have calls on in foon, and take their calls. foon opens when a call rings. Calls carry each side’s camera and sound. Without headphones, the other side may hear itself.
settings-avb-calls-note-mac = Call the other computers on this network that have calls on in foon, and take their calls. While calls are on, foon starts at login and stays open with no window, so it rings when a call comes. Calls carry each side’s camera and sound. Without headphones, the other side may hear itself.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } sends silence: { $error }
settings-avb-audio-error-input = { $stream } plays nowhere: { $error }
settings-avb-call-name = Name in calls
settings-avb-call-name-note = What other computers list this one as. Left empty, it’s this computer’s name, { $name }.
settings-call-name-note-phone = The name others see in calls. Left empty, it’s this phone’s name, { $name }.
avb-could-not-start = Could not use { $interface }: { $error }
avb-not-installed = Unavailable. To call the computers on this network, install { $packages } from foon.run.

## foon's own

app-name = foon
usage-help =
    Usage: foon [OPTION]

    Video calls with the other computers on this AVB network. Calls ring
    the running foon, which starts if needed.

    Options:
      -h, --help        Show this help
      -V, --version     Show the version
          --interfaces  Show the wired interfaces, and whether foon can
                        take calls on them
settings-call-interface-note = The wired port foon finds the other computers on. Calls need a port with a PTP hardware clock, such as an Intel I210's.
settings-call-interface-note-mac = The wired port foon finds the other computers on. Calls go through this Mac's own AVB entity, which needs AVB turned on for the port in Audio MIDI Setup's Network Device Browser.
home-title = Calls
# The mirror: a button's name, and the title of the window it opens,
# which shows this computer's camera to the person here alone.
mirror-title = Check how you look
mirror-none = No camera found.
# $error is the system's own words, often in English.
mirror-error = Couldn’t open the camera: { $error }
home-calls-off = Calls are off. Turn them on in Settings to call the other computers here and take their calls.
home-no-interface = Choose the wired port the other computers are on in Settings.
settings-tray = Tray icon
settings-tray-note = foon stays in the tray when its window closes, so calls still ring. Its menu opens foon and calls the other computers.
settings-tray-mac = Menu bar item
settings-tray-note-mac = foon stays in the menu bar when its window closes, so calls still ring. Its menu opens foon and calls the other computers.
settings-update-held = Updating waits until the call ends.
tray-open = Open foon
tray-call = Call { $name }
tray-quit = Quit foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = About foon
menu-settings = Settings…
menu-services = Services
menu-hide = Hide foon
menu-hide-others = Hide Others
menu-show-all = Show All
menu-edit = Edit
menu-cut = Cut
menu-copy = Copy
menu-paste = Paste
menu-select-all = Select All
menu-window = Window
menu-minimize = Minimize
menu-zoom = Zoom
menu-front = Bring All to Front
settings-camera = Camera
settings-camera-note = The camera calls send. avb-endpointd sends it from this computer's AVB entity.
settings-camera-none = avb-endpointd lists no camera on this port, so calls send no picture.
settings-camera-note-mac = The camera calls send, which foon codes and sends from this Mac's own AVB entity.
settings-camera-none-mac = No camera found, so calls send no picture.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = On this network
home-internet-section = Over the internet
home-link-field = Paste a call link
home-link-unreadable = That isn’t a foon call link.
home-links-note = Make a call link and send it to whoever you want to hear from. Anyone with it can call this computer until it ends or you withdraw it.
home-links-note-phone = Make a call link and send it to whoever you want to hear from. Anyone with it can call you until it ends or you withdraw it.
home-link-make = Make a link
home-link-lasting-hour = For an hour
home-link-lasting-day = For a day
home-link-lasting-week = For a week
home-link-lasting-always = Until withdrawn
home-link-copy = Copy link
home-link-copied = Copied
home-link-withdraw = Withdraw link
home-link-previews = See and hear callers before you answer
home-computer-previews = See and hear callers before you answer
home-link-ends-minutes = { $count ->
    [one] Ends in a minute
   *[other] Ends in { $count } minutes
}
home-link-ends-hours = { $count ->
    [one] Ends in an hour
   *[other] Ends in { $count } hours
}
home-link-ends-days = { $count ->
    [one] Ends in a day
   *[other] Ends in { $count } days
}
home-mailbox-connecting = Connecting to the call service…
home-mailbox-down = Can’t reach the call service, so your links can’t ring here. Trying again…
home-too-many-links = You have as many links as you can make. Withdraw one first.
# $error is the system's own words, often in English.
internet-could-not-start = Internet calls couldn’t start: { $error }
call-camera-none = No camera found, so the call sends no picture.
call-camera-error = Your camera isn’t reaching the call: { $error }
settings-internet-calls = Internet calls
settings-internet-calls-note = Call and take calls with call links, over the internet, through foon’s call service.
settings-ring-while-closed = Ring while foon is closed
settings-ring-while-closed-note = Google’s push service wakes your phone when someone calls. It isn’t told who calls, or with which link.
settings-ring-while-closed-note-apple = Apple’s push service wakes your phone when someone calls. It isn’t told who calls, or with which link.
settings-ring-while-closed-note-computer = Google’s push service wakes your computer when someone calls. It isn’t told who calls, or with which link.
settings-internet-camera = Camera for internet calls
settings-internet-camera-none = No camera found, so internet calls send no picture.
settings-quality = Quality of internet calls
settings-quality-note = Lower quality uses less data, both ways. In a call under way, it changes only what you send.
settings-quality-full = Full camera resolution
settings-quality-medium = Medium (up to 720p)
settings-quality-saver = Save data
settings-internet-microphone = Microphone for internet calls
settings-internet-service = Call service
settings-internet-service-note = The service your call links ring through, foon’s own or one you run. Calls ring only between computers that name the same one.
settings-microphone-default = The system’s default
settings-ring-tone = Ring tone
# The ring tones' names.
settings-ring-tone-chime = Chime
settings-ring-tone-bell = Bell
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Beeps
settings-ring-tone-soft = Soft
settings-ring-play = Play the ring tone
settings-ring-volume = Ring volume
settings-ring-volume-note = How loud calls ring.
settings-speaker = Speaker
settings-speaker-note = Where calls ring, and where you hear the other side in internet calls.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Codes your camera’s pictures when this computer has no hardware video encoder. foon downloads it from Cisco when you turn it on.
settings-openh264-downloading = Downloading OpenH264 from Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Couldn’t download OpenH264: { $error }
settings-appearance = Appearance
settings-appearance-system = Follow system
settings-appearance-light = Light
settings-appearance-dark = Dark
settings-colors = Colors
settings-system-accent = Use the system accent color
settings-omarchy-note = Colors are built from the accent of “{ $theme }”.
settings-system-accent-note = Colors are built from the system's accent color.
settings-system-accent-none = The system has no accent color, so foon uses the one chosen below.
settings-accent-chosen-note = Colors are built from the color chosen below.
settings-controls = Controls
settings-overlay = Float controls
settings-overlay-note = A call’s buttons float over the picture and slide away while the pointer rests or is outside the window. Off, they stay in a bar at the bottom.
settings-overlay-delay = Hide after
settings-overlay-delay-note = How long the pointer rests over a call before its buttons slide away.
settings-seconds = { $seconds } s
settings-transparency = Transparency
settings-transparency-note = How much of the picture shows through the floating controls.
settings-percent = { $percent }%
settings-corner-radius = Corner radius
settings-corner-radius-note = For dialogs and the floating controls.
settings-pixels = { $pixels } px
settings-animations = Animations
settings-animations-note = Sliding bars and panels, growing dialogs and springy buttons.
settings-animations-reduced = Off while the system asks for reduced motion.
