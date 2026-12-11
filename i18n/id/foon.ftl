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
call-in-call = Dalam panggilan
call-accept = Terima
call-decline = Tolak
call-hang-up = Tutup
call-camera = Kamera
call-camera-off = Kamera mati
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
avb-could-not-start = Tidak dapat memakai { $interface }: { $error }

## foon's own

app-name = foon
