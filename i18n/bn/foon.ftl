# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = বাংলা

## Common

common-cancel = বাতিল করুন
common-close = বন্ধ করুন
common-more = আরও
overlay-keep-shown = কন্ট্রোল স্থির রাখুন
overlay-auto-hide = কন্ট্রোল ছবির উপরে ভাসিয়ে রাখুন

## Calls

action-call = কল করুন
action-mute = মিউট করুন
action-unmute = আনমিউট করুন
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = এখানে কোনো কম্পিউটার কল নেয় না
call-calling = কল করা হচ্ছে…
call-ringing = রিং হচ্ছে…
call-incoming = আপনাকে কল করছে
call-incoming-soon = একটি কল আসছে…
call-in-call = কলে আছেন
call-accept = গ্রহণ করুন
call-decline = প্রত্যাখ্যান করুন
call-hang-up = কল কাটুন
call-camera = ক্যামেরা
call-camera-off = ক্যামেরা বন্ধ
call-preview-switch = রিং হওয়ার সময় তাদের আমাকে দেখতে ও শুনতে দিন
call-previewing = তারা আপনাকে দেখতে ও শুনতে পাচ্ছে
call-preview-incoming = আপনি গ্রহণ না করা পর্যন্ত তারা আপনাকে দেখতে বা শুনতে পাবে না
call-interrupted = সংযোগে বিঘ্ন ঘটছে…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = আপনার মাইক্রোফোনের শব্দ কলে পৌঁছাচ্ছে না: { $error }
call-speakers-error = কলের শব্দ আপনার স্পিকারে পৌঁছাচ্ছে না: { $error }
call-microphone-silent = আপনার মাইক্রোফোন নীরব। এটি চালু আছে এবং ভলিউম বাড়ানো আছে কিনা দেখুন।
avb-pipewire-alsa = pipewire-alsa ইনস্টল করুন, যাতে AVB স্ট্রিমগুলো সাউন্ড সার্ভারের মাইক্রোফোন ও স্পিকার ব্যবহার করতে পারে।
call-ended = কল শেষ হয়েছে
call-declined = প্রত্যাখ্যাত
call-busy = ব্যস্ত, পরে আবার চেষ্টা করুন
call-no-answer = কোনো উত্তর নেই
call-unreachable = যোগাযোগ করা যায়নি
call-unavailable = কল নেয় না
call-missed = মিস করা কল
call-hung-up = কল কেটে দিয়েছে
call-lost = সংযোগ বিচ্ছিন্ন হয়েছে

## Settings

settings-title = সেটিংস
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = সাধারণ
settings-tab-sound = শব্দ
settings-tab-network = নেটওয়ার্ক
settings-tab-internet = ইন্টারনেট
settings-tab-appearance = চেহারা
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (ডেভেলপমেন্ট বিল্ড, { $build })
settings-avb-interface = AVB interface
settings-avb-off = বন্ধ
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (শুধু তালিকা: PTP clock নেই)
settings-avb-off-mac = { $interface } (শুধু তালিকা: AVB বন্ধ)
settings-avb-calls = ভিডিও কল
settings-avb-calls-note = এই নেটওয়ার্কের যেসব কম্পিউটারে foon-এ কল চালু আছে, তাদের কল করুন এবং তাদের কল নিন। কল এলে foon খুলে যায়। কলে দুই পাশের ক্যামেরা ও শব্দ যায়। হেডফোন ছাড়া অন্য পাশ নিজের শব্দ শুনতে পারে।
settings-avb-calls-note-mac = এই নেটওয়ার্কের যেসব কম্পিউটারে foon-এ কল চালু আছে, তাদের কল করুন এবং তাদের কল নিন। কল চালু থাকলে foon লগ ইন করার সময় শুরু হয় এবং কোনো উইন্ডো ছাড়াই খোলা থাকে, তাই কল এলে রিং হয়। কলে দুই পাশের ক্যামেরা ও শব্দ যায়। হেডফোন ছাড়া অন্য পাশ নিজের শব্দ শুনতে পারে।
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } নীরবতা পাঠাচ্ছে: { $error }
settings-avb-audio-error-input = { $stream } কোথাও বাজছে না: { $error }
settings-avb-call-name = কলে নাম
settings-avb-call-name-note = অন্য কম্পিউটারগুলো এটিকে এই নামে দেখে। খালি রাখলে এটি এই কম্পিউটারের নাম, { $name }।
settings-call-name-note-phone = কলে অন্যরা আপনাকে এই নামে দেখেন। খালি রাখলে এটি এই ফোনের নাম, { $name }।
avb-could-not-start = { $interface } ব্যবহার করা যায়নি: { $error }
avb-not-installed = উপলব্ধ নয়। এই নেটওয়ার্কের কম্পিউটারগুলোকে কল করতে foon.run থেকে { $packages } ইনস্টল করুন।

