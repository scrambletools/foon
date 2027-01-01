#![allow(unsafe_code)]

use std::cell::RefCell;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use dispatch2::DispatchQueue;
use internet_calling::{Call, CallId, Ended, InternetCalling, Phase, Settings, Snapshot};
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_avf_audio::{
    AVAudioSession, AVAudioSessionCategoryOptions, AVAudioSessionCategoryPlayAndRecord,
};
use objc2_call_kit::{
    CXAction, CXAnswerCallAction, CXCallController, CXCallEndedReason, CXCallUpdate,
    CXEndCallAction, CXHandle, CXHandleType, CXProvider, CXProviderConfiguration,
    CXProviderDelegate, CXSetMutedCallAction, CXStartCallAction,
};
use objc2_foundation::{NSError, NSLocale, NSSet, NSString, NSUUID};
use objc2_push_kit::{
    PKPushCredentials, PKPushPayload, PKPushRegistry, PKPushRegistryDelegate, PKPushType,
    PKPushTypeVoIP,
};

use crate::External;

pub const POSSIBLE: bool = true;

/// How long the call screen waits for the ring this phone was woken for.
const RING_WAIT: Duration = Duration::from_secs(25);

/// What makes a call's number the call screen's: the other half of its UUID.
const CALL_MARK: [u8; 8] = *b"foon.run";

/// What the call screen refuses a call for that foon is to ring for itself: anything unknown, and no permission.
const RING_ANYWAY: [isize; 2] = [0, 1];

static CALLING: Mutex<Option<Arc<InternetCalling>>> = Mutex::new(None);
static TOKEN: Mutex<Option<String>> = Mutex::new(None);
/// Whether foon wants to be woken, and the call service wakes iPhones.
static WANTED: AtomicBool = AtomicBool::new(false);
/// Whether the phone's call screen rings, in foon's place.
static SCREEN_RINGS: AtomicBool = AtomicBool::new(false);
static ACCEPTED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// The phone's call screen, on the main thread alone.
    static SCREEN: RefCell<Option<CallScreen>> = const { RefCell::new(None) };
}

struct CallScreen {
    provider: Retained<CXProvider>,
    controller: Retained<CXCallController>,
    pushes: Retained<PKPushRegistry>,
    _listener: Retained<Listener>,
    shown: Option<Shown>,
    /// The call last taken off the screen, which may still be ending.
    over: Option<CallId>,
    /// A ring declined before it came.
    declined: Option<CallId>,
}

/// The call on the call screen.
#[derive(Clone)]
struct Shown {
    uuid: Retained<NSUUID>,
    /// None where the push named no call.
    call: Option<CallId>,
    name: String,
    /// The mailbox told of the call, rather than only the push.
    came: bool,
    answered: bool,
    connected: bool,
    muted: bool,
}

fn calling() -> Option<Arc<InternetCalling>> {
    CALLING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

fn call() -> Option<Call> {
    calling()?.snapshot().call
}

fn uuid(call: CallId) -> Retained<NSUUID> {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&call.0.to_be_bytes());
    bytes[8..].copy_from_slice(&CALL_MARK);
    NSUUID::from_bytes(bytes)
}

fn on_main(run: impl FnOnce() + Send + 'static) {
    DispatchQueue::main().exec_async(run);
}

fn with_screen<T>(run: impl FnOnce(&mut CallScreen) -> T) -> Option<T> {
    SCREEN.with_borrow_mut(|screen| screen.as_mut().map(run))
}

/// Apple allows no call screen of an app's own in mainland China, and the simulator shows none.
fn has_call_screen() -> bool {
    let asked = !crate::paths::PRODUCTION && std::env::var_os("FOON_CALL_SCREEN").is_some();
    let china = NSLocale::currentLocale()
        .regionCode()
        .is_some_and(|country| country.to_string() == "CN");
    asked || !(china || cfg!(target_abi = "sim"))
}

