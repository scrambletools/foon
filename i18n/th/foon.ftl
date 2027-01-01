# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = ไทย

## Common

common-cancel = ยกเลิก
common-close = ปิด
common-more = เพิ่มเติม
overlay-keep-shown = ตรึงตัวควบคุมไว้กับที่
overlay-auto-hide = ให้ตัวควบคุมลอยเหนือภาพ

## Calls

action-call = โทร
action-mute = ปิดเสียง
action-unmute = เปิดเสียง
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = ไม่มีคอมพิวเตอร์ที่นี่รับสาย
call-calling = กำลังโทร…
call-ringing = กำลังเรียก…
call-incoming = กำลังโทรหาคุณ
call-incoming-soon = มีสายกำลังเข้ามา…
call-in-call = อยู่ในสาย
call-accept = รับสาย
call-decline = ปฏิเสธ
call-hang-up = วางสาย
call-camera = กล้อง
call-camera-off = ปิดกล้องอยู่
call-preview-switch = ให้อีกฝ่ายเห็นและได้ยินฉันขณะเรียกสาย
call-previewing = อีกฝ่ายเห็นและได้ยินคุณ
call-preview-incoming = อีกฝ่ายจะไม่เห็นหรือได้ยินคุณจนกว่าคุณจะรับสาย
call-interrupted = การเชื่อมต่อสะดุด…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = เสียงจากไมโครโฟนไปไม่ถึงสายสนทนา: { $error }
call-speakers-error = เสียงสายสนทนาไปไม่ถึงลำโพง: { $error }
call-microphone-silent = ไมโครโฟนของคุณเงียบ ตรวจสอบว่าเปิดอยู่และเร่งระดับเสียงไว้
avb-pipewire-alsa = ติดตั้ง pipewire-alsa เพื่อให้สตรีม AVB ใช้ไมโครโฟนและลำโพงของเซิร์ฟเวอร์เสียงได้
call-ended = สิ้นสุดการโทร
call-declined = ถูกปฏิเสธ
call-busy = สายไม่ว่าง ลองใหม่ภายหลัง
call-no-answer = ไม่มีผู้รับสาย
call-unreachable = ติดต่อไม่ได้
call-unavailable = ไม่รับสาย
call-missed = สายที่ไม่ได้รับ
call-hung-up = วางสายแล้ว
call-lost = การเชื่อมต่อขาดหาย

## Settings

settings-title = การตั้งค่า
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = ทั่วไป
settings-tab-sound = เสียง
settings-tab-network = เครือข่าย
settings-tab-internet = อินเทอร์เน็ต
settings-tab-appearance = ลักษณะที่ปรากฏ
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (บิลด์สำหรับการพัฒนา, { $build })
settings-avb-interface = อินเทอร์เฟซ AVB
settings-avb-off = ปิด
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (แสดงรายการเท่านั้น: ไม่มีคล็อก PTP)
settings-avb-off-mac = { $interface } (แสดงรายการเท่านั้น: AVB ปิดอยู่)
settings-avb-calls = วิดีโอคอล
settings-avb-calls-note = โทรหาคอมพิวเตอร์เครื่องอื่นในเครือข่ายนี้ที่เปิดการโทรใน foon ไว้ และรับสายจากเครื่องเหล่านั้น foon จะเปิดขึ้นเมื่อมีสายเรียกเข้า การโทรส่งกล้องและเสียงของทั้งสองฝั่ง หากไม่ใช้หูฟัง อีกฝั่งอาจได้ยินเสียงตัวเอง
settings-avb-calls-note-mac = โทรหาคอมพิวเตอร์เครื่องอื่นในเครือข่ายนี้ที่เปิดการโทรใน foon ไว้ และรับสายจากเครื่องเหล่านั้น ขณะที่เปิดการโทรไว้ foon จะเริ่มทำงานเมื่อเข้าสู่ระบบและเปิดอยู่โดยไม่มีหน้าต่าง จึงดังเมื่อมีสายเข้า การโทรส่งกล้องและเสียงของทั้งสองฝั่ง หากไม่ใช้หูฟัง อีกฝั่งอาจได้ยินเสียงตัวเอง
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } กำลังส่งความเงียบ: { $error }
settings-avb-audio-error-input = { $stream } ไม่ได้เล่นที่ใดเลย: { $error }
settings-avb-call-name = ชื่อในการโทร
settings-avb-call-name-note = ชื่อที่คอมพิวเตอร์เครื่องอื่นเห็นเครื่องนี้ หากเว้นว่างไว้ จะเป็นชื่อของคอมพิวเตอร์เครื่องนี้ { $name }
settings-call-name-note-phone = ชื่อที่คนอื่นเห็นในการโทร หากเว้นว่างไว้ จะเป็นชื่อของโทรศัพท์เครื่องนี้ { $name }
avb-could-not-start = ใช้ { $interface } ไม่ได้: { $error }
avb-not-installed = ใช้งานไม่ได้ หากต้องการโทรหาคอมพิวเตอร์ในเครือข่ายนี้ ให้ติดตั้ง { $packages } จาก foon.run

