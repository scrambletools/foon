# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Bahasa Indonesia

## Common

common-cancel = Batal
common-close = Tutup
common-more = Lainnya
overlay-keep-shown = Tambatkan kontrol
overlay-auto-hide = Kontrol melayang di atas gambar

## Calls

action-call = Panggil
action-mute = Bisukan
action-unmute = Bunyikan
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Tidak ada komputer di sini yang menerima panggilan
call-calling = Memanggil…
call-ringing = Berdering…
call-incoming = Memanggil Anda
call-incoming-soon = Ada panggilan masuk…
call-in-call = Dalam panggilan
call-accept = Terima
call-decline = Tolak
call-hang-up = Tutup
call-camera = Kamera
call-camera-off = Kamera mati
call-preview-switch = Izinkan mereka melihat dan mendengar saya saat berdering
call-previewing = Mereka dapat melihat dan mendengar Anda
call-preview-incoming = Mereka tidak dapat melihat atau mendengar Anda sampai Anda menerima
call-interrupted = Sambungan tersendat…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Suara mikrofon Anda tidak sampai ke panggilan: { $error }
call-speakers-error = Suara panggilan tidak sampai ke speaker Anda: { $error }
call-microphone-silent = Mikrofon Anda senyap. Pastikan mikrofon menyala dan volumenya dinaikkan.
avb-pipewire-alsa = Pasang pipewire-alsa agar stream AVB dapat memakai mikrofon dan speaker server suara.
call-ended = Panggilan berakhir
call-declined = Ditolak
call-busy = Sibuk, coba lagi nanti
call-no-answer = Tidak ada jawaban
call-unreachable = Tidak dapat dihubungi
call-unavailable = Tidak menerima panggilan
call-missed = Panggilan tak terjawab
call-hung-up = Menutup panggilan
call-lost = Sambungan terputus

## Settings

settings-title = Pengaturan
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Umum
settings-tab-sound = Suara
settings-tab-network = Jaringan
settings-tab-internet = Internet
settings-tab-appearance = Tampilan
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (versi pengembangan, { $build })
settings-avb-interface = Antarmuka AVB
settings-avb-off = Mati
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (hanya daftar: tanpa clock PTP)
settings-avb-off-mac = { $interface } (hanya daftar: AVB mati)
settings-avb-calls = Panggilan video
settings-avb-calls-note = Panggil komputer lain di jaringan ini yang mengaktifkan panggilan di foon, dan terima panggilan mereka. foon terbuka saat ada panggilan berdering. Panggilan membawa kamera dan suara dari kedua sisi. Tanpa headphone, sisi lain mungkin mendengar suaranya sendiri.
settings-avb-calls-note-mac = Panggil komputer lain di jaringan ini yang mengaktifkan panggilan di foon, dan terima panggilan mereka. Selama panggilan aktif, foon mulai saat login dan tetap terbuka tanpa jendela, sehingga berdering saat ada panggilan. Panggilan membawa kamera dan suara dari kedua sisi. Tanpa headphone, sisi lain mungkin mendengar suaranya sendiri.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } mengirim keheningan: { $error }
settings-avb-audio-error-input = { $stream } tidak diputar di mana pun: { $error }
settings-avb-call-name = Nama dalam panggilan
settings-avb-call-name-note = Nama yang dilihat komputer lain untuk komputer ini. Jika kosong, ini nama komputer ini, { $name }.
settings-call-name-note-phone = Nama yang dilihat orang lain dalam panggilan. Jika kosong, ini nama ponsel ini, { $name }.
avb-could-not-start = Tidak dapat memakai { $interface }: { $error }
avb-not-installed = Tidak tersedia. Untuk memanggil komputer di jaringan ini, instal { $packages } dari foon.run.

## foon's own

app-name = foon
usage-help =
    Penggunaan: foon [OPSI]

    Panggilan video dengan komputer lain di jaringan AVB ini. Panggilan
    berdering di foon yang sedang berjalan, yang akan dijalankan bila perlu.

    Opsi:
      -h, --help        Tampilkan bantuan ini
      -V, --version     Tampilkan versi
          --interfaces  Tampilkan antarmuka kabel, dan apakah foon dapat
                        menerima panggilan melaluinya
