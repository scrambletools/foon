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
call-incoming-soon = Έρχεται κλήση…
call-in-call = Σε κλήση
call-accept = Αποδοχή
call-decline = Απόρριψη
call-hang-up = Τερματισμός
call-camera = Κάμερα
call-camera-off = Η κάμερα είναι απενεργοποιημένη
call-preview-switch = Να με βλέπουν και να με ακούν όσο χτυπά
call-previewing = Σας βλέπουν και σας ακούν
call-preview-incoming = Δεν σας βλέπουν ούτε σας ακούν μέχρι να αποδεχτείτε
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
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Γενικά
settings-tab-sound = Ήχος
settings-tab-network = Δίκτυο
settings-tab-internet = Διαδίκτυο
settings-tab-appearance = Εμφάνιση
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
settings-call-name-note-phone = Το όνομα που βλέπουν οι άλλοι στις κλήσεις. Κενό, είναι το όνομα αυτού του τηλεφώνου, { $name }.
avb-could-not-start = Δεν ήταν δυνατή η χρήση της διεπαφής { $interface }: { $error }
avb-not-installed = Μη διαθέσιμο. Για να καλείτε τους υπολογιστές σε αυτό το δίκτυο, εγκαταστήστε: { $packages } από το foon.run.

## foon's own

app-name = foon
usage-help =
    Χρήση: foon [ΕΠΙΛΟΓΗ]

    Βιντεοκλήσεις με τους άλλους υπολογιστές αυτού του δικτύου AVB. Οι κλήσεις
    χτυπούν στο foon που εκτελείται, το οποίο ξεκινά αν χρειάζεται.

    Επιλογές:
      -h, --help        Εμφάνιση αυτής της βοήθειας
      -V, --version     Εμφάνιση της έκδοσης
          --interfaces  Εμφάνιση των ενσύρματων διεπαφών και του αν μπορεί
                        το foon να δέχεται κλήσεις μέσω αυτών
