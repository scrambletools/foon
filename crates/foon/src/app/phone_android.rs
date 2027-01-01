//! What foon asks of Android itself.

use scramble_ui::mobile::java::jni::JNIEnv;
use scramble_ui::mobile::java::jni::objects::{JObject, JValue};
use scramble_ui::mobile::java::{self, attempt, with_context};

use crate::External;

const SERVICE: &str = "run.foon.CallService";

pub fn device_name() -> Option<String> {
    let set = with_context(|env, context| {
        let resolver = env
            .call_method(
                context,
                "getContentResolver",
                "()Landroid/content/ContentResolver;",
                &[],
            )?
            .l()?;
        let key = env.new_string("device_name")?;
        let name = attempt(env, |env| {
            env.call_static_method(
                "android/provider/Settings$Global",
                "getString",
                "(Landroid/content/ContentResolver;Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&resolver), JValue::Object(&key)],
            )?
            .l()
        });
        java::text(env, name.unwrap_or_default())
    });
    let named =
        |name: Option<Option<String>>| name.flatten().filter(|name| !name.trim().is_empty());
    named(set).or_else(|| {
        named(with_context(|env, _| {
            let model = env
                .get_static_field("android/os/Build", "MODEL", "Ljava/lang/String;")?
                .l()?;
            java::text(env, model)
        }))
    })
}

pub fn is_computer() -> bool {
    with_context(|env, context| {
        let packages = env
            .call_method(
                context,
                "getPackageManager",
                "()Landroid/content/pm/PackageManager;",
                &[],
            )?
            .l()?;
        let feature = env.new_string("android.hardware.type.pc")?;
        env.call_method(
            packages,
            "hasSystemFeature",
            "(Ljava/lang/String;)Z",
            &[JValue::Object(&feature)],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Shows the call with `name` in a notification, which lets it go on behind other apps, or takes it away.
pub fn keep_call(name: Option<&str>) {
    with_context(|env, context| {
        let class = java::class(env, context, SERVICE)?;
        let Some(name) = name else {
            env.call_static_method(
                class,
                "hide",
                "(Landroid/content/Context;)V",
                &[JValue::Object(context)],
            )?;
            return Ok(());
        };
        let name = env.new_string(name)?;
        let says = env.new_string(crate::fl!("call-in-call"))?;
        env.call_static_method(
            class,
            "show",
            "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)V",
            &[
                JValue::Object(context),
                JValue::Object(&name),
                JValue::Object(&says),
            ],
        )?;
        Ok(())
    });
}

pub fn set_turned(quarters: u8) {
    scramble_media::android::set_display_rotation(quarters);
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_run_foon_CallService_removed(_: JNIEnv, _: JObject) {
    crate::post(External::Removed);
}