## foon's own

app-name = foon
usage-help =
    ব্যবহার: foon [OPTION]

    এই AVB নেটওয়ার্কের অন্য কম্পিউটারগুলোর সঙ্গে ভিডিও কল। কল চালু থাকা
    foon-এ রিং করে, যা প্রয়োজনে নিজেই চালু হয়।

    বিকল্প:
      -h, --help        এই সহায়তা দেখান
      -V, --version     সংস্করণ দেখান
          --interfaces  তারযুক্ত interface-গুলো দেখান, এবং foon সেগুলোতে
                        কল নিতে পারে কি না
settings-call-interface-note = যে তারযুক্ত পোর্টে foon অন্য কম্পিউটারগুলো খুঁজে পায়। কলের জন্য PTP হার্ডওয়্যার ঘড়ি আছে এমন পোর্ট লাগে, যেমন Intel I210-এর।
settings-call-interface-note-mac = যে তারযুক্ত পোর্টে foon অন্য কম্পিউটারগুলো খুঁজে পায়। কল যায় এই Mac-এর নিজস্ব AVB entity দিয়ে, যার জন্য Audio MIDI Setup-এর Network Device Browser-এ পোর্টটির AVB চালু থাকতে হবে।
home-title = কল
mirror-title = আপনাকে কেমন দেখাচ্ছে দেখে নিন
mirror-none = কোনো ক্যামেরা পাওয়া যায়নি।
mirror-error = ক্যামেরা খোলা যায়নি: { $error }
home-calls-off = কল বন্ধ আছে। এখানকার অন্য কম্পিউটারগুলোকে কল করতে এবং তাদের কল নিতে সেটিংসে কল চালু করুন।
home-no-interface = অন্য কম্পিউটারগুলো যে তারযুক্ত পোর্টে আছে, সেটিংসে সেটি বেছে নিন।
settings-tray = ট্রে আইকন
settings-tray-note = উইন্ডো বন্ধ হলেও foon ট্রেতে থেকে যায়, তাই কল এলে রিং হয়। এর মেনু foon খোলে এবং অন্য কম্পিউটারগুলোকে কল করে।
settings-tray-mac = মেনু বার আইটেম
settings-tray-note-mac = উইন্ডো বন্ধ হলেও foon মেনু বারে থেকে যায়, তাই কল এলে রিং হয়। এর মেনু foon খোলে এবং অন্য কম্পিউটারগুলোকে কল করে।
settings-update-held = কল শেষ না হওয়া পর্যন্ত আপডেট অপেক্ষা করবে।
tray-open = foon খুলুন
tray-call = { $name }-কে কল করুন
tray-quit = foon থেকে প্রস্থান করুন
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = foon সম্পর্কে
menu-settings = সেটিংস…
menu-services = পরিষেবা
menu-hide = foon লুকান
menu-hide-others = অন্যগুলো লুকান
menu-show-all = সব দেখান
menu-edit = সম্পাদনা
menu-cut = কাট করুন
menu-copy = কপি করুন
menu-paste = পেস্ট করুন
menu-select-all = সব নির্বাচন করুন
menu-window = উইন্ডো
menu-minimize = ছোট করুন
menu-zoom = জুম
menu-front = সব সামনে আনুন
settings-camera = ক্যামেরা
settings-camera-note = কল যে ক্যামেরা পাঠায়। avb-endpointd এটি এই কম্পিউটারের AVB entity থেকে পাঠায়।
settings-camera-none = avb-endpointd-এর তালিকায় এই পোর্টে কোনো ক্যামেরা নেই, তাই কলে কোনো ছবি যায় না।
settings-camera-note-mac = কল যে ক্যামেরা পাঠায়। foon এটি এনকোড করে এই Mac-এর নিজস্ব AVB entity থেকে পাঠায়।
settings-camera-none-mac = কোনো ক্যামেরা পাওয়া যায়নি, তাই কলে কোনো ছবি যায় না।
# Internet calls: calls rung through call links, over the internet.
home-avb-section = এই নেটওয়ার্কে
home-internet-section = ইন্টারনেটে
home-link-field = কল লিংক পেস্ট করুন
home-link-unreadable = এটি foon-এর কল লিংক নয়।
home-links-note = একটি কল লিংক তৈরি করুন এবং যাঁর কাছ থেকে কল পেতে চান তাঁকে পাঠান। লিংকটি যাঁর কাছে আছে তিনি এই কম্পিউটারে কল করতে পারেন, যতক্ষণ না লিংকের মেয়াদ শেষ হয় বা আপনি সেটি প্রত্যাহার করেন।
home-links-note-phone = একটি কল লিংক তৈরি করুন এবং যাঁর কাছ থেকে কল পেতে চান তাঁকে পাঠান। লিংকটি যাঁর কাছে আছে তিনি আপনাকে কল করতে পারেন, যতক্ষণ না লিংকের মেয়াদ শেষ হয় বা আপনি সেটি প্রত্যাহার করেন।
home-link-make = লিংক তৈরি করুন
home-link-lasting-hour = এক ঘণ্টার জন্য
home-link-lasting-day = এক দিনের জন্য
home-link-lasting-week = এক সপ্তাহের জন্য
home-link-lasting-always = প্রত্যাহার না করা পর্যন্ত
home-link-copy = লিংক কপি করুন
home-link-copied = কপি করা হয়েছে
home-link-withdraw = লিংক প্রত্যাহার করুন
home-link-previews = উত্তর দেওয়ার আগে কলারকে দেখুন ও শুনুন
home-computer-previews = উত্তর দেওয়ার আগে কলারকে দেখুন ও শুনুন
home-link-ends-minutes = { $count ->
    [1] এক মিনিটে মেয়াদ শেষ হবে
   *[other] { $count } মিনিটে মেয়াদ শেষ হবে
}
home-link-ends-hours = { $count ->
    [1] এক ঘণ্টায় মেয়াদ শেষ হবে
   *[other] { $count } ঘণ্টায় মেয়াদ শেষ হবে
}
home-link-ends-days = { $count ->
    [1] এক দিনে মেয়াদ শেষ হবে
   *[other] { $count } দিনে মেয়াদ শেষ হবে
}
home-mailbox-connecting = কল পরিষেবার সঙ্গে সংযোগ করা হচ্ছে…
home-mailbox-down = কল পরিষেবায় পৌঁছানো যাচ্ছে না, তাই আপনার লিংকগুলো এখানে রিং করতে পারছে না। আবার চেষ্টা করা হচ্ছে…
home-too-many-links = আপনি যতগুলো লিংক তৈরি করতে পারেন, সবগুলোই তৈরি হয়ে গেছে। আগে একটি প্রত্যাহার করুন।
# $error is the system's own words, often in English.
internet-could-not-start = ইন্টারনেট কল চালু করা যায়নি: { $error }
call-camera-none = কোনো ক্যামেরা পাওয়া যায়নি, তাই কলে কোনো ছবি যাচ্ছে না।
call-camera-error = আপনার ক্যামেরার ছবি কলে পৌঁছাচ্ছে না: { $error }
settings-internet-calls = ইন্টারনেট কল
settings-internet-calls-note = কল লিংক দিয়ে, ইন্টারনেটে, foon-এর কল পরিষেবার মাধ্যমে কল করুন ও কল নিন।
settings-ring-while-closed = foon বন্ধ থাকলেও রিং করুক
settings-ring-while-closed-note = কেউ কল করলে Google-এর পুশ পরিষেবা আপনার ফোনকে জাগায়। কে কল করছেন বা কোন লিংক দিয়ে, তা তাকে জানানো হয় না।
settings-ring-while-closed-note-apple = কেউ কল করলে Apple-এর পুশ পরিষেবা আপনার ফোনকে জাগায়। কে কল করছেন বা কোন লিংক দিয়ে, তা তাকে জানানো হয় না।
settings-ring-while-closed-note-computer = কেউ কল করলে Google-এর পুশ পরিষেবা আপনার কম্পিউটারকে জাগায়। কে কল করছেন বা কোন লিংক দিয়ে, তা তাকে জানানো হয় না।
settings-internet-camera = ইন্টারনেট কলের ক্যামেরা
settings-internet-camera-none = কোনো ক্যামেরা পাওয়া যায়নি, তাই ইন্টারনেট কলে কোনো ছবি যায় না।
settings-quality = ইন্টারনেট কলের মান
settings-quality-note = মান কমালে দুই দিকেই কম ডেটা খরচ হয়। কল চলার সময় বদলালে শুধু আপনি যা পাঠান তা-ই বদলায়।
settings-quality-full = ক্যামেরার পূর্ণ রেজোলিউশন
settings-quality-medium = মাঝারি (720p পর্যন্ত)
settings-quality-saver = ডেটা সাশ্রয়
settings-internet-microphone = ইন্টারনেট কলের মাইক্রোফোন
settings-internet-service = কল পরিষেবা
settings-internet-service-note = যে পরিষেবার মাধ্যমে আপনার কল লিংক রিং করে, foon-এর নিজেরটি বা আপনার চালানো কোনোটি। কেবল একই পরিষেবা দেওয়া কম্পিউটারগুলোর মধ্যেই কল রিং করে।
settings-microphone-default = সিস্টেমের ডিফল্ট
settings-ring-tone = রিংটোন
# The ring tones' names.
settings-ring-tone-chime = টুংটাং
settings-ring-tone-bell = ঘণ্টা
settings-ring-tone-marimba = মারিম্বা
settings-ring-tone-beeps = বিপ
settings-ring-tone-soft = মৃদু
settings-ring-play = রিংটোন বাজান
settings-ring-volume = রিংয়ের ভলিউম
settings-ring-volume-note = কল কত জোরে রিং হবে।
settings-speaker = স্পিকার
settings-speaker-note = কল কোথায় রিং হবে, আর ইন্টারনেট কলে অন্য পাশকে কোথায় শুনবেন।
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = এই কম্পিউটারে হার্ডওয়্যার ভিডিও এনকোডার না থাকলে আপনার ক্যামেরার ছবি এনকোড করে। আপনি চালু করলে foon এটি Cisco থেকে ডাউনলোড করে।
settings-openh264-downloading = Cisco থেকে OpenH264 ডাউনলোড করা হচ্ছে…
# $error is the system's own words, often in English.
settings-openh264-failed = OpenH264 ডাউনলোড করা যায়নি: { $error }
settings-appearance = চেহারা
settings-appearance-system = সিস্টেম অনুযায়ী
settings-appearance-light = হালকা
settings-appearance-dark = গাঢ়
settings-colors = রং
settings-system-accent = সিস্টেমের অ্যাকসেন্ট রং ব্যবহার করুন
settings-omarchy-note = রংগুলো “{ $theme }”-এর অ্যাকসেন্ট থেকে তৈরি।
settings-system-accent-note = রংগুলো সিস্টেমের অ্যাকসেন্ট রং থেকে তৈরি।
settings-system-accent-none = সিস্টেমে কোনো অ্যাকসেন্ট রং নেই, তাই foon নিচে বেছে নেওয়া রং ব্যবহার করে।
settings-accent-chosen-note = রংগুলো নিচে বেছে নেওয়া রং থেকে তৈরি।
settings-controls = কন্ট্রোল
settings-overlay = ভাসমান কন্ট্রোল
settings-overlay-note = কলের বোতামগুলো ছবির উপরে ভেসে থাকে, এবং পয়েন্টার স্থির থাকলে বা উইন্ডোর বাইরে থাকলে সরে যায়। বন্ধ থাকলে সেগুলো নিচের একটি বারে থাকে।
settings-overlay-delay = লুকানোর বিলম্ব
settings-overlay-delay-note = কলের উপরে পয়েন্টার কতক্ষণ স্থির থাকলে তার বোতামগুলো সরে যাবে।
settings-seconds = { $seconds } সেকেন্ড
settings-transparency = স্বচ্ছতা
settings-transparency-note = ভাসমান কন্ট্রোলের ভেতর দিয়ে ছবির কতটা দেখা যায়।
settings-percent = { $percent }%
settings-corner-radius = কোণের ব্যাসার্ধ
settings-corner-radius-note = ডায়ালগ ও ভাসমান কন্ট্রোলের জন্য।
settings-pixels = { $pixels } px
settings-animations = অ্যানিমেশন
settings-animations-note = সরে যাওয়া বার ও প্যানেল, বড় হয়ে ওঠা ডায়ালগ এবং লাফিয়ে ওঠা বোতাম।
settings-animations-reduced = সিস্টেম কম গতি চাইলে বন্ধ থাকে।
