# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Русский

## Common

common-cancel = Отменить
common-close = Закрыть
common-more = Ещё
overlay-keep-shown = Закрепить элементы управления
overlay-auto-hide = Показывать элементы управления поверх изображения

## Calls

action-call = Позвонить
action-mute = Выключить звук
action-unmute = Включить звук
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Здесь нет компьютеров, принимающих звонки
call-calling = Вызов…
call-ringing = Звонит…
call-incoming = Звонит вам
call-in-call = Идёт звонок
call-accept = Принять
call-decline = Отклонить
call-hang-up = Завершить
call-camera = Камера
call-camera-off = Камера выключена
call-interrupted = Связь прерывается…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Звук микрофона не доходит до звонка: { $error }
call-speakers-error = Звук звонка не доходит до ваших динамиков: { $error }
call-microphone-silent = Микрофон молчит. Проверьте, что он включён и громкость прибавлена.
avb-pipewire-alsa = Установите pipewire-alsa, чтобы потоки AVB могли использовать микрофон и динамики звукового сервера.
call-ended = Звонок завершён
call-declined = Отклонено
call-busy = Занято, попробуйте позже
call-no-answer = Нет ответа
call-unreachable = Не удалось связаться
call-unavailable = Не принимает звонки
call-missed = Пропущенный звонок
call-hung-up = Завершил звонок
call-lost = Связь потеряна

## Settings

settings-title = Настройки
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (сборка для разработки, { $build })
settings-avb-interface = Интерфейс AVB
settings-avb-off = Выкл.
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (только просмотр: нет часов PTP)
settings-avb-off-mac = { $interface } (только просмотр: AVB выключен)
settings-avb-calls = Видеозвонки
settings-avb-calls-note = Звоните другим компьютерам в этой сети, на которых в foon включены звонки, и принимайте их звонки. foon открывается, когда поступает звонок. Звонки передают камеру и звук обеих сторон. Без наушников другая сторона может слышать саму себя.
settings-avb-calls-note-mac = Звоните другим компьютерам в этой сети, на которых в foon включены звонки, и принимайте их звонки. Пока звонки включены, foon запускается при входе в систему и остаётся открытым без окна, чтобы звонить, когда поступает звонок. Звонки передают камеру и звук обеих сторон. Без наушников другая сторона может слышать саму себя.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } отправляет тишину: { $error }
settings-avb-audio-error-input = { $stream } нигде не воспроизводится: { $error }
settings-avb-call-name = Имя в звонках
settings-avb-call-name-note = Под этим именем этот компьютер видят другие. Если оставить пустым, это имя компьютера, { $name }.
avb-could-not-start = Не удалось использовать { $interface }: { $error }

## foon's own

app-name = foon
