# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = हिन्दी

## Common

common-cancel = रद्द करें
common-close = बंद करें
common-more = अधिक
overlay-keep-shown = नियंत्रण डॉक करके रखें
overlay-auto-hide = नियंत्रण चित्र के ऊपर तैरते रखें

## Calls

action-call = कॉल करें
action-mute = म्यूट करें
action-unmute = अनम्यूट करें
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = यहाँ कोई कंप्यूटर कॉल नहीं लेता
call-calling = कॉल की जा रही है…
call-ringing = घंटी बज रही है…
call-incoming = आपको कॉल कर रहा है
call-in-call = कॉल पर
call-accept = स्वीकार करें
call-decline = अस्वीकार करें
call-hang-up = कॉल काटें
call-camera = कैमरा
call-camera-off = कैमरा बंद है
call-interrupted = कनेक्शन में रुकावट…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = आपके माइक्रोफ़ोन की आवाज़ कॉल तक नहीं पहुँच रही: { $error }
call-speakers-error = कॉल की आवाज़ आपके स्पीकर तक नहीं पहुँच रही: { $error }
call-microphone-silent = आपका माइक्रोफ़ोन चुप है। जाँचें कि वह चालू है और उसकी आवाज़ बढ़ी हुई है।
avb-pipewire-alsa = pipewire-alsa इंस्टॉल करें, ताकि AVB स्ट्रीम साउंड सर्वर के माइक्रोफ़ोन और स्पीकर इस्तेमाल कर सकें।
call-ended = कॉल समाप्त
call-declined = अस्वीकार किया
call-busy = व्यस्त, बाद में फिर कोशिश करें
call-no-answer = कोई जवाब नहीं
call-unreachable = संपर्क नहीं हो सका
call-unavailable = कॉल नहीं लेता
call-missed = छूटी हुई कॉल
call-hung-up = कॉल काट दी
call-lost = कनेक्शन टूट गया

## Settings

settings-title = सेटिंग्स
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (डेवलपमेंट बिल्ड, { $build })
settings-avb-interface = AVB interface
settings-avb-off = बंद
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (केवल सूची: PTP clock नहीं है)
settings-avb-off-mac = { $interface } (केवल सूची: AVB बंद है)
settings-avb-calls = वीडियो कॉल
settings-avb-calls-note = इस नेटवर्क के उन दूसरे कंप्यूटरों को कॉल करें जिन पर foon में कॉल चालू हैं, और उनकी कॉल लें। कॉल की घंटी बजने पर foon खुल जाता है। कॉल दोनों ओर का कैमरा और आवाज़ ले जाती हैं। हेडफ़ोन के बिना दूसरी ओर अपनी ही आवाज़ सुन सकती है।
settings-avb-calls-note-mac = इस नेटवर्क के उन दूसरे कंप्यूटरों को कॉल करें जिन पर foon में कॉल चालू हैं, और उनकी कॉल लें। जब तक कॉल चालू हैं, foon लॉग इन करते समय शुरू होता है और बिना किसी विंडो के खुला रहता है, ताकि कॉल आने पर घंटी बजे। कॉल दोनों ओर का कैमरा और आवाज़ ले जाती हैं। हेडफ़ोन के बिना दूसरी ओर अपनी ही आवाज़ सुन सकती है।
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } ख़ामोशी भेज रहा है: { $error }
settings-avb-audio-error-input = { $stream } कहीं नहीं चल रहा: { $error }
settings-avb-call-name = कॉल में नाम
settings-avb-call-name-note = दूसरे कंप्यूटर इस कंप्यूटर को इसी नाम से देखते हैं। खाली छोड़ने पर यह इस कंप्यूटर का नाम है, { $name }।
avb-could-not-start = { $interface } इस्तेमाल नहीं किया जा सका: { $error }

## foon's own

app-name = foon
