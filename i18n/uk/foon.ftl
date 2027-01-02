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
call-incoming-soon = Надходить дзвінок…
call-in-call = Триває дзвінок
call-accept = Прийняти
call-decline = Відхилити
call-hang-up = Завершити
call-camera = Камера
call-camera-off = Камеру вимкнено
call-preview-switch = Дозволити бачити й чути мене під час виклику
call-previewing = Вас бачать і чують
call-preview-incoming = Вас не бачать і не чують, доки ви не приймете виклик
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Загальні
settings-tab-sound = Звук
settings-tab-network = Мережа
settings-tab-internet = Інтернет
settings-tab-appearance = Оформлення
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
settings-call-name-note-phone = Під цим ім’ям вас бачать у дзвінках. Якщо залишити порожнім, це ім’я телефону, { $name }.
avb-could-not-start = Не вдалося використати { $interface }: { $error }
avb-not-installed = Недоступно. Щоб телефонувати комп’ютерам у цій мережі, установіть { $packages } із сайту foon.run.

## foon's own

app-name = foon
usage-help =
    Використання: foon [ПАРАМЕТР]

    Відеодзвінки з іншими комп’ютерами в цій мережі AVB. Дзвінки надходять
    до запущеного foon; якщо його не запущено, він запуститься.

    Параметри:
      -h, --help        Показати цю довідку
      -V, --version     Показати версію
          --interfaces  Показати дротові інтерфейси та чи може foon
                        приймати на них дзвінки
