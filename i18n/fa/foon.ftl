# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = فارسی

## Common

common-cancel = لغو
common-close = بستن
common-more = بیشتر
overlay-keep-shown = ثابت نگه‌داشتن کنترل‌ها
overlay-auto-hide = شناور کردن کنترل‌ها روی تصویر

## Calls

action-call = تماس
action-mute = قطع صدا
action-unmute = وصل صدا
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = هیچ رایانه‌ای در اینجا تماس نمی‌پذیرد
call-calling = در حال تماس…
call-ringing = در حال زنگ خوردن…
call-incoming = با شما تماس می‌گیرد
call-incoming-soon = تماسی در راه است…
call-in-call = در تماس
call-accept = پذیرفتن
call-decline = رد کردن
call-hang-up = قطع تماس
call-camera = دوربین
call-camera-off = دوربین خاموش است
call-preview-switch = اجازهٔ دیدن و شنیدن من هنگام زنگ خوردن
call-previewing = شما را می‌بینند و می‌شنوند
call-preview-incoming = تا تماس را نپذیرید، شما را نمی‌بینند و نمی‌شنوند
call-interrupted = اتصال ناپایدار است…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = صدای میکروفون شما به تماس نمی‌رسد: { $error }
call-speakers-error = صدای تماس به بلندگوهای شما نمی‌رسد: { $error }
call-microphone-silent = میکروفون شما بی‌صداست. بررسی کنید که روشن باشد و صدایش زیاد باشد.
avb-pipewire-alsa = pipewire-alsa را نصب کنید تا جریان‌های AVB بتوانند از میکروفون و بلندگوهای سرور صدا استفاده کنند.
call-ended = تماس پایان یافت
call-declined = رد شد
call-busy = مشغول است، بعداً دوباره امتحان کنید
call-no-answer = پاسخی نیامد
call-unreachable = دسترسی ممکن نشد
call-unavailable = تماس نمی‌پذیرد
call-missed = تماس از دست رفته
call-hung-up = تماس را قطع کرد
call-lost = ارتباط قطع شد

## Settings

settings-title = تنظیمات
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = عمومی
settings-tab-sound = صدا
settings-tab-network = شبکه
settings-tab-internet = اینترنت
settings-tab-appearance = ظاهر
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (نسخهٔ توسعه، { $build })
settings-avb-interface = رابط AVB
settings-avb-off = خاموش
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (فقط فهرست: بدون ساعت PTP)
settings-avb-off-mac = { $interface } (فقط فهرست: AVB خاموش است)
settings-avb-calls = تماس‌های تصویری
settings-avb-calls-note = با رایانه‌های دیگر این شبکه که تماس در foon برایشان روشن است تماس بگیرید و تماس‌هایشان را بپذیرید. وقتی تماسی زنگ می‌خورد foon باز می‌شود. تماس‌ها دوربین و صدای هر دو طرف را می‌برند. بدون هدفون، ممکن است طرف مقابل صدای خودش را بشنود.
settings-avb-calls-note-mac = با رایانه‌های دیگر این شبکه که تماس در foon برایشان روشن است تماس بگیرید و تماس‌هایشان را بپذیرید. تا وقتی تماس‌ها روشن است، foon هنگام ورود به سیستم شروع می‌شود و بدون پنجره باز می‌ماند تا وقتی تماسی می‌آید زنگ بزند. تماس‌ها دوربین و صدای هر دو طرف را می‌برند. بدون هدفون، ممکن است طرف مقابل صدای خودش را بشنود.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } سکوت می‌فرستد: { $error }
settings-avb-audio-error-input = { $stream } هیچ جا پخش نمی‌شود: { $error }
settings-avb-call-name = نام در تماس‌ها
settings-avb-call-name-note = نامی که رایانه‌های دیگر این یکی را با آن می‌بینند. اگر خالی بماند، نام همین رایانه است، { $name }.
settings-call-name-note-phone = نامی که دیگران در تماس‌ها از شما می‌بینند. اگر خالی بماند، نام همین تلفن است، { $name }.
avb-could-not-start = استفاده از { $interface } ممکن نشد: { $error }
avb-not-installed = در دسترس نیست. برای تماس با رایانه‌های این شبکه، { $packages } را از foon.run نصب کنید.

