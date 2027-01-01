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
call-incoming-soon = Có cuộc gọi đến…
call-in-call = Đang trong cuộc gọi
call-accept = Nhận
call-decline = Từ chối
call-hang-up = Gác máy
call-camera = Camera
call-camera-off = Camera đang tắt
call-preview-switch = Cho họ thấy và nghe tôi khi đang đổ chuông
call-previewing = Họ có thể thấy và nghe bạn
call-preview-incoming = Họ không thấy hay nghe được bạn cho đến khi bạn nhận cuộc gọi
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Chung
settings-tab-sound = Âm thanh
settings-tab-network = Mạng
settings-tab-internet = Internet
settings-tab-appearance = Giao diện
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
settings-call-name-note-phone = Tên mà người khác thấy trong cuộc gọi. Để trống thì là tên của điện thoại này, { $name }.
avb-could-not-start = Không thể dùng { $interface }: { $error }
avb-not-installed = Không khả dụng. Để gọi các máy tính trong mạng này, hãy cài đặt { $packages } từ foon.run.

## foon's own

app-name = foon
usage-help =
    Cách dùng: foon [TÙY CHỌN]

    Gọi video với các máy tính khác trong mạng AVB này. Cuộc gọi đổ chuông
    ở foon đang chạy, và foon sẽ khởi động nếu cần.

    Tùy chọn:
      -h, --help        Hiển thị trợ giúp này
      -V, --version     Hiển thị phiên bản
          --interfaces  Hiển thị các giao diện mạng có dây, và foon có thể
                        nhận cuộc gọi trên đó hay không
