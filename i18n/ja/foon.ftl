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
call-incoming-soon = 着信があります…
call-in-call = 通話中
call-accept = 応答
call-decline = 拒否
call-hang-up = 通話を終了
call-camera = カメラ
call-camera-off = カメラはオフです
call-preview-switch = 呼び出し中に自分の映像と音声を相手に送る
call-previewing = 相手に映像と音声が届いています
call-preview-incoming = 応答するまで相手に映像と音声は届きません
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = 一般
settings-tab-sound = サウンド
settings-tab-network = ネットワーク
settings-tab-internet = インターネット
settings-tab-appearance = 外観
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
settings-call-name-note-phone = 通話で相手に表示される名前です。空欄のときはこのスマートフォンの名前、{ $name } になります。
avb-could-not-start = { $interface }を使用できませんでした：{ $error }
avb-not-installed = 利用できません。このネットワークのコンピューターに発信するには、foon.run から { $packages } をインストールしてください。

## foon's own

app-name = foon
usage-help =
    使い方：foon [OPTION]

    この AVB ネットワーク上のほかのコンピュータとビデオ通話をします。
    着信は動作中の foon で鳴り、foon が起動していなければ起動します。

    オプション：
      -h, --help        このヘルプを表示
      -V, --version     バージョンを表示
          --interfaces  有線インターフェイスと、それぞれで foon が通話を
                        受けられるかどうかを表示
