//! On a Mac, a launch agent in `~/Library/LaunchAgents` starts foon in the background at login while calls are on, so a call rings.

#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};

/// The option the agent starts foon with.
pub const BACKGROUND: &str = "--background";

/// The agent's label: the app's identifier, so foon and a dev build each have their own.
fn label(bundle: Option<&str>) -> String {
    bundle.unwrap_or(crate::app::APP_ID).to_owned()
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn agent(program: &str, bundle: Option<&str>) -> String {
    let associated = bundle.map_or(String::new(), |bundle| {
        format!(
            "\t<key>AssociatedBundleIdentifiers</key>\n\t<string>{}</string>\n",
            escaped(bundle)
        )
    });
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
         \t<key>Label</key>\n\
         \t<string>{label}</string>\n\
         \t<key>ProgramArguments</key>\n\
         \t<array>\n\
         \t\t<string>{program}</string>\n\
         \t\t<string>{BACKGROUND}</string>\n\
         \t</array>\n\
         \t<key>RunAtLoad</key>\n\
         \t<true/>\n\
         \t<key>LimitLoadToSessionType</key>\n\
         \t<string>Aqua</string>\n\
         \t<key>ProcessType</key>\n\
         \t<string>Interactive</string>\n\
         {associated}\
         </dict>\n\
         </plist>\n",
        label = escaped(&label(bundle)),
        program = escaped(program),
    )
}

#[cfg(target_os = "macos")]
fn bundle() -> Option<String> {
    use objc2_foundation::NSBundle;
    NSBundle::mainBundle()
        .bundleIdentifier()
        .map(|id| id.to_string())
}

#[cfg(target_os = "macos")]
fn path(bundle: Option<&str>) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        Path::new(&home)
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", label(bundle))),
    )
}

/// Writes the agent where `on` says and it changed, as macOS tells the person of each new one; else takes it away.
#[cfg(target_os = "macos")]
pub fn follow(on: bool) {
    let bundle = bundle();
    let Some(path) = path(bundle.as_deref()) else {
        return;
    };
    if !on {
        if path.exists()
            && let Err(error) = std::fs::remove_file(&path)
        {
            eprintln!("foon: could not stop starting at login: {error}");
        }
        return;
    }
    let program = std::env::current_exe().and_then(|exe| exe.canonicalize());
    let Ok(program) = program else {
        return;
    };
    let text = agent(&program.to_string_lossy(), bundle.as_deref());
    if std::fs::read_to_string(&path).is_ok_and(|was| was == text) {
        return;
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&partial, text.as_bytes()))
        .and_then(|()| std::fs::rename(&partial, &path));
    if let Err(error) = written {
        eprintln!("foon: could not start at login: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_starts_foon_in_the_background_at_login() {
        let text = agent(
            "/Applications/foon & more.app/Contents/MacOS/foon",
            Some("run.foon"),
        );
        assert!(text.contains("<key>Label</key>\n\t<string>run.foon</string>"));
        assert!(text.contains(
            "<string>/Applications/foon &amp; more.app/Contents/MacOS/foon</string>\n\
             \t\t<string>--background</string>"
        ));
        assert!(text.contains("<key>RunAtLoad</key>\n\t<true/>"));
        assert!(
            text.contains("<key>AssociatedBundleIdentifiers</key>\n\t<string>run.foon</string>")
        );
        assert!(text.ends_with("</dict>\n</plist>\n"));
    }

    #[test]
    fn a_dev_build_and_a_build_out_of_a_bundle_have_agents_of_their_own() {
        assert_eq!(label(Some("run.foon.dev")), "run.foon.dev");
        let text = agent("/Users/me/foon/target/release/foon", None);
        assert!(text.contains(&format!("<string>{}</string>", crate::app::APP_ID)));
        assert!(!text.contains("AssociatedBundleIdentifiers"));
    }
}
