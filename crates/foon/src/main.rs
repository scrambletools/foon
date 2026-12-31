//! foon: video calls with the other computers on an AVB network.

// Release builds on Windows open no console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
mod activation;
mod app;
mod avb_helpers;
mod call_view;
mod camera;
mod home_view;
mod i18n;
#[cfg(any(target_os = "macos", test))]
mod login_macos;
#[cfg(target_os = "macos")]
mod menu_macos;
mod mirror_view;
#[cfg(target_os = "macos")]
mod open_macos;
mod openh264;
mod paths;
#[cfg(target_os = "linux")]
mod self_view;
mod settings;
mod settings_view;
mod tray;
mod update;
mod video;
mod window;

#[cfg(target_os = "linux")]
use std::sync::OnceLock;
use std::time::Duration;

use scramble_system::{instance, process};
use scramble_ui::font;
use scramble_ui::inbox::Inbox;

/// Events from other threads, delivered through a subscription.
#[derive(Debug, Clone)]
pub enum External {
    /// The AVB network or the calls changed.
    Avb,
    /// The internet calls or their links changed.
    Internet,
    /// The network under an internet call bears this many bits a second.
    InternetRate(u64),
    /// The other side of an internet call lost a picture, and asks for a key one.
    InternetKeyframe,
    /// avb-endpointd woke foon for a call ringing here, as its parameter and the Ring's flags say it.
    Call(String, u8),
    /// The ended call of this number has shown long enough.
    CallEndedShown(u64),
    /// What a player in the call's window says.
    CallPlayer(scramble_media::Event),
    /// The mirror's camera shows its first picture, or failed.
    Mirror,
    /// Another launch of foon, or a launcher through the bus, asked it to show itself.
    Activate,
    /// The system asked foon to quit, as at logout or shutdown, or the Mac's app menu did.
    #[cfg(unix)]
    Terminate,
    /// The Mac's app menu asked for Settings.
    #[cfg(target_os = "macos")]
    Settings,
    /// The tray icon's or menu bar item's menu asked this.
    Tray(tray::Asked),
    /// Started for a ring that never came, or at login with calls or the menu bar item off since: foon goes.
    WokenIdle,
}

static EVENTS: Inbox<External> = Inbox::new();
#[cfg(target_os = "linux")]
static ACTIVATION: OnceLock<Option<activation::Service>> = OnceLock::new();