settings-call-interface-note = foon がほかのコンピュータを見つける有線ポートです。通話には、Intel I210 などの PTP ハードウェアクロックがあるポートが必要です。
settings-call-interface-note-mac = foon がほかのコンピュータを見つける有線ポートです。通話はこの Mac 自身の AVB エンティティを通じて行われるため、「Audio MIDI設定」の「ネットワーク装置ブラウザ」で、このポートの AVB をオンにする必要があります。
home-title = 通話
mirror-title = 自分の映りを確認
mirror-none = カメラが見つかりません。
mirror-error = カメラを開けませんでした：{ $error }
home-calls-off = 通話はオフです。ここにあるほかのコンピュータに発信し、その着信を受けるには、設定でオンにしてください。
home-no-interface = 設定で、ほかのコンピュータがつながっている有線ポートを選んでください。
settings-tray = トレイアイコン
settings-tray-note = ウインドウを閉じても foon はトレイに残るので、着信は引き続き鳴ります。そのメニューから foon を開いたり、ほかのコンピュータに発信したりできます。
settings-tray-mac = メニューバー項目
settings-tray-note-mac = ウインドウを閉じても foon はメニューバーに残るので、着信は引き続き鳴ります。そのメニューから foon を開いたり、ほかのコンピュータに発信したりできます。
settings-update-held = 通話が終わるまで、アップデートは待機します。
tray-open = foon を開く
tray-call = { $name } に発信
tray-quit = foon を終了
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = foon について
menu-settings = 設定…
menu-services = サービス
menu-hide = foon を非表示
menu-hide-others = ほかを非表示
menu-show-all = すべてを表示
menu-edit = 編集
menu-cut = カット
menu-copy = コピー
menu-paste = ペースト
menu-select-all = すべてを選択
menu-window = ウインドウ
menu-minimize = しまう
menu-zoom = 拡大／縮小
menu-front = すべてを手前に移動
settings-camera = カメラ
settings-camera-note = 通話で送るカメラです。avb-endpointd がこのコンピュータの AVB エンティティから送ります。
settings-camera-none = このポートには avb-endpointd が示すカメラがないため、通話では映像を送りません。
settings-camera-note-mac = 通話で送るカメラです。foon がエンコードし、この Mac 自身の AVB エンティティから送ります。
settings-camera-none-mac = カメラが見つからないため、通話では映像を送りません。
# Internet calls: calls rung through call links, over the internet.
home-avb-section = このネットワーク上
home-internet-section = インターネット経由
home-link-field = 通話リンクを貼り付け
home-link-unreadable = foon の通話リンクではありません。
home-links-note = 通話リンクを作成して、連絡を受けたい相手に送ります。リンクを持っている人は、リンクの期限が切れるか、こちらで取り消すまで、このコンピュータに発信できます。
home-links-note-phone = 通話リンクを作成して、連絡を受けたい相手に送ります。リンクを持っている人は、リンクの期限が切れるか、こちらで取り消すまで、あなたに発信できます。
home-link-make = リンクを作成
home-link-lasting-hour = 1 時間
home-link-lasting-day = 1 日
home-link-lasting-week = 1 週間
home-link-lasting-always = 取り消すまで
home-link-copy = リンクをコピー
home-link-copied = コピーしました
home-link-withdraw = リンクを取り消す
home-link-previews = 応答する前に発信者の映像と音声を確認する
home-computer-previews = 応答する前に発信者の映像と音声を確認する
home-link-ends-minutes = { $count ->
   *[other] { $count } 分後に終了
}
home-link-ends-hours = { $count ->
   *[other] { $count } 時間後に終了
}
home-link-ends-days = { $count ->
   *[other] { $count } 日後に終了
}
home-mailbox-connecting = 通話サービスに接続しています…
home-mailbox-down = 通話サービスに接続できないため、リンクでここを呼び出せません。再試行しています…
home-too-many-links = 作成できるリンクの上限に達しています。先にどれかを取り消してください。
# $error is the system's own words, often in English.
internet-could-not-start = インターネット通話を開始できませんでした：{ $error }
call-camera-none = カメラが見つからないため、この通話では映像を送りません。
call-camera-error = カメラの映像が通話に届いていません：{ $error }
settings-internet-calls = インターネット通話
settings-internet-calls-note = foon の通話サービスを通じて、通話リンクでインターネット経由の発信と着信ができます。
settings-ring-while-closed = foon を閉じていても鳴らす
settings-ring-while-closed-note = 誰かが電話をかけると、Google のプッシュサービスがスマートフォンを起こします。発信者やどのリンクかは伝わりません。
settings-ring-while-closed-note-apple = 誰かが電話をかけると、Apple のプッシュサービスがスマートフォンを起こします。発信者やどのリンクかは伝わりません。
settings-ring-while-closed-note-computer = 誰かが電話をかけると、Google のプッシュサービスがコンピュータを起こします。発信者やどのリンクかは伝わりません。
settings-internet-camera = インターネット通話のカメラ
settings-internet-camera-none = カメラが見つからないため、インターネット通話では映像を送りません。
settings-quality = インターネット通話の画質
settings-quality-note = 画質を下げると、送受信ともデータ量が減ります。通話中に変えると、こちらから送る映像だけが変わります。
settings-quality-full = カメラの最大解像度
settings-quality-medium = 標準（720p まで）
settings-quality-saver = データ節約
settings-internet-microphone = インターネット通話のマイク
settings-internet-service = 通話サービス
settings-internet-service-note = 通話リンクの呼び出しが経由するサービスです。foon のサービスか、自分で運用するサービスを使えます。同じサービスを指定しているコンピュータ同士でのみ呼び出せます。
settings-microphone-default = システムのデフォルト
settings-ring-tone = 着信音
# The ring tones' names.
settings-ring-tone-chime = チャイム
settings-ring-tone-bell = ベル
settings-ring-tone-marimba = マリンバ
settings-ring-tone-beeps = ビープ
settings-ring-tone-soft = ソフト
settings-ring-play = 着信音を再生
settings-ring-volume = 着信音量
settings-ring-volume-note = 着信が鳴るときの音量です。
settings-speaker = スピーカー
settings-speaker-note = 着信が鳴り、インターネット通話では相手の声が聞こえる出力先です。
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = このコンピュータにハードウェアのビデオエンコーダがないときに、カメラの映像をエンコードします。オンにすると foon が Cisco からダウンロードします。
settings-openh264-downloading = Cisco から OpenH264 をダウンロードしています…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 をダウンロードできませんでした：{ $error }
settings-appearance = 外観
settings-appearance-system = システムに従う
settings-appearance-light = ライト
settings-appearance-dark = ダーク
settings-colors = カラー
settings-system-accent = システムのアクセントカラーを使用
settings-omarchy-note = 「{ $theme }」のアクセントからカラーを作成しています。
settings-system-accent-note = システムのアクセントカラーからカラーを作成しています。
settings-system-accent-none = システムにアクセントカラーがないため、foonは下で選択したカラーを使用しています。
settings-accent-chosen-note = 下で選択したカラーからカラーを作成しています。
settings-controls = コントロール
settings-overlay = コントロールをフローティング表示
settings-overlay-note = 通話のボタンは映像の上に浮かび、ポインタが止まっているあいだや、ウインドウの外にあるあいだはスライドして隠れます。オフにすると、ウインドウ下部のバーに表示されたままになります。
settings-overlay-delay = 隠すまでの時間
settings-overlay-delay-note = 通話の上でポインタが止まってから、ボタンがスライドして隠れるまでの時間です。
settings-seconds = { $seconds }秒
settings-transparency = 透明度
settings-transparency-note = フローティングコントロール越しに映像が透けて見える度合いです。
settings-percent = { $percent }%
settings-corner-radius = 角の半径
settings-corner-radius-note = ダイアログとフローティングコントロールに適用されます。
settings-pixels = { $pixels } px
settings-animations = アニメーション
settings-animations-note = バーやパネルのスライド、ダイアログの拡大、弾むボタン。
settings-animations-reduced = システムで動きを減らす設定がオンのあいだはオフになります。
