# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = اردو

## Common

common-cancel = منسوخ کریں
common-close = بند کریں
common-more = مزید
overlay-keep-shown = کنٹرولز ایک جگہ جما کر رکھیں
overlay-auto-hide = کنٹرولز کو تصویر کے اوپر تیرنے دیں

## Calls

action-call = کال کریں
action-mute = آواز بند کریں
action-unmute = آواز چالو کریں
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = یہاں کوئی کمپیوٹر کالیں نہیں لیتا
call-calling = کال ہو رہی ہے…
call-ringing = گھنٹی بج رہی ہے…
call-incoming = آپ کو کال کر رہا ہے
call-incoming-soon = ایک کال آ رہی ہے…
call-in-call = کال پر
call-accept = قبول کریں
call-decline = مسترد کریں
call-hang-up = کال ختم کریں
call-camera = کیمرا
call-camera-off = کیمرا بند ہے
call-preview-switch = گھنٹی بجنے کے دوران انہیں مجھے دیکھنے اور سننے دیں
call-previewing = وہ آپ کو دیکھ اور سن سکتے ہیں
call-preview-incoming = جب تک آپ قبول نہ کریں، وہ آپ کو نہ دیکھ سکتے ہیں نہ سن سکتے ہیں
call-interrupted = رابطے میں خلل…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = آپ کے مائیکروفون کی آواز کال تک نہیں پہنچ رہی: { $error }
call-speakers-error = کال کی آواز آپ کے اسپیکرز تک نہیں پہنچ رہی: { $error }
call-microphone-silent = آپ کا مائیکروفون خاموش ہے۔ دیکھیں کہ یہ آن ہو اور اس کی آواز بڑھی ہوئی ہو۔
avb-pipewire-alsa = pipewire-alsa انسٹال کریں تاکہ AVB اسٹریمز ساؤنڈ سرور کے مائیکروفون اور اسپیکرز استعمال کر سکیں۔
call-ended = کال ختم ہو گئی
call-declined = مسترد کر دی گئی
call-busy = مصروف، بعد میں دوبارہ کوشش کریں
call-no-answer = کوئی جواب نہیں
call-unreachable = رابطہ نہیں ہو سکا
call-unavailable = کالیں نہیں لیتا
call-missed = چھوٹی ہوئی کال
call-hung-up = کال ختم کر دی
call-lost = رابطہ ٹوٹ گیا

## Settings

settings-title = ترتیبات
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = عمومی
settings-tab-sound = آواز
settings-tab-network = نیٹ ورک
settings-tab-internet = انٹرنیٹ
settings-tab-appearance = ظاہری شکل
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (ڈیولپمنٹ بلڈ، { $build })
settings-avb-interface = AVB انٹرفیس
settings-avb-off = بند
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (صرف فہرست: PTP کلاک نہیں)
settings-avb-off-mac = { $interface } (صرف فہرست: AVB بند ہے)
settings-avb-calls = ویڈیو کالیں
settings-avb-calls-note = اس نیٹ ورک کے ان دوسرے کمپیوٹرز کو کال کریں جن پر foon میں کالیں آن ہیں، اور ان کی کالیں لیں۔ کال کی گھنٹی بجنے پر foon کھل جاتا ہے۔ کالیں ہر طرف کا کیمرا اور آواز لے جاتی ہیں۔ ہیڈفون کے بغیر دوسری طرف اپنی آواز سن سکتی ہے۔
settings-avb-calls-note-mac = اس نیٹ ورک کے ان دوسرے کمپیوٹرز کو کال کریں جن پر foon میں کالیں آن ہیں، اور ان کی کالیں لیں۔ جب تک کالیں آن ہیں، foon لاگ اِن پر شروع ہوتا ہے اور بغیر ونڈو کے کھلا رہتا ہے، تاکہ کال آنے پر گھنٹی بجے۔ کالیں ہر طرف کا کیمرا اور آواز لے جاتی ہیں۔ ہیڈفون کے بغیر دوسری طرف اپنی آواز سن سکتی ہے۔
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } خاموشی بھیج رہا ہے: { $error }
settings-avb-audio-error-input = { $stream } کہیں نہیں چل رہا: { $error }
settings-avb-call-name = کالوں میں نام
settings-avb-call-name-note = وہ نام جس سے دوسرے کمپیوٹر اسے دیکھتے ہیں۔ خالی چھوڑیں تو یہ اس کمپیوٹر کا نام ہے، { $name }۔
settings-call-name-note-phone = وہ نام جو دوسرے کال میں دیکھتے ہیں۔ خالی چھوڑیں تو یہ اس فون کا نام ہے، { $name }۔
avb-could-not-start = { $interface } استعمال نہیں کیا جا سکا: { $error }
avb-not-installed = دستیاب نہیں۔ اس نیٹ ورک کے کمپیوٹرز کو کال کرنے کے لیے foon.run سے { $packages } انسٹال کریں۔

