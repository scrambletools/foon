//! foon: video calls with the other computers on an AVB network.

// Release builds on Windows open no console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
mod activation;
mod app;
mod avb_helpers;
mod call_view;
mod camera;
#[cfg(target_os = "macos")]
mod dock_macos;
mod home_view;
mod i18n;
#[cfg(unix)]
mod instance;
#[cfg(windows)]
#[path = "instance_windows.rs"]
mod instance;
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

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

use iced::futures::StreamExt;
use iced::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use scramble_ui::{font, omarchy};

/// Events from other threads, delivered through a subscription.
#[derive(Debug, Clone)]
pub enum External {
    OmarchyThemeChanged,
    /// The AVB network or the calls changed.
    Avb,
    /// The internet calls or their links changed.
    Internet,
    /// The network under an internet call bears this many bits a second.
    InternetRate(u64),
    /// The other side of an internet call lost a picture, and asks for a key one.
    InternetKeyframe,
    /// It is time to ask again for the token that wakes this phone.
    NextToken,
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
    /// The person swept foon off the phone's list of open apps.
    #[cfg(target_os = "android")]
    Removed,
    /// The phone's own call screen turned the microphone off, or on again.
    #[cfg(target_os = "ios")]
    Muted(bool),
    /// Started for a ring that never came, or at login with calls or the menu bar item off since: foon goes.
    WokenIdle,
}

static EXTERNAL_EVENTS: Mutex<Option<UnboundedReceiver<External>>> = Mutex::new(None);
static EXTERNAL_SENDER: OnceLock<UnboundedSender<External>> = OnceLock::new();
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
    if let Some(sender) = EXTERNAL_SENDER.get() {
        let _ = sender.unbounded_send(event);
    }
}

static REDRAW_SENDER: OnceLock<UnboundedSender<()>> = OnceLock::new();
static REDRAW_ASKED: AtomicBool = AtomicBool::new(false);

/// Draws every window again soon, from any thread, as a live picture is ready.
pub fn redraw() {
    if let Some(sender) = REDRAW_SENDER.get()
        && !REDRAW_ASKED.swap(true, Ordering::AcqRel)
    {
        let _ = sender.unbounded_send(());
    }
}

/// The task that makes the redraws `redraw` asks for.
pub fn redraws<T: Send + 'static>() -> iced::Task<T> {
    let (sender, receiver) = mpsc::unbounded();
    if REDRAW_SENDER.set(sender).is_err() {
        return iced::Task::none();
    }
    iced::Task::run(receiver, |()| ()).then(|()| {
        REDRAW_ASKED.store(false, Ordering::Release);
        iced_runtime::task::effect(iced_runtime::Action::Window(
            iced_runtime::window::Action::RedrawAll,
        ))
    })
}

fn external_events() -> impl iced::futures::Stream<Item = External> {
    let receiver = EXTERNAL_EVENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    iced::futures::stream::iter(receiver).flatten()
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

/// Puts how foon draws, and what goes wrong with it, in a development build's log.
#[cfg(target_os = "android")]
struct DevelopmentLog;

#[cfg(target_os = "android")]
impl log::Log for DevelopmentLog {
    fn enabled(&self, about: &log::Metadata) -> bool {
        about.level() <= log::Level::Warn || about.target().starts_with("iced_wgpu")
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!("{}: {}", record.target(), record.args());
        }
    }

    fn flush(&self) {}
}

#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: scramble_ui::mobile::AndroidApp) {
    scramble_ui::mobile::start(app);
    if let Some((vm, context)) = scramble_ui::mobile::java::pointers() {
        // SAFETY: both live as long as the process.
        unsafe { scramble_media::android::set_java(vm, context) };
    }
    if !paths::PRODUCTION && log::set_logger(&DevelopmentLog).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    if let Err(error) = main() {
        eprintln!("foon: {error}");
    }
}

fn main() -> iced::Result {
    #[cfg(target_os = "ios")]
    {
        scramble_ui::mobile::start();
        app::listen_for_calls();
    }
    // Started by an update's download, this installs it, starts foon again and goes.
    if let Some(code) = update::run_helper() {
        std::process::exit(code);
    }
    #[cfg(windows)]
    attach_console();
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

    let (sender, receiver) = mpsc::unbounded();
    let _ = EXTERNAL_SENDER.set(sender);

    #[cfg(unix)]
    if let Some(socket) = paths::runtime_dir().map(|dir| dir.join(instance::SOCKET_NAME)) {
        match instance::claim_or_forward(&socket) {
            Ok(instance::Role::Forwarded) => {
                if test_call.is_some() {
                    eprintln!("foon: foon runs already, so it makes no test call");
                }
                return Ok(());
            }
            Ok(instance::Role::Primary(listener)) => {
                listener.spawn(|| post(External::Activate));
            }
            Err(error) => eprintln!("foon: running without single instance: {error}"),
        }
    }
    #[cfg(windows)]
    match instance::claim_or_forward(&instance::pipe_name()) {
        Ok(instance::Role::Forwarded) => {
            if test_call.is_some() {
                eprintln!("foon: foon runs already, so it makes no test call");
            }
            return Ok(());
        }
        Ok(instance::Role::Primary(listener)) => {
            listener.spawn(|| post(External::Activate));
        }
        Err(error) => eprintln!("foon: running without single instance: {error}"),
    }

    #[cfg(target_os = "macos")]
    {
        open_macos::install(|| post(External::Activate));
        menu_macos::install();
    }

    let omarchy_dir = omarchy::current_theme_dir();
    if let Some(dir) = omarchy_dir.clone() {
        omarchy::watch(dir, || post(External::OmarchyThemeChanged));
    }
    *EXTERNAL_EVENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(receiver);
    #[cfg(all(unix, not(any(target_os = "android", target_os = "ios"))))]
    watch_signals();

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
        move || {
            app::Foon::boot(
                omarchy_dir.clone(),
                woken || background,
                test_call.clone(),
                link_test.clone(),
            )
        },
        app::Foon::update,
        app::Foon::view,
    )
    .settings(iced::Settings {
        fonts: font::files().chain(scramble_ui::mobile::fonts()).collect(),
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

/// SIGTERM, SIGINT and SIGHUP quit foon as closing it does, so a call under way ends on the other side too; a second one ends it at once.
#[cfg(all(unix, not(any(target_os = "android", target_os = "ios"))))]
fn watch_signals() {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
    let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGTERM, SIGINT, SIGHUP]) else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("signals".into())
        .spawn(move || {
            let mut signals = signals.forever();
            if signals.next().is_some() {
                post(External::Terminate);
            }
            if let Some(signal) = signals.next() {
                std::process::exit(128 + signal);
            }
        });
}

/// Writes --help and --version to the terminal foon was started from, as an app with no console window has nowhere else to print.
#[cfg(windows)]
#[allow(unsafe_code)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: takes no pointers, and fails harmlessly with no parent console or one already attached.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::futures::FutureExt;

    #[test]
    fn a_redraw_asked_before_the_start_holds_up_none_after() {
        redraw();
        let mut drawn = iced_runtime::task::into_stream(redraws::<()>()).unwrap();
        redraw();
        let polls = std::iter::repeat_with(|| drawn.next().now_or_never().flatten());
        assert!(polls.take(3).any(|action| action.is_some()));
    }
}