/// Listens for the pushes that wake this phone, and for what the person presses on its call screen, from foon's start on.
pub fn listen() {
    if !has_call_screen() {
        return;
    }
    SCREEN_RINGS.store(true, Ordering::Relaxed);
    on_main(|| {
        let listener = Listener::new();
        // SAFETY: on the main thread, whose queue each of these then calls the listener on.
        let screen = unsafe {
            let looks = CXProviderConfiguration::new();
            looks.setSupportsVideo(true);
            looks.setMaximumCallGroups(1);
            looks.setMaximumCallsPerCallGroup(1);
            looks.setIncludesCallsInRecents(false);
            let provider = CXProvider::initWithConfiguration(CXProvider::alloc(), &looks);
            provider.setDelegate_queue(Some(ProtocolObject::from_ref(&*listener)), None);
            let pushes =
                PKPushRegistry::initWithQueue(PKPushRegistry::alloc(), Some(DispatchQueue::main()));
            pushes.setDelegate(Some(ProtocolObject::from_ref(&*listener)));
            CallScreen {
                provider,
                controller: CXCallController::new(),
                pushes,
                _listener: listener,
                shown: None,
                over: None,
                declined: None,
            }
        };
        ask_for_token(&screen.pushes);
        SCREEN.set(Some(screen));
        follow();
    });
}

fn ask_for_token(pushes: &PKPushRegistry) {
    // SAFETY: PushKit's own constant, on the main thread.
    unsafe { pushes.setDesiredPushTypes(Some(&NSSet::from_slice(&[PKPushTypeVoIP]))) };
}

pub fn adopt(settings: Settings) -> io::Result<Arc<InternetCalling>> {
    let started = internet_calling::start(settings, || {
        crate::post(External::Internet);
        on_main(follow);
    })?;
    let started = Arc::new(started);
    *CALLING.lock().unwrap_or_else(PoisonError::into_inner) = Some(started.clone());
    Ok(started)
}

pub fn release() {
    let calling = CALLING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    drop(calling);
    on_main(follow);
}

/// Who wakes this phone, where the call service can have it woken.
pub fn waker(snapshot: &Snapshot) -> Option<String> {
    snapshot.wakes_apple.then(|| "apple".to_owned())
}

pub fn register(_waker: &str) {
    WANTED.store(true, Ordering::Relaxed);
    leave_token();
}

pub fn forget() {
    eprintln!("foon: Apple's push service gave this phone up, so it asks anew");
    on_main(|| {
        with_screen(|screen| {
            // SAFETY: on the main thread.
            unsafe { screen.pushes.setDesiredPushTypes(None) };
            ask_for_token(&screen.pushes);
        });
    });
}

fn leave_token() {
    let token = TOKEN.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if let (Some(token), Some(calling), true) = (token, calling(), WANTED.load(Ordering::Relaxed)) {
        eprintln!("foon: Apple's push service wakes this phone for a ring");
        calling.wake_by(Some(token));
    }
}

/// Whether foon rings itself: where the call screen does not.
pub fn rings_here() -> bool {
    !SCREEN_RINGS.load(Ordering::Relaxed)
}

/// Whether the person just answered the ring on the call screen, and iOS gave foon the sound.
pub fn accepted() -> bool {
    call().is_some_and(|call| call.phase == Phase::Incoming)
        && ACCEPTED.swap(false, Ordering::Relaxed)
}

pub fn rang_for_nothing() -> bool {
    false
}

pub fn behind_lock() {}

/// Tells the call screen that the person turned the microphone off in foon, or on again.
pub fn muted(muted: bool) {
    on_main(move || {
        with_screen(|screen| {
            let Some(shown) = screen.shown.as_mut().filter(|shown| shown.muted != muted) else {
                return;
            };
            shown.muted = muted;
            let uuid = shown.uuid.clone();
            // SAFETY: on the main thread.
            let action = unsafe {
                CXSetMutedCallAction::initWithCallUUID_muted(
                    CXSetMutedCallAction::alloc(),
                    &uuid,
                    muted,
                )
            };
            screen.ask(&action);
        });
    });
}

fn update(name: &str) -> Retained<CXCallUpdate> {
    // SAFETY: a new object, set up before anyone else has it.
    unsafe {
        let update = CXCallUpdate::new();
        update.setRemoteHandle(Some(&handle()));
        update.setLocalizedCallerName(Some(&NSString::from_str(name)));
        update.setHasVideo(true);
        update.setSupportsHolding(false);
        update.setSupportsGrouping(false);
        update.setSupportsUngrouping(false);
        update.setSupportsDTMF(false);
        update
    }
}

