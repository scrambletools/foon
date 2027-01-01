# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = 繁體中文

## Common

common-cancel = 取消
common-close = 關閉
common-more = 更多
overlay-keep-shown = 固定控制項
overlay-auto-hide = 讓控制項浮在畫面上

## Calls

action-call = 通話
action-mute = 靜音
action-unmute = 取消靜音
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = 這裡沒有可接聽通話的電腦
call-calling = 正在撥號…
call-ringing = 正在響鈴…
call-incoming = 來電
call-incoming-soon = 有來電…
call-in-call = 通話中
call-accept = 接聽
call-decline = 拒絕
call-hang-up = 掛斷
call-camera = 攝影機
call-camera-off = 攝影機已關閉
call-preview-switch = 響鈴時讓對方看到並聽到我
call-previewing = 對方能看到並聽到你
call-preview-incoming = 接聽前對方看不到也聽不到你
call-interrupted = 連線不穩定…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = 麥克風的聲音沒有傳到通話中：{ $error }
call-speakers-error = 通話的聲音沒有傳到喇叭：{ $error }
call-microphone-silent = 麥克風沒有聲音。請確認它已開啟並調高音量。
avb-pipewire-alsa = 安裝 pipewire-alsa，讓 AVB 串流可以使用音效伺服器的麥克風和喇叭。
call-ended = 通話已結束
call-declined = 已拒絕
call-busy = 對方忙線中，請稍後再試
call-no-answer = 無人接聽
call-unreachable = 無法聯繫
call-unavailable = 不接聽通話
call-missed = 未接來電
call-hung-up = 對方已掛斷
call-lost = 連線已中斷

## Settings

settings-title = 設定
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = 一般
settings-tab-sound = 聲音
settings-tab-network = 網路
settings-tab-internet = 網際網路
settings-tab-appearance = 外觀
settings-version = foon { $version }（{ $build }）
settings-version-development = foon { $version }（開發版，{ $build }）
settings-avb-interface = AVB 介面
settings-avb-off = 關閉
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface }（僅列出：沒有 PTP 時鐘）
settings-avb-off-mac = { $interface }（僅列出：AVB 已關閉）
settings-avb-calls = 視訊通話
settings-avb-calls-note = 撥打給此網路中在 foon 開啟通話的其他電腦，並接聽它們的來電。有來電時 foon 會開啟。通話會傳送雙方的攝影機畫面和聲音。不戴耳機時，對方可能會聽到自己的聲音。
settings-avb-calls-note-mac = 撥打給此網路中在 foon 開啟通話的其他電腦，並接聽它們的來電。開啟通話期間，foon 會在登入時啟動，並在沒有視窗的情況下保持開啟，以便有來電時響鈴。通話會傳送雙方的攝影機畫面和聲音。不戴耳機時，對方可能會聽到自己的聲音。
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } 正在傳送靜音：{ $error }
settings-avb-audio-error-input = { $stream } 沒有在任何地方播放：{ $error }
settings-avb-call-name = 通話中的名稱
settings-avb-call-name-note = 其他電腦看到的這台電腦名稱。留空則使用這台電腦的名稱 { $name }。
settings-call-name-note-phone = 其他人在通話中看到的名稱。留空則使用這支手機的名稱 { $name }。
avb-could-not-start = 無法使用 { $interface }：{ $error }
avb-not-installed = 無法使用。若要撥打給此網路上的電腦，請從 foon.run 安裝 { $packages }。

## foon's own

app-name = foon
usage-help =
    用法：foon [OPTION]

    與此 AVB 網路上的其他電腦進行視訊通話。來電會讓執行中的 foon 響鈴，
    必要時會先啟動 foon。

    選項：
      -h, --help        顯示此說明
      -V, --version     顯示版本
          --interfaces  顯示有線介面，以及 foon 能否在這些介面上接聽
                        通話
