# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = 한국어

## Common

common-cancel = 취소
common-close = 닫기
common-more = 더 보기
overlay-keep-shown = 컨트롤 고정
overlay-auto-hide = 컨트롤을 영상 위에 띄우기

## Calls

action-call = 통화
action-mute = 음소거
action-unmute = 음소거 해제
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = 여기에는 통화를 받는 컴퓨터가 없습니다
call-calling = 거는 중…
call-ringing = 신호 가는 중…
call-incoming = 전화가 왔습니다
call-incoming-soon = 전화가 오고 있습니다…
call-in-call = 통화 중
call-accept = 받기
call-decline = 거절
call-hang-up = 끊기
call-camera = 카메라
call-camera-off = 카메라 꺼짐
call-preview-switch = 벨이 울리는 동안 상대방이 나를 보고 듣게 하기
call-previewing = 상대방에게 영상과 음성이 전송되고 있습니다
call-preview-incoming = 받기 전까지는 상대방에게 영상과 음성이 전송되지 않습니다
call-interrupted = 연결이 불안정합니다…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = 마이크 소리가 통화에 전달되지 않습니다: { $error }
call-speakers-error = 통화 소리가 스피커에 전달되지 않습니다: { $error }
call-microphone-silent = 마이크에서 소리가 들어오지 않습니다. 마이크가 켜져 있고 볼륨이 올라가 있는지 확인하세요.
avb-pipewire-alsa = pipewire-alsa를 설치하면 AVB 스트림이 사운드 서버의 마이크와 스피커를 쓸 수 있습니다.
call-ended = 통화가 끝났습니다
call-declined = 거절됨
call-busy = 통화 중입니다. 나중에 다시 시도하세요
call-no-answer = 응답 없음
call-unreachable = 연결할 수 없음
call-unavailable = 통화를 받지 않음
call-missed = 부재중 통화
call-hung-up = 상대가 끊음
call-lost = 연결이 끊어졌습니다

## Settings

settings-title = 설정
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = 일반
settings-tab-sound = 소리
settings-tab-network = 네트워크
settings-tab-internet = 인터넷
settings-tab-appearance = 모양
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (개발 빌드, { $build })
settings-avb-interface = AVB 인터페이스
settings-avb-off = 끔
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (목록만: PTP 클록 없음)
settings-avb-off-mac = { $interface } (목록만: AVB 꺼짐)
settings-avb-calls = 영상 통화
settings-avb-calls-note = 이 네트워크에서 foon의 통화를 켠 다른 컴퓨터에 전화를 걸고, 그 컴퓨터의 전화를 받습니다. 전화가 오면 foon이 열립니다. 통화는 양쪽의 카메라와 소리를 전합니다. 헤드폰 없이 쓰면 상대가 자기 목소리를 들을 수 있습니다.
settings-avb-calls-note-mac = 이 네트워크에서 foon의 통화를 켠 다른 컴퓨터에 전화를 걸고, 그 컴퓨터의 전화를 받습니다. 통화가 켜져 있는 동안 foon은 로그인할 때 시작되어 창 없이 열려 있으므로, 전화가 오면 울립니다. 통화는 양쪽의 카메라와 소리를 전합니다. 헤드폰 없이 쓰면 상대가 자기 목소리를 들을 수 있습니다.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream }에서 무음을 보내고 있습니다: { $error }
settings-avb-audio-error-input = { $stream }이(가) 어디에서도 재생되지 않습니다: { $error }
settings-avb-call-name = 통화에서 쓸 이름
settings-avb-call-name-note = 다른 컴퓨터에 이 컴퓨터가 표시되는 이름입니다. 비워 두면 이 컴퓨터의 이름인 { $name }입니다.
settings-call-name-note-phone = 통화에서 다른 사람에게 표시되는 이름입니다. 비워 두면 이 휴대전화의 이름인 { $name }입니다.
avb-could-not-start = { $interface }을(를) 사용할 수 없습니다: { $error }
avb-not-installed = 사용할 수 없습니다. 이 네트워크의 컴퓨터에 전화하려면 foon.run에서 { $packages } 패키지를 설치하세요.

## foon's own

app-name = foon
usage-help =
    사용법: foon [OPTION]

    이 AVB 네트워크의 다른 컴퓨터와 영상 통화를 합니다. 전화는 실행 중인
    foon에서 울리며, 필요하면 foon이 시작됩니다.

    옵션:
      -h, --help        이 도움말 보기
      -V, --version     버전 보기
          --interfaces  유선 인터페이스와, 각 인터페이스에서 foon이 통화를
                        받을 수 있는지 보기
