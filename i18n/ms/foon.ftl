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
call-in-call = Dalam panggilan
call-accept = Terima
call-decline = Tolak
call-hang-up = Letak
call-camera = Kamera
call-camera-off = Kamera dimatikan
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
avb-could-not-start = Tidak dapat menggunakan { $interface }: { $error }

## foon's own

app-name = foon
