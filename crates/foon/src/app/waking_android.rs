use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use internet_calling::{CallId, InternetCalling, Phase, Routing, Settings, Snapshot};
use scramble_ui::mobile::java::jni::errors::Result;
use scramble_ui::mobile::java::jni::objects::{JObject, JString, JValue};
use scramble_ui::mobile::java::jni::sys::{jboolean, jstring};
use scramble_ui::mobile::java::jni::{JNIEnv, JavaVM};
use scramble_ui::mobile::java::{self, attempt, told, with_context};

use crate::External;

pub const POSSIBLE: bool = true;

const RINGS: &str = "run.foon.RingService";
const ADDRESSES: &str = "run.foon.PushAddress";

/// What the token's registration goes by, which comes back in front of the token.
const REGISTRATION: &str = "0:foon";

/// How long a woken foon waits for the ring it was woken for.
const RING_WAIT: Duration = Duration::from_secs(25);

/// How often a woken foon looks whether it may go.
const LOOK: Duration = Duration::from_millis(500);

/// The calls and who holds them: the app, or a foon woken with no app.
struct Held {
    calling: Option<Arc<InternetCalling>>,
    app: bool,
    /// The call the notification rings for.
    rings: Option<CallId>,
    /// While woken for a ring, until when to wait for it.
    woken: Option<Instant>,
}

static HELD: Mutex<Held> = Mutex::new(Held {
    calling: None,
    app: false,
    rings: None,
    woken: None,
});
static VISIBLE: AtomicBool = AtomicBool::new(false);
static ACCEPTED: AtomicBool = AtomicBool::new(false);
/// Whether foon came to the front and may show over the lock screen for a call that is gone.
static CAME: AtomicBool = AtomicBool::new(false);

fn held() -> MutexGuard<'static, Held> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

fn begin(settings: Settings) -> io::Result<Arc<InternetCalling>> {
    internet_calling::start(settings, || {
        crate::post(External::Internet);
        follow();
    })
    .map(Arc::new)
}

/// The calls a woken foon already began, with the call that rings, or new ones.
pub fn adopt(settings: Settings) -> io::Result<Arc<InternetCalling>> {
    let mut held = held();
    let calling = match held.calling.clone() {
        Some(calling) => calling,
        None => begin(settings)?,
    };
    held.calling = Some(calling.clone());
    held.app = true;
    drop(held);
    crate::post(External::Internet);
    follow();
    Ok(calling)
}

pub fn release() {
    let calling = held().calling.take();
    drop(calling);
}

/// Rings by the notification while a call rings and foon does not show it, and by foon itself once it does.
fn follow() {
    let mut held = held();
    let ringing = held
        .calling
        .as_ref()
        .and_then(|calling| calling.snapshot().call)
        .filter(|call| call.phase == Phase::Incoming)
        .filter(|_| !(held.app && VISIBLE.load(Ordering::Relaxed)));
    let rings = ringing.as_ref().map(|call| call.id);
    if held.rings == rings {
        return;
    }
    held.rings = rings;
    match ringing {
        Some(call) => ring(&call.name),
        None => quiet(),
    }
}

fn ring(name: &str) {
    with_context(|env, context| {
        let class = java::class(env, context, RINGS)?;
        let texts = [
            name.to_owned(),
            crate::fl!("call-incoming"),
            crate::fl!("call-accept"),
            crate::fl!("call-decline"),
        ];
        let texts = java::strings(env, &texts.each_ref().map(String::as_str))?;
        env.call_static_method(
            class,
            "ring",
            "(Landroid/content/Context;[Ljava/lang/String;)V",
            &[JValue::Object(context), JValue::Object(&texts)],
        )?;
        Ok(())
    });
}

fn quiet() {
    tell_service("quiet");
}

fn tell_service(what: &str) {
    with_context(|env, context| {
        let class = java::class(env, context, RINGS)?;
        env.call_static_method(
            class,
            what,
            "(Landroid/content/Context;)V",
            &[JValue::Object(context)],
        )?;
        Ok(())
    });
}

/// The key Google's push service binds the token to, once the call service gave it.
pub fn waker(snapshot: &Snapshot) -> Option<String> {
    snapshot.wake_key.clone()
}

pub fn muted(_muted: bool) {}

/// Asks Google's push service for the token that wakes this phone, bound to `key`.
pub fn register(key: &str) {
    with_context(|env, context| {
        let class = java::class(env, context, ADDRESSES)?;
        let (key, kid) = (env.new_string(key)?, env.new_string(REGISTRATION)?);
        env.call_static_method(
            class,
            "ask",
            "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)V",
            &[
                JValue::Object(context),
                JValue::Object(&key),
                JValue::Object(&kid),
            ],
        )?;
        Ok(())
    });
}

/// Forgets the name this phone's token goes by, so that the next one asked for is new.
pub fn forget() {
    eprintln!("foon: Google's push service gave this phone up, so it asks anew");
    with_context(|env, context| {
        let class = java::class(env, context, ADDRESSES)?;
        env.call_static_method(
            class,
            "forget",
            "(Landroid/content/Context;)V",
            &[JValue::Object(context)],
        )?;
        Ok(())
    });
}

/// Whether foon rings itself: while it shows, and the phone is not silenced.
pub fn rings_here() -> bool {
    const NORMAL: i32 = 2;
    VISIBLE.load(Ordering::Relaxed)
        && with_context(|env, context| {
            let audio = java::service(env, context, "android/media/AudioManager")?;
            env.call_method(audio, "getRingerMode", "()I", &[])?.i()
        }) == Some(NORMAL)
}

