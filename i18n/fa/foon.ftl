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
call-in-call = در تماس
call-accept = پذیرفتن
call-decline = رد کردن
call-hang-up = قطع تماس
call-camera = دوربین
call-camera-off = دوربین خاموش است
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
avb-could-not-start = استفاده از { $interface } ممکن نشد: { $error }

## foon's own

app-name = foon