## foon's own

app-name = foon
usage-help =
    استعمال: foon [OPTION]

    اس AVB نیٹ ورک کے دوسرے کمپیوٹرز کے ساتھ ویڈیو کالیں۔ کالیں چلتے ہوئے
    foon پر گھنٹی بجاتی ہیں، جو ضرورت ہو تو شروع ہو جاتا ہے۔

    اختیارات:
      -h, --help        یہ مدد دکھائیں
      -V, --version     ورژن دکھائیں
          --interfaces  وائرڈ انٹرفیسز دکھائیں، اور یہ کہ کیا foon ان پر
                        کالیں لے سکتا ہے
settings-call-interface-note = وہ وائرڈ پورٹ جس پر foon دوسرے کمپیوٹرز ڈھونڈتا ہے۔ کالوں کے لیے ایسا پورٹ درکار ہے جس میں PTP ہارڈویئر کلاک ہو، جیسے Intel I210 کی۔
settings-call-interface-note-mac = وہ وائرڈ پورٹ جس پر foon دوسرے کمپیوٹرز ڈھونڈتا ہے۔ کالیں اس Mac کی اپنی AVB اینٹٹی کے ذریعے جاتی ہیں، جس کے لیے Audio MIDI Setup کے Network Device Browser میں اس پورٹ کے لیے AVB آن ہونا ضروری ہے۔
home-title = کالیں
mirror-title = دیکھیں آپ کیسے لگ رہے ہیں
mirror-none = کوئی کیمرا نہیں ملا۔
mirror-error = کیمرا نہیں کھل سکا: { $error }
home-calls-off = کالیں بند ہیں۔ یہاں کے دوسرے کمپیوٹرز کو کال کرنے اور ان کی کالیں لینے کے لیے انہیں ترتیبات میں آن کریں۔
home-no-interface = ترتیبات میں وہ وائرڈ پورٹ منتخب کریں جس پر دوسرے کمپیوٹر ہیں۔
settings-tray = ٹرے آئیکن
settings-tray-note = foon اپنی ونڈو بند ہونے پر ٹرے میں رہتا ہے، اس لیے کالوں کی گھنٹی بجتی رہتی ہے۔ اس کا مینو foon کھولتا ہے اور دوسرے کمپیوٹرز کو کال کرتا ہے۔
settings-tray-mac = مینو بار آئٹم
settings-tray-note-mac = foon اپنی ونڈو بند ہونے پر مینو بار میں رہتا ہے، اس لیے کالوں کی گھنٹی بجتی رہتی ہے۔ اس کا مینو foon کھولتا ہے اور دوسرے کمپیوٹرز کو کال کرتا ہے۔
settings-update-held = اپ ڈیٹ کال ختم ہونے تک انتظار کرے گا۔
tray-open = foon کھولیں
tray-call = { $name } کو کال کریں
tray-quit = foon بند کریں
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = foon کے بارے میں
menu-settings = ترتیبات…
menu-services = خدمات
menu-hide = foon چھپائیں
menu-hide-others = دیگر چھپائیں
menu-show-all = سب دکھائیں
menu-edit = ترمیم
menu-cut = کاٹیں
menu-copy = کاپی کریں
menu-paste = چسپاں کریں
menu-select-all = سب منتخب کریں
menu-window = ونڈو
menu-minimize = چھوٹا کریں
menu-zoom = زوم
menu-front = سب کو سامنے لائیں
settings-camera = کیمرا
settings-camera-note = وہ کیمرا جو کالیں بھیجتی ہیں۔ avb-endpointd اسے اس کمپیوٹر کی AVB اینٹٹی سے بھیجتا ہے۔
settings-camera-none = avb-endpointd اس پورٹ پر کوئی کیمرا نہیں دکھاتا، اس لیے کالیں کوئی تصویر نہیں بھیجتیں۔
settings-camera-note-mac = وہ کیمرا جو کالیں بھیجتی ہیں، جسے foon انکوڈ کر کے اس Mac کی اپنی AVB اینٹٹی سے بھیجتا ہے۔
settings-camera-none-mac = کوئی کیمرا نہیں ملا، اس لیے کالیں کوئی تصویر نہیں بھیجتیں۔
# Internet calls: calls rung through call links, over the internet.
home-avb-section = اس نیٹ ورک پر
home-internet-section = انٹرنیٹ پر
home-link-field = کال لنک پیسٹ کریں
home-link-unreadable = یہ foon کا کال لنک نہیں ہے۔
home-links-note = ایک کال لنک بنائیں اور اسے اس شخص کو بھیجیں جس کی کال آپ لینا چاہتے ہیں۔ جس کے پاس بھی یہ لنک ہو وہ اس کمپیوٹر کو کال کر سکتا ہے، جب تک لنک ختم نہ ہو یا آپ اسے واپس نہ لیں۔
home-links-note-phone = ایک کال لنک بنائیں اور اسے اس شخص کو بھیجیں جس کی کال آپ لینا چاہتے ہیں۔ جس کے پاس بھی یہ لنک ہو وہ آپ کو کال کر سکتا ہے، جب تک لنک ختم نہ ہو یا آپ اسے واپس نہ لیں۔
home-link-make = لنک بنائیں
home-link-lasting-hour = ایک گھنٹے کے لیے
home-link-lasting-day = ایک دن کے لیے
home-link-lasting-week = ایک ہفتے کے لیے
home-link-lasting-always = واپس لینے تک
home-link-copy = لنک کاپی کریں
home-link-copied = کاپی ہو گیا
home-link-withdraw = لنک واپس لیں
home-link-previews = جواب دینے سے پہلے کال کرنے والے کو دیکھیں اور سنیں
home-computer-previews = جواب دینے سے پہلے کال کرنے والے کو دیکھیں اور سنیں
home-link-ends-minutes = { $count ->
    [one] ایک منٹ میں ختم ہوتا ہے
   *[other] { $count } منٹ میں ختم ہوتا ہے
}
home-link-ends-hours = { $count ->
    [one] ایک گھنٹے میں ختم ہوتا ہے
   *[other] { $count } گھنٹوں میں ختم ہوتا ہے
}
home-link-ends-days = { $count ->
    [one] ایک دن میں ختم ہوتا ہے
   *[other] { $count } دنوں میں ختم ہوتا ہے
}
home-mailbox-connecting = کال سروس سے رابطہ ہو رہا ہے…
home-mailbox-down = foon کال سروس تک نہیں پہنچ پا رہا، اس لیے آپ کے لنکس یہاں گھنٹی نہیں بجا سکتے۔ دوبارہ کوشش ہو رہی ہے…
home-too-many-links = آپ کے پاس اتنے لنکس ہیں جتنے آپ بنا سکتے ہیں۔ پہلے ایک واپس لیں۔
# $error is the system's own words, often in English.
internet-could-not-start = انٹرنیٹ کالیں شروع نہیں ہو سکیں: { $error }
call-camera-none = کوئی کیمرا نہیں ملا، اس لیے کال کوئی تصویر نہیں بھیجتی۔
call-camera-error = آپ کے کیمرے کی تصویر کال تک نہیں پہنچ رہی: { $error }
settings-internet-calls = انٹرنیٹ کالیں
settings-internet-calls-note = کال لنکس کے ساتھ، انٹرنیٹ پر، foon کی کال سروس کے ذریعے کال کریں اور کالیں لیں۔
settings-ring-while-closed = foon بند ہونے پر بھی گھنٹی بجے
settings-ring-while-closed-note = جب کوئی کال کرتا ہے تو Google کی پُش سروس آپ کے فون کو جگاتی ہے۔ اسے نہیں بتایا جاتا کہ کون کال کر رہا ہے یا کس لنک سے۔
settings-ring-while-closed-note-apple = جب کوئی کال کرتا ہے تو Apple کی پُش سروس آپ کے فون کو جگاتی ہے۔ اسے نہیں بتایا جاتا کہ کون کال کر رہا ہے یا کس لنک سے۔
settings-ring-while-closed-note-computer = جب کوئی کال کرتا ہے تو Google کی پُش سروس آپ کے کمپیوٹر کو جگاتی ہے۔ اسے نہیں بتایا جاتا کہ کون کال کر رہا ہے یا کس لنک سے۔
settings-internet-camera = انٹرنیٹ کالوں کے لیے کیمرا
settings-internet-camera-none = کوئی کیمرا نہیں ملا، اس لیے انٹرنیٹ کالیں کوئی تصویر نہیں بھیجتیں۔
settings-quality = انٹرنیٹ کالوں کا معیار
settings-quality-note = کم معیار دونوں طرف کم ڈیٹا استعمال کرتا ہے۔ جاری کال میں صرف وہی بدلتا ہے جو آپ بھیجتے ہیں۔
settings-quality-full = کیمرے کی پوری ریزولیوشن
settings-quality-medium = درمیانہ (720p تک)
settings-quality-saver = ڈیٹا کی بچت
settings-internet-microphone = انٹرنیٹ کالوں کے لیے مائیکروفون
settings-internet-service = کال سروس
settings-internet-service-note = وہ سروس جس کے ذریعے آپ کے کال لنکس گھنٹی بجاتے ہیں، foon کی اپنی یا آپ کی چلائی ہوئی۔ کالوں کی گھنٹی صرف ان کمپیوٹرز کے درمیان بجتی ہے جن میں ایک ہی سروس درج ہو۔
settings-microphone-default = سسٹم کا ڈیفالٹ
settings-ring-tone = رنگ ٹون
# The ring tones' names.
settings-ring-tone-chime = جھنکار
settings-ring-tone-bell = گھنٹی
settings-ring-tone-marimba = مرمبا
settings-ring-tone-beeps = بیپ
settings-ring-tone-soft = دھیمی
settings-ring-play = رنگ ٹون چلائیں
settings-ring-volume = گھنٹی کا والیوم
settings-ring-volume-note = کالوں کی گھنٹی کتنی اونچی بجتی ہے۔
settings-speaker = اسپیکر
settings-speaker-note = جہاں کالوں کی گھنٹی بجتی ہے، اور جہاں آپ انٹرنیٹ کالوں میں دوسری طرف کو سنتے ہیں۔
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = جب اس کمپیوٹر میں ہارڈویئر ویڈیو انکوڈر نہ ہو تو آپ کے کیمرے کی تصویریں انکوڈ کرتا ہے۔ آپ کے آن کرنے پر foon اسے Cisco سے ڈاؤن لوڈ کرتا ہے۔
settings-openh264-downloading = Cisco سے OpenH264 ڈاؤن لوڈ ہو رہا ہے…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 ڈاؤن لوڈ نہیں ہو سکا: { $error }
settings-appearance = ظاہری شکل
settings-appearance-system = سسٹم کے مطابق
settings-appearance-light = روشن
settings-appearance-dark = تاریک
settings-colors = رنگ
settings-system-accent = سسٹم کا ایکسنٹ رنگ استعمال کریں
settings-omarchy-note = رنگ “{ $theme }” کے ایکسنٹ رنگ سے بنائے جاتے ہیں۔
settings-system-accent-note = رنگ سسٹم کے ایکسنٹ رنگ سے بنائے جاتے ہیں۔
settings-system-accent-none = سسٹم میں کوئی ایکسنٹ رنگ نہیں ہے، اس لیے foon نیچے منتخب کیا گیا رنگ استعمال کرتا ہے۔
settings-accent-chosen-note = رنگ نیچے منتخب کیے گئے رنگ سے بنائے جاتے ہیں۔
settings-controls = کنٹرولز
settings-overlay = تیرتے کنٹرولز
settings-overlay-note = کال کے بٹن تصویر کے اوپر تیرتے ہیں، اور جب پوائنٹر رکا ہو یا ونڈو سے باہر ہو تو کھسک کر ہٹ جاتے ہیں۔ بند ہونے پر وہ نیچے ایک بار میں رہتے ہیں۔
settings-overlay-delay = اتنی دیر بعد چھپائیں
settings-overlay-delay-note = کال کے بٹن کھسک کر ہٹنے سے پہلے پوائنٹر کال پر کتنی دیر رکا رہے۔
settings-seconds = { $seconds } سیکنڈ
settings-transparency = شفافیت
settings-transparency-note = تیرتے کنٹرولز میں سے تصویر کتنی نظر آئے۔
settings-percent = { $percent }%
settings-corner-radius = کونوں کی گولائی
settings-corner-radius-note = ڈائیلاگز اور تیرتے کنٹرولز کے لیے۔
settings-pixels = { $pixels } پکسل
settings-animations = اینیمیشنز
settings-animations-note = کھسکتی بارز اور پینلز، پھیلتے ڈائیلاگز اور لچکدار بٹن۔
settings-animations-reduced = جب سسٹم کم حرکت کا تقاضا کرے تو بند رہتی ہیں۔
