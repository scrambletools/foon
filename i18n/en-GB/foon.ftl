# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = English (UK)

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
call-in-call = In a call
call-accept = Accept
call-decline = Decline
call-hang-up = Hang up
call-camera = Camera
call-camera-off = Camera off
call-interrupted = Connection interrupted…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Your microphone isn’t reaching the call: { $error }
call-speakers-error = The call isn’t reaching your speakers: { $error }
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
avb-could-not-start = Could not use { $interface }: { $error }

## foon's own

app-name = foon
