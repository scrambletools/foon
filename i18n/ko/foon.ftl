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
call-in-call = 통화 중
call-accept = 받기
call-decline = 거절
call-hang-up = 끊기
call-camera = 카메라
call-camera-off = 카메라 꺼짐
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
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (개발 빌드, { $build })
settings-avb-interface = AVB 인터페이스
settings-avb-off = 끔
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (목록만: PTP 클록 없음)
settings-avb-off-mac = { $interface } (목록만: AVB 꺼짐)
settings-avb-calls = 영상 통화
settings-avb-calls-note = 이 네트워크에서 foon의 통화를 켠 다른 컴퓨터에 전화를 걸고, 그 컴퓨터의 전화를 받습니다. 전화가 오면 foon가 열립니다. 통화는 양쪽의 카메라와 소리를 전합니다. 헤드폰 없이 쓰면 상대가 자기 목소리를 들을 수 있습니다.
settings-avb-calls-note-mac = 이 네트워크에서 foon의 통화를 켠 다른 컴퓨터에 전화를 걸고, 그 컴퓨터의 전화를 받습니다. 통화가 켜져 있는 동안 foon는 로그인할 때 시작되어 창 없이 열려 있으므로, 전화가 오면 울립니다. 통화는 양쪽의 카메라와 소리를 전합니다. 헤드폰 없이 쓰면 상대가 자기 목소리를 들을 수 있습니다.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream }에서 무음을 보내고 있습니다: { $error }
settings-avb-audio-error-input = { $stream }이(가) 어디에서도 재생되지 않습니다: { $error }
settings-avb-call-name = 통화에서 쓸 이름
settings-avb-call-name-note = 다른 컴퓨터에 이 컴퓨터가 표시되는 이름입니다. 비워 두면 이 컴퓨터의 이름인 { $name }입니다.
avb-could-not-start = { $interface }을(를) 사용할 수 없습니다: { $error }

## foon's own

app-name = foon
