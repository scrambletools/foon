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
call-incoming-soon = مكالمة في الطريق…
call-in-call = في مكالمة
call-accept = قبول
call-decline = رفض
call-hang-up = إنهاء المكالمة
call-camera = الكاميرا
call-camera-off = الكاميرا متوقفة
call-preview-switch = السماح لهم برؤيتي وسماعي أثناء الرنين
call-previewing = يمكنهم رؤيتك وسماعك
call-preview-incoming = لا يمكنهم رؤيتك أو سماعك حتى تقبل المكالمة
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = عام
settings-tab-sound = الصوت
settings-tab-network = الشبكة
settings-tab-internet = الإنترنت
settings-tab-appearance = المظهر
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
settings-call-name-note-phone = الاسم الذي يراه الآخرون في المكالمات. إذا تُرك فارغًا فهو اسم هذا الهاتف، { $name }.
avb-could-not-start = تعذّر استخدام { $interface }: { $error }
avb-not-installed = غير متاحة. للاتصال بالحواسيب على هذه الشبكة، ثبّت { $packages } من foon.run.

## foon's own

app-name = foon
usage-help =
    الاستخدام: foon [OPTION]

    مكالمات فيديو مع الحواسيب الأخرى على شبكة AVB هذه. ترنّ المكالمات في
    foon قيد التشغيل، والذي يبدأ عند الحاجة.

    الخيارات:
      -h, --help        عرض هذه المساعدة
      -V, --version     عرض الإصدار
          --interfaces  عرض الواجهات السلكية، وما إذا كان foon يستطيع
                        استقبال المكالمات عليها
