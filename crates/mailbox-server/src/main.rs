//! foon-mailbox: foon's mailbox service, served from this machine.

use std::path::PathBuf;
use std::process::ExitCode;

use mailbox_server::{Server, Settings, TlsFiles, key_kept};

const USAGE: &str = "\
usage: foon-mailbox [--listen ADDRESS] [--data FOLDER] [--cert FILE --key FILE] [--wake-key FILE]

  --listen ADDRESS  where to listen, 127.0.0.1:8787 if not given
  --data FOLDER     where to keep the mailboxes; in memory if not given
  --cert FILE       the certificate chain, PEM, for TLS
  --key FILE        its private key, PEM
  --wake-key FILE   wakes phones for their rings through Google's push service,
                    by the key in FILE, which is made if missing

Without --cert and --key it speaks plain WebSockets, for this computer or
behind a proxy that speaks TLS. It loads the certificate files again
within an hour of their changing.";

fn main() -> ExitCode {
    let settings = match settings(std::env::args().skip(1)) {
        Ok(Some(settings)) => settings,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(why) => {
            eprintln!("foon-mailbox: {why}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let kept = match &settings.data {
        Some(folder) => format!("mailboxes in {}", folder.display()),
        None => "mailboxes in memory".into(),
    };
    match Server::start(settings) {
        Ok(server) => {
            eprintln!("foon-mailbox: serving {}, {kept}", server.service());
            server.wait();
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("foon-mailbox: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The settings the arguments give, or none when they ask for help.
fn settings(mut arguments: impl Iterator<Item = String>) -> Result<Option<Settings>, String> {
    let mut settings = Settings {
        listen: "127.0.0.1:8787".into(),
        ..Settings::default()
    };
    let (mut cert, mut key, mut wake_key) = (None, None, None);
    while let Some(argument) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| format!("{argument} wants a value"))
        };
        match argument.as_str() {
            "--listen" => settings.listen = value()?,
            "--data" => settings.data = Some(PathBuf::from(value()?)),
            "--cert" => cert = Some(PathBuf::from(value()?)),
            "--key" => key = Some(PathBuf::from(value()?)),
            "--wake-key" => wake_key = Some(PathBuf::from(value()?)),
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("{argument} isn't an option")),
        }
    }
    settings.tls = match (cert, key) {
        (Some(cert), Some(key)) => Some(TlsFiles { cert, key }),
        (None, None) => None,
        _ => return Err("--cert and --key go together".into()),
    };
    settings.wake_key = wake_key
        .map(|file| key_kept(&file).map_err(|error| format!("{}: {error}", file.display())))
        .transpose()?;
    Ok(Some(settings))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(arguments: &[&str]) -> Result<Option<Settings>, String> {
        settings(arguments.iter().map(|argument| argument.to_string()))
    }

    #[test]
    fn arguments_give_settings() {
        let plain = parsed(&[]).unwrap().unwrap();
        assert_eq!(plain.listen, "127.0.0.1:8787");
        assert_eq!((plain.data, plain.tls), (None, None));

        let served = parsed(&[
            "--listen",
            "0.0.0.0:443",
            "--data",
            "/var/lib/foon-mailbox",
            "--cert",
            "fullchain.pem",
            "--key",
            "privkey.pem",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(served.listen, "0.0.0.0:443");
        assert_eq!(served.data, Some(PathBuf::from("/var/lib/foon-mailbox")));
        assert_eq!(
            served.tls,
            Some(TlsFiles {
                cert: "fullchain.pem".into(),
                key: "privkey.pem".into(),
            })
        );
    }

    #[test]
    fn wrong_arguments_say_why() {
        assert_eq!(parsed(&["--help"]), Ok(None));
        assert!(parsed(&["--cert", "fullchain.pem"]).is_err());
        assert!(parsed(&["--data"]).is_err());
        assert!(parsed(&["--port", "443"]).is_err());
    }
}
