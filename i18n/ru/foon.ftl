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
call-incoming-soon = Поступает звонок…
call-in-call = Идёт звонок
call-accept = Принять
call-decline = Отклонить
call-hang-up = Завершить
call-camera = Камера
call-camera-off = Камера выключена
call-preview-switch = Разрешить видеть и слышать меня во время вызова
call-previewing = Вас видят и слышат
call-preview-incoming = Вас не видят и не слышат, пока вы не примете вызов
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Общие
settings-tab-sound = Звук
settings-tab-network = Сеть
settings-tab-internet = Интернет
settings-tab-appearance = Оформление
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
settings-call-name-note-phone = Под этим именем вас видят в звонках. Если оставить пустым, это имя телефона, { $name }.
avb-could-not-start = Не удалось использовать { $interface }: { $error }
avb-not-installed = Недоступно. Чтобы звонить компьютерам в этой сети, установите { $packages } с сайта foon.run.

## foon's own

app-name = foon
usage-help =
    Использование: foon [ПАРАМЕТР]

    Видеозвонки с другими компьютерами в этой сети AVB. Звонки поступают
    в запущенный foon; если он не запущен, он запустится.

    Параметры:
      -h, --help        Показать эту справку
      -V, --version     Показать версию
          --interfaces  Показать проводные интерфейсы и то, может ли foon
                        принимать на них звонки
