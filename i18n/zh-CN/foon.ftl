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
call-in-call = 通话中
call-accept = 接听
call-decline = 拒绝
call-hang-up = 挂断
call-camera = 摄像头
call-camera-off = 摄像头已关闭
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
avb-could-not-start = 无法使用 { $interface }：{ $error }

## foon's own

app-name = foon
