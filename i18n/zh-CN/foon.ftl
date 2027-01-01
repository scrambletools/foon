# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = 简体中文

## Common

common-cancel = 取消
common-close = 关闭
common-more = 更多
overlay-keep-shown = 固定控件
overlay-auto-hide = 让控件浮在画面上

## Calls

action-call = 通话
action-mute = 静音
action-unmute = 取消静音
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = 这里没有可接听通话的电脑
call-calling = 正在呼叫…
call-ringing = 正在响铃…
call-incoming = 来电
call-incoming-soon = 有来电…
call-in-call = 通话中
call-accept = 接听
call-decline = 拒绝
call-hang-up = 挂断
call-camera = 摄像头
call-camera-off = 摄像头已关闭
call-preview-switch = 响铃时让对方看到并听到我
call-previewing = 对方能看到并听到你
call-preview-incoming = 接听前对方看不到也听不到你
call-interrupted = 连接不稳定…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = 麦克风的声音没有传到通话中：{ $error }
call-speakers-error = 通话的声音没有传到扬声器：{ $error }
call-microphone-silent = 麦克风没有声音。请检查它是否已打开并调高了音量。
avb-pipewire-alsa = 安装 pipewire-alsa，让 AVB 流可以使用声音服务器的麦克风和扬声器。
call-ended = 通话已结束
call-declined = 已拒绝
call-busy = 对方忙，请稍后再试
call-no-answer = 无人接听
call-unreachable = 无法联系
call-unavailable = 不接听通话
call-missed = 未接来电
call-hung-up = 对方已挂断
call-lost = 连接已断开

## Settings

settings-title = 设置
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = 通用
settings-tab-sound = 声音
settings-tab-network = 网络
settings-tab-internet = 互联网
settings-tab-appearance = 外观
settings-version = foon { $version }（{ $build }）
settings-version-development = foon { $version }（开发版，{ $build }）
settings-avb-interface = AVB 接口
settings-avb-off = 关闭
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface }（仅列出：没有 PTP 时钟）
settings-avb-off-mac = { $interface }（仅列出：AVB 已关闭）
settings-avb-calls = 视频通话
settings-avb-calls-note = 呼叫此网络中在 foon 里开启了通话的其他电脑，并接听它们的来电。有来电时 foon 会打开。通话会传送双方的摄像头画面和声音。不戴耳机时，对方可能会听到自己的声音。
settings-avb-calls-note-mac = 呼叫此网络中在 foon 里开启了通话的其他电脑，并接听它们的来电。开启通话期间，foon 会在登录时启动，并在没有窗口的情况下保持打开，以便有来电时响铃。通话会传送双方的摄像头画面和声音。不戴耳机时，对方可能会听到自己的声音。
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } 正在发送静音：{ $error }
settings-avb-audio-error-input = { $stream } 没有在任何地方播放：{ $error }
settings-avb-call-name = 通话中的名称
settings-avb-call-name-note = 其他电脑看到的这台电脑的名称。留空则使用这台电脑的名称 { $name }。
settings-call-name-note-phone = 其他人在通话中看到的名称。留空则使用这部手机的名称 { $name }。
avb-could-not-start = 无法使用 { $interface }：{ $error }
avb-not-installed = 不可用。要呼叫此网络上的电脑，请从 foon.run 安装 { $packages }。

## foon's own

app-name = foon
usage-help =
    用法：foon [OPTION]

    与此 AVB 网络上的其他电脑进行视频通话。来电会让正在运行的 foon 响铃，
    如有需要会先启动 foon。

    选项：
      -h, --help        显示此帮助
      -V, --version     显示版本
          --interfaces  显示有线接口，以及 foon 能否在这些接口上接听
                        通话
