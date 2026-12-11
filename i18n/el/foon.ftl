# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Ελληνικά

## Common

common-cancel = Ακύρωση
common-close = Κλείσιμο
common-more = Περισσότερα
overlay-keep-shown = Στοιχεία ελέγχου σε σταθερή θέση
overlay-auto-hide = Αιωρούμενα στοιχεία ελέγχου πάνω από την εικόνα

## Calls

action-call = Κλήση
action-mute = Σίγαση
action-unmute = Κατάργηση σίγασης
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Κανένας υπολογιστής εδώ δεν δέχεται κλήσεις
call-calling = Γίνεται κλήση…
call-ringing = Χτυπάει…
call-incoming = Σας καλεί
call-in-call = Σε κλήση
call-accept = Αποδοχή
call-decline = Απόρριψη
call-hang-up = Τερματισμός
call-camera = Κάμερα
call-camera-off = Η κάμερα είναι απενεργοποιημένη
call-interrupted = Η σύνδεση διακόπτεται…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Το μικρόφωνό σας δεν φτάνει στην κλήση: { $error }
call-speakers-error = Η κλήση δεν φτάνει στα ηχεία σας: { $error }
call-microphone-silent = Το μικρόφωνό σας είναι σιωπηλό. Ελέγξτε ότι είναι ενεργό και ότι η ένταση είναι ανεβασμένη.
avb-pipewire-alsa = Εγκαταστήστε το pipewire-alsa, ώστε οι ροές AVB να μπορούν να χρησιμοποιούν το μικρόφωνο και τα ηχεία του διακομιστή ήχου.
call-ended = Η κλήση τερματίστηκε
call-declined = Απορρίφθηκε
call-busy = Κατειλημμένο, δοκιμάστε αργότερα
call-no-answer = Καμία απάντηση
call-unreachable = Δεν ήταν δυνατή η επικοινωνία
call-unavailable = Δεν δέχεται κλήσεις
call-missed = Αναπάντητη κλήση
call-hung-up = Έκλεισε
call-lost = Η σύνδεση χάθηκε

## Settings

settings-title = Ρυθμίσεις
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (έκδοση ανάπτυξης, { $build })
settings-avb-interface = Διεπαφή AVB
settings-avb-off = Ανενεργό
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (μόνο προβολή: χωρίς ρολόι PTP)
settings-avb-off-mac = { $interface } (μόνο προβολή: το AVB είναι ανενεργό)
settings-avb-calls = Βιντεοκλήσεις
settings-avb-calls-note = Καλέστε τους άλλους υπολογιστές αυτού του δικτύου που έχουν ενεργές τις κλήσεις στο foon και δεχτείτε τις κλήσεις τους. Το foon ανοίγει όταν χτυπά μια κλήση. Οι κλήσεις μεταφέρουν την κάμερα και τον ήχο κάθε πλευράς. Χωρίς ακουστικά, η άλλη πλευρά μπορεί να ακούει τον εαυτό της.
settings-avb-calls-note-mac = Καλέστε τους άλλους υπολογιστές αυτού του δικτύου που έχουν ενεργές τις κλήσεις στο foon και δεχτείτε τις κλήσεις τους. Όσο οι κλήσεις είναι ενεργές, το foon ξεκινά κατά τη σύνδεση και μένει ανοιχτό χωρίς παράθυρο, ώστε να χτυπά όταν έρχεται μια κλήση. Οι κλήσεις μεταφέρουν την κάμερα και τον ήχο κάθε πλευράς. Χωρίς ακουστικά, η άλλη πλευρά μπορεί να ακούει τον εαυτό της.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = Το { $stream } στέλνει σιωπή: { $error }
settings-avb-audio-error-input = Το { $stream } δεν αναπαράγεται πουθενά: { $error }
settings-avb-call-name = Όνομα στις κλήσεις
settings-avb-call-name-note = Το όνομα με το οποίο βλέπουν αυτόν τον υπολογιστή οι άλλοι. Κενό, είναι το όνομα αυτού του υπολογιστή, { $name }.
avb-could-not-start = Δεν ήταν δυνατή η χρήση της διεπαφής { $interface }: { $error }

## foon's own

app-name = foon
