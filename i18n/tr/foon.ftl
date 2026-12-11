# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Türkçe

## Common

common-cancel = Vazgeç
common-close = Kapat
common-more = Diğer
overlay-keep-shown = Denetimleri sabit tut
overlay-auto-hide = Denetimleri görüntünün üzerinde yüzdür

## Calls

action-call = Ara
action-mute = Sesi Kapat
action-unmute = Sesi Aç
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Buradaki hiçbir bilgisayar arama kabul etmiyor
call-calling = Aranıyor…
call-ringing = Çalıyor…
call-incoming = Sizi arıyor
call-in-call = Görüşmede
call-accept = Kabul et
call-decline = Reddet
call-hang-up = Kapat
call-camera = Kamera
call-camera-off = Kamera kapalı
call-interrupted = Bağlantı kesintili…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Mikrofonunuzun sesi aramaya ulaşmıyor: { $error }
call-speakers-error = Aramanın sesi hoparlörlerinize ulaşmıyor: { $error }
call-microphone-silent = Mikrofonunuz sessiz. Açık olduğunu ve sesinin açıldığını kontrol edin.
avb-pipewire-alsa = AVB akışlarının ses sunucusunun mikrofonunu ve hoparlörlerini kullanabilmesi için pipewire-alsa’yı yükleyin.
call-ended = Arama bitti
call-declined = Reddedildi
call-busy = Meşgul, daha sonra yeniden deneyin
call-no-answer = Yanıt yok
call-unreachable = Ulaşılamadı
call-unavailable = Arama kabul etmiyor
call-missed = Cevapsız arama
call-hung-up = Kapattı
call-lost = Bağlantı koptu

## Settings

settings-title = Ayarlar
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (geliştirme sürümü, { $build })
settings-avb-interface = AVB arabirimi
settings-avb-off = Kapalı
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (yalnızca listeler: PTP saati yok)
settings-avb-off-mac = { $interface } (yalnızca listeler: AVB kapalı)
settings-avb-calls = Görüntülü aramalar
settings-avb-calls-note = Bu ağda foon’da aramaları açık olan diğer bilgisayarları arayın ve onların aramalarını kabul edin. Bir arama geldiğinde foon açılır. Aramalar iki tarafın kamerasını ve sesini taşır. Kulaklık olmadan karşı taraf kendi sesini duyabilir.
settings-avb-calls-note-mac = Bu ağda foon’da aramaları açık olan diğer bilgisayarları arayın ve onların aramalarını kabul edin. Aramalar açıkken foon oturum açılırken başlar ve penceresiz açık kalır, böylece bir arama geldiğinde çalar. Aramalar iki tarafın kamerasını ve sesini taşır. Kulaklık olmadan karşı taraf kendi sesini duyabilir.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } sessizlik gönderiyor: { $error }
settings-avb-audio-error-input = { $stream } hiçbir yerde çalınmıyor: { $error }
settings-avb-call-name = Aramalardaki ad
settings-avb-call-name-note = Diğer bilgisayarların bunu gördüğü ad. Boş bırakılırsa bu bilgisayarın adıdır, { $name }.
avb-could-not-start = { $interface } kullanılamadı: { $error }

## foon's own

app-name = foon