/// Whether the person just accepted a call on its notification.
pub fn accepted() -> bool {
    ACCEPTED.swap(false, Ordering::Relaxed)
}

/// Whether foon came to the front since this last said so, with no call on.
pub fn rang_for_nothing() -> bool {
    let idle = held()
        .calling
        .as_ref()
        .and_then(|calling| calling.snapshot().call)
        .is_none_or(|call| matches!(call.phase, Phase::Ended(_)));
    idle && CAME.swap(false, Ordering::Relaxed)
}

/// Once the call is over, foon no longer shows over the lock screen.
pub fn behind_lock() {
    java::on_main(|env, activity| {
        for what in ["setShowWhenLocked", "setTurnScreenOn"] {
            env.call_method(activity, what, "(Z)V", &[JValue::Bool(0)])?;
        }
        Ok(())
    });
}

/// Gives this process the phone's Java, folders and authorities before foon's activity does, all as scramble-ui sets them later.
#[allow(unsafe_code)]
fn settle(env: &mut JNIEnv, context: &JObject) -> Result<()> {
    if java::pointers().is_some() {
        return Ok(());
    }
    let vm: JavaVM = env.get_java_vm()?;
    // SAFETY: the machine is the process's and the context the caller's; it is no activity, so it is let go of as one.
    unsafe { java::start(vm.get_java_vm_pointer().cast(), context.as_raw().cast()) };
    java::gone(env, context)?;
    let files = env
        .call_method(context, "getFilesDir", "()Ljava/io/File;", &[])?
        .l()?;
    if let Some(home) = java::said(env, &files)? {
        let home = std::path::PathBuf::from(home);
        let cache = home.join("../cache");
        // SAFETY: nothing of foon's runs yet, and scramble-ui later writes the same over these.
        unsafe {
            std::env::set_var("SSL_CERT_FILE", cache.join("authorities.pem"));
            std::env::set_var("TMPDIR", cache);
            std::env::set_var("HOME", home);
        }
    }
    Ok(())
}

/// Hears the ring this phone was woken for, with the app's calls or some of its own.
fn woken() {
    let mut held = held();
    let watched = held.woken.replace(Instant::now() + RING_WAIT).is_some();
    if let Some(calling) = &held.calling {
        calling.woken();
    } else {
        let path = crate::paths::config_file();
        let settings = path
            .and_then(|path| crate::settings::Settings::load(&path).ok())
            .unwrap_or_default();
        let settings = super::super::internet::calling_settings(&settings, Routing::Every);
        match settings.map(begin) {
            Some(Ok(calling)) => held.calling = Some(calling),
            Some(Err(error)) => eprintln!("foon: woken, but internet calls can't start: {error}"),
            None => {}
        }
    }
    drop(held);
    follow();
    if !watched {
        std::thread::spawn(watch);
    }
}

/// Lets the phone sleep again once the ring is over or never came.
fn watch() {
    let mut rang = false;
    loop {
        std::thread::sleep(LOOK);
        let mut held = held();
        let rings = held
            .calling
            .as_ref()
            .and_then(|calling| calling.snapshot().call)
            .is_some_and(|call| call.phase == Phase::Incoming);
        rang |= rings;
        let waits = !rang && held.woken.is_some_and(|until| Instant::now() < until);
        if rings || waits {
            continue;
        }
        held.woken = None;
        let done = (!held.app).then(|| held.calling.take()).flatten();
        drop(held);
        // Says goodbye before the phone may sleep.
        drop(done);
        tell_service("rest");
        return;
    }
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_RingService_words(
    mut env: JNIEnv,
    _: JObject,
    context: JObject,
) -> jstring {
    let words =
        settle(&mut env, &context).and_then(|()| env.new_string(crate::fl!("call-incoming-soon")));
    told(&mut env, words).unwrap_or_default().into_raw()
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_RingService_woken(_: JNIEnv, _: JObject) {
    std::thread::spawn(woken);
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_PushReceiver_heard(_: JNIEnv, _: JObject) {
    std::thread::spawn(woken);
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_PushReceiver_declined(_: JNIEnv, _: JObject) {
    if let Some(calling) = &held().calling {
        calling.answer(false);
    }
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_PushAddress_came(mut env: JNIEnv, _: JObject, answer: JString) {
    let answer = attempt(&mut env, |env| Ok(String::from(env.get_string(&answer)?)));
    let token = answer.as_deref().and_then(|answer| {
        answer
            .strip_prefix(REGISTRATION)
            .and_then(|rest| rest.strip_prefix(':'))
    });
    let Some(token) = token else {
        eprintln!("foon: closed, it won't ring: Google's push service gave no token ({answer:?})");
        return;
    };
    if let Some(calling) = &held().calling {
        eprintln!("foon: Google's push service wakes this phone for a ring");
        calling.wake_by(Some(token.to_owned()));
    }
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_FoonActivity_shows(_: JNIEnv, _: JObject, now: jboolean) {
    VISIBLE.store(now != 0, Ordering::Relaxed);
    if now != 0 {
        CAME.store(true, Ordering::Relaxed);
    }
    crate::post(External::Internet);
    std::thread::spawn(follow);
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_FoonActivity_accepted(_: JNIEnv, _: JObject) {
    ACCEPTED.store(true, Ordering::Relaxed);
    crate::post(External::Internet);
}