settings-call-interface-note = Η ενσύρματη θύρα στην οποία το foon βρίσκει τους άλλους υπολογιστές. Οι κλήσεις χρειάζονται θύρα με ρολόι υλικού PTP, όπως αυτό της Intel I210.
settings-call-interface-note-mac = Η ενσύρματη θύρα στην οποία το foon βρίσκει τους άλλους υπολογιστές. Οι κλήσεις περνούν από την οντότητα AVB αυτού του Mac, η οποία χρειάζεται ενεργό AVB για τη θύρα στην Περιήγηση συσκευών δικτύου της Διαμόρφωσης MIDI ήχου.
home-title = Κλήσεις
mirror-title = Δείτε πώς φαίνεστε
mirror-none = Δεν βρέθηκε κάμερα.
mirror-error = Δεν ήταν δυνατό το άνοιγμα της κάμερας: { $error }
home-calls-off = Οι κλήσεις είναι απενεργοποιημένες. Ενεργοποιήστε τις στις Ρυθμίσεις για να καλείτε τους άλλους υπολογιστές εδώ και να δέχεστε τις κλήσεις τους.
home-no-interface = Επιλέξτε στις Ρυθμίσεις την ενσύρματη θύρα στην οποία βρίσκονται οι άλλοι υπολογιστές.
settings-tray = Εικονίδιο στην περιοχή ειδοποιήσεων
settings-tray-note = Το foon μένει στην περιοχή ειδοποιήσεων όταν κλείνει το παράθυρό του, ώστε οι κλήσεις να χτυπούν ακόμη. Το μενού του ανοίγει το foon και καλεί τους άλλους υπολογιστές.
settings-tray-mac = Εικονίδιο στη γραμμή μενού
settings-tray-note-mac = Το foon μένει στη γραμμή μενού όταν κλείνει το παράθυρό του, ώστε οι κλήσεις να χτυπούν ακόμη. Το μενού του ανοίγει το foon και καλεί τους άλλους υπολογιστές.
settings-update-held = Η ενημέρωση περιμένει να τελειώσει η κλήση.
tray-open = Άνοιγμα foon
tray-call = Κλήση προς { $name }
tray-quit = Τερματισμός foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Πληροφορίες για το foon
menu-settings = Ρυθμίσεις…
menu-services = Υπηρεσίες
menu-hide = Απόκρυψη foon
menu-hide-others = Απόκρυψη άλλων
menu-show-all = Εμφάνιση όλων
menu-edit = Επεξεργασία
menu-cut = Αποκοπή
menu-copy = Αντιγραφή
menu-paste = Επικόλληση
menu-select-all = Επιλογή όλων
menu-window = Παράθυρο
menu-minimize = Ελαχιστοποίηση
menu-zoom = Ζουμ
menu-front = Μεταφορά όλων μπροστά
settings-camera = Κάμερα
settings-camera-note = Η κάμερα που στέλνουν οι κλήσεις. Το avb-endpointd τη στέλνει από την οντότητα AVB αυτού του υπολογιστή.
settings-camera-none = Το avb-endpointd δεν εμφανίζει καμία κάμερα σε αυτή τη θύρα, οπότε οι κλήσεις δεν στέλνουν εικόνα.
settings-camera-note-mac = Η κάμερα που στέλνουν οι κλήσεις, την οποία το foon κωδικοποιεί και στέλνει από την οντότητα AVB αυτού του Mac.
settings-camera-none-mac = Δεν βρέθηκε κάμερα, οπότε οι κλήσεις δεν στέλνουν εικόνα.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Σε αυτό το δίκτυο
home-internet-section = Μέσω διαδικτύου
home-link-field = Επικολλήστε έναν σύνδεσμο κλήσης
home-link-unreadable = Αυτό δεν είναι σύνδεσμος κλήσης του foon.
home-links-note = Δημιουργήστε έναν σύνδεσμο κλήσης και στείλτε τον σε όποιον θέλετε να σας καλέσει. Όποιος τον έχει μπορεί να καλέσει αυτόν τον υπολογιστή μέχρι να λήξει ή να τον ανακαλέσετε.
home-links-note-phone = Δημιουργήστε έναν σύνδεσμο κλήσης και στείλτε τον σε όποιον θέλετε να σας καλέσει. Όποιος τον έχει μπορεί να σας καλέσει μέχρι να λήξει ή να τον ανακαλέσετε.
home-link-make = Δημιουργία συνδέσμου
home-link-lasting-hour = Για μία ώρα
home-link-lasting-day = Για μία ημέρα
home-link-lasting-week = Για μία εβδομάδα
home-link-lasting-always = Μέχρι ανάκλησης
home-link-copy = Αντιγραφή συνδέσμου
home-link-copied = Αντιγράφηκε
home-link-withdraw = Ανάκληση συνδέσμου
home-link-previews = Δείτε και ακούστε όποιον καλεί πριν απαντήσετε
home-computer-previews = Δείτε και ακούστε όποιον καλεί πριν απαντήσετε
home-link-ends-minutes = { $count ->
    [one] Λήγει σε ένα λεπτό
   *[other] Λήγει σε { $count } λεπτά
}
home-link-ends-hours = { $count ->
    [one] Λήγει σε μία ώρα
   *[other] Λήγει σε { $count } ώρες
}
home-link-ends-days = { $count ->
    [one] Λήγει σε μία ημέρα
   *[other] Λήγει σε { $count } ημέρες
}
home-mailbox-connecting = Σύνδεση με την υπηρεσία κλήσεων…
home-mailbox-down = Δεν είναι δυνατή η σύνδεση με την υπηρεσία κλήσεων, οπότε οι σύνδεσμοί σας δεν μπορούν να καλέσουν εδώ. Γίνεται νέα προσπάθεια…
home-too-many-links = Έχετε όσους συνδέσμους μπορείτε να δημιουργήσετε. Ανακαλέστε πρώτα έναν.
# $error is the system's own words, often in English.
internet-could-not-start = Δεν ήταν δυνατή η έναρξη των κλήσεων μέσω διαδικτύου: { $error }
call-camera-none = Δεν βρέθηκε κάμερα, οπότε η κλήση δεν στέλνει εικόνα.
call-camera-error = Η κάμερά σας δεν φτάνει στην κλήση: { $error }
settings-internet-calls = Κλήσεις μέσω διαδικτύου
settings-internet-calls-note = Καλέστε και δεχτείτε κλήσεις μέσω διαδικτύου με συνδέσμους κλήσης, που περνούν από την υπηρεσία κλήσεων του foon.
settings-ring-while-closed = Κουδούνισμα όταν το foon είναι κλειστό
settings-ring-while-closed-note = Η υπηρεσία ειδοποιήσεων της Google ξυπνά το τηλέφωνό σας όταν κάποιος καλεί. Δεν μαθαίνει ποιος καλεί ούτε με ποιον σύνδεσμο.
settings-ring-while-closed-note-apple = Η υπηρεσία ειδοποιήσεων της Apple ξυπνά το τηλέφωνό σας όταν κάποιος καλεί. Δεν μαθαίνει ποιος καλεί ούτε με ποιον σύνδεσμο.
settings-ring-while-closed-note-computer = Η υπηρεσία ειδοποιήσεων της Google ξυπνά τον υπολογιστή σας όταν κάποιος καλεί. Δεν μαθαίνει ποιος καλεί ούτε με ποιον σύνδεσμο.
settings-internet-camera = Κάμερα για κλήσεις μέσω διαδικτύου
settings-internet-camera-none = Δεν βρέθηκε κάμερα, οπότε οι κλήσεις μέσω διαδικτύου δεν στέλνουν εικόνα.
settings-quality = Ποιότητα κλήσεων μέσω διαδικτύου
settings-quality-note = Η χαμηλότερη ποιότητα χρησιμοποιεί λιγότερα δεδομένα και προς τις δύο κατευθύνσεις. Σε κλήση που βρίσκεται σε εξέλιξη, αλλάζει μόνο ό,τι στέλνετε.
settings-quality-full = Πλήρης ανάλυση κάμερας
settings-quality-medium = Μεσαία (έως 720p)
settings-quality-saver = Εξοικονόμηση δεδομένων
settings-internet-microphone = Μικρόφωνο για κλήσεις μέσω διαδικτύου
settings-internet-service = Υπηρεσία κλήσεων
settings-internet-service-note = Η υπηρεσία μέσω της οποίας καλούν οι σύνδεσμοι κλήσης σας, του ίδιου του foon ή μια που εκτελείτε εσείς. Οι κλήσεις χτυπούν μόνο ανάμεσα σε υπολογιστές που ορίζουν την ίδια.
settings-microphone-default = Η προεπιλογή του συστήματος
settings-ring-tone = Ήχος κλήσης
# The ring tones' names.
settings-ring-tone-chime = Καμπανάκι
settings-ring-tone-bell = Κουδούνι
settings-ring-tone-marimba = Μαρίμπα
settings-ring-tone-beeps = Μπιπ
settings-ring-tone-soft = Απαλό
settings-ring-play = Αναπαραγωγή ήχου κλήσης
settings-ring-volume = Ένταση ήχου κλήσης
settings-ring-volume-note = Πόσο δυνατά χτυπούν οι κλήσεις.
settings-speaker = Ηχείο
settings-speaker-note = Πού χτυπούν οι κλήσεις και πού ακούτε την άλλη πλευρά στις κλήσεις μέσω διαδικτύου.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Κωδικοποιεί τις εικόνες της κάμεράς σας όταν αυτός ο υπολογιστής δεν έχει κωδικοποιητή βίντεο υλικού. Το foon το κατεβάζει από τη Cisco όταν το ενεργοποιήσετε.
settings-openh264-downloading = Λήψη του OpenH264 από τη Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Δεν ήταν δυνατή η λήψη του OpenH264: { $error }
settings-appearance = Εμφάνιση
settings-appearance-system = Σύμφωνα με το σύστημα
settings-appearance-light = Φωτεινή
settings-appearance-dark = Σκούρα
settings-colors = Χρώματα
settings-system-accent = Χρήση του χρώματος έμφασης του συστήματος
settings-omarchy-note = Τα χρώματα προκύπτουν από το χρώμα έμφασης του θέματος «{ $theme }».
settings-system-accent-note = Τα χρώματα προκύπτουν από το χρώμα έμφασης του συστήματος.
settings-system-accent-none = Το σύστημα δεν έχει χρώμα έμφασης, οπότε το foon χρησιμοποιεί αυτό που έχει επιλεγεί παρακάτω.
settings-accent-chosen-note = Τα χρώματα προκύπτουν από το χρώμα που έχει επιλεγεί παρακάτω.
settings-controls = Στοιχεία ελέγχου
settings-overlay = Αιωρούμενα στοιχεία ελέγχου
settings-overlay-note = Τα κουμπιά της κλήσης αιωρούνται πάνω από την εικόνα και αποσύρονται όσο ο δείκτης μένει ακίνητος ή βρίσκεται έξω από το παράθυρο. Όταν είναι απενεργοποιημένο, μένουν σε μια γραμμή στο κάτω μέρος.
settings-overlay-delay = Απόκρυψη μετά από
settings-overlay-delay-note = Πόση ώρα μένει ακίνητος ο δείκτης πάνω από μια κλήση πριν αποσυρθούν τα κουμπιά της.
settings-seconds = { $seconds } δευτ.
settings-transparency = Διαφάνεια
settings-transparency-note = Πόσο διακρίνεται η εικόνα μέσα από τα αιωρούμενα στοιχεία ελέγχου.
settings-percent = { $percent }%
settings-corner-radius = Ακτίνα γωνιών
settings-corner-radius-note = Για τα παράθυρα διαλόγου και τα αιωρούμενα στοιχεία ελέγχου.
settings-pixels = { $pixels } px
settings-animations = Κινούμενα εφέ
settings-animations-note = Γραμμές και πλαίσια που γλιστρούν, παράθυρα διαλόγου που μεγαλώνουν και ελαστικά κουμπιά.
settings-animations-reduced = Ανενεργά όσο το σύστημα ζητά μειωμένη κίνηση.