settings-call-interface-note = foon 用来查找其他电脑的有线端口。通话需要带有 PTP 硬件时钟的端口，例如 Intel I210 的端口。
settings-call-interface-note-mac = foon 用来查找其他电脑的有线端口。通话经过这台 Mac 自己的 AVB 实体，为此需要在“音频MIDI设置”的“网络设备浏览器”中为该端口打开 AVB。
home-title = 通话
mirror-title = 看看自己的样子
mirror-none = 找不到摄像头。
mirror-error = 无法打开摄像头：{ $error }
home-calls-off = 通话已关闭。在“设置”中打开通话，即可呼叫这里的其他电脑并接听它们的来电。
home-no-interface = 请在“设置”中选择其他电脑所连接的有线端口。
settings-tray = 托盘图标
settings-tray-note = 关闭窗口后 foon 仍会留在托盘中，因此来电照样响铃。它的菜单可以打开 foon 和呼叫其他电脑。
settings-tray-mac = 菜单栏项目
settings-tray-note-mac = 关闭窗口后 foon 仍会留在菜单栏中，因此来电照样响铃。它的菜单可以打开 foon 和呼叫其他电脑。
settings-update-held = 更新会等到通话结束。
tray-open = 打开 foon
tray-call = 呼叫 { $name }
tray-quit = 退出 foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = 关于 foon
menu-settings = 设置…
menu-services = 服务
menu-hide = 隐藏 foon
menu-hide-others = 隐藏其他
menu-show-all = 全部显示
menu-edit = 编辑
menu-cut = 剪切
menu-copy = 拷贝
menu-paste = 粘贴
menu-select-all = 全选
menu-window = 窗口
menu-minimize = 最小化
menu-zoom = 缩放
menu-front = 前置全部窗口
settings-camera = 摄像头
settings-camera-note = 通话所发送的摄像头。avb-endpointd 会从这台电脑的 AVB 实体发送它。
settings-camera-none = avb-endpointd 在此端口上没有列出摄像头，因此通话不会发送画面。
settings-camera-note-mac = 通话所发送的摄像头，由 foon 编码并从这台 Mac 自己的 AVB 实体发送。
settings-camera-none-mac = 找不到摄像头，因此通话不会发送画面。
# Internet calls: calls rung through call links, over the internet.
home-avb-section = 在此网络上
home-internet-section = 通过互联网
home-link-field = 粘贴通话链接
home-link-unreadable = 这不是 foon 通话链接。
home-links-note = 创建一个通话链接，发给你希望联系你的人。持有链接的人都可以呼叫这台电脑，直到链接到期或你将其撤回。
home-links-note-phone = 创建一个通话链接，发给你希望联系你的人。持有链接的人都可以呼叫你，直到链接到期或你将其撤回。
home-link-make = 创建链接
home-link-lasting-hour = 1 小时
home-link-lasting-day = 1 天
home-link-lasting-week = 1 周
home-link-lasting-always = 直到撤回
home-link-copy = 复制链接
home-link-copied = 已复制
home-link-withdraw = 撤回链接
home-link-previews = 接听前先看到并听到来电者
home-computer-previews = 接听前先看到并听到来电者
home-link-ends-minutes = { $count ->
   *[other] { $count } 分钟后到期
}
home-link-ends-hours = { $count ->
   *[other] { $count } 小时后到期
}
home-link-ends-days = { $count ->
   *[other] { $count } 天后到期
}
home-mailbox-connecting = 正在连接通话服务…
home-mailbox-down = 无法连接到通话服务，因此你的链接无法在这里响铃。正在重试…
home-too-many-links = 你的链接数量已达上限。请先撤回一个。
# $error is the system's own words, often in English.
internet-could-not-start = 互联网通话无法启动：{ $error }
call-camera-none = 找不到摄像头，因此此通话不会发送画面。
call-camera-error = 摄像头的画面没有传到通话中：{ $error }
settings-internet-calls = 互联网通话
settings-internet-calls-note = 通过 foon 的通话服务，用通话链接在互联网上呼叫和接听通话。
settings-ring-while-closed = foon 关闭时也响铃
settings-ring-while-closed-note = 有人呼叫时，Google 的推送服务会唤醒您的手机。它不会得知是谁呼叫，也不会得知用的是哪个链接。
settings-ring-while-closed-note-apple = 有人呼叫时，Apple 的推送服务会唤醒您的手机。它不会得知是谁呼叫，也不会得知用的是哪个链接。
settings-ring-while-closed-note-computer = 有人呼叫时，Google 的推送服务会唤醒您的电脑。它不会得知是谁呼叫，也不会得知用的是哪个链接。
settings-internet-camera = 互联网通话的摄像头
settings-internet-camera-none = 找不到摄像头，因此互联网通话不会发送画面。
settings-quality = 互联网通话的画质
settings-quality-note = 较低的画质在收发两个方向都更省流量。通话进行中更改时，只影响您发送的画面。
settings-quality-full = 摄像头的完整分辨率
settings-quality-medium = 中等（最高 720p）
settings-quality-saver = 节省流量
settings-internet-microphone = 互联网通话的麦克风
settings-internet-service = 通话服务
settings-internet-service-note = 你的通话链接响铃所经由的服务，可以是 foon 自己的，也可以是你自己运行的。通话只会在指定了同一服务的电脑之间响铃。
settings-microphone-default = 系统默认
settings-ring-tone = 铃声
# The ring tones' names.
settings-ring-tone-chime = 叮咚
settings-ring-tone-bell = 电话铃
settings-ring-tone-marimba = 马林巴
settings-ring-tone-beeps = 哔哔
settings-ring-tone-soft = 柔和
settings-ring-play = 试听铃声
settings-ring-volume = 铃声音量
settings-ring-volume-note = 来电响铃的音量。
settings-speaker = 扬声器
settings-speaker-note = 来电在这里响铃，互联网通话中也在这里听到对方。
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = 在这台电脑没有硬件视频编码器时，为你的摄像头画面编码。打开后 foon 会从 Cisco 下载它。
settings-openh264-downloading = 正在从 Cisco 下载 OpenH264…
# $error is the system's own words, often in English.
settings-openh264-failed = 无法下载 OpenH264：{ $error }
settings-appearance = 外观
settings-appearance-system = 跟随系统
settings-appearance-light = 浅色
settings-appearance-dark = 深色
settings-colors = 颜色
settings-system-accent = 使用系统强调色
settings-omarchy-note = 颜色根据“{ $theme }”的强调色生成。
settings-system-accent-note = 颜色根据系统的强调色生成。
settings-system-accent-none = 系统没有强调色，因此 foon 使用下方选择的颜色。
settings-accent-chosen-note = 颜色根据下方选择的颜色生成。
settings-controls = 控件
settings-overlay = 浮动控件
settings-overlay-note = 通话按钮浮在画面上方，指针停住不动或位于窗口外时会滑出隐藏。关闭后，按钮会留在窗口底部的栏中。
settings-overlay-delay = 隐藏前等待
settings-overlay-delay-note = 指针在通话上停住多久后，按钮才滑出隐藏。
settings-seconds = { $seconds } 秒
settings-transparency = 透明度
settings-transparency-note = 透过浮动控件能看到多少画面内容。
settings-percent = { $percent }%
settings-corner-radius = 圆角半径
settings-corner-radius-note = 用于对话框和浮动控件。
settings-pixels = { $pixels } px
settings-animations = 动画
settings-animations-note = 滑动的栏和面板、展开的对话框以及有弹性的按钮。
settings-animations-reduced = 系统要求减弱动态效果时关闭。