fn handle() -> Retained<CXHandle> {
    // SAFETY: a new object of plain text.
    unsafe {
        CXHandle::initWithType_value(
            CXHandle::alloc(),
            CXHandleType::Generic,
            &NSString::from_str("foon"),
        )
    }
}

/// The caller's name, or foon's where the caller gave none.
fn named(name: &str) -> String {
    if name.is_empty() {
        "foon".to_owned()
    } else {
        name.to_owned()
    }
}

/// Brings the call screen to how foon's call stands.
fn follow() {
    let call = call();
    with_screen(|screen| screen.follow(call.as_ref()));
}

impl CallScreen {
    fn follow(&mut self, call: Option<&Call>) {
        let live = call.filter(|call| !matches!(call.phase, Phase::Ended(_)));
        if let Some(shown) = &self.shown {
            let same = live.is_some_and(|live| shown.call.is_none_or(|id| id == live.id));
            // A ring this phone was woken for may still come, unless it came and went.
            let gone = call.is_some_and(|call| shown.call == Some(call.id)) || shown.came;
            if !same && gone {
                self.end(ended_why(call));
            }
        }
        let Some(live) = live.filter(|live| self.over != Some(live.id)) else {
            return;
        };
        if self.declined == Some(live.id) {
            self.over = self.declined.take();
            if let Some(calling) = calling() {
                calling.answer(false);
            }
            return;
        }
        if self.shown.is_none() {
            self.show(live);
        }
        self.keep_up(live);
    }

    fn show(&mut self, call: &Call) {
        let (uuid, name) = (uuid(call.id), named(&call.name));
        self.shown = Some(Shown {
            uuid: uuid.clone(),
            call: Some(call.id),
            name: name.clone(),
            came: true,
            answered: false,
            connected: false,
            muted: false,
        });
        if !call.outgoing {
            self.report(&uuid, &name);
            return;
        }
        // SAFETY: on the main thread.
        let action = unsafe {
            let action = CXStartCallAction::initWithCallUUID_handle(
                CXStartCallAction::alloc(),
                &uuid,
                &handle(),
            );
            action.setVideo(true);
            action
        };
        self.ask(&action);
    }

    /// Takes over what changed in `call`: its name, and that it was answered.
    fn keep_up(&mut self, call: &Call) {
        let Some(shown) = self
            .shown
            .as_mut()
            .filter(|shown| shown.call.is_none_or(|id| id == call.id))
        else {
            return;
        };
        shown.came = true;
        shown.call = Some(call.id);
        let name = named(&call.name);
        let renamed = shown.name != name;
        let connects = call.phase == Phase::InCall && !shown.connected;
        let answered = shown.answered;
        shown.answered |= connects;
        shown.connected |= connects;
        shown.name.clone_from(&name);
        let uuid = shown.uuid.clone();
        // SAFETY: on the main thread, for a call the screen shows or has just let go.
        unsafe {
            if renamed {
                self.provider
                    .reportCallWithUUID_updated(&uuid, &update(&name));
            }
            if connects && call.outgoing {
                self.provider
                    .reportOutgoingCallWithUUID_connectedAtDate(&uuid, None);
            } else if connects && !answered {
                let action =
                    CXAnswerCallAction::initWithCallUUID(CXAnswerCallAction::alloc(), &uuid);
                self.ask(&action);
            }
        }
    }

    fn report(&self, uuid: &NSUUID, name: &str) {
        SCREEN_RINGS.store(true, Ordering::Relaxed);
        let done = RcBlock::new(|error: *mut NSError| {
            // SAFETY: CallKit's error or none, valid for this call.
            let Some(error) = (unsafe { error.as_ref() }) else {
                return;
            };
            eprintln!("foon: the call screen did not take a ring: {error}");
            if RING_ANYWAY.contains(&error.code()) {
                SCREEN_RINGS.store(false, Ordering::Relaxed);
                crate::post(External::Internet);
            }
        });
        // SAFETY: on the main thread, with a block that touches only what any thread may.
        unsafe {
            self.provider
                .reportNewIncomingCallWithUUID_update_completion(uuid, &update(name), &done);
        }
    }

