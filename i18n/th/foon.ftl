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
call-in-call = อยู่ในสาย
call-accept = รับสาย
call-decline = ปฏิเสธ
call-hang-up = วางสาย
call-camera = กล้อง
call-camera-off = ปิดกล้องอยู่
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
avb-could-not-start = ใช้ { $interface } ไม่ได้: { $error }

## foon's own

app-name = foon
