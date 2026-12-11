# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Tiếng Việt

## Common

common-cancel = Hủy
common-close = Đóng
common-more = Thêm
overlay-keep-shown = Giữ cố định các nút điều khiển
overlay-auto-hide = Cho các nút điều khiển nổi trên hình

## Calls

action-call = Gọi
action-mute = Tắt tiếng
action-unmute = Bật tiếng
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Không máy tính nào ở đây nhận cuộc gọi
call-calling = Đang gọi…
call-ringing = Đang đổ chuông…
call-incoming = Đang gọi bạn
call-in-call = Đang trong cuộc gọi
call-accept = Nhận
call-decline = Từ chối
call-hang-up = Gác máy
call-camera = Camera
call-camera-off = Camera đang tắt
call-interrupted = Kết nối bị gián đoạn…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Âm thanh micro của bạn không đến được cuộc gọi: { $error }
call-speakers-error = Âm thanh cuộc gọi không đến được loa của bạn: { $error }
call-microphone-silent = Micrô của bạn đang im lặng. Hãy kiểm tra xem micrô đã bật và được tăng âm lượng chưa.
avb-pipewire-alsa = Hãy cài pipewire-alsa để các luồng AVB có thể dùng micro và loa của máy chủ âm thanh.
call-ended = Cuộc gọi đã kết thúc
call-declined = Đã từ chối
call-busy = Máy bận, hãy thử lại sau
call-no-answer = Không trả lời
call-unreachable = Không liên lạc được
call-unavailable = Không nhận cuộc gọi
call-missed = Cuộc gọi nhỡ
call-hung-up = Đã gác máy
call-lost = Mất kết nối

## Settings

settings-title = Cài đặt
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (bản phát triển, { $build })
settings-avb-interface = Giao diện AVB
settings-avb-off = Tắt
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (chỉ liệt kê: không có đồng hồ PTP)
settings-avb-off-mac = { $interface } (chỉ liệt kê: AVB đang tắt)
settings-avb-calls = Gọi video
settings-avb-calls-note = Gọi các máy tính khác trong mạng này đã bật cuộc gọi trong foon, và nhận cuộc gọi của chúng. foon mở ra khi có cuộc gọi đổ chuông. Cuộc gọi truyền camera và âm thanh của mỗi bên. Không dùng tai nghe, bên kia có thể nghe thấy chính mình.
settings-avb-calls-note-mac = Gọi các máy tính khác trong mạng này đã bật cuộc gọi trong foon, và nhận cuộc gọi của chúng. Khi cuộc gọi đang bật, foon khởi động lúc đăng nhập và vẫn mở mà không có cửa sổ, để đổ chuông khi có cuộc gọi đến. Cuộc gọi truyền camera và âm thanh của mỗi bên. Không dùng tai nghe, bên kia có thể nghe thấy chính mình.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } đang gửi khoảng lặng: { $error }
settings-avb-audio-error-input = { $stream } không phát ở đâu cả: { $error }
settings-avb-call-name = Tên trong cuộc gọi
settings-avb-call-name-note = Tên mà các máy tính khác thấy máy này. Để trống thì là tên của máy tính này, { $name }.
avb-could-not-start = Không thể dùng { $interface }: { $error }

## foon's own

app-name = foon
