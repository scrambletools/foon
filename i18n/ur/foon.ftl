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
call-in-call = کال پر
call-accept = قبول کریں
call-decline = مسترد کریں
call-hang-up = کال ختم کریں
call-camera = کیمرا
call-camera-off = کیمرا بند ہے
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
avb-could-not-start = { $interface } استعمال نہیں کیا جا سکا: { $error }

## foon's own

app-name = foon