/// Whether foon holds the name on the session bus that avb-endpointd wakes it by.
pub(crate) fn holds_bus_name() -> bool {
    #[cfg(target_os = "linux")]
    {
        ACTIVATION.get().is_some_and(Option::is_some)
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// How long foon, started by the bus, waits for the ring it was started for.
const WOKEN_WAIT: Duration = Duration::from_secs(30);

/// Sends `event` to the app from any thread.
pub fn post(event: External) {
    EVENTS.send(event);
}

fn external_events() -> impl iced::futures::Stream<Item = External> {
    EVENTS.stream()
}

fn version() -> String {
    let build = if paths::PRODUCTION {
        concat!(" (", env!("FOON_COMMIT"), ")")
    } else {
        concat!(
            " (dev build, ",
            env!("FOON_COMMIT"),
            ", ",
            env!("FOON_BUILT"),
            " UTC)"
        )
    };
    format!(
        "foon {}{build}, FFmpeg {}",
        env!("CARGO_PKG_VERSION"),
        scramble_media::ffmpeg_version()
    )
}

/// Says whether foon may use raw Ethernet, and which wired interfaces it could take calls on.
/// The value an option takes, the next argument.
fn value(arguments: &mut impl Iterator<Item = String>, option: &str) -> String {
    arguments.next().unwrap_or_else(|| {
        eprintln!("foon: {option} takes a value");
        std::process::exit(2);
    })
}

fn print_interfaces() {
    match avb_media::check_access() {
        Ok(()) => println!("raw Ethernet: ready"),
        Err(error) => println!("raw Ethernet: {error}"),
    }
    let interfaces = avb_media::interfaces();
    if interfaces.is_empty() {
        println!("no wired interfaces found");
    }
    let width = interfaces
        .iter()
        .map(|interface| interface.name.len())
        .max()
        .unwrap_or(0);
    let (can, cannot) = if cfg!(target_os = "macos") {
        ("AVB on, can take calls", "AVB off in Audio MIDI Setup")
    } else {
        (
            "PTP hardware clock, can take calls",
            "no PTP hardware clock",
        )
    };
    for interface in interfaces {
        println!(
            "{:<width$}  {:<4}  {}",
            interface.name,
            if interface.up { "up" } else { "down" },
            if interface.can_send { can } else { cannot },
        );
    }
}

fn main() -> iced::Result {
    // Started by an update's download, this installs it, starts foon again and goes.
    if let Some(code) = update::run_helper() {
        std::process::exit(code);
    }
    process::join_terminal();
    scramble_ui::input::remember_interface_thread();
    // Started by the session bus for a ring, or at login on a Mac: no window until asked.
    let mut woken = false;
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut background = false;
    let mut call = None;
    let mut answer = None;
    let mut hang_up_after = None;
    let mut routing = internet_calling::Routing::Every;
    let mut preview = None;
    let mut link_test = None;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "" => {}
            "-h" | "--help" => {
                println!("{}", fl!("usage-help"));
                return Ok(());
            }
            "-V" | "--version" => {
                println!("{}", version());
                return Ok(());
            }
            "--interfaces" => {
                print_interfaces();
                return Ok(());
            }
            "--gapplication-service" => woken = true,
            #[cfg(target_os = "macos")]
            login_macos::BACKGROUND => background = true,
            // A development build's test call, with nobody there to press Call or hang up.
            "--call" if !paths::PRODUCTION => call = Some(value(&mut arguments, "--call")),
            "--answer" if !paths::PRODUCTION => answer = Some(value(&mut arguments, "--answer")),
            // The same over the internet: make a link and answer its call, or call a link.
            "--make-link" if !paths::PRODUCTION => {
                link_test = Some(app::LinkTest::Make(
                    value(&mut arguments, "--make-link").into(),
                ));
            }
            "--call-link" if !paths::PRODUCTION => {
                link_test = Some(app::LinkTest::Call(value(&mut arguments, "--call-link")));
            }
            // A development build's timing of the camera calls send, coded with nothing sent.
            #[cfg(target_os = "macos")]
            "--camera-test" if !paths::PRODUCTION => {
                let text = value(&mut arguments, "--camera-test");
                let Some(seconds) = app::seconds(&text) else {
                    eprintln!("foon: --camera-test takes whole seconds, not {text:?}");
                    std::process::exit(2);
                };
                std::process::exit(if app::camera_test(seconds.as_secs()) {
                    0
                } else {
                    1
                });
            }
            "--relay-only" if !paths::PRODUCTION => routing = internet_calling::Routing::Relayed,
            "--relay-only-tls" if !paths::PRODUCTION => {
                routing = internet_calling::Routing::RelayedOverTls;
            }
            "--preview" if !paths::PRODUCTION => {
                let text = value(&mut arguments, "--preview");
                preview = Some(app::seconds(&text).unwrap_or_else(|| {
                    eprintln!("foon: --preview takes whole seconds, not {text:?}");
                    std::process::exit(2);
                }));
            }
            "--hang-up-after" if !paths::PRODUCTION => {
                let text = value(&mut arguments, "--hang-up-after");
                hang_up_after = Some(app::seconds(&text).unwrap_or_else(|| {
                    eprintln!("foon: --hang-up-after takes whole seconds, not {text:?}");
                    std::process::exit(2);
                }));
            }
            option => {
                eprintln!("foon: unknown option {option}\n\n{}\n", fl!("usage-help"));
                std::process::exit(2);
            }
        }
    }
    if [call.is_some(), answer.is_some(), link_test.is_some()]
        .into_iter()
        .filter(|given| *given)
        .count()
        > 1
    {
        eprintln!("foon: a test call takes one of --call, --answer, --make-link or --call-link");
        std::process::exit(2);
    }
    if hang_up_after.is_some() && call.is_none() && answer.is_none() && link_test.is_none() {
        eprintln!("foon: --hang-up-after goes with --call, --answer, --make-link or --call-link");
        std::process::exit(2);
    }
    if routing != internet_calling::Routing::Every && link_test.is_none() {
        eprintln!("foon: --relay-only and --relay-only-tls go with --make-link or --call-link");
        std::process::exit(2);
    }
    if preview.is_some() && link_test.is_none() {
        eprintln!("foon: --preview goes with --make-link or --call-link");
        std::process::exit(2);
    }
    let link_test = link_test.map(|test| (test, hang_up_after, routing, preview));
    let test_call = call
        .map(|name| (name, false))
        .or(answer.map(|name| (name, true)))
        .map(|(name, answer)| app::TestCall {
            name,
            answer,
            hang_up_after,
        });
    // Before anything looks for a sound device, so cpal reaches the sound server.
    #[cfg(target_os = "linux")]
    scramble_media::pulse_cookie::ensure();

    match instance::claim(&paths::APP, &[]) {
        Ok(instance::Role::Passed) => {
            if test_call.is_some() {
                eprintln!("foon: foon runs already, so it makes no test call");
            }
            return Ok(());
        }
        Ok(instance::Role::First(listener)) => {
            if let Err(error) = listener.listen(|_| post(External::Activate)) {
                eprintln!("foon: later launches can't reach this one: {error}");
            }
        }
        Err(error) => eprintln!("foon: running without single instance: {error}"),
    }

    #[cfg(target_os = "macos")]
    {
        open_macos::install(|| post(External::Activate));
        menu_macos::install();
    }

    // As at logout: a call under way then ends on the other side too.
    #[cfg(unix)]
    if let Err(error) = process::on_end(|| post(External::Terminate)) {
        eprintln!("foon: signals end foon at once: {error}");
    }

    #[cfg(target_os = "linux")]
    let _ = ACTIVATION.set(activation::start(|asked| {
        post(match asked {
            activation::Asked::Activate => External::Activate,
            activation::Asked::Call(parameter, flags) => External::Call(parameter, flags),
        });
    }));
    if woken {
        std::thread::spawn(|| {
            std::thread::sleep(WOKEN_WAIT);
            post(External::WokenIdle);
        });
    }

    iced::daemon(
        move || app::Foon::boot(woken || background, test_call.clone(), link_test.clone()),
        app::Foon::update,
        app::Foon::view,
    )
    .settings(iced::Settings {
        fonts: font::files().collect(),
        default_font: font::TEXT,
        default_text_size: font::DEFAULT_SIZE.into(),
        antialiasing: true,
        ..iced::Settings::default()
    })
    .title(app::Foon::title)
    .theme(app::Foon::theme)
    .subscription(app::Foon::subscription)
    .run()
}
