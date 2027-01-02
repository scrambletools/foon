# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = עברית

## Common

common-cancel = ביטול
common-close = סגירה
common-more = עוד
overlay-keep-shown = עיגון הפקדים
overlay-auto-hide = פקדים צפים מעל התמונה

## Calls

action-call = התקשרות
action-mute = השתקה
action-unmute = ביטול השתקה
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = אין כאן מחשבים שמקבלים שיחות
call-calling = מתקשר…
call-ringing = מצלצל…
call-incoming = מתקשר אליך
call-incoming-soon = שיחה בדרך…
call-in-call = בשיחה
call-accept = קבלה
call-decline = דחייה
call-hang-up = ניתוק
call-camera = מצלמה
call-camera-off = המצלמה כבויה
call-preview-switch = לאפשר להם לראות ולשמוע אותי בזמן הצלצול
call-previewing = רואים ושומעים אותך
call-preview-incoming = לא רואים ולא שומעים אותך עד שהשיחה תתקבל
call-interrupted = החיבור משתבש…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = הקול מהמיקרופון לא מגיע לשיחה: { $error }
call-speakers-error = קול השיחה לא מגיע לרמקולים: { $error }
call-microphone-silent = המיקרופון שלך שקט. בדוק שהוא פועל ושעוצמתו מוגברת.
avb-pipewire-alsa = כדאי להתקין את pipewire-alsa כדי שזרמי AVB יוכלו להשתמש במיקרופון וברמקולים של שרת הקול.
call-ended = השיחה הסתיימה
call-declined = נדחתה
call-busy = תפוס, כדאי לנסות שוב מאוחר יותר
call-no-answer = אין מענה
call-unreachable = לא ניתן היה להשיג
call-unavailable = לא מקבל שיחות
call-missed = שיחה שלא נענתה
call-hung-up = ניתק
call-lost = החיבור אבד

## Settings

settings-title = הגדרות
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = כללי
settings-tab-sound = קול
settings-tab-network = רשת
settings-tab-internet = אינטרנט
settings-tab-appearance = מראה
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (גרסת פיתוח, { $build })
settings-avb-interface = ממשק AVB
settings-avb-off = כבוי
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (הצגה בלבד: אין שעון PTP)
settings-avb-off-mac = { $interface } (הצגה בלבד: AVB כבוי)
settings-avb-calls = שיחות וידאו
settings-avb-calls-note = אפשר להתקשר למחשבים האחרים ברשת הזו שהשיחות מופעלות בהם ב־foon, ולקבל את השיחות שלהם. foon נפתח כששיחה מצלצלת. שיחות נושאות את המצלמה והקול של כל צד. בלי אוזניות, הצד השני עלול לשמוע את עצמו.
settings-avb-calls-note-mac = אפשר להתקשר למחשבים האחרים ברשת הזו שהשיחות מופעלות בהם ב־foon, ולקבל את השיחות שלהם. כל עוד השיחות מופעלות, foon מופעל בכניסה למערכת ונשאר פתוח בלי חלון, כדי שיצלצל כשמגיעה שיחה. שיחות נושאות את המצלמה והקול של כל צד. בלי אוזניות, הצד השני עלול לשמוע את עצמו.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } שולח שקט: { $error }
settings-avb-audio-error-input = { $stream } לא מתנגן בשום מקום: { $error }
settings-avb-call-name = שם בשיחות
settings-avb-call-name-note = השם שבו מחשבים אחרים רואים את המחשב הזה. אם נשאר ריק, זה שם המחשב, { $name }.
settings-call-name-note-phone = השם שאחרים רואים בשיחות. אם נשאר ריק, זה שם הטלפון, { $name }.
avb-could-not-start = לא ניתן להשתמש ב-{ $interface }: { $error }
avb-not-installed = לא זמין. כדי להתקשר למחשבים ברשת הזו, יש להתקין את { $packages } מ-foon.run.

## foon's own

app-name = foon
usage-help =
    שימוש: foon [OPTION]

    שיחות וידאו עם המחשבים האחרים ברשת ה־AVB הזו. שיחות מצלצלות ב־foon
    שכבר פועל, והוא מופעל אם צריך.

    אפשרויות:
      -h, --help        הצגת העזרה הזו
      -V, --version     הצגת הגרסה
          --interfaces  הצגת הממשקים הקוויים, והאם foon יכול לקבל
                        בהם שיחות