    fn end(&mut self, why: CXCallEndedReason) {
        let Some(shown) = self.shown.take() else {
            return;
        };
        self.over = shown.call;
        ACCEPTED.store(false, Ordering::Relaxed);
        SCREEN_RINGS.store(true, Ordering::Relaxed);
        // SAFETY: on the main thread.
        unsafe {
            self.provider
                .reportCallWithUUID_endedAtDate_reason(&shown.uuid, None, why);
        }
    }

    fn ask(&self, action: &CXAction) {
        let done = RcBlock::new(|error: *mut NSError| {
            // SAFETY: CallKit's error or none, valid for this call.
            if let Some(error) = unsafe { error.as_ref() } {
                eprintln!("foon: the call screen did not follow: {error}");
            }
        });
        // SAFETY: on the main thread, with a block that touches nothing of its own.
        unsafe {
            self.controller
                .requestTransactionWithAction_completion(action, &done);
        }
    }

    /// A push woke this phone for `call`, which iOS must see on the call screen at once.
    fn woken(&mut self, call: Option<CallId>) {
        let uuid = call.map_or_else(NSUUID::new, uuid);
        let known = self.shown.as_ref().is_some_and(|shown| shown.uuid == uuid);
        let over = call.is_some() && self.over == call;
        self.report(
            &uuid,
            self.shown
                .as_ref()
                .filter(|_| known)
                .map_or("foon", |shown| &shown.name),
        );
        if known {
            return;
        }
        if over || self.shown.is_some() {
            // SAFETY: on the main thread.
            unsafe {
                self.provider.reportCallWithUUID_endedAtDate_reason(
                    &uuid,
                    None,
                    CXCallEndedReason::Unanswered,
                );
            }
            return;
        }
        self.shown = Some(Shown {
            uuid,
            call,
            name: "foon".to_owned(),
            came: false,
            answered: false,
            connected: false,
            muted: false,
        });
        std::thread::spawn(move || {
            std::thread::sleep(RING_WAIT);
            on_main(move || {
                with_screen(|screen| {
                    let waits = screen
                        .shown
                        .as_ref()
                        .is_some_and(|shown| !shown.came && shown.call == call);
                    if waits {
                        screen.end(CXCallEndedReason::Unanswered);
                    }
                });
            });
        });
    }

    /// The person ended the call on the call screen, or declined it there.
    fn ended_here(&mut self) {
        let Some(shown) = self.shown.take() else {
            return;
        };
        ACCEPTED.store(false, Ordering::Relaxed);
        if !shown.came {
            self.declined = shown.call;
            return;
        }
        self.over = shown.call;
        let rings = call().is_some_and(|call| call.phase == Phase::Incoming);
        if let Some(calling) = calling() {
            if rings {
                calling.answer(false);
            } else {
                calling.leave();
            }
        }
    }
}

fn ended_why(call: Option<&Call>) -> CXCallEndedReason {
    match call.map(|call| call.phase) {
        Some(Phase::Ended(Ended::Missed | Ended::NoAnswer)) => CXCallEndedReason::Unanswered,
        Some(Phase::Ended(Ended::Unreachable | Ended::Unavailable | Ended::Lost)) => {
            CXCallEndedReason::Failed
        }
        _ => CXCallEndedReason::RemoteEnded,
    }
}

/// Has the sound go both ways before iOS gives it to foon, as the microphone opens only after.
fn ready_sound() {
    // SAFETY: the app's one audio session, with a category and options that go together.
    let ready = unsafe {
        AVAudioSessionCategoryPlayAndRecord.map_or(Ok(()), |category| {
            AVAudioSession::sharedInstance().setCategory_withOptions_error(
                category,
                AVAudioSessionCategoryOptions::DefaultToSpeaker
                    | AVAudioSessionCategoryOptions::AllowBluetoothA2DP,
            )
        })
    };
    if let Err(error) = ready {
        eprintln!("foon: the call's sound isn't ready: {error}");
    }
}

