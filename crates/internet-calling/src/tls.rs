//! Which certificates foon's own connections trust: those the system does.

use std::sync::Arc;

use rustls::ClientConfig;

#[cfg(not(target_os = "android"))]
pub fn tls_config() -> Result<Arc<ClientConfig>, rustls::Error> {
    use rustls_platform_verifier::ConfigVerifierExt;
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    ClientConfig::with_platform_verifier().map(Arc::new)
}

/// The system's verifier needs a Java part, so this takes the authorities from the file `SSL_CERT_FILE` names, which scramble-ui makes.
#[cfg(target_os = "android")]
pub fn tls_config() -> Result<Arc<ClientConfig>, rustls::Error> {
    use rustls::pki_types::CertificateDer;
    use rustls::pki_types::pem::PemObject;
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let mut roots = rustls::RootCertStore::empty();
    if let Some(bundle) = std::env::var_os("SSL_CERT_FILE")
        && let Ok(authorities) = CertificateDer::pem_file_iter(bundle)
    {
        roots.add_parsable_certificates(authorities.flatten());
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