settings-call-interface-note = Port kabel tempat foon menemukan komputer lain. Panggilan memerlukan port dengan clock perangkat keras PTP, seperti milik Intel I210.
settings-call-interface-note-mac = Port kabel tempat foon menemukan komputer lain. Panggilan berjalan melalui entitas AVB milik Mac ini sendiri, yang memerlukan AVB diaktifkan untuk port itu di Browser Perangkat Jaringan pada Pengaturan MIDI Audio.
home-title = Panggilan
mirror-title = Periksa penampilan Anda
mirror-none = Tidak ada kamera yang ditemukan.
mirror-error = Tidak dapat membuka kamera: { $error }
home-calls-off = Panggilan nonaktif. Aktifkan di Pengaturan untuk memanggil komputer lain di sini dan menerima panggilan mereka.
home-no-interface = Di Pengaturan, pilih port kabel tempat komputer lain berada.
settings-tray = Ikon baki
settings-tray-note = foon tetap ada di baki saat jendelanya ditutup, sehingga panggilan tetap berdering. Menunya membuka foon dan memanggil komputer lain.
settings-tray-mac = Item bilah menu
settings-tray-note-mac = foon tetap ada di bilah menu saat jendelanya ditutup, sehingga panggilan tetap berdering. Menunya membuka foon dan memanggil komputer lain.
settings-update-held = Pembaruan menunggu hingga panggilan selesai.
tray-open = Buka foon
tray-call = Panggil { $name }
tray-quit = Keluar dari foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Tentang foon
menu-settings = Pengaturan…
menu-services = Layanan
menu-hide = Sembunyikan foon
menu-hide-others = Sembunyikan Lainnya
menu-show-all = Tampilkan Semua
menu-edit = Edit
menu-cut = Potong
menu-copy = Salin
menu-paste = Tempel
menu-select-all = Pilih Semua
menu-window = Jendela
menu-minimize = Minimalkan
menu-zoom = Maksimalkan
menu-front = Bawa Semua ke Depan
settings-camera = Kamera
settings-camera-note = Kamera yang dikirim panggilan. avb-endpointd mengirimnya dari entitas AVB komputer ini.
settings-camera-none = avb-endpointd tidak mencantumkan kamera di port ini, sehingga panggilan tidak mengirim gambar.
settings-camera-note-mac = Kamera yang dikirim panggilan, yang dikodekan dan dikirim foon dari entitas AVB milik Mac ini sendiri.
settings-camera-none-mac = Tidak ada kamera yang ditemukan, sehingga panggilan tidak mengirim gambar.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Di jaringan ini
home-internet-section = Melalui internet
home-link-field = Tempelkan tautan panggilan
home-link-unreadable = Itu bukan tautan panggilan foon.
home-links-note = Buat tautan panggilan dan kirimkan kepada siapa pun yang panggilannya ingin Anda terima. Siapa pun yang memilikinya dapat memanggil komputer ini sampai tautan itu berakhir atau Anda mencabutnya.
home-links-note-phone = Buat tautan panggilan dan kirimkan kepada siapa pun yang panggilannya ingin Anda terima. Siapa pun yang memilikinya dapat memanggil Anda sampai tautan itu berakhir atau Anda mencabutnya.
home-link-make = Buat tautan
home-link-lasting-hour = Selama satu jam
home-link-lasting-day = Selama satu hari
home-link-lasting-week = Selama satu minggu
home-link-lasting-always = Sampai dicabut
home-link-copy = Salin tautan
home-link-copied = Disalin
home-link-withdraw = Cabut tautan
home-link-previews = Lihat dan dengar penelepon sebelum menjawab
home-computer-previews = Lihat dan dengar penelepon sebelum menjawab
home-link-ends-minutes = { $count ->
   *[other] Berakhir dalam { $count } menit
}
home-link-ends-hours = { $count ->
   *[other] Berakhir dalam { $count } jam
}
home-link-ends-days = { $count ->
   *[other] Berakhir dalam { $count } hari
}
home-mailbox-connecting = Menghubungkan ke layanan panggilan…
home-mailbox-down = Tidak dapat menjangkau layanan panggilan, sehingga tautan Anda tidak dapat berdering di sini. Mencoba lagi…
home-too-many-links = Anda sudah memiliki tautan sebanyak yang dapat Anda buat. Cabut salah satunya terlebih dahulu.
# $error is the system's own words, often in English.
internet-could-not-start = Panggilan internet tidak dapat dimulai: { $error }
call-camera-none = Tidak ada kamera yang ditemukan, sehingga panggilan tidak mengirim gambar.
call-camera-error = Gambar kamera Anda tidak sampai ke panggilan: { $error }
settings-internet-calls = Panggilan internet
settings-internet-calls-note = Panggil dan terima panggilan dengan tautan panggilan, melalui internet, lewat layanan panggilan foon.
settings-ring-while-closed = Berdering saat foon ditutup
settings-ring-while-closed-note = Layanan push Google membangunkan ponsel Anda saat ada yang memanggil. Layanan itu tidak diberi tahu siapa yang memanggil atau dengan tautan mana.
settings-ring-while-closed-note-apple = Layanan push Apple membangunkan ponsel Anda saat ada yang memanggil. Layanan itu tidak diberi tahu siapa yang memanggil atau dengan tautan mana.
settings-ring-while-closed-note-computer = Layanan push Google membangunkan komputer Anda saat ada yang memanggil. Layanan itu tidak diberi tahu siapa yang memanggil atau dengan tautan mana.
settings-internet-camera = Kamera untuk panggilan internet
settings-internet-camera-none = Tidak ada kamera yang ditemukan, sehingga panggilan internet tidak mengirim gambar.
settings-quality = Kualitas panggilan internet
settings-quality-note = Kualitas lebih rendah memakai lebih sedikit data di kedua arah. Dalam panggilan yang sedang berlangsung, hanya yang Anda kirim yang berubah.
settings-quality-full = Resolusi penuh kamera
settings-quality-medium = Sedang (hingga 720p)
settings-quality-saver = Hemat data
settings-internet-microphone = Mikrofon untuk panggilan internet
settings-internet-service = Layanan panggilan
settings-internet-service-note = Layanan yang dilalui tautan panggilan Anda saat berdering, milik foon sendiri atau yang Anda jalankan. Panggilan hanya berdering di antara komputer yang menentukan layanan yang sama.
settings-microphone-default = Bawaan sistem
settings-ring-tone = Nada dering
# The ring tones' names.
settings-ring-tone-chime = Denting
settings-ring-tone-bell = Bel
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bip
settings-ring-tone-soft = Lembut
settings-ring-play = Putar nada dering
settings-ring-volume = Volume dering
settings-ring-volume-note = Seberapa keras panggilan berdering.
settings-speaker = Speaker
settings-speaker-note = Tempat panggilan berdering dan tempat Anda mendengar lawan bicara dalam panggilan internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Mengodekan gambar kamera Anda saat komputer ini tidak memiliki enkoder video perangkat keras. foon mengunduhnya dari Cisco saat Anda mengaktifkannya.
settings-openh264-downloading = Mengunduh OpenH264 dari Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Tidak dapat mengunduh OpenH264: { $error }
settings-appearance = Tampilan
settings-appearance-system = Ikuti sistem
settings-appearance-light = Terang
settings-appearance-dark = Gelap
settings-colors = Warna
settings-system-accent = Gunakan warna aksen sistem
settings-omarchy-note = Warna dibuat dari aksen “{ $theme }”.
settings-system-accent-note = Warna dibuat dari warna aksen sistem.
settings-system-accent-none = Sistem tidak memiliki warna aksen, sehingga foon memakai warna yang dipilih di bawah.
settings-accent-chosen-note = Warna dibuat dari warna yang dipilih di bawah.
settings-controls = Kontrol
settings-overlay = Kontrol melayang
settings-overlay-note = Tombol panggilan melayang di atas gambar, lalu bergeser menyingkir saat penunjuk diam atau berada di luar jendela. Jika dimatikan, tombol tetap berada di bilah bagian bawah.
settings-overlay-delay = Sembunyikan setelah
settings-overlay-delay-note = Berapa lama penunjuk diam di atas panggilan sebelum tombolnya bergeser menyingkir.
settings-seconds = { $seconds } dtk
settings-transparency = Transparansi
settings-transparency-note = Seberapa banyak gambar yang terlihat menembus kontrol melayang.
settings-percent = { $percent }%
settings-corner-radius = Radius sudut
settings-corner-radius-note = Untuk dialog dan kontrol melayang.
settings-pixels = { $pixels } px
settings-animations = Animasi
settings-animations-note = Bilah dan panel yang bergeser, dialog yang membesar, dan tombol yang memantul.
settings-animations-reduced = Nonaktif selama sistem meminta gerakan dikurangi.