## foon's own

app-name = foon
usage-help =
    วิธีใช้: foon [OPTION]

    วิดีโอคอลกับคอมพิวเตอร์เครื่องอื่นในเครือข่าย AVB นี้ สายจะเรียกเข้าที่ foon
    ที่กำลังทำงานอยู่ ซึ่งจะเริ่มทำงานเองหากจำเป็น

    ตัวเลือก:
      -h, --help        แสดงวิธีใช้นี้
      -V, --version     แสดงเวอร์ชัน
          --interfaces  แสดงอินเทอร์เฟซแบบมีสาย และบอกว่า foon รับสาย
                        บนอินเทอร์เฟซเหล่านั้นได้หรือไม่
settings-call-interface-note = พอร์ตแบบมีสายที่ foon ใช้ค้นหาคอมพิวเตอร์เครื่องอื่น การโทรต้องใช้พอร์ตที่มีคล็อกฮาร์ดแวร์ PTP เช่นของ Intel I210
settings-call-interface-note-mac = พอร์ตแบบมีสายที่ foon ใช้ค้นหาคอมพิวเตอร์เครื่องอื่น การโทรจะผ่านเอนทิตี AVB ของ Mac เครื่องนี้เอง ซึ่งต้องเปิด AVB สำหรับพอร์ตนี้ไว้ในหน้าต่างเลือกหาอุปกรณ์เครือข่ายของแอปการตั้งค่าเสียง MIDI
home-title = การโทร
mirror-title = ดูว่าคุณดูเป็นอย่างไร
mirror-none = ไม่พบกล้อง
mirror-error = เปิดกล้องไม่ได้: { $error }
home-calls-off = การโทรปิดอยู่ เปิดในการตั้งค่าเพื่อโทรหาคอมพิวเตอร์เครื่องอื่นที่นี่และรับสายจากเครื่องเหล่านั้น
home-no-interface = เลือกพอร์ตแบบมีสายที่คอมพิวเตอร์เครื่องอื่นต่ออยู่ในการตั้งค่า
settings-tray = ไอคอนในถาดระบบ
settings-tray-note = foon จะอยู่ในถาดระบบเมื่อปิดหน้าต่าง สายเรียกเข้าจึงยังดังอยู่ เมนูของ foon ใช้เปิด foon และโทรหาคอมพิวเตอร์เครื่องอื่น
settings-tray-mac = รายการในแถบเมนู
settings-tray-note-mac = foon จะอยู่ในแถบเมนูเมื่อปิดหน้าต่าง สายเรียกเข้าจึงยังดังอยู่ เมนูของ foon ใช้เปิด foon และโทรหาคอมพิวเตอร์เครื่องอื่น
settings-update-held = การอัปเดตจะรอจนกว่าการโทรจะสิ้นสุด
tray-open = เปิด foon
tray-call = โทรหา { $name }
tray-quit = ออกจาก foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = เกี่ยวกับ foon
menu-settings = การตั้งค่า…
menu-services = บริการ
menu-hide = ซ่อน foon
menu-hide-others = ซ่อนแอปอื่น
menu-show-all = แสดงทั้งหมด
menu-edit = แก้ไข
menu-cut = ตัด
menu-copy = คัดลอก
menu-paste = วาง
menu-select-all = เลือกทั้งหมด
menu-window = หน้าต่าง
menu-minimize = ย่อ
menu-zoom = ซูม
menu-front = นำทั้งหมดมาไว้ด้านหน้า
settings-camera = กล้อง
settings-camera-note = กล้องที่ใช้ส่งในการโทร avb-endpointd จะส่งกล้องนี้จากเอนทิตี AVB ของคอมพิวเตอร์เครื่องนี้
settings-camera-none = avb-endpointd ไม่มีกล้องในรายการสำหรับพอร์ตนี้ การโทรจึงไม่ส่งภาพ
settings-camera-note-mac = กล้องที่ใช้ส่งในการโทร ซึ่ง foon เข้ารหัสและส่งจากเอนทิตี AVB ของ Mac เครื่องนี้เอง
settings-camera-none-mac = ไม่พบกล้อง การโทรจึงไม่ส่งภาพ
# Internet calls: calls rung through call links, over the internet.
home-avb-section = ในเครือข่ายนี้
home-internet-section = ผ่านอินเทอร์เน็ต
home-link-field = วางลิงก์การโทร
home-link-unreadable = นี่ไม่ใช่ลิงก์การโทรของ foon
home-links-note = สร้างลิงก์การโทรแล้วส่งให้คนที่คุณอยากให้โทรหา ใครก็ตามที่มีลิงก์นี้จะโทรหาคอมพิวเตอร์เครื่องนี้ได้จนกว่าลิงก์จะหมดอายุหรือคุณเพิกถอน
home-links-note-phone = สร้างลิงก์การโทรแล้วส่งให้คนที่คุณอยากให้โทรหา ใครก็ตามที่มีลิงก์นี้จะโทรหาคุณได้จนกว่าลิงก์จะหมดอายุหรือคุณเพิกถอน
home-link-make = สร้างลิงก์
home-link-lasting-hour = หนึ่งชั่วโมง
home-link-lasting-day = หนึ่งวัน
home-link-lasting-week = หนึ่งสัปดาห์
home-link-lasting-always = จนกว่าจะเพิกถอน
home-link-copy = คัดลอกลิงก์
home-link-copied = คัดลอกแล้ว
home-link-withdraw = เพิกถอนลิงก์
home-link-previews = ดูและฟังผู้โทรก่อนรับสาย
home-computer-previews = ดูและฟังผู้โทรก่อนรับสาย
home-link-ends-minutes = { $count ->
   *[other] หมดอายุใน { $count } นาที
}
home-link-ends-hours = { $count ->
   *[other] หมดอายุใน { $count } ชั่วโมง
}
home-link-ends-days = { $count ->
   *[other] หมดอายุใน { $count } วัน
}
home-mailbox-connecting = กำลังเชื่อมต่อกับบริการการโทร…
home-mailbox-down = เชื่อมต่อกับบริการการโทรไม่ได้ ลิงก์ของคุณจึงเรียกสายมาที่นี่ไม่ได้ กำลังลองอีกครั้ง…
home-too-many-links = คุณมีลิงก์ครบจำนวนที่สร้างได้แล้ว เพิกถอนลิงก์หนึ่งก่อน
# $error is the system's own words, often in English.
internet-could-not-start = เริ่มการโทรผ่านอินเทอร์เน็ตไม่ได้: { $error }
call-camera-none = ไม่พบกล้อง การโทรนี้จึงไม่ส่งภาพ
call-camera-error = ภาพจากกล้องไปไม่ถึงสายสนทนา: { $error }
settings-internet-calls = การโทรผ่านอินเทอร์เน็ต
settings-internet-calls-note = โทรและรับสายด้วยลิงก์การโทรผ่านอินเทอร์เน็ต โดยผ่านบริการการโทรของ foon
settings-ring-while-closed = ส่งเสียงเรียกเข้าเมื่อปิด foon
settings-ring-while-closed-note = บริการพุชของ Google จะปลุกโทรศัพท์ของคุณเมื่อมีคนโทรมา โดยไม่รู้ว่าใครโทรมาหรือใช้ลิงก์ใด
settings-ring-while-closed-note-apple = บริการพุชของ Apple จะปลุกโทรศัพท์ของคุณเมื่อมีคนโทรมา โดยไม่รู้ว่าใครโทรมาหรือใช้ลิงก์ใด
settings-ring-while-closed-note-computer = บริการพุชของ Google จะปลุกคอมพิวเตอร์ของคุณเมื่อมีคนโทรมา โดยไม่รู้ว่าใครโทรมาหรือใช้ลิงก์ใด
settings-internet-camera = กล้องสำหรับการโทรผ่านอินเทอร์เน็ต
settings-internet-camera-none = ไม่พบกล้อง การโทรผ่านอินเทอร์เน็ตจึงไม่ส่งภาพ
settings-quality = คุณภาพการโทรผ่านอินเทอร์เน็ต
settings-quality-note = คุณภาพที่ต่ำลงใช้ข้อมูลน้อยลงทั้งสองทาง ระหว่างสายที่กำลังคุยอยู่ จะเปลี่ยนเฉพาะสิ่งที่คุณส่ง
settings-quality-full = ความละเอียดเต็มของกล้อง
settings-quality-medium = ปานกลาง (สูงสุด 720p)
settings-quality-saver = ประหยัดข้อมูล
settings-internet-microphone = ไมโครโฟนสำหรับการโทรผ่านอินเทอร์เน็ต
settings-internet-service = บริการการโทร
settings-internet-service-note = บริการที่ลิงก์การโทรของคุณใช้เรียกสาย จะเป็นของ foon เองหรือบริการที่คุณรันเองก็ได้ การโทรจะเรียกสายได้เฉพาะระหว่างคอมพิวเตอร์ที่ระบุบริการเดียวกัน
settings-microphone-default = ค่าเริ่มต้นของระบบ
settings-ring-tone = เสียงเรียกเข้า
# The ring tones' names.
settings-ring-tone-chime = ระฆัง
settings-ring-tone-bell = กริ่ง
settings-ring-tone-marimba = มาริมบา
settings-ring-tone-beeps = บี๊บ
settings-ring-tone-soft = นุ่มนวล
settings-ring-play = เล่นเสียงเรียกเข้า
settings-ring-volume = ระดับเสียงเรียกเข้า
settings-ring-volume-note = สายเรียกเข้าดังแค่ไหน
settings-speaker = ลำโพง
settings-speaker-note = ลำโพงที่สายเรียกเข้าดัง และที่คุณได้ยินเสียงอีกฝ่ายในการโทรผ่านอินเทอร์เน็ต
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = เข้ารหัสภาพจากกล้องของคุณเมื่อคอมพิวเตอร์เครื่องนี้ไม่มีตัวเข้ารหัสวิดีโอแบบฮาร์ดแวร์ foon จะดาวน์โหลดจาก Cisco เมื่อคุณเปิดใช้
settings-openh264-downloading = กำลังดาวน์โหลด OpenH264 จาก Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = ดาวน์โหลด OpenH264 ไม่ได้: { $error }
settings-appearance = ลักษณะที่ปรากฏ
settings-appearance-system = ตามระบบ
settings-appearance-light = สว่าง
settings-appearance-dark = มืด
settings-colors = สี
settings-system-accent = ใช้สีเน้นของระบบ
settings-omarchy-note = สีสร้างจากสีเน้นของ “{ $theme }”
settings-system-accent-note = สีสร้างจากสีเน้นของระบบ
settings-system-accent-none = ระบบไม่มีสีเน้น foon จึงใช้สีที่เลือกไว้ด้านล่าง
settings-accent-chosen-note = สีสร้างจากสีที่เลือกไว้ด้านล่าง
settings-controls = ตัวควบคุม
settings-overlay = ตัวควบคุมแบบลอย
settings-overlay-note = ปุ่มของการโทรจะลอยอยู่เหนือภาพ และเลื่อนหายไปเมื่อตัวชี้หยุดนิ่งหรืออยู่นอกหน้าต่าง เมื่อปิดไว้ ปุ่มจะอยู่ในแถบด้านล่าง
settings-overlay-delay = ซ่อนหลังจาก
settings-overlay-delay-note = ระยะเวลาที่ตัวชี้หยุดนิ่งอยู่เหนือการโทร ก่อนที่ปุ่มจะเลื่อนหายไป
settings-seconds = { $seconds } วินาที
settings-transparency = ความโปร่งใส
settings-transparency-note = ภาพจะมองเห็นผ่านตัวควบคุมแบบลอยได้มากเพียงใด
settings-percent = { $percent }%
settings-corner-radius = รัศมีมุม
settings-corner-radius-note = สำหรับกล่องโต้ตอบและตัวควบคุมแบบลอย
settings-pixels = { $pixels } px
settings-animations = ภาพเคลื่อนไหว
settings-animations-note = แถบและแผงที่เลื่อนเข้าออก กล่องโต้ตอบที่ขยายขึ้น และปุ่มที่เด้งได้
settings-animations-reduced = ปิดอยู่ขณะที่ระบบขอให้ลดการเคลื่อนไหว
