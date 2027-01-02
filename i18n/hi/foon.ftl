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
call-incoming-soon = एक कॉल आ रही है…
call-in-call = कॉल पर
call-accept = स्वीकार करें
call-decline = अस्वीकार करें
call-hang-up = कॉल काटें
call-camera = कैमरा
call-camera-off = कैमरा बंद है
call-preview-switch = घंटी बजते समय उन्हें मुझे देखने और सुनने दें
call-previewing = वे आपको देख और सुन सकते हैं
call-preview-incoming = जब तक आप स्वीकार नहीं करते, वे आपको न देख सकते हैं न सुन सकते हैं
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = सामान्य
settings-tab-sound = आवाज़
settings-tab-network = नेटवर्क
settings-tab-internet = इंटरनेट
settings-tab-appearance = दिखावट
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
settings-call-name-note-phone = कॉल में दूसरे आपको इसी नाम से देखते हैं। खाली छोड़ने पर यह इस फ़ोन का नाम है, { $name }।
avb-could-not-start = { $interface } इस्तेमाल नहीं किया जा सका: { $error }
avb-not-installed = उपलब्ध नहीं है। इस नेटवर्क के कंप्यूटरों को कॉल करने के लिए foon.run से { $packages } इंस्टॉल करें।

## foon's own

app-name = foon
usage-help =
    उपयोग: foon [OPTION]

    इस AVB नेटवर्क के दूसरे कंप्यूटरों के साथ वीडियो कॉल। कॉल चल रहे foon
    पर घंटी बजाती हैं, जो ज़रूरत पड़ने पर शुरू हो जाता है।

    विकल्प:
      -h, --help        यह सहायता दिखाएँ
      -V, --version     संस्करण दिखाएँ
          --interfaces  वायर्ड interfaces दिखाएँ, और यह कि foon उन पर कॉल
                        ले सकता है या नहीं
