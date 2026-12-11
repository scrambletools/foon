# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = العربية

## Common

common-cancel = إلغاء
common-close = إغلاق
common-more = المزيد
overlay-keep-shown = إبقاء عناصر التحكم مثبّتة
overlay-auto-hide = تعويم عناصر التحكم فوق الصورة

## Calls

action-call = اتصال مرئي
action-mute = كتم الصوت
action-unmute = إلغاء كتم الصوت
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = لا يوجد هنا حاسوب يستقبل المكالمات
call-calling = جارٍ الاتصال…
call-ringing = يرنّ…
call-incoming = يتصل بك
call-in-call = في مكالمة
call-accept = قبول
call-decline = رفض
call-hang-up = إنهاء المكالمة
call-camera = الكاميرا
call-camera-off = الكاميرا متوقفة
call-interrupted = الاتصال متقطع…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = لا يصل صوت ميكروفونك إلى المكالمة: { $error }
call-speakers-error = لا يصل صوت المكالمة إلى مكبرات الصوت لديك: { $error }
call-microphone-silent = الميكروفون صامت. تحقق من أنه مشغّل وأن مستواه مرتفع.
avb-pipewire-alsa = ثبّت pipewire-alsa لتتمكن تدفقات AVB من استخدام ميكروفون خادم الصوت ومكبرات الصوت فيه.
call-ended = انتهت المكالمة
call-declined = رُفضت
call-busy = مشغول، حاول لاحقًا
call-no-answer = لا رد
call-unreachable = تعذّر الوصول إليه
call-unavailable = لا يستقبل المكالمات
call-missed = مكالمة فائتة
call-hung-up = أنهى المكالمة
call-lost = انقطع الاتصال

## Settings

settings-title = الإعدادات
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (إصدار تطويري، { $build })
settings-avb-interface = واجهة AVB
settings-avb-off = إيقاف
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (للعرض فقط: لا توجد ساعة PTP)
settings-avb-off-mac = { $interface } (للعرض فقط: AVB متوقف)
settings-avb-calls = مكالمات الفيديو
settings-avb-calls-note = اتصل بالحواسيب الأخرى على هذه الشبكة التي فعّلت المكالمات في foon، واستقبل مكالماتها. يفتح foon عندما ترنّ مكالمة. تحمل المكالمات كاميرا كل طرف وصوته. بدون سماعات رأس قد يسمع الطرف الآخر صوته.
settings-avb-calls-note-mac = اتصل بالحواسيب الأخرى على هذه الشبكة التي فعّلت المكالمات في foon، واستقبل مكالماتها. ما دامت المكالمات مفعّلة، يبدأ foon عند تسجيل الدخول ويبقى مفتوحًا بلا نافذة، فيرنّ عندما تأتي مكالمة. تحمل المكالمات كاميرا كل طرف وصوته. بدون سماعات رأس قد يسمع الطرف الآخر صوته.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = يرسل { $stream } صمتًا: { $error }
settings-avb-audio-error-input = لا يُشغَّل { $stream } في أي مكان: { $error }
settings-avb-call-name = الاسم في المكالمات
settings-avb-call-name-note = الاسم الذي ترى به الحواسيب الأخرى هذا الحاسوب. إذا تُرك فارغًا فهو اسم هذا الحاسوب، { $name }.
avb-could-not-start = تعذّر استخدام { $interface }: { $error }

## foon's own

app-name = foon
