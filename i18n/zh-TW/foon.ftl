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
call-in-call = 通話中
call-accept = 接聽
call-decline = 拒絕
call-hang-up = 掛斷
call-camera = 攝影機
call-camera-off = 攝影機已關閉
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
avb-could-not-start = 無法使用 { $interface }：{ $error }

## foon's own

app-name = foon