settings-call-interface-note = Дротовий порт, через який foon знаходить інші комп’ютери. Для дзвінків потрібен порт з апаратним годинником PTP, як-от в Intel I210.
settings-call-interface-note-mac = Дротовий порт, через який foon знаходить інші комп’ютери. Дзвінки йдуть через власну сутність AVB цього Mac, тож для порту потрібно ввімкнути AVB в переглядачі мережевих пристроїв програми «Конфігуратор Audio-MIDI».
home-title = Дзвінки
mirror-title = Перевірити, який ви маєте вигляд
mirror-none = Камеру не знайдено.
mirror-error = Не вдалося відкрити камеру: { $error }
home-calls-off = Дзвінки вимкнено. Увімкніть їх у параметрах, щоб телефонувати іншим комп’ютерам тут і приймати їхні дзвінки.
home-no-interface = Виберіть у параметрах дротовий порт, до якого підключено інші комп’ютери.
settings-tray = Значок у треї
settings-tray-note = foon лишається в треї після закриття вікна, тож дзвінки й далі надходять. З його меню можна відкрити foon і зателефонувати іншим комп’ютерам.
settings-tray-mac = Значок у рядку меню
settings-tray-note-mac = foon лишається в рядку меню після закриття вікна, тож дзвінки й далі надходять. З його меню можна відкрити foon і зателефонувати іншим комп’ютерам.
settings-update-held = Оновлення зачекає, доки не завершиться дзвінок.
tray-open = Відкрити foon
tray-call = Зателефонувати { $name }
tray-quit = Вийти з foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Про foon
menu-settings = Параметри…
menu-services = Послуги
menu-hide = Сховати foon
menu-hide-others = Сховати інші
menu-show-all = Показати всі
menu-edit = Редагування
menu-cut = Вирізати
menu-copy = Скопіювати
menu-paste = Вставити
menu-select-all = Вибрати все
menu-window = Вікно
menu-minimize = Згорнути
menu-zoom = Масштаб
menu-front = Усі на передній план
settings-camera = Камера
settings-camera-note = Камера, яку передають дзвінки. avb-endpointd надсилає її із сутності AVB цього комп’ютера.
settings-camera-none = avb-endpointd не показує жодної камери на цьому порту, тож дзвінки не передають зображення.
settings-camera-note-mac = Камера, яку передають дзвінки; foon кодує її зображення й надсилає його із власної сутності AVB цього Mac.
settings-camera-none-mac = Камеру не знайдено, тож дзвінки не передають зображення.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = У цій мережі
home-internet-section = Через інтернет
home-link-field = Вставте посилання для дзвінка
home-link-unreadable = Це не посилання для дзвінка foon.
home-links-note = Створіть посилання для дзвінка й надішліть його тим, від кого чекаєте дзвінка. Будь-хто, у кого воно є, може зателефонувати на цей комп’ютер, доки воно не спливе або доки ви його не відкличете.
home-links-note-phone = Створіть посилання для дзвінка й надішліть його тим, від кого чекаєте дзвінка. Будь-хто, у кого воно є, може вам зателефонувати, доки воно не спливе або доки ви його не відкличете.
home-link-make = Створити посилання
home-link-lasting-hour = На годину
home-link-lasting-day = На день
home-link-lasting-week = На тиждень
home-link-lasting-always = До відкликання
home-link-copy = Копіювати посилання
home-link-copied = Скопійовано
home-link-withdraw = Відкликати посилання
home-link-previews = Бачити й чути того, хто телефонує, до відповіді
home-computer-previews = Бачити й чути того, хто телефонує, до відповіді
home-link-ends-minutes = { $count ->
    [1] Спливає через хвилину
    [one] Спливає через { $count } хвилину
    [few] Спливає через { $count } хвилини
    [many] Спливає через { $count } хвилин
   *[other] Спливає через { $count } хвилини
}
home-link-ends-hours = { $count ->
    [1] Спливає через годину
    [one] Спливає через { $count } годину
    [few] Спливає через { $count } години
    [many] Спливає через { $count } годин
   *[other] Спливає через { $count } години
}
home-link-ends-days = { $count ->
    [1] Спливає через день
    [one] Спливає через { $count } день
    [few] Спливає через { $count } дні
    [many] Спливає через { $count } днів
   *[other] Спливає через { $count } дня
}
home-mailbox-connecting = Підключення до служби дзвінків…
home-mailbox-down = Не вдається зв’язатися зі службою дзвінків, тож ваші посилання не можуть викликати цей комп’ютер. Повторна спроба…
home-too-many-links = У вас уже стільки посилань, скільки можна створити. Спочатку відкличте одне.
# $error is the system's own words, often in English.
internet-could-not-start = Не вдалося запустити дзвінки через інтернет: { $error }
call-camera-none = Камеру не знайдено, тож дзвінок не передає зображення.
call-camera-error = Зображення камери не доходить до дзвінка: { $error }
settings-internet-calls = Дзвінки через інтернет
settings-internet-calls-note = Телефонуйте й приймайте дзвінки за посиланнями для дзвінків через інтернет за допомогою служби дзвінків foon.
settings-ring-while-closed = Дзвонити, коли foon закрито
settings-ring-while-closed-note = Коли хтось телефонує, служба сповіщень Google будить телефон. Їй не повідомляється, хто телефонує й за яким посиланням.
settings-ring-while-closed-note-apple = Коли хтось телефонує, служба сповіщень Apple будить телефон. Їй не повідомляється, хто телефонує й за яким посиланням.
settings-ring-while-closed-note-computer = Коли хтось телефонує, служба сповіщень Google будить комп’ютер. Їй не повідомляється, хто телефонує й за яким посиланням.
settings-internet-camera = Камера для дзвінків через інтернет
settings-internet-camera-none = Камеру не знайдено, тож дзвінки через інтернет не передають зображення.
settings-quality = Якість дзвінків через інтернет
settings-quality-note = За нижчої якості витрачається менше даних в обидва боки. Під час дзвінка змінюється лише те, що надсилаєте ви.
settings-quality-full = Повна роздільна здатність камери
settings-quality-medium = Середня (до 720p)
settings-quality-saver = Заощадження даних
settings-internet-microphone = Мікрофон для дзвінків через інтернет
settings-internet-service = Служба дзвінків
settings-internet-service-note = Служба, через яку ваші посилання для дзвінків викликають цей комп’ютер: власна служба foon або та, яку запускаєте ви. Дзвінки надходять лише між комп’ютерами, у яких указано ту саму службу.
settings-microphone-default = Системний за замовчуванням
settings-ring-tone = Мелодія дзвінка
# The ring tones' names.
settings-ring-tone-chime = Передзвін
settings-ring-tone-bell = Дзвоник
settings-ring-tone-marimba = Маримба
settings-ring-tone-beeps = Пікання
settings-ring-tone-soft = М’яка
settings-ring-play = Прослухати мелодію дзвінка
settings-ring-volume = Гучність дзвінка
settings-ring-volume-note = Наскільки гучно звучить сигнал, коли надходить дзвінок.
settings-speaker = Динамік
settings-speaker-note = Де звучить сигнал, коли надходить дзвінок, і де ви чуєте іншу сторону в дзвінках через інтернет.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Кодує зображення з вашої камери, якщо цей комп’ютер не має апаратного відеокодувальника. foon завантажує його з Cisco, коли ви його вмикаєте.
settings-openh264-downloading = Завантаження OpenH264 з Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Не вдалося завантажити OpenH264: { $error }
settings-appearance = Оформлення
settings-appearance-system = Як у системі
settings-appearance-light = Світле
settings-appearance-dark = Темне
settings-colors = Кольори
settings-system-accent = Використовувати акцентний колір системи
settings-omarchy-note = Кольори побудовано на основі акцентного кольору теми «{ $theme }».
settings-system-accent-note = Кольори побудовано на основі акцентного кольору системи.
settings-system-accent-none = У системі немає акцентного кольору, тому foon використовує колір, вибраний нижче.
settings-accent-chosen-note = Кольори побудовано на основі кольору, вибраного нижче.
settings-controls = Елементи керування
settings-overlay = Плаваючі елементи керування
settings-overlay-note = Кнопки дзвінка розташовуються поверх зображення й ховаються, коли вказівник нерухомий або поза вікном. Якщо вимкнути, вони лишаються на панелі внизу вікна.
settings-overlay-delay = Ховати через
settings-overlay-delay-note = Скільки вказівник має залишатися нерухомим над дзвінком, перш ніж його кнопки сховаються.
settings-seconds = { $seconds } с
settings-transparency = Прозорість
settings-transparency-note = Наскільки зображення просвічує крізь плаваючі елементи керування.
settings-percent = { $percent }%
settings-corner-radius = Радіус заокруглення
settings-corner-radius-note = Для діалогів і плаваючих елементів керування.
settings-pixels = { $pixels } px
settings-animations = Анімація
settings-animations-note = Висувні панелі, діалоги, що розгортаються, і пружні кнопки.
settings-animations-reduced = Вимкнено, поки в системі ввімкнено зменшення руху.
