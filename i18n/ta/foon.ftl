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
call-incoming-soon = ஒரு அழைப்பு வருகிறது…
call-in-call = அழைப்பில்
call-accept = ஏற்கவும்
call-decline = நிராகரிக்கவும்
call-hang-up = துண்டிக்கவும்
call-camera = கேமரா
call-camera-off = கேமரா அணைக்கப்பட்டுள்ளது
call-preview-switch = ஒலிக்கும்போது என்னைப் பார்க்கவும் கேட்கவும் அனுமதி
call-previewing = அவர்கள் உங்களைப் பார்க்கவும் கேட்கவும் முடியும்
call-preview-incoming = நீங்கள் ஏற்கும் வரை அவர்களால் உங்களைப் பார்க்கவோ கேட்கவோ முடியாது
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = பொது
settings-tab-sound = ஒலி
settings-tab-network = நெட்வொர்க்
settings-tab-internet = இணையம்
settings-tab-appearance = தோற்றம்
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (மேம்பாட்டுப் பதிப்பு, { $build })
settings-avb-interface = AVB interface
settings-avb-off = முடக்கம்
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (பட்டியலிட மட்டும்: PTP clock இல்லை)
settings-avb-off-mac = { $interface } (பட்டியலிட மட்டும்: AVB முடக்கத்தில் உள்ளது)
settings-avb-calls = வீடியோ அழைப்புகள்
settings-avb-calls-note = இந்த நெட்வொர்க்கில் foon-இல் அழைப்புகள் இயக்கப்பட்ட மற்ற கணினிகளை அழைக்கவும், அவற்றின் அழைப்புகளை ஏற்கவும். அழைப்பு ஒலிக்கும்போது foon திறக்கும். அழைப்புகள் இரு பக்கத்தின் கேமராவையும் ஒலியையும் கொண்டு செல்கின்றன. ஹெட்ஃபோன் இல்லாமல், மறுபக்கம் தன் குரலையே கேட்கக்கூடும்.
settings-avb-calls-note-mac = இந்த நெட்வொர்க்கில் foon-இல் அழைப்புகள் இயக்கப்பட்ட மற்ற கணினிகளை அழைக்கவும், அவற்றின் அழைப்புகளை ஏற்கவும். அழைப்புகள் இயக்கத்தில் இருக்கும் வரை, உள்நுழையும்போது foon தொடங்கி சாளரம் இல்லாமல் திறந்தே இருக்கும், அதனால் அழைப்பு வரும்போது ஒலிக்கும். அழைப்புகள் இரு பக்கத்தின் கேமராவையும் ஒலியையும் கொண்டு செல்கின்றன. ஹெட்ஃபோன் இல்லாமல், மறுபக்கம் தன் குரலையே கேட்கக்கூடும்.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } மௌனத்தை அனுப்புகிறது: { $error }
settings-avb-audio-error-input = { $stream } எங்கும் இயங்கவில்லை: { $error }
settings-avb-call-name = அழைப்புகளில் பெயர்
settings-avb-call-name-note = மற்ற கணினிகள் இதைக் காணும் பெயர். காலியாக விட்டால், இது இந்தக் கணினியின் பெயர், { $name }.
settings-call-name-note-phone = அழைப்புகளில் மற்றவர்கள் காணும் பெயர். காலியாக விட்டால், இது இந்தத் தொலைபேசியின் பெயர், { $name }.
avb-could-not-start = { $interface }-ஐப் பயன்படுத்த முடியவில்லை: { $error }
avb-not-installed = கிடைக்கவில்லை. இந்த நெட்வொர்க்கில் உள்ள கணினிகளை அழைக்க, foon.run இலிருந்து { $packages } நிறுவவும்.

## foon's own

app-name = foon
usage-help =
    பயன்பாடு: foon [OPTION]

    இந்த AVB நெட்வொர்க்கில் உள்ள மற்ற கணினிகளுடன் வீடியோ அழைப்புகள்.
    அழைப்புகள் இயங்கும் foon-இல் ஒலிக்கும்; தேவைப்பட்டால் foon தானாகத்
    தொடங்கும்.

    விருப்பங்கள்:
      -h, --help        இந்த உதவியைக் காட்டு
      -V, --version     பதிப்பைக் காட்டு
          --interfaces  கம்பிவழி interfaces-ஐயும், அவற்றில் foon அழைப்புகளை
                        ஏற்க முடியுமா என்பதையும் காட்டு
