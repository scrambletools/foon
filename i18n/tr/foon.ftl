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
call-incoming-soon = Bir arama geliyor…
call-in-call = Görüşmede
call-accept = Kabul et
call-decline = Reddet
call-hang-up = Kapat
call-camera = Kamera
call-camera-off = Kamera kapalı
call-preview-switch = Çalarken beni görmelerine ve duymalarına izin ver
call-previewing = Sizi görüyor ve duyuyorlar
call-preview-incoming = Kabul edene kadar sizi göremez ve duyamazlar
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Genel
settings-tab-sound = Ses
settings-tab-network = Ağ
settings-tab-internet = İnternet
settings-tab-appearance = Görünüm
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
settings-call-name-note-phone = Aramalarda başkalarının gördüğü ad. Boş bırakılırsa bu telefonun adıdır, { $name }.
avb-could-not-start = { $interface } kullanılamadı: { $error }
avb-not-installed = Kullanılamıyor. Bu ağdaki bilgisayarları aramak için foon.run adresinden { $packages } yükleyin.

## foon's own

app-name = foon
usage-help =
    Kullanım: foon [SEÇENEK]

    Bu AVB ağındaki diğer bilgisayarlarla görüntülü aramalar. Aramalar
    çalışan foon’u çaldırır; foon gerekirse başlatılır.

    Seçenekler:
      -h, --help        Bu yardımı göster
      -V, --version     Sürümü göster
          --interfaces  Kablolu arabirimleri ve foon’un bunlar üzerinden
                        arama kabul edip edemeyeceğini göster
