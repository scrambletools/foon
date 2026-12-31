//! Which certificates foon's own connections trust: those the system does.

use std::sync::Arc;

use rustls::ClientConfig;

#[cfg(not(target_os = "android"))]
pub fn tls_config() -> Result<Arc<ClientConfig>, rustls::Error> {
    use rustls_platform_verifier::ConfigVerifierExt;
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    ClientConfig::with_platform_verifier().map(Arc::new)
}

/// The system's verifier needs a Java part, so this reads the system's authorities from where Android keeps them.
#[cfg(target_os = "android")]
pub fn tls_config() -> Result<Arc<ClientConfig>, rustls::Error> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let mut roots = rustls::RootCertStore::empty();
    for folder in [
        "/apex/com.android.conscrypt/cacerts",
        "/system/etc/security/cacerts",
    ] {
        if roots.is_empty() {
            let found = rustls_native_certs::load_certs_from_paths(None, Some(folder.as_ref()));
            roots.add_parsable_certificates(found.certs);
        }
    }
    if roots.is_empty() {
        return Err(rustls::Error::General(
            "the system's certificate authorities were not found".into(),
        ));
    }
    Ok(Arc::new(
        ClientConfig::builder_with_provider(
            Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
        )
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth(),
    ))
}
