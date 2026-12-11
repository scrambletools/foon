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
call-in-call = בשיחה
call-accept = קבלה
call-decline = דחייה
call-hang-up = ניתוק
call-camera = מצלמה
call-camera-off = המצלמה כבויה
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
avb-could-not-start = לא ניתן להשתמש ב-{ $interface }: { $error }

## foon's own

app-name = foon