settings-call-interface-note = foon மற்ற கணினிகளைக் கண்டறியும் கம்பிவழிப் போர்ட். அழைப்புகளுக்கு Intel I210-இனுடையது போன்ற PTP வன்பொருள் கடிகாரம் உள்ள போர்ட் தேவை.
settings-call-interface-note-mac = foon மற்ற கணினிகளைக் கண்டறியும் கம்பிவழிப் போர்ட். அழைப்புகள் இந்த Mac-இன் சொந்த AVB entity வழியாகச் செல்லும்; அதற்கு Audio MIDI Setup-இன் Network Device Browser-இல் இந்தப் போர்ட்டுக்கு AVB இயக்கப்பட்டிருக்க வேண்டும்.
home-title = அழைப்புகள்
mirror-title = நீங்கள் எப்படித் தெரிகிறீர்கள் என்று பாருங்கள்
mirror-none = கேமரா எதுவும் கிடைக்கவில்லை.
mirror-error = கேமராவைத் திறக்க முடியவில்லை: { $error }
home-calls-off = அழைப்புகள் முடக்கத்தில் உள்ளன. இங்குள்ள மற்ற கணினிகளை அழைக்கவும் அவற்றின் அழைப்புகளை ஏற்கவும், அமைப்புகளில் அழைப்புகளை இயக்கவும்.
home-no-interface = மற்ற கணினிகள் உள்ள கம்பிவழிப் போர்ட்டை அமைப்புகளில் தேர்ந்தெடுக்கவும்.
settings-tray = ட்ரே ஐகான்
settings-tray-note = சாளரம் மூடிய பிறகும் foon ட்ரேயில் இருக்கும், அதனால் அழைப்புகள் தொடர்ந்து ஒலிக்கும். அதன் மெனு foon-ஐத் திறக்கும், மற்ற கணினிகளை அழைக்கும்.
settings-tray-mac = மெனு பட்டி உருப்படி
settings-tray-note-mac = சாளரம் மூடிய பிறகும் foon மெனு பட்டியில் இருக்கும், அதனால் அழைப்புகள் தொடர்ந்து ஒலிக்கும். அதன் மெனு foon-ஐத் திறக்கும், மற்ற கணினிகளை அழைக்கும்.
settings-update-held = அழைப்பு முடியும் வரை புதுப்பிப்பு காத்திருக்கும்.
tray-open = foon-ஐத் திற
tray-call = { $name }-ஐ அழை
tray-quit = foon-இலிருந்து வெளியேறு
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = foon பற்றி
menu-settings = அமைப்புகள்…
menu-services = சேவைகள்
menu-hide = foon-ஐ மறை
menu-hide-others = மற்றவற்றை மறை
menu-show-all = அனைத்தையும் காட்டு
menu-edit = திருத்து
menu-cut = வெட்டு
menu-copy = நகலெடு
menu-paste = ஒட்டு
menu-select-all = அனைத்தையும் தேர்ந்தெடு
menu-window = சாளரம்
menu-minimize = குறுக்கு
menu-zoom = சாளரத்தைப் பெரிதாக்கு
menu-front = அனைத்தையும் முன்னால் கொண்டுவா
settings-camera = கேமரா
settings-camera-note = அழைப்புகள் அனுப்பும் கேமரா. avb-endpointd இதை இந்தக் கணினியின் AVB entity-இலிருந்து அனுப்பும்.
settings-camera-none = avb-endpointd இந்தப் போர்ட்டில் எந்தக் கேமராவையும் பட்டியலிடவில்லை, அதனால் அழைப்புகள் படம் எதையும் அனுப்பாது.
settings-camera-note-mac = அழைப்புகள் அனுப்பும் கேமரா. foon இதைக் குறியாக்கி, இந்த Mac-இன் சொந்த AVB entity-இலிருந்து அனுப்பும்.
settings-camera-none-mac = கேமரா எதுவும் கிடைக்கவில்லை, அதனால் அழைப்புகள் படம் எதையும் அனுப்பாது.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = இந்த நெட்வொர்க்கில்
home-internet-section = இணையம் வழியாக
home-link-field = அழைப்பு இணைப்பை ஒட்டு
home-link-unreadable = அது foon அழைப்பு இணைப்பு இல்லை.
home-links-note = ஓர் அழைப்பு இணைப்பை உருவாக்கி, யாரிடமிருந்து அழைப்பு வர விரும்புகிறீர்களோ அவருக்கு அனுப்புங்கள். அது உள்ள எவரும், இணைப்பு காலாவதியாகும் வரை அல்லது நீங்கள் அதைத் திரும்பப் பெறும் வரை இந்தக் கணினியை அழைக்கலாம்.
home-links-note-phone = ஓர் அழைப்பு இணைப்பை உருவாக்கி, யாரிடமிருந்து அழைப்பு வர விரும்புகிறீர்களோ அவருக்கு அனுப்புங்கள். அது உள்ள எவரும், இணைப்பு காலாவதியாகும் வரை அல்லது நீங்கள் அதைத் திரும்பப் பெறும் வரை உங்களை அழைக்கலாம்.
home-link-make = இணைப்பை உருவாக்கு
home-link-lasting-hour = ஒரு மணிநேரத்துக்கு
home-link-lasting-day = ஒரு நாளுக்கு
home-link-lasting-week = ஒரு வாரத்துக்கு
home-link-lasting-always = திரும்பப் பெறும் வரை
home-link-copy = இணைப்பை நகலெடு
home-link-copied = நகலெடுக்கப்பட்டது
home-link-withdraw = இணைப்பைத் திரும்பப் பெறு
home-link-previews = பதிலளிக்கும் முன் அழைப்பவரைப் பார்த்துக் கேளுங்கள்
home-computer-previews = பதிலளிக்கும் முன் அழைப்பவரைப் பார்த்துக் கேளுங்கள்
home-link-ends-minutes = { $count ->
    [one] ஒரு நிமிடத்தில் காலாவதியாகும்
   *[other] { $count } நிமிடங்களில் காலாவதியாகும்
}
home-link-ends-hours = { $count ->
    [one] ஒரு மணிநேரத்தில் காலாவதியாகும்
   *[other] { $count } மணிநேரத்தில் காலாவதியாகும்
}
home-link-ends-days = { $count ->
    [one] ஒரு நாளில் காலாவதியாகும்
   *[other] { $count } நாட்களில் காலாவதியாகும்
}
home-mailbox-connecting = அழைப்புச் சேவையுடன் இணைக்கிறது…
home-mailbox-down = அழைப்புச் சேவையை அடைய முடியவில்லை, அதனால் உங்கள் இணைப்புகள் இங்கே ஒலிக்க முடியாது. மீண்டும் முயல்கிறது…
home-too-many-links = நீங்கள் உருவாக்கக்கூடிய அதிகபட்ச இணைப்புகள் உங்களிடம் உள்ளன. முதலில் ஒன்றைத் திரும்பப் பெறவும்.
# $error is the system's own words, often in English.
internet-could-not-start = இணைய அழைப்புகளைத் தொடங்க முடியவில்லை: { $error }
call-camera-none = கேமரா எதுவும் கிடைக்கவில்லை, அதனால் அழைப்பு படம் எதையும் அனுப்பாது.
call-camera-error = உங்கள் கேமராவின் படம் அழைப்பை அடையவில்லை: { $error }
settings-internet-calls = இணைய அழைப்புகள்
settings-internet-calls-note = அழைப்பு இணைப்புகள் மூலம், இணையம் வழியாக, foon-இன் அழைப்புச் சேவையைப் பயன்படுத்தி அழைக்கவும் அழைப்புகளை ஏற்கவும்.
settings-ring-while-closed = foon மூடியிருக்கும்போதும் ஒலிக்கட்டும்
settings-ring-while-closed-note = யாராவது அழைக்கும்போது Google-இன் புஷ் சேவை உங்கள் ஃபோனை எழுப்பும். யார் அழைக்கிறார்கள், எந்த இணைப்பில் என்பது அதற்குத் தெரிவிக்கப்படாது.
settings-ring-while-closed-note-apple = யாராவது அழைக்கும்போது Apple-இன் புஷ் சேவை உங்கள் ஃபோனை எழுப்பும். யார் அழைக்கிறார்கள், எந்த இணைப்பில் என்பது அதற்குத் தெரிவிக்கப்படாது.
settings-ring-while-closed-note-computer = யாராவது அழைக்கும்போது Google-இன் புஷ் சேவை உங்கள் கணினியை எழுப்பும். யார் அழைக்கிறார்கள், எந்த இணைப்பில் என்பது அதற்குத் தெரிவிக்கப்படாது.
settings-internet-camera = இணைய அழைப்புகளுக்கான கேமரா
settings-internet-camera-none = கேமரா எதுவும் கிடைக்கவில்லை, அதனால் இணைய அழைப்புகள் படம் எதையும் அனுப்பாது.
settings-quality = இணைய அழைப்புகளின் தரம்
settings-quality-note = குறைந்த தரம் இரு திசைகளிலும் குறைவான தரவைப் பயன்படுத்தும். நடந்துகொண்டிருக்கும் அழைப்பில், நீங்கள் அனுப்புவது மட்டுமே மாறும்.
settings-quality-full = கேமராவின் முழுத் தெளிவுத்திறன்
settings-quality-medium = நடுத்தரம் (720p வரை)
settings-quality-saver = தரவைச் சேமி
settings-internet-microphone = இணைய அழைப்புகளுக்கான மைக்ரோஃபோன்
settings-internet-service = அழைப்புச் சேவை
settings-internet-service-note = உங்கள் அழைப்பு இணைப்புகள் ஒலிக்கப் பயன்படும் சேவை, foon-இன் சொந்தச் சேவையோ நீங்கள் இயக்கும் சேவையோ. ஒரே சேவையைக் குறிப்பிடும் கணினிகளுக்கு இடையே மட்டுமே அழைப்புகள் ஒலிக்கும்.
settings-microphone-default = கணினியின் இயல்புநிலை
settings-ring-tone = ரிங்டோன்
# The ring tones' names.
settings-ring-tone-chime = மணியோசை
settings-ring-tone-bell = மணி
settings-ring-tone-marimba = மரிம்பா
settings-ring-tone-beeps = பீப் ஒலிகள்
settings-ring-tone-soft = மென்மை
settings-ring-play = ரிங்டோனை இயக்கு
settings-ring-volume = ரிங்டோன் ஒலி அளவு
settings-ring-volume-note = அழைப்புகள் எவ்வளவு சத்தமாக ஒலிக்கும்.
settings-speaker = ஸ்பீக்கர்
settings-speaker-note = அழைப்புகள் எங்கே ஒலிக்கும், இணைய அழைப்புகளில் மறுபக்கத்தை எங்கே கேட்பீர்கள்.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = இந்தக் கணினியில் வன்பொருள் வீடியோ குறியாக்கி இல்லாதபோது உங்கள் கேமராவின் படங்களைக் குறியாக்கும். நீங்கள் இதை இயக்கும்போது foon இதை Cisco-விடமிருந்து பதிவிறக்கும்.
settings-openh264-downloading = Cisco-விடமிருந்து OpenH264-ஐப் பதிவிறக்குகிறது…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264-ஐப் பதிவிறக்க முடியவில்லை: { $error }
settings-appearance = தோற்றம்
settings-appearance-system = கணினியைப் பின்பற்று
settings-appearance-light = வெளிர்
settings-appearance-dark = அடர்
settings-colors = வண்ணங்கள்
settings-system-accent = கணினியின் அக்சென்ட் வண்ணத்தைப் பயன்படுத்து
settings-omarchy-note = வண்ணங்கள் “{ $theme }” இன் அக்சென்ட்டிலிருந்து உருவாக்கப்படுகின்றன.
settings-system-accent-note = வண்ணங்கள் கணினியின் அக்சென்ட் வண்ணத்திலிருந்து உருவாக்கப்படுகின்றன.
settings-system-accent-none = கணினியில் அக்சென்ட் வண்ணம் இல்லை, எனவே foon கீழே தேர்ந்தெடுக்கப்பட்ட வண்ணத்தைப் பயன்படுத்துகிறது.
settings-accent-chosen-note = வண்ணங்கள் கீழே தேர்ந்தெடுக்கப்பட்ட வண்ணத்திலிருந்து உருவாக்கப்படுகின்றன.
settings-controls = கட்டுப்பாடுகள்
settings-overlay = கட்டுப்பாடுகளை மிதக்கவிடு
settings-overlay-note = அழைப்பின் பொத்தான்கள் படத்தின் மேல் மிதக்கும்; சுட்டி அசையாமல் இருக்கும்போதோ சாளரத்திற்கு வெளியே இருக்கும்போதோ நகர்ந்து மறையும். அணைத்தால், அவை கீழே உள்ள பட்டியில் இருக்கும்.
settings-overlay-delay = இதற்குப் பின் மறை
settings-overlay-delay-note = அழைப்பின் பொத்தான்கள் நகர்ந்து மறைவதற்கு முன், அழைப்பின் மேல் சுட்டி எவ்வளவு நேரம் அசையாமல் இருக்க வேண்டும்.
settings-seconds = { $seconds } வி.
settings-transparency = ஒளிபுகுதன்மை
settings-transparency-note = மிதக்கும் கட்டுப்பாடுகளின் வழியே படம் எவ்வளவு தெரியும்.
settings-percent = { $percent }%
settings-corner-radius = மூலை ஆரம்
settings-corner-radius-note = உரையாடல்களுக்கும் மிதக்கும் கட்டுப்பாடுகளுக்கும்.
settings-pixels = { $pixels } px
settings-animations = அனிமேஷன்கள்
settings-animations-note = நகரும் பட்டிகளும் பலகங்களும், விரியும் உரையாடல்களும், துள்ளும் பொத்தான்களும்.
settings-animations-reduced = கணினி குறைந்த இயக்கத்தைக் கோரும்போது முடக்கப்படும்.
