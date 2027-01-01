# foon's interface text. English (i18n/en/foon.ftl) is the source.

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = Kiswahili

## Common

common-cancel = Ghairi
common-close = Funga
common-more = Zaidi
overlay-keep-shown = Weka vidhibiti mahali pake
overlay-auto-hide = Vidhibiti vielee juu ya picha

## Calls

action-call = Piga simu
action-mute = Zima sauti
action-unmute = Washa sauti
# Calls with the other foon computers on the AVB network: the
# list's note, and a call's window, under the other side's
# name.
call-none = Hakuna kompyuta hapa inayopokea simu
call-calling = Inapiga…
call-ringing = Inaita…
call-incoming = Anakupigia
call-incoming-soon = Simu inaingia…
call-in-call = Kwenye simu
call-accept = Pokea
call-decline = Kataa
call-hang-up = Kata simu
call-camera = Kamera
call-camera-off = Kamera imezimwa
call-preview-switch = Waruhusu wanione na kunisikia simu ikilia
call-previewing = Wanaweza kukuona na kukusikia
call-preview-incoming = Hawawezi kukuona wala kukusikia hadi upokee
call-interrupted = Muunganisho umekatizwa…
# $error is the sound device's own words, as avb-endpointd gives them,
# often in English.
call-microphone-error = Sauti ya maikrofoni yako haifiki kwenye simu: { $error }
call-speakers-error = Sauti ya simu haifiki kwenye spika zako: { $error }
call-microphone-silent = Maikrofoni yako iko kimya. Hakikisha imewashwa na sauti yake imeongezwa.
avb-pipewire-alsa = Sakinisha pipewire-alsa ili mitiririko ya AVB iweze kutumia maikrofoni na spika za seva ya sauti.
call-ended = Simu imekwisha
call-declined = Imekataliwa
call-busy = Ana shughuli, jaribu tena baadaye
call-no-answer = Hakuna jibu
call-unreachable = Haikuweza kufikiwa
call-unavailable = Haipokei simu
call-missed = Simu ambayo haikupokelewa
call-hung-up = Amekata simu
call-lost = Muunganisho umepotea

## Settings

settings-title = Mipangilio
# Settings' tabs, shown as icons with these names as tooltips.
settings-tab-general = Jumla
settings-tab-sound = Sauti
settings-tab-network = Mtandao
settings-tab-internet = Intaneti
settings-tab-appearance = Mwonekano
settings-version = foon { $version } ({ $build })
settings-version-development = foon { $version } (toleo la usanidi, { $build })
settings-avb-interface = Kiolesura cha AVB
settings-avb-off = Imezimwa
# An interface foon can list streams on but not send from.
settings-avb-no-clock = { $interface } (huorodhesha tu: hakuna saa ya PTP)
settings-avb-off-mac = { $interface } (huorodhesha tu: AVB imezimwa)
settings-avb-calls = Simu za video
settings-avb-calls-note = Piga simu kwa kompyuta nyingine kwenye mtandao huu ambazo zimewasha simu katika foon, na upokee simu zao. foon hufunguka simu inapoita. Simu hubeba kamera na sauti ya kila upande. Bila vipokea sauti, upande mwingine unaweza kujisikia wenyewe.
settings-avb-calls-note-mac = Piga simu kwa kompyuta nyingine kwenye mtandao huu ambazo zimewasha simu katika foon, na upokee simu zao. Simu zikiwa zimewashwa, foon huanza unapoingia na hubaki wazi bila dirisha, ili ilie simu inapoingia. Simu hubeba kamera na sauti ya kila upande. Bila vipokea sauti, upande mwingine unaweza kujisikia wenyewe.
# $stream is the stream's name, as "Call"; $error as for
# call-microphone-error.
settings-avb-audio-error-output = { $stream } inatuma ukimya: { $error }
settings-avb-audio-error-input = { $stream } haichezwi popote: { $error }
settings-avb-call-name = Jina kwenye simu
settings-avb-call-name-note = Jina ambalo kompyuta nyingine huiona hii nalo. Likiachwa tupu, ni jina la kompyuta hii, { $name }.
settings-call-name-note-phone = Jina ambalo wengine huona kwenye simu. Likiachwa tupu, ni jina la simu hii, { $name }.
avb-could-not-start = Haiwezi kutumia { $interface }: { $error }
avb-not-installed = Haipatikani. Ili kupigia simu kompyuta zilizo kwenye mtandao huu, sakinisha { $packages } kutoka foon.run.

## foon's own

app-name = foon
usage-help =
    Matumizi: foon [OPTION]

    Simu za video na kompyuta nyingine kwenye mtandao huu wa AVB. Simu huita
    foon inayofanya kazi, ambayo huanza ikihitajika.

    Chaguo:
      -h, --help        Onyesha msaada huu
      -V, --version     Onyesha toleo
          --interfaces  Onyesha violesura vya waya, na kama foon inaweza
                        kupokea simu kupitia hivyo