settings-call-interface-note = Cổng có dây mà foon dùng để tìm các máy tính khác. Cuộc gọi cần một cổng có đồng hồ phần cứng PTP, chẳng hạn của Intel I210.
settings-call-interface-note-mac = Cổng có dây mà foon dùng để tìm các máy tính khác. Cuộc gọi đi qua thực thể AVB riêng của máy Mac này, và cần bật AVB cho cổng này trong Trình duyệt Thiết bị Mạng của Thiết lập MIDI âm thanh.
home-title = Cuộc gọi
mirror-title = Xem bạn trông thế nào
mirror-none = Không tìm thấy camera.
mirror-error = Không mở được camera: { $error }
home-calls-off = Cuộc gọi đang tắt. Hãy bật trong Cài đặt để gọi các máy tính khác ở đây và nhận cuộc gọi của chúng.
home-no-interface = Hãy chọn trong Cài đặt cổng có dây mà các máy tính khác đang dùng.
settings-tray = Biểu tượng khay hệ thống
settings-tray-note = foon vẫn ở trong khay hệ thống khi cửa sổ đóng, nên cuộc gọi vẫn đổ chuông. Menu của nó mở foon và gọi các máy tính khác.
settings-tray-mac = Mục trên thanh menu
settings-tray-note-mac = foon vẫn ở trên thanh menu khi cửa sổ đóng, nên cuộc gọi vẫn đổ chuông. Menu của nó mở foon và gọi các máy tính khác.
settings-update-held = Bản cập nhật sẽ chờ đến khi cuộc gọi kết thúc.
tray-open = Mở foon
tray-call = Gọi { $name }
tray-quit = Thoát foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Giới thiệu về foon
menu-settings = Cài đặt…
menu-services = Dịch vụ
menu-hide = Ẩn foon
menu-hide-others = Ẩn các ứng dụng khác
menu-show-all = Hiển thị tất cả
menu-edit = Sửa
menu-cut = Cắt
menu-copy = Sao chép
menu-paste = Dán
menu-select-all = Chọn tất cả
menu-window = Cửa sổ
menu-minimize = Thu nhỏ cửa sổ
menu-zoom = Thu phóng
menu-front = Đưa tất cả ra trước
settings-camera = Camera
settings-camera-note = Camera mà cuộc gọi gửi đi. avb-endpointd gửi nó từ thực thể AVB của máy tính này.
settings-camera-none = avb-endpointd không liệt kê camera nào trên cổng này, nên cuộc gọi không gửi hình.
settings-camera-note-mac = Camera mà cuộc gọi gửi đi, được foon mã hóa và gửi từ thực thể AVB riêng của máy Mac này.
settings-camera-none-mac = Không tìm thấy camera, nên cuộc gọi không gửi hình.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Trong mạng này
home-internet-section = Qua Internet
home-link-field = Dán liên kết cuộc gọi
home-link-unreadable = Đó không phải là liên kết cuộc gọi foon.
home-links-note = Tạo một liên kết cuộc gọi và gửi cho người bạn muốn nhận cuộc gọi từ họ. Bất kỳ ai có liên kết đều có thể gọi máy tính này cho đến khi liên kết hết hạn hoặc bạn thu hồi nó.
home-links-note-phone = Tạo một liên kết cuộc gọi và gửi cho người bạn muốn nhận cuộc gọi từ họ. Bất kỳ ai có liên kết đều có thể gọi cho bạn cho đến khi liên kết hết hạn hoặc bạn thu hồi nó.
home-link-make = Tạo liên kết
home-link-lasting-hour = Trong một giờ
home-link-lasting-day = Trong một ngày
home-link-lasting-week = Trong một tuần
home-link-lasting-always = Đến khi thu hồi
home-link-copy = Sao chép liên kết
home-link-copied = Đã sao chép
home-link-withdraw = Thu hồi liên kết
home-link-previews = Xem và nghe người gọi trước khi trả lời
home-computer-previews = Xem và nghe người gọi trước khi trả lời
home-link-ends-minutes = { $count ->
   *[other] Hết hạn sau { $count } phút
}
home-link-ends-hours = { $count ->
   *[other] Hết hạn sau { $count } giờ
}
home-link-ends-days = { $count ->
   *[other] Hết hạn sau { $count } ngày
}
home-mailbox-connecting = Đang kết nối tới dịch vụ cuộc gọi…
home-mailbox-down = Không kết nối được tới dịch vụ cuộc gọi, nên các liên kết của bạn không thể đổ chuông ở đây. Đang thử lại…
home-too-many-links = Bạn đã có số liên kết tối đa có thể tạo. Hãy thu hồi một liên kết trước.
# $error is the system's own words, often in English.
internet-could-not-start = Không thể bắt đầu cuộc gọi qua Internet: { $error }
call-camera-none = Không tìm thấy camera, nên cuộc gọi không gửi hình.
call-camera-error = Hình từ camera của bạn không đến được cuộc gọi: { $error }
settings-internet-calls = Cuộc gọi qua Internet
settings-internet-calls-note = Gọi và nhận cuộc gọi bằng liên kết cuộc gọi, qua Internet, thông qua dịch vụ cuộc gọi của foon.
settings-ring-while-closed = Đổ chuông khi foon đã đóng
settings-ring-while-closed-note = Dịch vụ thông báo đẩy của Google đánh thức điện thoại của bạn khi có người gọi. Dịch vụ này không được biết ai gọi hay gọi bằng liên kết nào.
settings-ring-while-closed-note-apple = Dịch vụ thông báo đẩy của Apple đánh thức điện thoại của bạn khi có người gọi. Dịch vụ này không được biết ai gọi hay gọi bằng liên kết nào.
settings-ring-while-closed-note-computer = Dịch vụ thông báo đẩy của Google đánh thức máy tính của bạn khi có người gọi. Dịch vụ này không được biết ai gọi hay gọi bằng liên kết nào.
settings-internet-camera = Camera cho cuộc gọi qua Internet
settings-internet-camera-none = Không tìm thấy camera, nên cuộc gọi qua Internet không gửi hình.
settings-quality = Chất lượng cuộc gọi qua Internet
settings-quality-note = Chất lượng thấp hơn dùng ít dữ liệu hơn ở cả hai chiều. Trong cuộc gọi đang diễn ra, chỉ phần bạn gửi thay đổi.
settings-quality-full = Độ phân giải đầy đủ của camera
settings-quality-medium = Trung bình (tối đa 720p)
settings-quality-saver = Tiết kiệm dữ liệu
settings-internet-microphone = Micrô cho cuộc gọi qua Internet
settings-internet-service = Dịch vụ cuộc gọi
settings-internet-service-note = Dịch vụ mà các liên kết cuộc gọi của bạn đổ chuông qua đó, của chính foon hoặc do bạn tự chạy. Cuộc gọi chỉ đổ chuông giữa các máy tính chỉ định cùng một dịch vụ.
settings-microphone-default = Mặc định của hệ thống
settings-ring-tone = Nhạc chuông
# The ring tones' names.
settings-ring-tone-chime = Leng keng
settings-ring-tone-bell = Chuông
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Bíp
settings-ring-tone-soft = Êm dịu
settings-ring-play = Phát nhạc chuông
settings-ring-volume = Âm lượng chuông
settings-ring-volume-note = Độ to khi cuộc gọi đổ chuông.
settings-speaker = Loa
settings-speaker-note = Nơi cuộc gọi đổ chuông, và nơi bạn nghe thấy bên kia trong cuộc gọi qua Internet.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Mã hóa hình từ camera của bạn khi máy tính này không có bộ mã hóa video phần cứng. foon tải nó về từ Cisco khi bạn bật.
settings-openh264-downloading = Đang tải OpenH264 từ Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Không thể tải OpenH264: { $error }
settings-appearance = Giao diện
settings-appearance-system = Theo hệ thống
settings-appearance-light = Sáng
settings-appearance-dark = Tối
settings-colors = Màu sắc
settings-system-accent = Dùng màu nhấn của hệ thống
settings-omarchy-note = Màu sắc được tạo từ màu nhấn của “{ $theme }”.
settings-system-accent-note = Màu sắc được tạo từ màu nhấn của hệ thống.
settings-system-accent-none = Hệ thống không có màu nhấn nên foon dùng màu được chọn bên dưới.
settings-accent-chosen-note = Màu sắc được tạo từ màu được chọn bên dưới.
settings-controls = Nút điều khiển
settings-overlay = Nút điều khiển nổi
settings-overlay-note = Các nút của cuộc gọi nổi phía trên hình, và trượt đi khi con trỏ đứng yên hoặc ở ngoài cửa sổ. Khi tắt, các nút nằm trong một thanh ở phía dưới.
settings-overlay-delay = Ẩn sau
settings-overlay-delay-note = Thời gian con trỏ đứng yên trên cuộc gọi trước khi các nút của nó trượt đi.
settings-seconds = { $seconds } giây
settings-transparency = Độ trong suốt
settings-transparency-note = Mức độ hình hiện xuyên qua các nút điều khiển nổi.
settings-percent = { $percent }%
settings-corner-radius = Bán kính góc
settings-corner-radius-note = Cho hộp thoại và các nút điều khiển nổi.
settings-pixels = { $pixels } px
settings-animations = Hiệu ứng động
settings-animations-note = Thanh và bảng trượt, hộp thoại phóng to và nút bấm nảy.
settings-animations-reduced = Tắt khi hệ thống yêu cầu giảm chuyển động.
