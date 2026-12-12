//! The server's certificate, loaded from PEM files and loaded again when they change, as certbot renews them.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::TlsAcceptor;

/// The certificate chain's file and its private key's, both PEM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsFiles {
    pub cert: PathBuf,
    pub key: PathBuf,
}

pub(crate) struct Certificates {
    files: TlsFiles,
    changed: (Option<SystemTime>, Option<SystemTime>),
    acceptor: TlsAcceptor,
}

impl Certificates {
    pub(crate) fn load(files: TlsFiles) -> io::Result<Certificates> {
        let changed = changed(&files);
        let acceptor = TlsAcceptor::from(config(&files)?);
        Ok(Certificates {
            files,
            changed,
            acceptor,
        })
    }

    pub(crate) fn acceptor(&self) -> TlsAcceptor {
        self.acceptor.clone()
    }

    /// Loads the files again if they changed, and keeps the certificate in use if they don't load.
    pub(crate) fn refresh(&mut self) {
        let changed = changed(&self.files);
        if changed == self.changed {
            return;
        }
        match config(&self.files) {
            Ok(config) => {
                eprintln!("foon-mailbox: loaded the renewed certificate");
                self.acceptor = TlsAcceptor::from(config);
                self.changed = changed;
            }
            Err(error) => {
                eprintln!(
                    "foon-mailbox: kept the certificate in use, as the new files don't load: {error}"
                );
            }
        }
    }
}

fn changed(files: &TlsFiles) -> (Option<SystemTime>, Option<SystemTime>) {
    let modified = |path| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    };
    (modified(&files.cert), modified(&files.key))
}

fn config(files: &TlsFiles) -> io::Result<Arc<ServerConfig>> {
    let unreadable = |what: &str, error: String| {
        io::Error::new(io::ErrorKind::InvalidData, format!("{what}: {error}"))
    };
    let cert = files.cert.display().to_string();
    let chain = CertificateDer::pem_file_iter(&files.cert)
        .map_err(|error| unreadable(&cert, error.to_string()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| unreadable(&cert, error.to_string()))?;
    if chain.is_empty() {
        return Err(unreadable(&cert, "no certificate in it".into()));
    }
    let key = PrivateKeyDer::from_pem_file(&files.key)
        .map_err(|error| unreadable(&files.key.display().to_string(), error.to_string()))?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(io::Error::other)?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(io::Error::other)?;
    Ok(Arc::new(config))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::Path;
    use std::time::Duration;

    /// Writes a file and sets when it changed, as a Mac's copy keeps the original's time and two quick writes can share one.
    fn put(path: &Path, contents: &[u8], seconds: u64) {
        let mut file = fs::File::create(path).unwrap();
        file.write_all(contents).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
            .unwrap();
    }

    #[test]
    fn renewed_files_load_and_broken_ones_leave_the_certificate_in_use() {
        let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/localhost");
        let cert = fs::read(fixtures.join("cert.pem")).unwrap();
        let key = fs::read(fixtures.join("key.pem")).unwrap();
        let folder =
            std::env::temp_dir().join(format!("mailbox-server-tls-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let files = TlsFiles {
            cert: folder.join("cert.pem"),
            key: folder.join("key.pem"),
        };
        put(&files.cert, &cert, 1);
        put(&files.key, &key, 1);
        let mut certificates = Certificates::load(files.clone()).unwrap();
        let first = certificates.changed;

        put(&files.cert, b"not a certificate", 2);
        assert!(Certificates::load(files.clone()).is_err());
        certificates.refresh();
        assert_eq!(certificates.changed, first);

        put(&files.cert, &cert, 3);
        certificates.refresh();
        assert_ne!(certificates.changed, first);
        assert_eq!(certificates.changed, changed(&files));
        fs::remove_dir_all(&folder).unwrap();
    }
}
