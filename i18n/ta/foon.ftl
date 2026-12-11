# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = தமிழ்

## Common

common-cancel = ரத்துசெய்
common-close = மூடு
common-more = மேலும்
overlay-keep-shown = கட்டுப்பாடுகளை நிலையாக வை
overlay-auto-hide = கட்டுப்பாடுகளைப் படத்தின் மேல் மிதக்கவிடு

## Calls

action-call = அழை
action-mute = ஒலியடக்கு
action-unmute = ஒலியை மீட்டமை
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = இங்கே எந்தக் கணினியும் அழைப்புகளை ஏற்பதில்லை
call-calling = அழைக்கிறது…
call-ringing = ஒலிக்கிறது…
call-incoming = உங்களை அழைக்கிறது
call-in-call = அழைப்பில்
call-accept = ஏற்கவும்
call-decline = நிராகரிக்கவும்
call-hang-up = துண்டிக்கவும்
call-camera = கேமரா
call-camera-off = கேமரா அணைக்கப்பட்டுள்ளது
call-interrupted = இணைப்பில் தடங்கல்…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = உங்கள் மைக்ரோஃபோன் ஒலி அழைப்பை அடையவில்லை: { $error }
call-speakers-error = அழைப்பின் ஒலி உங்கள் ஸ்பீக்கர்களை அடையவில்லை: { $error }
call-microphone-silent = உங்கள் மைக்ரோஃபோன் அமைதியாக உள்ளது. அது இயக்கத்தில் உள்ளதா, ஒலி அளவு கூட்டப்பட்டுள்ளதா எனச் சரிபார்க்கவும்.
avb-pipewire-alsa = AVB ஸ்ட்ரீம்கள் ஒலி சேவையகத்தின் மைக்ரோஃபோனையும் ஸ்பீக்கர்களையும் பயன்படுத்த pipewire-alsa-வை நிறுவவும்.
call-ended = அழைப்பு முடிந்தது
call-declined = நிராகரிக்கப்பட்டது
call-busy = பிஸி, பிறகு மீண்டும் முயலவும்
call-no-answer = பதில் இல்லை
call-unreachable = தொடர்பு கொள்ள முடியவில்லை
call-unavailable = அழைப்புகளை ஏற்பதில்லை
call-missed = தவறிய அழைப்பு
call-hung-up = துண்டித்தது
call-lost = இணைப்பு துண்டிக்கப்பட்டது

## Settings

settings-title = அமைப்புகள்
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (மேம்பாட்டுப் பதிப்பு, { $build })
settings-avb-interface = AVB interface
settings-avb-off = முடக்கம்
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (பட்டியலிட மட்டும்: PTP clock இல்லை)
settings-avb-off-mac = { $interface } (பட்டியலிட மட்டும்: AVB முடக்கத்தில் உள்ளது)
settings-avb-calls = வீடியோ அழைப்புகள்
settings-avb-calls-note = இந்த வலையமைப்பில் foon-வில் அழைப்புகள் இயக்கப்பட்ட மற்ற கணினிகளை அழைக்கவும், அவற்றின் அழைப்புகளை ஏற்கவும். அழைப்பு ஒலிக்கும்போது foon திறக்கும். அழைப்புகள் இரு பக்கத்தின் கேமராவையும் ஒலியையும் கொண்டு செல்கின்றன. ஹெட்ஃபோன் இல்லாமல், மறுபக்கம் தன் குரலையே கேட்கக்கூடும்.
settings-avb-calls-note-mac = இந்த வலையமைப்பில் foon-வில் அழைப்புகள் இயக்கப்பட்ட மற்ற கணினிகளை அழைக்கவும், அவற்றின் அழைப்புகளை ஏற்கவும். அழைப்புகள் இயக்கத்தில் இருக்கும் வரை, உள்நுழையும்போது foon தொடங்கி சாளரம் இல்லாமல் திறந்தே இருக்கும், அதனால் அழைப்பு வரும்போது ஒலிக்கும். அழைப்புகள் இரு பக்கத்தின் கேமராவையும் ஒலியையும் கொண்டு செல்கின்றன. ஹெட்ஃபோன் இல்லாமல், மறுபக்கம் தன் குரலையே கேட்கக்கூடும்.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } மௌனத்தை அனுப்புகிறது: { $error }
settings-avb-audio-error-input = { $stream } எங்கும் இயங்கவில்லை: { $error }
settings-avb-call-name = அழைப்புகளில் பெயர்
settings-avb-call-name-note = மற்ற கணினிகள் இதைக் காணும் பெயர். காலியாக விட்டால், இது இந்தக் கணினியின் பெயர், { $name }.
avb-could-not-start = { $interface }-ஐப் பயன்படுத்த முடியவில்லை: { $error }

## foon's own

app-name = foon