settings-call-interface-note = Проводной порт, через который foon находит другие компьютеры. Для звонков нужен порт с аппаратными часами PTP, например как у Intel I210.
settings-call-interface-note-mac = Проводной порт, через который foon находит другие компьютеры. Звонки идут через собственную сущность AVB этого Mac, поэтому для порта нужно включить AVB в окне поиска сетевых устройств программы «Настройка Audio-MIDI».
home-title = Звонки
mirror-title = Проверить, как вы выглядите
mirror-none = Камера не найдена.
mirror-error = Не удалось открыть камеру: { $error }
home-calls-off = Звонки выключены. Включите их в настройках, чтобы звонить другим компьютерам здесь и принимать их звонки.
home-no-interface = Выберите в настройках проводной порт, к которому подключены другие компьютеры.
settings-tray = Значок в трее
settings-tray-note = foon остаётся в трее после закрытия окна, поэтому звонки по-прежнему поступают. Из его меню можно открыть foon и позвонить другим компьютерам.
settings-tray-mac = Значок в строке меню
settings-tray-note-mac = foon остаётся в строке меню после закрытия окна, поэтому звонки по-прежнему поступают. Из его меню можно открыть foon и позвонить другим компьютерам.
settings-update-held = Обновление подождёт, пока не закончится звонок.
tray-open = Открыть foon
tray-call = Позвонить { $name }
tray-quit = Завершить foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = О программе foon
menu-settings = Настройки…
menu-services = Службы
menu-hide = Скрыть foon
menu-hide-others = Скрыть остальные
menu-show-all = Показать все
menu-edit = Правка
menu-cut = Вырезать
menu-copy = Скопировать
menu-paste = Вставить
menu-select-all = Выбрать все
menu-window = Окно
menu-minimize = Свернуть
menu-zoom = Изменить масштаб
menu-front = Все окна на передний план
settings-camera = Камера
settings-camera-note = Камера, которую передают звонки. avb-endpointd отправляет её из сущности AVB этого компьютера.
settings-camera-none = avb-endpointd не показывает ни одной камеры на этом порту, поэтому звонки не передают изображение.
settings-camera-note-mac = Камера, которую передают звонки; foon кодирует её изображение и отправляет его из собственной сущности AVB этого Mac.
settings-camera-none-mac = Камера не найдена, поэтому звонки не передают изображение.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = В этой сети
home-internet-section = Через интернет
home-link-field = Вставьте ссылку для звонка
home-link-unreadable = Это не ссылка для звонка foon.
home-links-note = Создайте ссылку для звонка и отправьте её тем, от кого ждёте звонка. Любой, у кого она есть, может позвонить на этот компьютер, пока она не истечёт или пока вы её не отзовёте.
home-links-note-phone = Создайте ссылку для звонка и отправьте её тем, от кого ждёте звонка. Любой, у кого она есть, может вам позвонить, пока она не истечёт или пока вы её не отзовёте.
home-link-make = Создать ссылку
home-link-lasting-hour = На час
home-link-lasting-day = На день
home-link-lasting-week = На неделю
home-link-lasting-always = До отзыва
home-link-copy = Копировать ссылку
home-link-copied = Скопировано
home-link-withdraw = Отозвать ссылку
home-link-previews = Видеть и слышать звонящего до ответа
home-computer-previews = Видеть и слышать звонящего до ответа
home-link-ends-minutes = { $count ->
    [1] Истекает через минуту
    [one] Истекает через { $count } минуту
    [few] Истекает через { $count } минуты
    [many] Истекает через { $count } минут
   *[other] Истекает через { $count } минуты
}
home-link-ends-hours = { $count ->
    [1] Истекает через час
    [one] Истекает через { $count } час
    [few] Истекает через { $count } часа
    [many] Истекает через { $count } часов
   *[other] Истекает через { $count } часа
}
home-link-ends-days = { $count ->
    [1] Истекает через день
    [one] Истекает через { $count } день
    [few] Истекает через { $count } дня
    [many] Истекает через { $count } дней
   *[other] Истекает через { $count } дня
}
home-mailbox-connecting = Подключение к службе звонков…
home-mailbox-down = Не удаётся связаться со службой звонков, поэтому ваши ссылки не могут вызвать этот компьютер. Повторная попытка…
home-too-many-links = У вас уже столько ссылок, сколько можно создать. Сначала отзовите одну.
# $error is the system's own words, often in English.
internet-could-not-start = Не удалось запустить звонки через интернет: { $error }
call-camera-none = Камера не найдена, поэтому звонок не передаёт изображение.
call-camera-error = Изображение камеры не доходит до звонка: { $error }
settings-internet-calls = Звонки через интернет
settings-internet-calls-note = Звоните и принимайте звонки по ссылкам для звонков через интернет с помощью службы звонков foon.
settings-ring-while-closed = Звонить, когда foon закрыт
settings-ring-while-closed-note = Когда кто-то звонит, служба уведомлений Google будит телефон. Ей не сообщается, кто звонит и по какой ссылке.
settings-ring-while-closed-note-apple = Когда кто-то звонит, служба уведомлений Apple будит телефон. Ей не сообщается, кто звонит и по какой ссылке.
settings-ring-while-closed-note-computer = Когда кто-то звонит, служба уведомлений Google будит компьютер. Ей не сообщается, кто звонит и по какой ссылке.
settings-internet-camera = Камера для звонков через интернет
settings-internet-camera-none = Камера не найдена, поэтому звонки через интернет не передают изображение.
settings-quality = Качество звонков через интернет
settings-quality-note = При более низком качестве расходуется меньше трафика в обе стороны. Во время звонка меняется только то, что отправляете вы.
settings-quality-full = Полное разрешение камеры
settings-quality-medium = Среднее (до 720p)
settings-quality-saver = Экономия трафика
settings-internet-microphone = Микрофон для звонков через интернет
settings-internet-service = Служба звонков
settings-internet-service-note = Служба, через которую ваши ссылки для звонков вызывают компьютер: служба foon или запущенная вами. Звонки проходят только между компьютерами, в которых указана одна и та же служба.
settings-microphone-default = Системный по умолчанию
settings-ring-tone = Мелодия звонка
# The ring tones' names.
settings-ring-tone-chime = Перезвон
settings-ring-tone-bell = Колокольчик
settings-ring-tone-marimba = Маримба
settings-ring-tone-beeps = Пиканье
settings-ring-tone-soft = Мягкая
settings-ring-play = Прослушать мелодию звонка
settings-ring-volume = Громкость звонка
settings-ring-volume-note = Насколько громко звучит сигнал, когда поступает звонок.
settings-speaker = Динамик
settings-speaker-note = Где звучит сигнал, когда поступает звонок, и где вы слышите другую сторону в звонках через интернет.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Кодирует изображение с вашей камеры, если у этого компьютера нет аппаратного видеокодировщика. foon скачивает его у Cisco, когда вы его включаете.
settings-openh264-downloading = Скачивание OpenH264 у Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Не удалось скачать OpenH264: { $error }
settings-appearance = Оформление
settings-appearance-system = Как в системе
settings-appearance-light = Светлое
settings-appearance-dark = Тёмное
settings-colors = Цвета
settings-system-accent = Использовать акцентный цвет системы
settings-omarchy-note = Цвета строятся на основе акцентного цвета темы «{ $theme }».
settings-system-accent-note = Цвета строятся на основе акцентного цвета системы.
settings-system-accent-none = В системе нет акцентного цвета, поэтому foon использует цвет, выбранный ниже.
settings-accent-chosen-note = Цвета строятся на основе цвета, выбранного ниже.
settings-controls = Элементы управления
settings-overlay = Плавающие элементы управления
settings-overlay-note = Кнопки звонка располагаются поверх изображения и скрываются, когда указатель неподвижен или находится вне окна. Если выключить, они остаются на панели внизу окна.
settings-overlay-delay = Скрывать через
settings-overlay-delay-note = Сколько указатель должен пробыть неподвижно над звонком, прежде чем его кнопки скроются.
settings-seconds = { $seconds } с
settings-transparency = Прозрачность
settings-transparency-note = Насколько изображение просвечивает сквозь плавающие элементы управления.
settings-percent = { $percent }%
settings-corner-radius = Радиус скругления
settings-corner-radius-note = Для диалогов и плавающих элементов управления.
settings-pixels = { $pixels } px
settings-animations = Анимация
settings-animations-note = Выдвижные полосы и панели, раскрывающиеся диалоги и пружинящие кнопки.
settings-animations-reduced = Отключена, пока в системе включено уменьшение движения.