settings-call-interface-note = היציאה הקווית שבה foon מוצא את המחשבים האחרים. שיחות צריכות יציאה עם שעון חומרה של PTP, כמו של Intel I210.
settings-call-interface-note-mac = היציאה הקווית שבה foon מוצא את המחשבים האחרים. השיחות עוברות דרך ישות ה־AVB של ה־Mac הזה, ולשם כך צריך להפעיל AVB ליציאה הזו ב"דפדפן התקן רשת" של "הגדרת שמע MIDI".
home-title = שיחות
mirror-title = לבדוק איך רואים אותך
mirror-none = לא נמצאה מצלמה.
mirror-error = לא ניתן לפתוח את המצלמה: { $error }
home-calls-off = השיחות לא מופעלות. אפשר להפעיל אותן בהגדרות כדי להתקשר למחשבים האחרים כאן ולקבל את השיחות שלהם.
home-no-interface = יש לבחור בהגדרות את היציאה הקווית שהמחשבים האחרים מחוברים אליה.
settings-tray = סמל במגש המערכת
settings-tray-note = foon נשאר במגש המערכת כשהחלון שלו נסגר, כך ששיחות עדיין מצלצלות. התפריט שלו פותח את foon ומתקשר למחשבים האחרים.
settings-tray-mac = פריט בשורת התפריטים
settings-tray-note-mac = foon נשאר בשורת התפריטים כשהחלון שלו נסגר, כך ששיחות עדיין מצלצלות. התפריט שלו פותח את foon ומתקשר למחשבים האחרים.
settings-update-held = העדכון ימתין עד שהשיחה תסתיים.
tray-open = פתיחת foon
tray-call = התקשרות אל { $name }
tray-quit = יציאה מ־foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = אודות foon
menu-settings = הגדרות…
menu-services = שירותים
menu-hide = הסתרת foon
menu-hide-others = הסתרת האחרים
menu-show-all = הצגת הכול
menu-edit = עריכה
menu-cut = גזירה
menu-copy = העתקה
menu-paste = הדבקה
menu-select-all = בחירת הכול
menu-window = חלון
menu-minimize = מזעור
menu-zoom = הגדלת החלון
menu-front = הבאת הכול לחזית
settings-camera = מצלמה
settings-camera-note = המצלמה שהשיחות שולחות. avb-endpointd שולח אותה מישות ה־AVB של המחשב הזה.
settings-camera-none = avb-endpointd לא מציג אף מצלמה ביציאה הזו, כך שהשיחות לא שולחות תמונה.
settings-camera-note-mac = המצלמה שהשיחות שולחות, ש־foon מקודד ושולח מישות ה־AVB של ה־Mac הזה.
settings-camera-none-mac = לא נמצאה מצלמה, כך שהשיחות לא שולחות תמונה.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = ברשת הזו
home-internet-section = דרך האינטרנט
home-link-field = הדבקת קישור לשיחה
home-link-unreadable = זה לא קישור לשיחת foon.
home-links-note = יוצרים קישור לשיחה ושולחים אותו למי שרוצים לשמוע ממנו. כל מי שהקישור בידיו יכול להתקשר למחשב הזה עד שתוקפו מסתיים או שמבטלים אותו.
home-links-note-phone = יוצרים קישור לשיחה ושולחים אותו למי שרוצים לשמוע ממנו. כל מי שהקישור בידיו יכול להתקשר אליך עד שתוקפו מסתיים או שמבטלים אותו.
home-link-make = יצירת קישור
home-link-lasting-hour = לשעה
home-link-lasting-day = ליום
home-link-lasting-week = לשבוע
home-link-lasting-always = עד לביטול
home-link-copy = העתקת קישור
home-link-copied = הועתק
home-link-withdraw = ביטול קישור
home-link-previews = לראות ולשמוע את המתקשר לפני המענה
home-computer-previews = לראות ולשמוע את המתקשר לפני המענה
home-link-ends-minutes = { $count ->
    [one] מסתיים בעוד דקה
    [two] מסתיים בעוד שתי דקות
   *[other] מסתיים בעוד { $count } דקות
}
home-link-ends-hours = { $count ->
    [one] מסתיים בעוד שעה
    [two] מסתיים בעוד שעתיים
   *[other] מסתיים בעוד { $count } שעות
}
home-link-ends-days = { $count ->
    [one] מסתיים בעוד יום
    [two] מסתיים בעוד יומיים
   *[other] מסתיים בעוד { $count } ימים
}
home-mailbox-connecting = מתחבר לשירות השיחות…
home-mailbox-down = לא ניתן להגיע לשירות השיחות, ולכן הקישורים שלך לא יכולים לצלצל כאן. מנסה שוב…
home-too-many-links = הגעת למספר הקישורים המרבי. יש לבטל קודם אחד מהם.
# $error is the system's own words, often in English.
internet-could-not-start = לא ניתן היה להפעיל את שיחות האינטרנט: { $error }
call-camera-none = לא נמצאה מצלמה, כך שהשיחה לא שולחת תמונה.
call-camera-error = התמונה מהמצלמה לא מגיעה לשיחה: { $error }
settings-internet-calls = שיחות אינטרנט
settings-internet-calls-note = אפשר להתקשר ולקבל שיחות עם קישורים לשיחה, דרך האינטרנט, באמצעות שירות השיחות של foon.
settings-ring-while-closed = צלצול כש-foon סגור
settings-ring-while-closed-note = שירות ההתראות של Google מעיר את הטלפון כשמישהו מתקשר. נתוני המתקשר והקישור אינם נמסרים לו.
settings-ring-while-closed-note-apple = שירות ההתראות של Apple מעיר את הטלפון כשמישהו מתקשר. נתוני המתקשר והקישור אינם נמסרים לו.
settings-ring-while-closed-note-computer = שירות ההתראות של Google מעיר את המחשב כשמישהו מתקשר. נתוני המתקשר והקישור אינם נמסרים לו.
settings-internet-camera = מצלמה לשיחות אינטרנט
settings-internet-camera-none = לא נמצאה מצלמה, כך ששיחות אינטרנט לא שולחות תמונה.
settings-quality = איכות שיחות אינטרנט
settings-quality-note = איכות נמוכה יותר צורכת פחות נתונים בשני הכיוונים. בשיחה פעילה היא משנה רק את מה שנשלח מכאן.
settings-quality-full = הרזולוציה המלאה של המצלמה
settings-quality-medium = בינונית (עד 720p)
settings-quality-saver = חיסכון בנתונים
settings-internet-microphone = מיקרופון לשיחות אינטרנט
settings-internet-service = שירות שיחות
settings-internet-service-note = השירות שדרכו הקישורים שלך לשיחה מצלצלים, השירות של foon עצמו או שירות משלך. שיחות מצלצלות רק בין מחשבים שמציינים את אותו שירות.
settings-microphone-default = ברירת המחדל של המערכת
settings-ring-tone = צלצול
# The ring tones' names.
settings-ring-tone-chime = פעמונים
settings-ring-tone-bell = פעמון
settings-ring-tone-marimba = מרימבה
settings-ring-tone-beeps = צפצופים
settings-ring-tone-soft = רך
settings-ring-play = השמעת הצלצול
settings-ring-volume = עוצמת הצלצול
settings-ring-volume-note = באיזו עוצמה שיחות מצלצלות.
settings-speaker = רמקול
settings-speaker-note = איפה שיחות מצלצלות, ואיפה שומעים את הצד השני בשיחות אינטרנט.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = מקודד את התמונות מהמצלמה שלך כשאין במחשב הזה מקודד וידאו בחומרה. foon מוריד אותו מ־Cisco כשמפעילים אותו.
settings-openh264-downloading = מוריד את OpenH264 מ־Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = לא ניתן היה להוריד את OpenH264: { $error }
settings-appearance = מראה
settings-appearance-system = לפי המערכת
settings-appearance-light = בהיר
settings-appearance-dark = כהה
settings-colors = צבעים
settings-system-accent = שימוש בצבע ההדגשה של המערכת
settings-omarchy-note = הצבעים נבנים מצבע ההדגשה של "{ $theme }".
settings-system-accent-note = הצבעים נבנים מצבע ההדגשה של המערכת.
settings-system-accent-none = למערכת אין צבע הדגשה, ולכן foon משתמש בצבע שנבחר למטה.
settings-accent-chosen-note = הצבעים נבנים מהצבע שנבחר למטה.
settings-controls = פקדים
settings-overlay = פקדים צפים
settings-overlay-note = כפתורי השיחה צפים מעל התמונה ומחליקים הצידה כשהסמן נח או נמצא מחוץ לחלון. כשהאפשרות כבויה, הם נשארים בסרגל בתחתית.
settings-overlay-delay = הסתרה אחרי
settings-overlay-delay-note = כמה זמן הסמן נח מעל שיחה לפני שהכפתורים שלה מחליקים הצידה.
settings-seconds = { $seconds } ש׳
settings-transparency = שקיפות
settings-transparency-note = כמה מהתמונה נראה דרך הפקדים הצפים.
settings-percent = { $percent }%
settings-corner-radius = רדיוס פינות
settings-corner-radius-note = לחלונות דו-שיח ולפקדים הצפים.
settings-pixels = { $pixels } פיקסלים
settings-animations = אנימציות
settings-animations-note = סרגלים וחלוניות שמחליקים, חלונות דו-שיח שגדלים וכפתורים קפיציים.
settings-animations-reduced = כבויות כשהמערכת מבקשת להפחית תנועה.