settings-call-interface-note = Mlango wa waya ambao foon hutumia kupata kompyuta nyingine. Simu zinahitaji mlango wenye saa ya maunzi ya PTP, kama ule wa Intel I210.
settings-call-interface-note-mac = Mlango wa waya ambao foon hutumia kupata kompyuta nyingine. Simu hupitia huluki ya AVB ya Mac hii yenyewe, ambayo inahitaji AVB iwashwe kwa mlango huo katika Network Device Browser ya Audio MIDI Setup.
home-title = Simu
mirror-title = Angalia unavyoonekana
mirror-none = Hakuna kamera iliyopatikana.
mirror-error = Imeshindwa kufungua kamera: { $error }
home-calls-off = Simu zimezimwa. Ziwashe katika Mipangilio ili upige simu kwa kompyuta nyingine zilizo hapa na upokee simu zao.
home-no-interface = Katika Mipangilio, chagua mlango wa waya ambao kompyuta nyingine ziko.
settings-tray = Aikoni ya trei
settings-tray-note = foon hubaki kwenye trei dirisha lake linapofungwa, kwa hivyo simu bado huita. Menyu yake hufungua foon na hupiga simu kwa kompyuta nyingine.
settings-tray-mac = Kipengee cha upau wa menyu
settings-tray-note-mac = foon hubaki kwenye upau wa menyu dirisha lake linapofungwa, kwa hivyo simu bado huita. Menyu yake hufungua foon na hupiga simu kwa kompyuta nyingine.
settings-update-held = Sasisho litasubiri hadi simu iishe.
tray-open = Fungua foon
tray-call = Piga simu kwa { $name }
tray-quit = Ondoka kwenye foon
# The Mac's menu bar menus, as other Mac apps name them.
menu-about = Kuhusu foon
menu-settings = Mipangilio…
menu-services = Huduma
menu-hide = Ficha foon
menu-hide-others = Ficha Nyingine
menu-show-all = Onyesha Zote
menu-edit = Hariri
menu-cut = Kata
menu-copy = Nakili
menu-paste = Bandika
menu-select-all = Chagua Zote
menu-window = Dirisha
menu-minimize = Punguza Dirisha
menu-zoom = Kuza
menu-front = Leta Zote Mbele
settings-camera = Kamera
settings-camera-note = Kamera ambayo simu hutuma. avb-endpointd huituma kutoka kwa huluki ya AVB ya kompyuta hii.
settings-camera-none = avb-endpointd haiorodheshi kamera yoyote kwenye mlango huu, kwa hivyo simu hazitumi picha.
settings-camera-note-mac = Kamera ambayo simu hutuma. foon huisimba na kuituma kutoka kwa huluki ya AVB ya Mac hii yenyewe.
settings-camera-none-mac = Hakuna kamera iliyopatikana, kwa hivyo simu hazitumi picha.
# Internet calls: calls rung through call links, over the internet.
home-avb-section = Kwenye mtandao huu
home-internet-section = Kupitia intaneti
home-link-field = Bandika kiungo cha simu
home-link-unreadable = Hiki si kiungo cha simu cha foon.
home-links-note = Tengeneza kiungo cha simu na umtumie yeyote ambaye ungependa akupigie. Yeyote aliye nacho anaweza kupiga simu kwa kompyuta hii hadi muda wa kiungo uishe au ukiondoe.
home-links-note-phone = Tengeneza kiungo cha simu na umtumie yeyote ambaye ungependa akupigie. Yeyote aliye nacho anaweza kukupigia simu hadi muda wa kiungo uishe au ukiondoe.
home-link-make = Tengeneza kiungo
home-link-lasting-hour = Kwa saa moja
home-link-lasting-day = Kwa siku moja
home-link-lasting-week = Kwa wiki moja
home-link-lasting-always = Hadi kiondolewe
home-link-copy = Nakili kiungo
home-link-copied = Kimenakiliwa
home-link-withdraw = Ondoa kiungo
home-link-previews = Mwone na umsikie anayepiga kabla ya kujibu
home-computer-previews = Mwone na umsikie anayepiga kabla ya kujibu
home-link-ends-minutes = { $count ->
    [one] Kinaisha baada ya dakika moja
   *[other] Kinaisha baada ya dakika { $count }
}
home-link-ends-hours = { $count ->
    [one] Kinaisha baada ya saa moja
   *[other] Kinaisha baada ya saa { $count }
}
home-link-ends-days = { $count ->
    [one] Kinaisha baada ya siku moja
   *[other] Kinaisha baada ya siku { $count }
}
home-mailbox-connecting = Inaunganisha na huduma ya simu…
home-mailbox-down = Haiwezi kufikia huduma ya simu, kwa hivyo viungo vyako haviwezi kuita hapa. Inajaribu tena…
home-too-many-links = Una idadi ya juu kabisa ya viungo unavyoweza kutengeneza. Ondoa kimoja kwanza.
# $error is the system's own words, often in English.
internet-could-not-start = Simu za intaneti hazikuweza kuanza: { $error }
call-camera-none = Hakuna kamera iliyopatikana, kwa hivyo simu haitumi picha.
call-camera-error = Picha ya kamera yako haifiki kwenye simu: { $error }
settings-internet-calls = Simu za intaneti
settings-internet-calls-note = Piga na upokee simu kwa viungo vya simu, kupitia intaneti, kwa kutumia huduma ya simu ya foon.
settings-ring-while-closed = Ilie wakati foon imefungwa
settings-ring-while-closed-note = Huduma ya arifa ya Google huamsha simu yako mtu anapopiga. Haiambiwi ni nani anayepiga wala kwa kiungo kipi.
settings-ring-while-closed-note-apple = Huduma ya arifa ya Apple huamsha simu yako mtu anapopiga. Haiambiwi ni nani anayepiga wala kwa kiungo kipi.
settings-ring-while-closed-note-computer = Huduma ya arifa ya Google huamsha kompyuta yako mtu anapopiga. Haiambiwi ni nani anayepiga wala kwa kiungo kipi.
settings-internet-camera = Kamera kwa simu za intaneti
settings-internet-camera-none = Hakuna kamera iliyopatikana, kwa hivyo simu za intaneti hazitumi picha.
settings-quality = Ubora wa simu za intaneti
settings-quality-note = Ubora wa chini hutumia data kidogo pande zote mbili. Simu ikiwa inaendelea, hubadilisha unachotuma tu.
settings-quality-full = Mwonekano kamili wa kamera
settings-quality-medium = Wastani (hadi 720p)
settings-quality-saver = Okoa data
settings-internet-microphone = Maikrofoni kwa simu za intaneti
settings-internet-service = Huduma ya simu
settings-internet-service-note = Huduma ambayo viungo vyako vya simu huita kupitia kwayo, ya foon yenyewe au unayoiendesha wewe. Simu huita tu kati ya kompyuta zinazotaja huduma ileile.
settings-microphone-default = Chaguomsingi la mfumo
settings-ring-tone = Mlio wa simu
# The ring tones' names.
settings-ring-tone-chime = Kengele ndogo
settings-ring-tone-bell = Kengele
settings-ring-tone-marimba = Marimba
settings-ring-tone-beeps = Milio mifupi
settings-ring-tone-soft = Laini
settings-ring-play = Cheza mlio wa simu
settings-ring-volume = Sauti ya mlio
settings-ring-volume-note = Simu huita kwa sauti kubwa kiasi gani.
settings-speaker = Spika
settings-speaker-note = Mahali simu huita, na mahali unaposikia upande mwingine katika simu za intaneti.
# Cisco's license asks for these exact words: keep them in English in every language.
settings-openh264 = OpenH264 Video Codec provided by Cisco Systems, Inc.
settings-openh264-note = Husimba picha za kamera yako wakati kompyuta hii haina kisimbaji cha video cha maunzi. foon huipakua kutoka Cisco unapoiwasha.
settings-openh264-downloading = Inapakua OpenH264 kutoka Cisco…
# $error is the system's own words, often in English.
settings-openh264-failed = Imeshindwa kupakua OpenH264: { $error }
settings-appearance = Mwonekano
settings-appearance-system = Fuata mfumo
settings-appearance-light = Angavu
settings-appearance-dark = Giza
settings-colors = Rangi
settings-system-accent = Tumia rangi ya msisitizo ya mfumo
settings-omarchy-note = Rangi zinatokana na rangi ya msisitizo ya “{ $theme }”.
settings-system-accent-note = Rangi zinatokana na rangi ya msisitizo ya mfumo.
settings-system-accent-none = Mfumo hauna rangi ya msisitizo, kwa hivyo foon inatumia rangi iliyochaguliwa hapa chini.
settings-accent-chosen-note = Rangi zinatokana na rangi iliyochaguliwa hapa chini.
settings-controls = Vidhibiti
settings-overlay = Vidhibiti vinavyoelea
settings-overlay-note = Vitufe vya simu huelea juu ya picha, na huteleza mbali kielekezi kinapotulia au kikiwa nje ya dirisha. Kikizimwa, hubaki kwenye upau ulio chini.
settings-overlay-delay = Ficha baada ya
settings-overlay-delay-note = Muda ambao kielekezi hutulia juu ya simu kabla vitufe vyake havijateleza mbali.
settings-seconds = sekunde { $seconds }
settings-transparency = Uwazi
settings-transparency-note = Kiasi cha picha kinachoonekana kupitia vidhibiti vinavyoelea.
settings-percent = { $percent }%
settings-corner-radius = Mviringo wa pembe
settings-corner-radius-note = Kwa vidirisha na vidhibiti vinavyoelea.
settings-pixels = pikseli { $pixels }
settings-animations = Uhuishaji
settings-animations-note = Pau na paneli zinazoteleza, vidirisha vinavyokua na vitufe vinavyodunda.
settings-animations-reduced = Umezimwa wakati mfumo unaomba mwendo uliopunguzwa.
