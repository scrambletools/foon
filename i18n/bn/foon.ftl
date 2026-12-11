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
call-in-call = কলে আছেন
call-accept = গ্রহণ করুন
call-decline = প্রত্যাখ্যান করুন
call-hang-up = কল কাটুন
call-camera = ক্যামেরা
call-camera-off = ক্যামেরা বন্ধ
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
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (ডেভেলপমেন্ট বিল্ড, { $build })
settings-avb-interface = AVB interface
settings-avb-off = বন্ধ
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (শুধু তালিকা: PTP clock নেই)
settings-avb-off-mac = { $interface } (শুধু তালিকা: AVB বন্ধ)
settings-avb-calls = ভিডিও কল
settings-avb-calls-note = এই নেটওয়ার্কের যেসব কম্পিউটারে foon-তে কল চালু আছে, তাদের কল করুন এবং তাদের কল নিন। কল এলে foon খুলে যায়। কলে দুই পাশের ক্যামেরা ও শব্দ যায়। হেডফোন ছাড়া অন্য পাশ নিজের শব্দ শুনতে পারে।
settings-avb-calls-note-mac = এই নেটওয়ার্কের যেসব কম্পিউটারে foon-তে কল চালু আছে, তাদের কল করুন এবং তাদের কল নিন। কল চালু থাকলে foon লগ ইন করার সময় শুরু হয় এবং কোনো উইন্ডো ছাড়াই খোলা থাকে, তাই কল এলে রিং হয়। কলে দুই পাশের ক্যামেরা ও শব্দ যায়। হেডফোন ছাড়া অন্য পাশ নিজের শব্দ শুনতে পারে।
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } নীরবতা পাঠাচ্ছে: { $error }
settings-avb-audio-error-input = { $stream } কোথাও বাজছে না: { $error }
settings-avb-call-name = কলে নাম
settings-avb-call-name-note = অন্য কম্পিউটারগুলো এটিকে এই নামে দেখে। খালি রাখলে এটি এই কম্পিউটারের নাম, { $name }।
avb-could-not-start = { $interface } ব্যবহার করা যায়নি: { $error }

## foon's own

app-name = foon
