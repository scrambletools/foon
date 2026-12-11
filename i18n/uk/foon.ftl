# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Українська

## Common

common-cancel = Скасувати
common-close = Закрити
common-more = Ще
overlay-keep-shown = Закріпити елементи керування
overlay-auto-hide = Показувати елементи керування поверх зображення

## Calls

action-call = Зателефонувати
action-mute = Вимкнути звук
action-unmute = Увімкнути звук
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Тут немає комп’ютерів, які приймають дзвінки
call-calling = Виклик…
call-ringing = Дзвонить…
call-incoming = Телефонує вам
call-in-call = Триває дзвінок
call-accept = Прийняти
call-decline = Відхилити
call-hang-up = Завершити
call-camera = Камера
call-camera-off = Камеру вимкнено
call-interrupted = Зв’язок переривається…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Звук мікрофона не доходить до дзвінка: { $error }
call-speakers-error = Звук дзвінка не доходить до ваших динаміків: { $error }
call-microphone-silent = Мікрофон мовчить. Перевірте, що його ввімкнено й гучність додано.
avb-pipewire-alsa = Установіть pipewire-alsa, щоб потоки AVB могли використовувати мікрофон і динаміки звукового сервера.
call-ended = Дзвінок завершено
call-declined = Відхилено
call-busy = Зайнято, спробуйте пізніше
call-no-answer = Немає відповіді
call-unreachable = Не вдалося зв’язатися
call-unavailable = Не приймає дзвінки
call-missed = Пропущений дзвінок
call-hung-up = Завершив дзвінок
call-lost = Зв’язок втрачено

## Settings

settings-title = Параметри
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (збірка для розробки, { $build })
settings-avb-interface = Інтерфейс AVB
settings-avb-off = Вимкнено
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (лише перегляд: немає годинника PTP)
settings-avb-off-mac = { $interface } (лише перегляд: AVB вимкнено)
settings-avb-calls = Відеодзвінки
settings-avb-calls-note = Телефонуйте іншим комп’ютерам у цій мережі, на яких у foon увімкнено дзвінки, і приймайте їхні дзвінки. foon відкривається, коли надходить дзвінок. Дзвінки передають камеру й звук обох сторін. Без навушників інша сторона може чути саму себе.
settings-avb-calls-note-mac = Телефонуйте іншим комп’ютерам у цій мережі, на яких у foon увімкнено дзвінки, і приймайте їхні дзвінки. Поки дзвінки ввімкнено, foon запускається під час входу в систему й лишається відкритим без вікна, щоб дзвонити, коли надходить дзвінок. Дзвінки передають камеру й звук обох сторін. Без навушників інша сторона може чути саму себе.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } надсилає тишу: { $error }
settings-avb-audio-error-input = { $stream } ніде не відтворюється: { $error }
settings-avb-call-name = Ім’я в дзвінках
settings-avb-call-name-note = Під цим ім’ям цей комп’ютер бачать інші. Якщо залишити порожнім, це ім’я комп’ютера, { $name }.
avb-could-not-start = Не вдалося використати { $interface }: { $error }

## foon's own

app-name = foon