define_class!(
    /// Hears the call screen and the pushes, all on the main thread.
    #[unsafe(super(NSObject))]
    #[name = "FoonCallListener"]
    struct Listener;

    unsafe impl NSObjectProtocol for Listener {}

    unsafe impl CXProviderDelegate for Listener {
        #[unsafe(method(providerDidReset:))]
        fn reset(&self, _provider: &CXProvider) {
            eprintln!("foon: the phone's call screen started over");
            with_screen(CallScreen::ended_here);
        }

        #[unsafe(method(provider:performStartCallAction:))]
        fn start(&self, provider: &CXProvider, action: &CXStartCallAction) {
            // SAFETY: on the main thread, with the action CallKit asks for.
            unsafe {
                provider
                    .reportOutgoingCallWithUUID_startedConnectingAtDate(&action.callUUID(), None);
                action.fulfill();
            }
        }

        #[unsafe(method(provider:performAnswerCallAction:))]
        fn answer(&self, _provider: &CXProvider, action: &CXAnswerCallAction) {
            eprintln!("foon: the call screen answered the call");
            with_screen(|screen| {
                if let Some(shown) = &mut screen.shown {
                    shown.answered = true;
                }
            });
            ready_sound();
            // SAFETY: on the main thread, with the action CallKit asks for.
            unsafe { action.fulfill() };
        }

        #[unsafe(method(provider:performEndCallAction:))]
        fn end(&self, _provider: &CXProvider, action: &CXEndCallAction) {
            eprintln!("foon: the call screen ended the call");
            with_screen(CallScreen::ended_here);
            // SAFETY: as above.
            unsafe { action.fulfill() };
        }

        #[unsafe(method(provider:performSetMutedCallAction:))]
        fn set_muted(&self, _provider: &CXProvider, action: &CXSetMutedCallAction) {
            // SAFETY: as above.
            let muted = unsafe { action.isMuted() };
            with_screen(|screen| {
                if let Some(shown) = &mut screen.shown {
                    shown.muted = muted;
                }
            });
            crate::post(External::Muted(muted));
            // SAFETY: as above.
            unsafe { action.fulfill() };
        }

        #[unsafe(method(provider:didActivateAudioSession:))]
        fn sounds(&self, _provider: &CXProvider, _session: &AVAudioSession) {
            let answered = with_screen(|screen| {
                screen
                    .shown
                    .as_ref()
                    .is_some_and(|shown| shown.answered && !shown.connected)
            });
            if answered == Some(true) {
                ACCEPTED.store(true, Ordering::Relaxed);
                crate::post(External::Internet);
            }
        }
    }

    unsafe impl PKPushRegistryDelegate for Listener {
        #[unsafe(method(pushRegistry:didUpdatePushCredentials:forType:))]
        fn token(
            &self,
            _pushes: &PKPushRegistry,
            credentials: &PKPushCredentials,
            _kind: &PKPushType,
        ) {
            // SAFETY: the callback's own object.
            let token = unsafe { credentials.token() };
            let hex: String = token.iter().map(|byte| format!("{byte:02x}")).collect();
            *TOKEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(format!("apple:{hex}"));
            leave_token();
        }

        #[unsafe(method(pushRegistry:didInvalidatePushTokenForType:))]
        fn no_token(&self, _pushes: &PKPushRegistry, _kind: &PKPushType) {
            *TOKEN.lock().unwrap_or_else(PoisonError::into_inner) = None;
            if let Some(calling) = calling() {
                calling.wake_by(None);
            }
        }

        #[unsafe(method(pushRegistry:didReceiveIncomingPushWithPayload:forType:withCompletionHandler:))]
        fn push(
            &self,
            _pushes: &PKPushRegistry,
            payload: &PKPushPayload,
            _kind: &PKPushType,
            done: &DynBlock<dyn Fn()>,
        ) {
            // SAFETY: the callback's own object, whose dictionary holds what the service sent.
            let payload = unsafe { payload.dictionaryPayload() };
            let call = payload
                .objectForKey(&NSString::from_str("call"))
                .and_then(|call| call.downcast::<NSString>().ok())
                .and_then(|call| call.to_string().parse().ok());
            with_screen(|screen| screen.woken(call));
            if let Some(calling) = calling() {
                calling.woken();
            }
            done.call(());
        }
    }
);

impl Listener {
    fn new() -> Retained<Self> {
        // SAFETY: NSObject's own init.
        unsafe { msg_send![Self::alloc(), init] }
    }
}