settings-call-interface-note = foon이 다른 컴퓨터를 찾는 유선 포트입니다. 통화하려면 Intel I210 같은 PTP 하드웨어 클록이 있는 포트가 필요합니다.
settings-call-interface-note-mac = foon이 다른 컴퓨터를 찾는 유선 포트입니다. 통화는 이 Mac 자체의 AVB 엔티티를 거치므로, 오디오 MIDI 설정의 네트워크 기기 브라우저에서 이 포트의 AVB를 켜야 합니다.
home-title = 통화
mirror-title = 내 모습 확인
mirror-none = 카메라를 찾을 수 없습니다.
mirror-error = 카메라를 열 수 없습니다: { $error }
home-calls-off = 통화가 꺼져 있습니다. 여기 있는 다른 컴퓨터에 전화를 걸고 그 컴퓨터의 전화를 받으려면 설정에서 통화를 켜세요.
home-no-interface = 설정에서 다른 컴퓨터가 연결된 유선 포트를 고르세요.
settings-tray = 트레이 아이콘
settings-tray-note = 창을 닫아도 foon이 트레이에 남아 있으므로 전화가 계속 울립니다. 그 메뉴로 foon을 열고 다른 컴퓨터에 전화를 걸 수 있습니다.
settings-tray-mac = 메뉴 막대 항목
settings-tray-note-mac = 창을 닫아도 foon이 메뉴 막대에 남아 있으므로 전화가 계속 울립니다. 그 메뉴로 foon을 열고 다른 컴퓨터에 전화를 걸 수 있습니다.
settings-update-held = 통화가 끝날 때까지 업데이트를 기다립니다.
tray-open = foon 열기
tray-call = { $name }에 전화 걸기
tray-quit = foon 종료
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = foon에 관하여
menu-settings = 설정…
menu-services = 서비스
menu-hide = foon 가리기
menu-hide-others = 기타 가리기
menu-show-all = 모두 보기
menu-edit = 편집
menu-cut = 오려두기
menu-copy = 복사하기
menu-paste = 붙여넣기
menu-select-all = 모두 선택
menu-window = 윈도우
menu-minimize = 최소화
menu-zoom = 확대/축소
menu-front = 모두 앞으로 가져오기
settings-camera = 카메라
settings-camera-note = 통화에서 보낼 카메라입니다. avb-endpointd가 이 컴퓨터의 AVB 엔티티에서 보냅니다.
settings-camera-none = 이 포트에서 avb-endpointd가 나열하는 카메라가 없으므로 통화에서 영상을 보내지 않습니다.
settings-camera-note-mac = 통화에서 보낼 카메라입니다. foon이 인코딩하여 이 Mac 자체의 AVB 엔티티에서 보냅니다.
settings-camera-none-mac = 카메라를 찾을 수 없으므로 통화에서 영상을 보내지 않습니다.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = 이 네트워크에서
home-internet-section = 인터넷을 통해
home-link-field = 통화 링크 붙여 넣기
home-link-unreadable = foon 통화 링크가 아닙니다.
home-links-note = 통화 링크를 만들어 연락받고 싶은 사람에게 보내세요. 링크가 있는 사람은 누구나 링크가 만료되거나 내가 철회할 때까지 이 컴퓨터로 전화를 걸 수 있습니다.
home-links-note-phone = 통화 링크를 만들어 연락받고 싶은 사람에게 보내세요. 링크가 있는 사람은 누구나 링크가 만료되거나 내가 철회할 때까지 나에게 전화를 걸 수 있습니다.
home-link-make = 링크 만들기
home-link-lasting-hour = 1시간
home-link-lasting-day = 1일
home-link-lasting-week = 1주일
home-link-lasting-always = 철회할 때까지
home-link-copy = 링크 복사
home-link-copied = 복사됨
home-link-withdraw = 링크 철회
home-link-previews = 받기 전에 발신자 보고 듣기
home-computer-previews = 받기 전에 발신자 보고 듣기
home-link-ends-minutes = { $count ->
   *[other] { $count }분 후 만료
}
home-link-ends-hours = { $count ->
   *[other] { $count }시간 후 만료
}
home-link-ends-days = { $count ->
   *[other] { $count }일 후 만료
}
home-mailbox-connecting = 통화 서비스에 연결하는 중…
home-mailbox-down = 통화 서비스에 연결할 수 없어 내 링크로 오는 전화가 여기서 울리지 않습니다. 다시 시도하는 중…
home-too-many-links = 만들 수 있는 링크를 모두 만들었습니다. 먼저 링크 하나를 철회하세요.
# $error is the system's own words, often in English.
internet-could-not-start = 인터넷 통화를 시작할 수 없습니다: { $error }
call-camera-none = 카메라를 찾을 수 없으므로 이 통화에서 영상을 보내지 않습니다.
call-camera-error = 카메라 영상이 통화에 전달되지 않습니다: { $error }
settings-internet-calls = 인터넷 통화
settings-internet-calls-note = foon의 통화 서비스를 거쳐, 인터넷을 통해 통화 링크로 전화를 걸고 받습니다.
settings-ring-while-closed = foon이 닫혀 있어도 울리기
settings-ring-while-closed-note = 누군가 전화를 걸면 Google 푸시 서비스가 휴대전화를 깨웁니다. 누가 어떤 링크로 거는지는 전달되지 않습니다.
settings-ring-while-closed-note-apple = 누군가 전화를 걸면 Apple 푸시 서비스가 휴대전화를 깨웁니다. 누가 어떤 링크로 거는지는 전달되지 않습니다.
settings-ring-while-closed-note-computer = 누군가 전화를 걸면 Google 푸시 서비스가 컴퓨터를 깨웁니다. 누가 어떤 링크로 거는지는 전달되지 않습니다.
settings-internet-camera = 인터넷 통화에 쓸 카메라
settings-internet-camera-none = 카메라를 찾을 수 없으므로 인터넷 통화에서 영상을 보내지 않습니다.
settings-quality = 인터넷 통화 화질
settings-quality-note = 화질을 낮추면 보내고 받는 데이터가 모두 줄어듭니다. 통화 중에 바꾸면 내가 보내는 영상만 달라집니다.
settings-quality-full = 카메라 최대 해상도
settings-quality-medium = 중간(최대 720p)
settings-quality-saver = 데이터 절약
settings-internet-microphone = 인터넷 통화에 쓸 마이크
settings-internet-service = 통화 서비스
settings-internet-service-note = 통화 링크의 호출이 거쳐 가는 서비스로, foon의 서비스나 직접 운영하는 서비스입니다. 같은 서비스를 지정한 컴퓨터끼리만 전화가 울립니다.
settings-microphone-default = 시스템 기본값
settings-ring-tone = 벨소리
# The ring tones' names.
settings-ring-tone-chime = 차임
settings-ring-tone-bell = 벨
settings-ring-tone-marimba = 마림바
settings-ring-tone-beeps = 비프음
settings-ring-tone-soft = 소프트
settings-ring-play = 벨소리 재생
settings-ring-volume = 벨소리 음량
settings-ring-volume-note = 전화가 울리는 소리의 크기입니다.
settings-speaker = 스피커
settings-speaker-note = 전화가 울리고, 인터넷 통화에서 상대방 목소리가 들리는 곳입니다.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = 이 컴퓨터에 하드웨어 비디오 인코더가 없을 때 카메라 영상을 인코딩합니다. 켜면 foon이 Cisco에서 내려받습니다.
settings-openh264-downloading = Cisco에서 OpenH264를 내려받는 중…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264를 내려받을 수 없습니다: { $error }
settings-appearance = 모양
settings-appearance-system = 시스템 설정 따르기
settings-appearance-light = 라이트
settings-appearance-dark = 다크
settings-colors = 색상
settings-system-accent = 시스템 강조 색상 사용
settings-omarchy-note = “{ $theme }”의 강조 색상으로 색상을 만듭니다.
settings-system-accent-note = 시스템 강조 색상으로 색상을 만듭니다.
settings-system-accent-none = 시스템에 강조 색상이 없어 foon는 아래에서 선택한 색상을 사용합니다.
settings-accent-chosen-note = 아래에서 선택한 색상으로 색상을 만듭니다.
settings-controls = 컨트롤
settings-overlay = 컨트롤 띄우기
settings-overlay-note = 통화 버튼이 영상 위에 떠 있으며, 포인터가 멈춰 있거나 창 밖에 있는 동안에는 밀려나듯 사라집니다. 끄면 창 아래쪽 막대에 계속 표시됩니다.
settings-overlay-delay = 숨기기까지
settings-overlay-delay-note = 통화 화면 위에서 포인터가 멈춘 뒤 버튼이 사라질 때까지의 시간입니다.
settings-seconds = { $seconds }초
settings-transparency = 투명도
settings-transparency-note = 떠 있는 컨트롤을 통해 영상이 비치는 정도입니다.
settings-percent = { $percent }%
settings-corner-radius = 모서리 반경
settings-corner-radius-note = 대화상자와 떠 있는 컨트롤에 적용됩니다.
settings-pixels = { $pixels }px
settings-animations = 애니메이션
settings-animations-note = 미끄러지는 막대와 패널, 커지는 대화상자, 튕기는 버튼.
settings-animations-reduced = 시스템에서 동작 줄이기를 요청하는 동안에는 꺼집니다.
