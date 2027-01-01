# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Bahasa Melayu

## Common

common-cancel = Batal
common-close = Tutup
common-more = Lagi
overlay-keep-shown = Kekalkan kawalan di tempatnya
overlay-auto-hide = Kawalan terapung di atas gambar

## Calls

action-call = Panggil
action-mute = Senyapkan
action-unmute = Nyahsenyap
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Tiada komputer di sini yang menerima panggilan
call-calling = Memanggil…
call-ringing = Berdering…
call-incoming = Memanggil anda
call-incoming-soon = Ada panggilan masuk…
call-in-call = Dalam panggilan
call-accept = Terima
call-decline = Tolak
call-hang-up = Letak
call-camera = Kamera
call-camera-off = Kamera dimatikan
call-preview-switch = Benarkan mereka melihat dan mendengar saya semasa berdering
call-previewing = Mereka boleh melihat dan mendengar anda
call-preview-incoming = Mereka tidak dapat melihat atau mendengar anda sehingga anda menerima
call-interrupted = Sambungan tergendala…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Suara mikrofon anda tidak sampai ke panggilan: { $error }
call-speakers-error = Suara panggilan tidak sampai ke pembesar suara anda: { $error }
call-microphone-silent = Mikrofon anda senyap. Pastikan ia dihidupkan dan kelantangannya dinaikkan.
avb-pipewire-alsa = Pasang pipewire-alsa supaya strim AVB boleh menggunakan mikrofon dan pembesar suara pelayan bunyi.
call-ended = Panggilan tamat
call-declined = Ditolak
call-busy = Sibuk, cuba lagi kemudian
call-no-answer = Tiada jawapan
call-unreachable = Tidak dapat dihubungi
call-unavailable = Tidak menerima panggilan
call-missed = Panggilan terlepas
call-hung-up = Meletakkan panggilan
call-lost = Sambungan terputus

## Settings

settings-title = Tetapan
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Umum
settings-tab-sound = Bunyi
settings-tab-network = Rangkaian
settings-tab-internet = Internet
settings-tab-appearance = Penampilan
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (binaan pembangunan, { $build })
settings-avb-interface = Antara muka AVB
settings-avb-off = Mati
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (senarai sahaja: tiada jam PTP)
settings-avb-off-mac = { $interface } (senarai sahaja: AVB dimatikan)
settings-avb-calls = Panggilan video
settings-avb-calls-note = Panggil komputer lain dalam rangkaian ini yang menghidupkan panggilan dalam foon, dan terima panggilan mereka. foon dibuka apabila panggilan berdering. Panggilan membawa kamera dan bunyi kedua-dua pihak. Tanpa fon kepala, pihak lain mungkin mendengar suaranya sendiri.
settings-avb-calls-note-mac = Panggil komputer lain dalam rangkaian ini yang menghidupkan panggilan dalam foon, dan terima panggilan mereka. Selagi panggilan dihidupkan, foon bermula semasa log masuk dan kekal terbuka tanpa tetingkap, jadi ia berdering apabila panggilan masuk. Panggilan membawa kamera dan bunyi kedua-dua pihak. Tanpa fon kepala, pihak lain mungkin mendengar suaranya sendiri.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } menghantar senyap: { $error }
settings-avb-audio-error-input = { $stream } tidak dimainkan di mana-mana: { $error }
settings-avb-call-name = Nama dalam panggilan
settings-avb-call-name-note = Nama yang dilihat oleh komputer lain bagi komputer ini. Jika kosong, ia ialah nama komputer ini, { $name }.
settings-call-name-note-phone = Nama yang dilihat oleh orang lain dalam panggilan. Jika kosong, ia ialah nama telefon ini, { $name }.
avb-could-not-start = Tidak dapat menggunakan { $interface }: { $error }
avb-not-installed = Tidak tersedia. Untuk memanggil komputer di rangkaian ini, pasang { $packages } dari foon.run.

## foon's own

app-name = foon
usage-help =
    Penggunaan: foon [PILIHAN]

    Panggilan video dengan komputer lain pada rangkaian AVB ini. Panggilan
    berdering pada foon yang sedang berjalan, yang akan dimulakan jika perlu.

    Pilihan:
      -h, --help        Tunjukkan bantuan ini
      -V, --version     Tunjukkan versi
          --interfaces  Tunjukkan antara muka berwayar, dan sama ada foon
                        boleh menerima panggilan padanya
