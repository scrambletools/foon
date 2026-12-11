# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Kiswahili

## Common

common-cancel = Ghairi
common-close = Funga
common-more = Zaidi
overlay-keep-shown = Weka vidhibiti mahali pake
overlay-auto-hide = Vidhibiti vielee juu ya picha

## Calls

action-call = Piga simu
action-mute = Zima sauti
action-unmute = Washa sauti
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Hakuna kompyuta hapa inayopokea simu
call-calling = Inapiga…
call-ringing = Inaita…
call-incoming = Anakupigia
call-in-call = Kwenye simu
call-accept = Pokea
call-decline = Kataa
call-hang-up = Kata simu
call-camera = Kamera
call-camera-off = Kamera imezimwa
call-interrupted = Muunganisho umekatizwa…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Sauti ya maikrofoni yako haifiki kwenye simu: { $error }
call-speakers-error = Sauti ya simu haifiki kwenye spika zako: { $error }
call-microphone-silent = Maikrofoni yako iko kimya. Hakikisha imewashwa na sauti yake imeongezwa.
avb-pipewire-alsa = Sakinisha pipewire-alsa ili mitiririko ya AVB iweze kutumia maikrofoni na spika za seva ya sauti.
call-ended = Simu imekwisha
call-declined = Imekataliwa
call-busy = Ana shughuli, jaribu tena baadaye
call-no-answer = Hakuna jibu
call-unreachable = Haikuweza kufikiwa
call-unavailable = Haipokei simu
call-missed = Simu ambayo haikupokelewa
call-hung-up = Amekata simu
call-lost = Muunganisho umepotea

## Settings

settings-title = Mipangilio
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (toleo la usanidi, { $build })
settings-avb-interface = Kiolesura cha AVB
settings-avb-off = Imezimwa
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (huorodhesha tu: hakuna saa ya PTP)
settings-avb-off-mac = { $interface } (huorodhesha tu: AVB imezimwa)
settings-avb-calls = Simu za video
settings-avb-calls-note = Piga simu kwa kompyuta nyingine kwenye mtandao huu ambazo zimewasha simu katika foon, na upokee simu zao. foon hufunguka simu inapoita. Simu hubeba kamera na sauti ya kila upande. Bila vipokea sauti, upande mwingine unaweza kujisikia wenyewe.
settings-avb-calls-note-mac = Piga simu kwa kompyuta nyingine kwenye mtandao huu ambazo zimewasha simu katika foon, na upokee simu zao. Simu zikiwa zimewashwa, foon huanza unapoingia na hubaki wazi bila dirisha, ili ilie simu inapoingia. Simu hubeba kamera na sauti ya kila upande. Bila vipokea sauti, upande mwingine unaweza kujisikia wenyewe.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } inatuma ukimya: { $error }
settings-avb-audio-error-input = { $stream } haichezwi popote: { $error }
settings-avb-call-name = Jina kwenye simu
settings-avb-call-name-note = Jina ambalo kompyuta nyingine huiona hii nalo. Likiachwa tupu, ni jina la kompyuta hii, { $name }.
avb-could-not-start = Haiwezi kutumia { $interface }: { $error }

## foon's own

app-name = foon
