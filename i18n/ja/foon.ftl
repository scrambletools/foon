# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = 日本語

## Common

common-cancel = キャンセル
common-close = 閉じる
common-more = その他
overlay-keep-shown = コントロールを固定表示
overlay-auto-hide = コントロールを映像の上に浮かべる

## Calls

action-call = 通話
action-mute = ミュート
action-unmute = ミュートを解除
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = ここには通話を受けるコンピュータがありません
call-calling = 発信中…
call-ringing = 呼び出し中…
call-incoming = 着信中
call-in-call = 通話中
call-accept = 応答
call-decline = 拒否
call-hang-up = 通話を終了
call-camera = カメラ
call-camera-off = カメラはオフです
call-interrupted = 接続が途切れています…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = マイクの音声が通話に届いていません：{ $error }
call-speakers-error = 通話の音声がスピーカーに届いていません：{ $error }
call-microphone-silent = マイクが無音です。オンになっていて音量が上がっているか確認してください。
avb-pipewire-alsa = pipewire-alsa をインストールすると、AVB ストリームでサウンドサーバーのマイクとスピーカーを使えます。
call-ended = 通話が終了しました
call-declined = 拒否されました
call-busy = 話し中です。後でもう一度お試しください
call-no-answer = 応答がありません
call-unreachable = 接続できませんでした
call-unavailable = 通話を受け付けていません
call-missed = 不在着信
call-hung-up = 通話が終了されました
call-lost = 接続が切れました

## Settings

settings-title = 設定
settings-version = foon { $version }（{ $build }）
settings-version-development = foon { $version }（開発版、{ $build }）
settings-avb-interface = AVBインターフェイス
settings-avb-off = オフ
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface }（一覧のみ：PTPクロックなし）
settings-avb-off-mac = { $interface }（一覧のみ：AVBがオフ）
settings-avb-calls = ビデオ通話
settings-avb-calls-note = このネットワーク上で foon の通話をオンにしているほかのコンピュータに発信し、その着信を受けられます。着信があると foon が開きます。通話では双方のカメラと音声が届きます。ヘッドホンを使わないと、相手に自分の声が返って聞こえることがあります。
settings-avb-calls-note-mac = このネットワーク上で foon の通話をオンにしているほかのコンピュータに発信し、その着信を受けられます。通話がオンのあいだ、foon はログイン時に起動し、ウインドウなしで開いたままになるので、着信があると鳴ります。通話では双方のカメラと音声が届きます。ヘッドホンを使わないと、相手に自分の声が返って聞こえることがあります。
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } は無音を送っています：{ $error }
settings-avb-audio-error-input = { $stream } はどこでも再生されていません：{ $error }
settings-avb-call-name = 通話での名前
settings-avb-call-name-note = ほかのコンピュータに表示されるこのコンピュータの名前です。空欄のときはこのコンピュータの名前、{ $name } になります。
avb-could-not-start = { $interface }を使用できませんでした：{ $error }

## foon's own

app-name = foon