settings-call-interface-note = المنفذ السلكي الذي يجد foon من خلاله الحواسيب الأخرى. تحتاج المكالمات إلى منفذ فيه ساعة PTP في العتاد، مثل ساعة Intel I210.
settings-call-interface-note-mac = المنفذ السلكي الذي يجد foon من خلاله الحواسيب الأخرى. تمر المكالمات عبر كيان AVB الخاص بجهاز Mac هذا، والذي يتطلب تشغيل AVB لهذا المنفذ في مستعرض أجهزة الشبكة ضمن إعداد صوت MIDI.
home-title = المكالمات
mirror-title = تحقّق من مظهرك
mirror-none = لم يُعثَر على كاميرا.
mirror-error = تعذّر فتح الكاميرا: { $error }
home-calls-off = المكالمات غير مفعّلة. فعّلها في الإعدادات لتتصل بالحواسيب الأخرى هنا وتستقبل مكالماتها.
home-no-interface = اختر في الإعدادات المنفذ السلكي الذي تتصل به الحواسيب الأخرى.
settings-tray = أيقونة علبة النظام
settings-tray-note = يبقى foon في علبة النظام عند إغلاق نافذته، فتظل المكالمات ترنّ. وتفتح قائمته foon وتتصل بالحواسيب الأخرى.
settings-tray-mac = عنصر شريط القوائم
settings-tray-note-mac = يبقى foon في شريط القوائم عند إغلاق نافذته، فتظل المكالمات ترنّ. وتفتح قائمته foon وتتصل بالحواسيب الأخرى.
settings-update-held = ينتظر التحديث حتى تنتهي المكالمة.
tray-open = فتح foon
tray-call = اتصال بـ { $name }
tray-quit = إنهاء foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = حول foon
menu-settings = الإعدادات…
menu-services = الخدمات
menu-hide = إخفاء foon
menu-hide-others = إخفاء الآخرين
menu-show-all = إظهار الكل
menu-edit = تحرير
menu-cut = قص
menu-copy = نسخ
menu-paste = لصق
menu-select-all = تحديد الكل
menu-window = نافذة
menu-minimize = تصغير
menu-zoom = تكبير/تصغير
menu-front = إحضار الكل إلى الأمام
settings-camera = الكاميرا
settings-camera-note = الكاميرا التي ترسلها المكالمات. يرسلها avb-endpointd من كيان AVB الخاص بهذا الحاسوب.
settings-camera-none = لا يعرض avb-endpointd أي كاميرا على هذا المنفذ، لذا لا ترسل المكالمات أي صورة.
settings-camera-note-mac = الكاميرا التي ترسلها المكالمات، ويرمّز foon صورتها ويرسلها من كيان AVB الخاص بجهاز Mac هذا.
settings-camera-none-mac = لم يُعثَر على كاميرا، لذا لا ترسل المكالمات أي صورة.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = على هذه الشبكة
home-internet-section = عبر الإنترنت
home-link-field = الصق رابط مكالمة
home-link-unreadable = هذا ليس رابط مكالمة من foon.
home-links-note = أنشئ رابط مكالمة وأرسله إلى من تريد أن يتصل بك. يستطيع كل من لديه الرابط الاتصال بهذا الحاسوب حتى تنتهي مدته أو تُبطله.
home-links-note-phone = أنشئ رابط مكالمة وأرسله إلى من تريد أن يتصل بك. يستطيع كل من لديه الرابط الاتصال بك حتى تنتهي مدته أو تُبطله.
home-link-make = إنشاء رابط
home-link-lasting-hour = لمدة ساعة
home-link-lasting-day = لمدة يوم
home-link-lasting-week = لمدة أسبوع
home-link-lasting-always = حتى إبطاله
home-link-copy = نسخ الرابط
home-link-copied = تم النسخ
home-link-withdraw = إبطال الرابط
home-link-previews = رؤية المتصل وسماعه قبل الرد
home-computer-previews = رؤية المتصل وسماعه قبل الرد
home-link-ends-minutes = { $count ->
    [zero] ينتهي خلال { $count } دقيقة
    [one] ينتهي خلال دقيقة
    [two] ينتهي خلال دقيقتين
    [few] ينتهي خلال { $count } دقائق
    [many] ينتهي خلال { $count } دقيقة
   *[other] ينتهي خلال { $count } دقيقة
}
home-link-ends-hours = { $count ->
    [zero] ينتهي خلال { $count } ساعة
    [one] ينتهي خلال ساعة
    [two] ينتهي خلال ساعتين
    [few] ينتهي خلال { $count } ساعات
    [many] ينتهي خلال { $count } ساعة
   *[other] ينتهي خلال { $count } ساعة
}
home-link-ends-days = { $count ->
    [zero] ينتهي خلال { $count } يوم
    [one] ينتهي خلال يوم
    [two] ينتهي خلال يومين
    [few] ينتهي خلال { $count } أيام
    [many] ينتهي خلال { $count } يومًا
   *[other] ينتهي خلال { $count } يوم
}
home-mailbox-connecting = جارٍ الاتصال بخدمة المكالمات…
home-mailbox-down = تعذّر الوصول إلى خدمة المكالمات، لذا لا تستطيع روابطك أن ترنّ هنا. جارٍ إعادة المحاولة…
home-too-many-links = لديك أكبر عدد ممكن من الروابط. أبطِل أحدها أولًا.
# $error is the system's own words, often in English.
internet-could-not-start = تعذّر بدء مكالمات الإنترنت: { $error }
call-camera-none = لم يُعثَر على كاميرا، لذا لا ترسل المكالمة أي صورة.
call-camera-error = لا تصل صورة كاميرتك إلى المكالمة: { $error }
settings-internet-calls = مكالمات الإنترنت
settings-internet-calls-note = اتصل واستقبل المكالمات بروابط المكالمات، عبر الإنترنت، من خلال خدمة المكالمات في foon.
settings-ring-while-closed = الرنين عندما يكون foon مغلقًا
settings-ring-while-closed-note = توقظ خدمة الإشعارات من Google هاتفك عندما يتصل بك أحد. ولا تُبلَّغ بهوية المتصل ولا بالرابط المستخدم.
settings-ring-while-closed-note-apple = توقظ خدمة الإشعارات من Apple هاتفك عندما يتصل بك أحد. ولا تُبلَّغ بهوية المتصل ولا بالرابط المستخدم.
settings-ring-while-closed-note-computer = توقظ خدمة الإشعارات من Google حاسوبك عندما يتصل بك أحد. ولا تُبلَّغ بهوية المتصل ولا بالرابط المستخدم.
settings-internet-camera = كاميرا مكالمات الإنترنت
settings-internet-camera-none = لم يُعثَر على كاميرا، لذا لا ترسل مكالمات الإنترنت أي صورة.
settings-quality = جودة مكالمات الإنترنت
settings-quality-note = الجودة الأقل تستهلك بيانات أقل في الاتجاهين. أثناء مكالمة جارية، لا يتغيّر إلا ما ترسله.
settings-quality-full = دقة الكاميرا الكاملة
settings-quality-medium = متوسطة (حتى 720p)
settings-quality-saver = توفير البيانات
settings-internet-microphone = ميكروفون مكالمات الإنترنت
settings-internet-service = خدمة المكالمات
settings-internet-service-note = الخدمة التي ترنّ عبرها روابط مكالماتك، خدمة foon نفسها أو خدمة تشغّلها أنت. لا ترنّ المكالمات إلا بين الحواسيب التي تحدّد الخدمة نفسها.
settings-microphone-default = الافتراضي للنظام
settings-ring-tone = نغمة الرنين
# The ring tones' names.
settings-ring-tone-chime = رنّة
settings-ring-tone-bell = جرس
settings-ring-tone-marimba = ماريمبا
settings-ring-tone-beeps = صفير
settings-ring-tone-soft = هادئة
settings-ring-play = تشغيل نغمة الرنين
settings-ring-volume = مستوى صوت الرنين
settings-ring-volume-note = مدى ارتفاع صوت المكالمات عندما ترنّ.
settings-speaker = مكبر الصوت
settings-speaker-note = حيث ترنّ المكالمات، وحيث تسمع الطرف الآخر في مكالمات الإنترنت.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = يرمّز صور كاميرتك عندما لا يملك هذا الحاسوب مرمّز فيديو في العتاد. ينزّله foon من Cisco عندما تفعّله.
settings-openh264-downloading = جارٍ تنزيل OpenH264 من Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = تعذّر تنزيل OpenH264: { $error }
settings-appearance = المظهر
settings-appearance-system = اتباع النظام
settings-appearance-light = فاتح
settings-appearance-dark = داكن
settings-colors = الألوان
settings-system-accent = استخدام لون التمييز في النظام
settings-omarchy-note = الألوان مبنية على لون التمييز في سمة “{ $theme }”.
settings-system-accent-note = الألوان مبنية على لون التمييز في النظام.
settings-system-accent-none = لا يوجد لون تمييز في النظام، لذا يستخدم foon اللون المختار أدناه.
settings-accent-chosen-note = الألوان مبنية على اللون المختار أدناه.
settings-controls = عناصر التحكم
settings-overlay = عناصر تحكم عائمة
settings-overlay-note = تطفو أزرار المكالمة فوق الصورة، وتنزلق بعيدًا عندما يستقر المؤشر أو يكون خارج النافذة. عند الإيقاف، تبقى في شريط أسفل النافذة.
settings-overlay-delay = الإخفاء بعد
settings-overlay-delay-note = المدة التي يستقر فيها المؤشر فوق المكالمة قبل أن تنزلق أزرارها بعيدًا.
settings-seconds = { $seconds } ث
settings-transparency = الشفافية
settings-transparency-note = مقدار ما يظهر من الصورة عبر عناصر التحكم العائمة.
settings-percent = { $percent }%
settings-corner-radius = نصف قطر الزوايا
settings-corner-radius-note = لمربعات الحوار وعناصر التحكم العائمة.
settings-pixels = { $pixels } بكسل
settings-animations = الحركات
settings-animations-note = أشرطة ولوحات منزلقة، ومربعات حوار تتسع، وأزرار نابضة.
settings-animations-reduced = متوقفة عندما يطلب النظام تقليل الحركة.