settings-call-interface-note = वह वायर्ड पोर्ट, जिस पर foon दूसरे कंप्यूटरों को ढूँढता है। कॉल के लिए PTP हार्डवेयर घड़ी वाला पोर्ट चाहिए, जैसे Intel I210 का।
settings-call-interface-note-mac = वह वायर्ड पोर्ट, जिस पर foon दूसरे कंप्यूटरों को ढूँढता है। कॉल इस Mac की अपनी AVB entity से होकर जाती हैं, जिसके लिए ऑडियो MIDI सेटअप के नेटवर्क डिवाइस ब्राउज़र में इस पोर्ट के लिए AVB चालू होना चाहिए।
home-title = कॉल
mirror-title = देखें कि आप कैसे दिख रहे हैं
mirror-none = कोई कैमरा नहीं मिला।
mirror-error = कैमरा नहीं खुल सका: { $error }
home-calls-off = कॉल बंद हैं। यहाँ के दूसरे कंप्यूटरों को कॉल करने और उनकी कॉल लेने के लिए सेटिंग्स में कॉल चालू करें।
home-no-interface = सेटिंग्स में वह वायर्ड पोर्ट चुनें जिस पर दूसरे कंप्यूटर हैं।
settings-tray = ट्रे आइकन
settings-tray-note = विंडो बंद होने पर भी foon ट्रे में रहता है, ताकि कॉल की घंटी फिर भी बजे। उसका मेनू foon खोलता है और दूसरे कंप्यूटरों को कॉल करता है।
settings-tray-mac = मेनू बार आइटम
settings-tray-note-mac = विंडो बंद होने पर भी foon मेनू बार में रहता है, ताकि कॉल की घंटी फिर भी बजे। उसका मेनू foon खोलता है और दूसरे कंप्यूटरों को कॉल करता है।
settings-update-held = कॉल ख़त्म होने तक अपडेट रुका रहेगा।
tray-open = foon खोलें
tray-call = { $name } को कॉल करें
tray-quit = foon बंद करें
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = foon के बारे में
menu-settings = सेटिंग्स…
menu-services = सेवाएँ
menu-hide = foon छिपाएँ
menu-hide-others = अन्य को छिपाएँ
menu-show-all = सभी दिखाएँ
menu-edit = संपादित करें
menu-cut = कट करें
menu-copy = कॉपी करें
menu-paste = पेस्ट करें
menu-select-all = सभी चुनें
menu-window = विंडो
menu-minimize = छोटा करें
menu-zoom = ज़ूम करें
menu-front = सभी को सामने लाएँ
settings-camera = कैमरा
settings-camera-note = वह कैमरा जिसे कॉल भेजती हैं। avb-endpointd इसे इस कंप्यूटर की AVB entity से भेजता है।
settings-camera-none = avb-endpointd की सूची में इस पोर्ट पर कोई कैमरा नहीं है, इसलिए कॉल कोई तस्वीर नहीं भेजतीं।
settings-camera-note-mac = वह कैमरा जिसे कॉल भेजती हैं। foon इसे एन्कोड करके इस Mac की अपनी AVB entity से भेजता है।
settings-camera-none-mac = कोई कैमरा नहीं मिला, इसलिए कॉल कोई तस्वीर नहीं भेजतीं।
# Internet calls: calls rung through call links, over the internet.
home-avb-section = इस नेटवर्क पर
home-internet-section = इंटरनेट पर
home-link-field = कॉल लिंक पेस्ट करें
home-link-unreadable = यह foon का कॉल लिंक नहीं है।
home-links-note = कॉल लिंक बनाएँ और उसे उन्हें भेजें जिनकी कॉल आप लेना चाहते हैं। जिसके पास भी यह लिंक है, वह इस कंप्यूटर को तब तक कॉल कर सकता है जब तक लिंक ख़त्म न हो या आप उसे वापस न ले लें।
home-links-note-phone = कॉल लिंक बनाएँ और उसे उन्हें भेजें जिनकी कॉल आप लेना चाहते हैं। जिसके पास भी यह लिंक है, वह आपको तब तक कॉल कर सकता है जब तक लिंक ख़त्म न हो या आप उसे वापस न ले लें।
home-link-make = लिंक बनाएँ
home-link-lasting-hour = एक घंटे के लिए
home-link-lasting-day = एक दिन के लिए
home-link-lasting-week = एक हफ़्ते के लिए
home-link-lasting-always = वापस लेने तक
home-link-copy = लिंक कॉपी करें
home-link-copied = कॉपी हो गया
home-link-withdraw = लिंक वापस लें
home-link-previews = जवाब देने से पहले कॉल करने वाले को देखें और सुनें
home-computer-previews = जवाब देने से पहले कॉल करने वाले को देखें और सुनें
home-link-ends-minutes = { $count ->
    [1] एक मिनट में ख़त्म होगा
   *[other] { $count } मिनट में ख़त्म होगा
}
home-link-ends-hours = { $count ->
    [1] एक घंटे में ख़त्म होगा
   *[other] { $count } घंटे में ख़त्म होगा
}
home-link-ends-days = { $count ->
    [1] एक दिन में ख़त्म होगा
   *[other] { $count } दिन में ख़त्म होगा
}
home-mailbox-connecting = कॉल सेवा से कनेक्ट हो रहा है…
home-mailbox-down = कॉल सेवा तक पहुँचा नहीं जा सकता, इसलिए आपके लिंक यहाँ घंटी नहीं बजा सकते। फिर से कोशिश की जा रही है…
home-too-many-links = आप जितने लिंक बना सकते हैं, उतने आपके पास हैं। पहले कोई एक लिंक वापस लें।
# $error is the system's own words, often in English.
internet-could-not-start = इंटरनेट कॉल शुरू नहीं हो सकीं: { $error }
call-camera-none = कोई कैमरा नहीं मिला, इसलिए कॉल कोई तस्वीर नहीं भेज रही।
call-camera-error = आपके कैमरे की तस्वीर कॉल तक नहीं पहुँच रही: { $error }
settings-internet-calls = इंटरनेट कॉल
settings-internet-calls-note = कॉल लिंक से, इंटरनेट पर, foon की कॉल सेवा के ज़रिए कॉल करें और कॉल लें।
settings-ring-while-closed = foon बंद होने पर भी घंटी बजे
settings-ring-while-closed-note = जब कोई कॉल करता है, तो Google की पुश सेवा आपके फ़ोन को जगाती है। उसे यह नहीं बताया जाता कि कौन कॉल कर रहा है या किस लिंक से।
settings-ring-while-closed-note-apple = जब कोई कॉल करता है, तो Apple की पुश सेवा आपके फ़ोन को जगाती है। उसे यह नहीं बताया जाता कि कौन कॉल कर रहा है या किस लिंक से।
settings-ring-while-closed-note-computer = जब कोई कॉल करता है, तो Google की पुश सेवा आपके कंप्यूटर को जगाती है। उसे यह नहीं बताया जाता कि कौन कॉल कर रहा है या किस लिंक से।
settings-internet-camera = इंटरनेट कॉल के लिए कैमरा
settings-internet-camera-none = कोई कैमरा नहीं मिला, इसलिए इंटरनेट कॉल कोई तस्वीर नहीं भेजतीं।
settings-quality = इंटरनेट कॉल की गुणवत्ता
settings-quality-note = कम गुणवत्ता दोनों ओर कम डेटा खर्च करती है। चालू कॉल में इससे केवल वही बदलता है जो आप भेजते हैं।
settings-quality-full = कैमरे का पूरा रिज़ॉल्यूशन
settings-quality-medium = मध्यम (720p तक)
settings-quality-saver = डेटा बचाएँ
settings-internet-microphone = इंटरनेट कॉल के लिए माइक्रोफ़ोन
settings-internet-service = कॉल सेवा
settings-internet-service-note = वह सेवा जिसके ज़रिए आपके कॉल लिंक घंटी बजाते हैं, foon की अपनी या आपकी चलाई हुई। कॉल की घंटी केवल उन कंप्यूटरों के बीच बजती है जिनमें एक ही सेवा लिखी हो।
settings-microphone-default = सिस्टम का डिफ़ॉल्ट
settings-ring-tone = रिंगटोन
# The ring tones' names.
settings-ring-tone-chime = झंकार
settings-ring-tone-bell = घंटी
settings-ring-tone-marimba = मारिम्बा
settings-ring-tone-beeps = बीप
settings-ring-tone-soft = सौम्य
settings-ring-play = रिंगटोन चलाएँ
settings-ring-volume = घंटी का वॉल्यूम
settings-ring-volume-note = कॉल की घंटी कितनी ज़ोर से बजती है।
settings-speaker = स्पीकर
settings-speaker-note = कॉल की घंटी कहाँ बजती है, और इंटरनेट कॉल में दूसरी ओर की आवाज़ कहाँ सुनाई देती है।
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = जब इस कंप्यूटर में हार्डवेयर वीडियो एन्कोडर नहीं होता, तब यह आपके कैमरे की तस्वीरें एन्कोड करता है। आपके चालू करने पर foon इसे Cisco से डाउनलोड करता है।
settings-openh264-downloading = Cisco से OpenH264 डाउनलोड हो रहा है…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 डाउनलोड नहीं किया जा सका: { $error }
settings-appearance = दिखावट
settings-appearance-system = सिस्टम का पालन करें
settings-appearance-light = लाइट
settings-appearance-dark = डार्क
settings-colors = रंग
settings-system-accent = सिस्टम के एक्सेंट रंग का उपयोग करें
settings-omarchy-note = रंग “{ $theme }” के एक्सेंट से बनाए जाते हैं।
settings-system-accent-note = रंग सिस्टम के एक्सेंट रंग से बनाए जाते हैं।
settings-system-accent-none = सिस्टम में कोई एक्सेंट रंग नहीं है, इसलिए foon नीचे चुने गए रंग का उपयोग करता है।
settings-accent-chosen-note = रंग नीचे चुने गए रंग से बनाए जाते हैं।
settings-controls = नियंत्रण
settings-overlay = तैरते नियंत्रण
settings-overlay-note = कॉल के बटन चित्र के ऊपर तैरते हैं, और पॉइंटर के रुके रहने या विंडो से बाहर रहने पर खिसककर हट जाते हैं। बंद होने पर वे नीचे एक बार में रहते हैं।
settings-overlay-delay = छिपाने में देरी
settings-overlay-delay-note = कॉल पर पॉइंटर कितनी देर रुका रहे, उसके बाद उसके बटन खिसककर हट जाते हैं।
settings-seconds = { $seconds } सेकंड
settings-transparency = पारदर्शिता
settings-transparency-note = तैरते नियंत्रणों के आर-पार चित्र कितना दिखाई देता है।
settings-percent = { $percent }%
settings-corner-radius = कोने की त्रिज्या
settings-corner-radius-note = डायलॉग और तैरते नियंत्रणों के लिए।
settings-pixels = { $pixels } px
settings-animations = एनिमेशन
settings-animations-note = खिसकते बार और पैनल, बढ़ते डायलॉग और उछलते बटन।
settings-animations-reduced = जब सिस्टम कम गति माँगता है, तब बंद रहता है।