settings-call-interface-note = Port berwayar tempat foon menemui komputer lain. Panggilan memerlukan port dengan jam perkakasan PTP, seperti jam Intel I210.
settings-call-interface-note-mac = Port berwayar tempat foon menemui komputer lain. Panggilan melalui entiti AVB milik Mac ini sendiri, yang memerlukan AVB dihidupkan untuk port itu dalam Pelayar Peranti Rangkaian pada Persediaan MIDI Audio.
home-title = Panggilan
mirror-title = Semak penampilan anda
mirror-none = Tiada kamera ditemui.
mirror-error = Tidak dapat membuka kamera: { $error }
home-calls-off = Panggilan dimatikan. Hidupkannya dalam Tetapan untuk memanggil komputer lain di sini dan menerima panggilan mereka.
home-no-interface = Dalam Tetapan, pilih port berwayar tempat komputer lain berada.
settings-tray = Ikon dulang
settings-tray-note = foon kekal dalam dulang apabila tetingkapnya ditutup, jadi panggilan masih berdering. Menunya membuka foon dan memanggil komputer lain.
settings-tray-mac = Item bar menu
settings-tray-note-mac = foon kekal dalam bar menu apabila tetingkapnya ditutup, jadi panggilan masih berdering. Menunya membuka foon dan memanggil komputer lain.
settings-update-held = Kemas kini akan menunggu sehingga panggilan tamat.
tray-open = Buka foon
tray-call = Panggil { $name }
tray-quit = Keluar foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Perihal foon
menu-settings = Tetapan…
menu-services = Perkhidmatan
menu-hide = Sembunyikan foon
menu-hide-others = Sembunyikan Yang Lain
menu-show-all = Tunjukkan Semua
menu-edit = Edit
menu-cut = Potong
menu-copy = Salin
menu-paste = Tampal
menu-select-all = Pilih Semua
menu-window = Tetingkap
menu-minimize = Minimumkan
menu-zoom = Zum
menu-front = Bawa Semua ke Hadapan
settings-camera = Kamera
settings-camera-note = Kamera yang dihantar oleh panggilan. avb-endpointd menghantarnya daripada entiti AVB komputer ini.
settings-camera-none = avb-endpointd tidak menyenaraikan sebarang kamera pada port ini, jadi panggilan tidak menghantar gambar.
settings-camera-note-mac = Kamera yang dihantar oleh panggilan, yang dikod dan dihantar oleh foon daripada entiti AVB milik Mac ini sendiri.
settings-camera-none-mac = Tiada kamera ditemui, jadi panggilan tidak menghantar gambar.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Pada rangkaian ini
home-internet-section = Melalui internet
home-link-field = Tampal pautan panggilan
home-link-unreadable = Itu bukan pautan panggilan foon.
home-links-note = Buat pautan panggilan dan hantarkannya kepada sesiapa yang panggilannya anda mahu terima. Sesiapa yang memilikinya boleh memanggil komputer ini sehingga pautan itu tamat atau anda menarik baliknya.
home-links-note-phone = Buat pautan panggilan dan hantarkannya kepada sesiapa yang panggilannya anda mahu terima. Sesiapa yang memilikinya boleh memanggil anda sehingga pautan itu tamat atau anda menarik baliknya.
home-link-make = Buat pautan
home-link-lasting-hour = Selama sejam
home-link-lasting-day = Selama sehari
home-link-lasting-week = Selama seminggu
home-link-lasting-always = Sehingga ditarik balik
home-link-copy = Salin pautan
home-link-copied = Disalin
home-link-withdraw = Tarik balik pautan
home-link-previews = Lihat dan dengar pemanggil sebelum menjawab
home-computer-previews = Lihat dan dengar pemanggil sebelum menjawab
home-link-ends-minutes = { $count ->
   *[other] Tamat dalam { $count } minit
}
home-link-ends-hours = { $count ->
   *[other] Tamat dalam { $count } jam
}
home-link-ends-days = { $count ->
   *[other] Tamat dalam { $count } hari
}
home-mailbox-connecting = Menyambung ke perkhidmatan panggilan…
home-mailbox-down = Tidak dapat mencapai perkhidmatan panggilan, jadi pautan anda tidak boleh berdering di sini. Mencuba lagi…
home-too-many-links = Anda sudah mempunyai seberapa banyak pautan yang boleh dibuat. Tarik balik satu dahulu.
# $error is the system's own words, often in English.
internet-could-not-start = Panggilan internet tidak dapat dimulakan: { $error }
call-camera-none = Tiada kamera ditemui, jadi panggilan tidak menghantar gambar.
call-camera-error = Gambar kamera anda tidak sampai ke panggilan: { $error }
settings-internet-calls = Panggilan internet
settings-internet-calls-note = Buat dan terima panggilan dengan pautan panggilan, melalui internet, menerusi perkhidmatan panggilan foon.
settings-ring-while-closed = Berdering semasa foon ditutup
settings-ring-while-closed-note = Perkhidmatan tolak Google membangunkan telefon anda apabila seseorang memanggil. Ia tidak diberitahu siapa yang memanggil atau dengan pautan mana.
settings-ring-while-closed-note-apple = Perkhidmatan tolak Apple membangunkan telefon anda apabila seseorang memanggil. Ia tidak diberitahu siapa yang memanggil atau dengan pautan mana.
settings-ring-while-closed-note-computer = Perkhidmatan tolak Google membangunkan komputer anda apabila seseorang memanggil. Ia tidak diberitahu siapa yang memanggil atau dengan pautan mana.
settings-internet-camera = Kamera untuk panggilan internet
settings-internet-camera-none = Tiada kamera ditemui, jadi panggilan internet tidak menghantar gambar.
settings-quality = Kualiti panggilan internet
settings-quality-note = Kualiti yang lebih rendah menggunakan kurang data pada kedua-dua arah. Dalam panggilan yang sedang berlangsung, hanya yang anda hantar berubah.
settings-quality-full = Resolusi penuh kamera
settings-quality-medium = Sederhana (hingga 720p)
settings-quality-saver = Jimat data
settings-internet-microphone = Mikrofon untuk panggilan internet
settings-internet-service = Perkhidmatan panggilan
settings-internet-service-note = Perkhidmatan yang dilalui oleh pautan panggilan anda untuk berdering, sama ada milik foon sendiri atau yang anda jalankan. Panggilan berdering hanya antara komputer yang menamakan perkhidmatan yang sama.
settings-microphone-default = Lalai sistem
settings-ring-tone = Nada dering
# The ring tones' names.
settings-ring-tone-chime = Denting
settings-ring-tone-bell = Loceng
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bip
settings-ring-tone-soft = Lembut
settings-ring-play = Mainkan nada dering
settings-ring-volume = Kelantangan dering
settings-ring-volume-note = Sekuat mana panggilan berdering.
settings-speaker = Pembesar suara
settings-speaker-note = Tempat panggilan berdering, dan tempat anda mendengar pihak lain dalam panggilan internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Mengekod gambar kamera anda apabila komputer ini tiada pengekod video perkakasan. foon memuat turunnya daripada Cisco apabila anda menghidupkannya.
settings-openh264-downloading = Memuat turun OpenH264 daripada Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Tidak dapat memuat turun OpenH264: { $error }
settings-appearance = Penampilan
settings-appearance-system = Ikut sistem
settings-appearance-light = Cerah
settings-appearance-dark = Gelap
settings-colors = Warna
settings-system-accent = Guna warna aksen sistem
settings-omarchy-note = Warna dibina daripada aksen “{ $theme }”.
settings-system-accent-note = Warna dibina daripada warna aksen sistem.
settings-system-accent-none = Sistem tiada warna aksen, jadi foon menggunakan warna yang dipilih di bawah.
settings-accent-chosen-note = Warna dibina daripada warna yang dipilih di bawah.
settings-controls = Kawalan
settings-overlay = Kawalan terapung
settings-overlay-note = Butang panggilan terapung di atas gambar, dan menggelongsor pergi apabila penuding diam atau berada di luar tetingkap. Jika dimatikan, butang kekal dalam bar di bahagian bawah.
settings-overlay-delay = Sembunyikan selepas
settings-overlay-delay-note = Berapa lama penuding diam di atas panggilan sebelum butangnya menggelongsor pergi.
settings-seconds = { $seconds } saat
settings-transparency = Kelutsinaran
settings-transparency-note = Sejauh mana gambar kelihatan menembusi kawalan terapung.
settings-percent = { $percent }%
settings-corner-radius = Jejari bucu
settings-corner-radius-note = Untuk dialog dan kawalan terapung.
settings-pixels = { $pixels } px
settings-animations = Animasi
settings-animations-note = Bar dan panel yang menggelongsor, dialog yang membesar dan butang yang melantun.
settings-animations-reduced = Dimatikan selagi sistem meminta pergerakan dikurangkan.