settings-call-interface-note = foon’un diğer bilgisayarları bulduğu kablolu bağlantı noktası. Aramalar, Intel I210’daki gibi PTP donanım saati olan bir bağlantı noktası gerektirir.
settings-call-interface-note-mac = foon’un diğer bilgisayarları bulduğu kablolu bağlantı noktası. Aramalar bu Mac’in kendi AVB varlığı üzerinden gider; bunun için Ses/MIDI Ayarları’ndaki Ağ Aygıtı Tarayıcı’da bu bağlantı noktası için AVB’nin açık olması gerekir.
home-title = Aramalar
mirror-title = Nasıl göründüğünüze bakın
mirror-none = Kamera bulunamadı.
mirror-error = Kamera açılamadı: { $error }
home-calls-off = Aramalar kapalı. Buradaki diğer bilgisayarları aramak ve onların aramalarını kabul etmek için aramaları Ayarlar’da açın.
home-no-interface = Diğer bilgisayarların bağlı olduğu kablolu bağlantı noktasını Ayarlar’da seçin.
settings-tray = Tepsi simgesi
settings-tray-note = foon, penceresi kapandığında tepside kalır; böylece aramalar yine çalar. Menüsü foon’u açar ve diğer bilgisayarları arar.
settings-tray-mac = Menü çubuğu öğesi
settings-tray-note-mac = foon, penceresi kapandığında menü çubuğunda kalır; böylece aramalar yine çalar. Menüsü foon’u açar ve diğer bilgisayarları arar.
settings-update-held = Güncelleme, arama bitene kadar bekler.
tray-open = foon’u Aç
tray-call = Ara: { $name }
tray-quit = foon’dan Çık
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = foon Hakkında
menu-settings = Ayarlar…
menu-services = Hizmetler
menu-hide = foon’u Gizle
menu-hide-others = Diğerlerini Gizle
menu-show-all = Tümünü Göster
menu-edit = Düzen
menu-cut = Kes
menu-copy = Kopyala
menu-paste = Yapıştır
menu-select-all = Tümünü Seç
menu-window = Pencere
menu-minimize = Simge Durumuna Küçült
menu-zoom = Büyüt/Küçült
menu-front = Tümünü Öne Getir
settings-camera = Kamera
settings-camera-note = Aramaların gönderdiği kamera. avb-endpointd onu bu bilgisayarın AVB varlığından gönderir.
settings-camera-none = avb-endpointd bu bağlantı noktasında hiç kamera listelemiyor; bu yüzden aramalar görüntü göndermez.
settings-camera-note-mac = Aramaların gönderdiği kamera; foon onu kodlar ve bu Mac’in kendi AVB varlığından gönderir.
settings-camera-none-mac = Kamera bulunamadı; bu yüzden aramalar görüntü göndermez.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Bu ağda
home-internet-section = İnternet üzerinden
home-link-field = Bir arama bağlantısı yapıştırın
home-link-unreadable = Bu bir foon arama bağlantısı değil.
home-links-note = Bir arama bağlantısı oluşturun ve sizi aramasını istediğiniz kişiye gönderin. Bağlantıya sahip olan herkes, bağlantının süresi dolana ya da siz onu geri çekene kadar bu bilgisayarı arayabilir.
home-links-note-phone = Bir arama bağlantısı oluşturun ve sizi aramasını istediğiniz kişiye gönderin. Bağlantıya sahip olan herkes, bağlantının süresi dolana ya da siz onu geri çekene kadar sizi arayabilir.
home-link-make = Bağlantı oluştur
home-link-lasting-hour = Bir saatliğine
home-link-lasting-day = Bir günlüğüne
home-link-lasting-week = Bir haftalığına
home-link-lasting-always = Geri çekilene kadar
home-link-copy = Bağlantıyı kopyala
home-link-copied = Kopyalandı
home-link-withdraw = Bağlantıyı geri çek
home-link-previews = Cevaplamadan önce arayanı görün ve duyun
home-computer-previews = Cevaplamadan önce arayanı görün ve duyun
home-link-ends-minutes = { $count ->
    [one] Bir dakika içinde sona eriyor
   *[other] { $count } dakika içinde sona eriyor
}
home-link-ends-hours = { $count ->
    [one] Bir saat içinde sona eriyor
   *[other] { $count } saat içinde sona eriyor
}
home-link-ends-days = { $count ->
    [one] Bir gün içinde sona eriyor
   *[other] { $count } gün içinde sona eriyor
}
home-mailbox-connecting = Arama hizmetine bağlanılıyor…
home-mailbox-down = Arama hizmetine ulaşılamıyor; bu yüzden bağlantılarınız burada çalamaz. Yeniden deneniyor…
home-too-many-links = Oluşturabileceğiniz kadar bağlantınız var. Önce birini geri çekin.
# $error is the system's own words, often in English.
internet-could-not-start = İnternet aramaları başlatılamadı: { $error }
call-camera-none = Kamera bulunamadı; bu yüzden arama görüntü göndermiyor.
call-camera-error = Kameranızın görüntüsü aramaya ulaşmıyor: { $error }
settings-internet-calls = İnternet aramaları
settings-internet-calls-note = foon’un arama hizmeti aracılığıyla, internet üzerinden arama bağlantılarıyla arayın ve aramaları kabul edin.
settings-ring-while-closed = foon kapalıyken çal
settings-ring-while-closed-note = Biri aradığında Google’ın bildirim hizmeti telefonunuzu uyandırır. Kimin aradığı veya hangi bağlantıyla aradığı ona bildirilmez.
settings-ring-while-closed-note-apple = Biri aradığında Apple’ın bildirim hizmeti telefonunuzu uyandırır. Kimin aradığı veya hangi bağlantıyla aradığı ona bildirilmez.
settings-ring-while-closed-note-computer = Biri aradığında Google’ın bildirim hizmeti bilgisayarınızı uyandırır. Kimin aradığı veya hangi bağlantıyla aradığı ona bildirilmez.
settings-internet-camera = İnternet aramaları için kamera
settings-internet-camera-none = Kamera bulunamadı; bu yüzden internet aramaları görüntü göndermez.
settings-quality = İnternet aramalarının kalitesi
settings-quality-note = Düşük kalite her iki yönde de daha az veri kullanır. Süren bir aramada yalnızca sizin gönderdiğinizi değiştirir.
settings-quality-full = Kameranın tam çözünürlüğü
settings-quality-medium = Orta (en çok 720p)
settings-quality-saver = Veri tasarrufu
settings-internet-microphone = İnternet aramaları için mikrofon
settings-internet-service = Arama hizmeti
settings-internet-service-note = Arama bağlantılarınızın üzerinden çaldığı hizmet: foon’un kendi hizmeti ya da sizin çalıştırdığınız bir hizmet. Aramalar yalnızca aynı hizmeti belirten bilgisayarlar arasında çalar.
settings-microphone-default = Sistem varsayılanı
settings-ring-tone = Zil sesi
# The ring tones' names.
settings-ring-tone-chime = Çınlama
settings-ring-tone-bell = Zil
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bip
settings-ring-tone-soft = Yumuşak
settings-ring-play = Zil sesini çal
settings-ring-volume = Zil sesi düzeyi
settings-ring-volume-note = Aramaların ne kadar yüksek sesle çaldığı.
settings-speaker = Hoparlör
settings-speaker-note = Aramaların çaldığı ve internet aramalarında karşı tarafı duyduğunuz yer.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Bu bilgisayarda donanım video kodlayıcısı olmadığında kameranızın görüntülerini kodlar. Siz açtığınızda foon onu Cisco’dan indirir.
settings-openh264-downloading = OpenH264, Cisco’dan indiriliyor…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 indirilemedi: { $error }
settings-appearance = Görünüm
settings-appearance-system = Sisteme uy
settings-appearance-light = Açık
settings-appearance-dark = Koyu
settings-colors = Renkler
settings-system-accent = Sistem vurgu rengini kullan
settings-omarchy-note = Renkler “{ $theme }” temasının vurgu renginden oluşturulur.
settings-system-accent-note = Renkler sistemin vurgu renginden oluşturulur.
settings-system-accent-none = Sistemin vurgu rengi yok, bu yüzden foon aşağıda seçilen rengi kullanıyor.
settings-accent-chosen-note = Renkler aşağıda seçilen renkten oluşturulur.
settings-controls = Denetimler
settings-overlay = Yüzen denetimler
settings-overlay-note = Görüşmenin düğmeleri görüntünün üzerinde durur; işaretçi hareketsiz kaldığında ya da pencerenin dışındayken kayarak gizlenir. Kapalıyken alttaki bir çubukta kalır.
settings-overlay-delay = Gizleme süresi
settings-overlay-delay-note = Düğmeler kayarak gizlenmeden önce işaretçinin görüşmenin üzerinde ne kadar hareketsiz kalacağı.
settings-seconds = { $seconds } sn
settings-transparency = Saydamlık
settings-transparency-note = Yüzen denetimlerin arkasından görüntünün ne kadarının görüneceği.
settings-percent = %{ $percent }
settings-corner-radius = Köşe yarıçapı
settings-corner-radius-note = İletişim kutuları ve yüzen denetimler için.
settings-pixels = { $pixels } px
settings-animations = Animasyonlar
settings-animations-note = Kayan çubuklar ve paneller, büyüyen iletişim kutuları ve yaylanan düğmeler.
settings-animations-reduced = Sistem hareketin azaltılmasını istediğinde kapalıdır.