## foon's own

app-name = foon
usage-help =
    کاربرد: foon [گزینه]

    تماس تصویری با رایانه‌های دیگر این شبکهٔ AVB. تماس‌ها foon در حال اجرا را
    به زنگ درمی‌آورند و اگر foon در حال اجرا نباشد، اجرا می‌شود.

    گزینه‌ها:
      -h, --help        نمایش این راهنما
      -V, --version     نمایش نسخه
          --interfaces  نمایش رابط‌های سیمی و اینکه foon می‌تواند
                        روی آن‌ها تماس بپذیرد یا نه
settings-call-interface-note = درگاه سیمی‌ای که foon رایانه‌های دیگر را روی آن پیدا می‌کند. تماس‌ها به درگاهی با ساعت سخت‌افزاری PTP نیاز دارند، مانند ساعت Intel I210.
settings-call-interface-note-mac = درگاه سیمی‌ای که foon رایانه‌های دیگر را روی آن پیدا می‌کند. تماس‌ها از راه موجودیت AVB خود این Mac برقرار می‌شوند و برای آن باید AVB برای این درگاه در Network Device Browser برنامهٔ Audio MIDI Setup روشن باشد.
home-title = تماس‌ها
mirror-title = ببینید چطور دیده می‌شوید
mirror-none = هیچ دوربینی پیدا نشد.
mirror-error = دوربین باز نشد: { $error }
home-calls-off = تماس‌ها خاموش‌اند. آن‌ها را در تنظیمات روشن کنید تا با رایانه‌های دیگر اینجا تماس بگیرید و تماس‌هایشان را بپذیرید.
home-no-interface = درگاه سیمی‌ای را که رایانه‌های دیگر روی آن هستند در تنظیمات انتخاب کنید.
settings-tray = نماد سینی سیستم
settings-tray-note = foon پس از بسته شدن پنجره‌اش در سینی سیستم می‌ماند، پس تماس‌ها همچنان زنگ می‌خورند. منوی آن foon را باز می‌کند و با رایانه‌های دیگر تماس می‌گیرد.
settings-tray-mac = مورد نوار منو
settings-tray-note-mac = foon پس از بسته شدن پنجره‌اش در نوار منو می‌ماند، پس تماس‌ها همچنان زنگ می‌خورند. منوی آن foon را باز می‌کند و با رایانه‌های دیگر تماس می‌گیرد.
settings-update-held = به‌روزرسانی تا پایان تماس صبر می‌کند.
tray-open = باز کردن foon
tray-call = تماس با { $name }
tray-quit = خروج از foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = دربارهٔ foon
menu-settings = تنظیمات…
menu-services = خدمات
menu-hide = پنهان کردن foon
menu-hide-others = پنهان کردن بقیه
menu-show-all = نمایش همه
menu-edit = ویرایش
menu-cut = بریدن
menu-copy = کپی
menu-paste = چسباندن
menu-select-all = انتخاب همه
menu-window = پنجره
menu-minimize = کمینه کردن
menu-zoom = بزرگ/کوچک کردن
menu-front = آوردن همه به جلو
settings-camera = دوربین
settings-camera-note = دوربینی که تماس‌ها می‌فرستند. avb-endpointd آن را از موجودیت AVB این رایانه می‌فرستد.
settings-camera-none = avb-endpointd هیچ دوربینی روی این درگاه فهرست نمی‌کند، پس تماس‌ها تصویری نمی‌فرستند.
settings-camera-note-mac = دوربینی که تماس‌ها می‌فرستند، و foon تصویرش را کدگذاری می‌کند و از موجودیت AVB خود این Mac می‌فرستد.
settings-camera-none-mac = هیچ دوربینی پیدا نشد، پس تماس‌ها تصویری نمی‌فرستند.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = در این شبکه
home-internet-section = از راه اینترنت
home-link-field = یک پیوند تماس جای‌گذاری کنید
home-link-unreadable = این یک پیوند تماس foon نیست.
home-links-note = یک پیوند تماس بسازید و آن را برای هر کسی که می‌خواهید با شما تماس بگیرد بفرستید. هر کسی که آن را داشته باشد می‌تواند تا وقتی پیوند به پایان برسد یا آن را پس بگیرید با این رایانه تماس بگیرد.
home-links-note-phone = یک پیوند تماس بسازید و آن را برای هر کسی که می‌خواهید با شما تماس بگیرد بفرستید. هر کسی که آن را داشته باشد می‌تواند تا وقتی پیوند به پایان برسد یا آن را پس بگیرید با شما تماس بگیرد.
home-link-make = ساختن پیوند
home-link-lasting-hour = برای یک ساعت
home-link-lasting-day = برای یک روز
home-link-lasting-week = برای یک هفته
home-link-lasting-always = تا پس گرفتن
home-link-copy = کپی پیوند
home-link-copied = کپی شد
home-link-withdraw = پس گرفتن پیوند
home-link-previews = دیدن و شنیدن تماس‌گیرنده پیش از پاسخ
home-computer-previews = دیدن و شنیدن تماس‌گیرنده پیش از پاسخ
home-link-ends-minutes = { $count ->
    [1] یک دقیقهٔ دیگر پایان می‌یابد
   *[other] { $count } دقیقهٔ دیگر پایان می‌یابد
}
home-link-ends-hours = { $count ->
    [1] یک ساعت دیگر پایان می‌یابد
   *[other] { $count } ساعت دیگر پایان می‌یابد
}
home-link-ends-days = { $count ->
    [1] یک روز دیگر پایان می‌یابد
   *[other] { $count } روز دیگر پایان می‌یابد
}
home-mailbox-connecting = در حال اتصال به سرویس تماس…
home-mailbox-down = دسترسی به سرویس تماس ممکن نیست، پس پیوندهای شما نمی‌توانند اینجا زنگ بزنند. در حال تلاش دوباره…
home-too-many-links = به بیشترین تعداد پیوندی که می‌توانید بسازید رسیده‌اید. اول یکی را پس بگیرید.
# $error is the system's own words, often in English.
internet-could-not-start = شروع تماس‌های اینترنتی ممکن نشد: { $error }
call-camera-none = هیچ دوربینی پیدا نشد، پس این تماس تصویری نمی‌فرستد.
call-camera-error = تصویر دوربین شما به تماس نمی‌رسد: { $error }
settings-internet-calls = تماس‌های اینترنتی
settings-internet-calls-note = با پیوندهای تماس، از راه اینترنت و با سرویس تماس foon، تماس بگیرید و تماس بپذیرید.
settings-ring-while-closed = زنگ خوردن وقتی foon بسته است
settings-ring-while-closed-note = وقتی کسی تماس می‌گیرد، سرویس اعلان Google تلفن شما را بیدار می‌کند. به آن گفته نمی‌شود چه کسی یا با کدام پیوند تماس می‌گیرد.
settings-ring-while-closed-note-apple = وقتی کسی تماس می‌گیرد، سرویس اعلان Apple تلفن شما را بیدار می‌کند. به آن گفته نمی‌شود چه کسی یا با کدام پیوند تماس می‌گیرد.
settings-ring-while-closed-note-computer = وقتی کسی تماس می‌گیرد، سرویس اعلان Google رایانه شما را بیدار می‌کند. به آن گفته نمی‌شود چه کسی یا با کدام پیوند تماس می‌گیرد.
settings-internet-camera = دوربین تماس‌های اینترنتی
settings-internet-camera-none = هیچ دوربینی پیدا نشد، پس تماس‌های اینترنتی تصویری نمی‌فرستند.
settings-quality = کیفیت تماس‌های اینترنتی
settings-quality-note = کیفیت پایین‌تر در هر دو جهت دادهٔ کمتری مصرف می‌کند. در تماس جاری، فقط آنچه شما می‌فرستید تغییر می‌کند.
settings-quality-full = وضوح کامل دوربین
settings-quality-medium = متوسط (تا 720p)
settings-quality-saver = صرفه‌جویی در داده
settings-internet-microphone = میکروفون تماس‌های اینترنتی
settings-internet-service = سرویس تماس
settings-internet-service-note = سرویسی که پیوندهای تماس شما از راه آن زنگ می‌زنند، سرویس خود foon یا سرویسی که خودتان اجرا می‌کنید. تماس‌ها فقط میان رایانه‌هایی زنگ می‌خورند که سرویس یکسانی را مشخص کرده باشند.
settings-microphone-default = پیش‌فرض سیستم
settings-ring-tone = آهنگ زنگ
# The ring tones' names.
settings-ring-tone-chime = زنگوله
settings-ring-tone-bell = زنگ
settings-ring-tone-marimba = ماریمبا
settings-ring-tone-beeps = بیپ
settings-ring-tone-soft = ملایم
settings-ring-play = پخش آهنگ زنگ
settings-ring-volume = بلندی صدای زنگ
settings-ring-volume-note = تماس‌ها چقدر بلند زنگ بخورند.
settings-speaker = بلندگو
settings-speaker-note = جایی که تماس‌ها زنگ می‌خورند و جایی که در تماس‌های اینترنتی صدای طرف مقابل را می‌شنوید.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = وقتی این رایانه کدگذار سخت‌افزاری ویدیو ندارد، تصویر دوربین شما را کدگذاری می‌کند. foon وقتی آن را روشن کنید، آن را از Cisco بارگیری می‌کند.
settings-openh264-downloading = در حال بارگیری OpenH264 از Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = بارگیری OpenH264 ممکن نشد: { $error }
settings-appearance = ظاهر
settings-appearance-system = پیروی از سیستم
settings-appearance-light = روشن
settings-appearance-dark = تیره
settings-colors = رنگ‌ها
settings-system-accent = استفاده از رنگ تأکیدی سیستم
settings-omarchy-note = رنگ‌ها از رنگ تأکیدی پوستهٔ «{ $theme }» ساخته می‌شوند.
settings-system-accent-note = رنگ‌ها از رنگ تأکیدی سیستم ساخته می‌شوند.
settings-system-accent-none = سیستم رنگ تأکیدی ندارد، پس foon از رنگ انتخاب‌شده در پایین استفاده می‌کند.
settings-accent-chosen-note = رنگ‌ها از رنگ انتخاب‌شده در پایین ساخته می‌شوند.
settings-controls = کنترل‌ها
settings-overlay = کنترل‌های شناور
settings-overlay-note = دکمه‌های تماس روی تصویر شناور می‌شوند و وقتی نشانگر بی‌حرکت بماند یا بیرون از پنجره باشد، کنار می‌روند. اگر خاموش باشد، در نواری پایین پنجره می‌مانند.
settings-overlay-delay = پنهان شدن پس از
settings-overlay-delay-note = مدتی که نشانگر باید روی تماس بی‌حرکت بماند تا دکمه‌هایش کنار بروند.
settings-seconds = { $seconds } ثانیه
settings-transparency = شفافیت
settings-transparency-note = چه مقدار از تصویر از پشت کنترل‌های شناور دیده شود.
settings-percent = { $percent }%
settings-corner-radius = شعاع گوشه‌ها
settings-corner-radius-note = برای پنجره‌های گفتگو و کنترل‌های شناور.
settings-pixels = { $pixels } پیکسل
settings-animations = پویانمایی‌ها
settings-animations-note = نوارها و پنل‌های لغزان، پنجره‌های گفتگوی بازشونده و دکمه‌های فنری.
settings-animations-reduced = وقتی سیستم کاهش حرکت را درخواست کند، خاموش است.