settings-call-interface-note = foon 用來尋找其他電腦的有線連接埠。通話需要具備 PTP 硬體時鐘的連接埠，例如 Intel I210 的連接埠。
settings-call-interface-note-mac = foon 用來尋找其他電腦的有線連接埠。通話會經過這部 Mac 本身的 AVB 實體，因此需要在「音訊MIDI設定」的「網路裝置瀏覽器」中為該連接埠開啟 AVB。
home-title = 通話
mirror-title = 看看自己的樣子
mirror-none = 找不到攝影機。
mirror-error = 無法開啟攝影機：{ $error }
home-calls-off = 通話已關閉。在「設定」中開啟通話，即可撥打給這裡的其他電腦並接聽它們的來電。
home-no-interface = 請在「設定」中選擇其他電腦所連接的有線連接埠。
settings-tray = 系統匣圖示
settings-tray-note = 關閉視窗後 foon 仍會留在系統匣中，因此來電照樣響鈴。它的選單可以開啟 foon 和撥打給其他電腦。
settings-tray-mac = 選單列項目
settings-tray-note-mac = 關閉視窗後 foon 仍會留在選單列中，因此來電照樣響鈴。它的選單可以開啟 foon 和撥打給其他電腦。
settings-update-held = 更新會等到通話結束。
tray-open = 開啟 foon
tray-call = 撥打給 { $name }
tray-quit = 結束 foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = 關於 foon
menu-settings = 設定…
menu-services = 服務
menu-hide = 隱藏 foon
menu-hide-others = 隱藏其他
menu-show-all = 顯示全部
menu-edit = 編輯
menu-cut = 剪下
menu-copy = 拷貝
menu-paste = 貼上
menu-select-all = 全選
menu-window = 視窗
menu-minimize = 縮到最小
menu-zoom = 縮放
menu-front = 將此程式所有視窗移至最前
settings-camera = 攝影機
settings-camera-note = 通話所傳送的攝影機。avb-endpointd 會從這部電腦的 AVB 實體傳送它。
settings-camera-none = avb-endpointd 在此連接埠上沒有列出攝影機，因此通話不會傳送畫面。
settings-camera-note-mac = 通話所傳送的攝影機，由 foon 編碼並從這部 Mac 本身的 AVB 實體傳送。
settings-camera-none-mac = 找不到攝影機，因此通話不會傳送畫面。
# Internet calls: calls rung through call links, over the internet.
home-avb-section = 在此網路上
home-internet-section = 透過網際網路
home-link-field = 貼上通話連結
home-link-unreadable = 這不是 foon 通話連結。
home-links-note = 建立一個通話連結，傳給你希望與你聯絡的人。持有連結的人都可以撥打給這部電腦，直到連結到期或你將它撤回。
home-links-note-phone = 建立一個通話連結，傳給你希望與你聯絡的人。持有連結的人都可以撥打給你，直到連結到期或你將它撤回。
home-link-make = 建立連結
home-link-lasting-hour = 1 小時
home-link-lasting-day = 1 天
home-link-lasting-week = 1 週
home-link-lasting-always = 直到撤回
home-link-copy = 複製連結
home-link-copied = 已複製
home-link-withdraw = 撤回連結
home-link-previews = 接聽前先看到並聽到來電者
home-computer-previews = 接聽前先看到並聽到來電者
home-link-ends-minutes = { $count ->
   *[other] { $count } 分鐘後到期
}
home-link-ends-hours = { $count ->
   *[other] { $count } 小時後到期
}
home-link-ends-days = { $count ->
   *[other] { $count } 天後到期
}
home-mailbox-connecting = 正在連線到通話服務…
home-mailbox-down = 無法連線到通話服務，因此你的連結無法在這裡響鈴。正在重試…
home-too-many-links = 你的連結數量已達上限。請先撤回一個。
# $error is the system's own words, often in English.
internet-could-not-start = 網際網路通話無法啟動：{ $error }
call-camera-none = 找不到攝影機，因此此通話不會傳送畫面。
call-camera-error = 攝影機的畫面沒有傳到通話中：{ $error }
settings-internet-calls = 網際網路通話
settings-internet-calls-note = 透過 foon 的通話服務，用通話連結在網際網路上撥打和接聽通話。
settings-ring-while-closed = foon 關閉時也響鈴
settings-ring-while-closed-note = 有人來電時，Google 的推播服務會喚醒您的手機。它不會得知是誰來電，也不會得知用的是哪個連結。
settings-ring-while-closed-note-apple = 有人來電時，Apple 的推播服務會喚醒您的手機。它不會得知是誰來電，也不會得知用的是哪個連結。
settings-ring-while-closed-note-computer = 有人來電時，Google 的推播服務會喚醒您的電腦。它不會得知是誰來電，也不會得知用的是哪個連結。
settings-internet-camera = 網際網路通話的攝影機
settings-internet-camera-none = 找不到攝影機，因此網際網路通話不會傳送畫面。
settings-quality = 網際網路通話的畫質
settings-quality-note = 較低的畫質在收發兩個方向都更省數據用量。通話進行中變更時，只影響您傳送的畫面。
settings-quality-full = 攝影機的完整解析度
settings-quality-medium = 中等（最高 720p）
settings-quality-saver = 節省數據用量
settings-internet-microphone = 網際網路通話的麥克風
settings-internet-service = 通話服務
settings-internet-service-note = 你的通話連結響鈴所經由的服務，可以是 foon 自己的，也可以是你自行執行的。通話只會在指定了同一服務的電腦之間響鈴。
settings-microphone-default = 系統預設
settings-ring-tone = 鈴聲
# The ring tones' names.
settings-ring-tone-chime = 叮咚
settings-ring-tone-bell = 電話鈴
settings-ring-tone-marimba = 馬林巴
settings-ring-tone-beeps = 嗶嗶
settings-ring-tone-soft = 柔和
settings-ring-play = 試聽鈴聲
settings-ring-volume = 鈴聲音量
settings-ring-volume-note = 來電響鈴的音量。
settings-speaker = 喇叭
settings-speaker-note = 來電在這裡響鈴，網際網路通話中也在這裡聽到對方。
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = 在這部電腦沒有硬體視訊編碼器時，為你的攝影機畫面編碼。開啟後 foon 會從 Cisco 下載它。
settings-openh264-downloading = 正在從 Cisco 下載 OpenH264…
# $error is the system's own words, often in English.
settings-openh264-failed = 無法下載 OpenH264：{ $error }
settings-appearance = 外觀
settings-appearance-system = 依照系統
settings-appearance-light = 淺色
settings-appearance-dark = 深色
settings-colors = 顏色
settings-system-accent = 使用系統強調色
settings-omarchy-note = 顏色是根據「{ $theme }」的強調色產生。
settings-system-accent-note = 顏色是根據系統的強調色產生。
settings-system-accent-none = 系統沒有強調色，因此 foon 會使用下方選擇的顏色。
settings-accent-chosen-note = 顏色是根據下方選擇的顏色產生。
settings-controls = 控制項
settings-overlay = 浮動控制項
settings-overlay-note = 通話按鈕會浮在畫面上方，指標停住不動或移到視窗外時會滑出隱藏。關閉後，按鈕會留在視窗底部的列中。
settings-overlay-delay = 隱藏前等待
settings-overlay-delay-note = 指標在通話上停住多久後，按鈕才會滑出隱藏。
settings-seconds = { $seconds } 秒
settings-transparency = 透明度
settings-transparency-note = 透過浮動控制項能看到多少畫面內容。
settings-percent = { $percent }%
settings-corner-radius = 圓角半徑
settings-corner-radius-note = 用於對話框和浮動控制項。
settings-pixels = { $pixels } px
settings-animations = 動畫
settings-animations-note = 滑動的列與面板、展開的對話框和有彈性的按鈕。
settings-animations-reduced = 系統要求減少動態效果時會關閉。
