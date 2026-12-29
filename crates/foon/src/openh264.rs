//! Cisco's OpenH264, which codes an internet call's pictures on a computer with no hardware encoder. Cisco's license has each computer download it from Cisco and lets it be turned off and on again, so foon downloads it when Settings turn it on, and keeps it only once it matches Cisco's hash.

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, StreamOwned};
use rustls_platform_verifier::ConfigVerifierExt;
use sha2::{Digest, Sha256};

/// Where Cisco serves its builds.
const HOST: &str = "ciscobinary.openh264.org";

/// How long the download waits to connect, and for each piece.
const WAIT: Duration = Duration::from_secs(20);

/// The most bytes taken, packed or unpacked; Cisco's builds are about a megabyte.
const MOST: u64 = 16 << 20;

/// How OpenH264 stands, as Settings show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Off,
    Downloading,
    Ready(PathBuf),
    Failed(String),
}

/// What Cisco builds for a system and processor, and its SHA-256 as Cisco lists it.
fn library_for(os: &str, arch: &str) -> Option<(&'static str, &'static str)> {
    Some(match (os, arch) {
        ("linux", "x86_64") => (
            "libopenh264-2.7.0-linux64.8.so",
            "1522f873a482923c5ec018a4415e1866898197528828c50f90fd300c94620df3",
        ),
        ("linux", "aarch64") => (
            "libopenh264-2.7.0-linux-arm64.8.so",
            "9ac664b0154fd0868491c2a904397b8a05779874c0603b8b1f16ad15de1ffd82",
        ),
        ("macos", "aarch64") => (
            "libopenh264-2.7.0-mac-arm64.dylib",
            "2e1ae3cd10c08328ca03a1f304fd2a1a2a7e5658c6d5a8582101a963f7995ef0",
        ),
        ("macos", "x86_64") => (
            "libopenh264-2.7.0-mac-x64.dylib",
            "31d38bcbe9348e9b44ca38dd08fa1e2af79ffce6521276449ef05e3cd39136f4",
        ),
        ("windows", "x86_64") => (
            "openh264-2.7.0-win64.dll",
            "0ef5e7f3b38753b15c13afa0418d4d7805fa228e6adfd3e425bbf758cff1c288",
        ),
        ("windows", "aarch64") => (
            "openh264-2.7.0-win-arm64.dll",
            "2f8f11a40d1450fd5c7afc1c5e38b9f6ba6c95c47582845b16c0bfe154ed75a4",
        ),
        _ => return None,
    })
}

/// What Cisco builds for this computer.
fn library() -> Option<(&'static str, &'static str)> {
    library_for(std::env::consts::OS, std::env::consts::ARCH)
}

/// The App Store lets no app load code it downloads.
pub fn offered() -> bool {
    !crate::paths::APP_STORE && library().is_some()
}

/// Where the library is kept.
fn path() -> Option<PathBuf> {
    Some(
        crate::paths::data_dir()?
            .join("openh264")
            .join(library()?.0),
    )
}

/// The library, where it was downloaded before and still matches Cisco's hash.
pub fn downloaded() -> Option<PathBuf> {
    let path = path()?;
    let bytes = std::fs::read(&path).ok()?;
    (hex(&Sha256::digest(&bytes)) == library()?.1).then_some(path)
}

/// Downloads the library from Cisco, checks it against Cisco's hash and keeps it, giving where.
pub fn download() -> Result<PathBuf, String> {
    let (name, wanted) = library().ok_or("Cisco builds no OpenH264 for this computer")?;
    let path = path().ok_or("foon has no folder to keep it in")?;
    let packed = get(&format!("/{name}.bz2")).map_err(|error| error.to_string())?;
    let mut unpacked = Vec::new();
    bzip2::read::BzDecoder::new(packed.as_slice())
        .take(MOST)
        .read_to_end(&mut unpacked)
        .map_err(|error| format!("it didn't unpack: {error}"))?;
    let found = hex(&Sha256::digest(&unpacked));
    if found != wanted {
        return Err(format!(
            "it isn't the build Cisco lists, its SHA-256 is {found}"
        ));
    }
    let folder = path.parent().ok_or("foon has no folder to keep it in")?;
    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    // Written beside it first, so a library half written is never loaded.
    // Each download writes its own, as Settings can turn it off and on while one runs.
    static DOWNLOADS: AtomicU32 = AtomicU32::new(0);
    let part = path.with_extension(format!(
        "part{}-{}",
        std::process::id(),
        DOWNLOADS.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&part, &unpacked).map_err(|error| error.to_string())?;
    std::fs::rename(&part, &path).map_err(|error| error.to_string())?;
    Ok(path)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The body Cisco's server gives for `path`.
fn get(path: &str) -> io::Result<Vec<u8>> {
    let config = Arc::new(ClientConfig::with_platform_verifier().map_err(io::Error::other)?);
    let mut tcp = None;
    let mut failed = io::Error::other(format!("{HOST} has no address"));
    for address in (HOST, 443).to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, WAIT) {
            Ok(connected) => {
                tcp = Some(connected);
                break;
            }
            Err(error) => failed = error,
        }
    }
    let tcp = tcp.ok_or(failed)?;
    tcp.set_read_timeout(Some(WAIT))?;
    tcp.set_write_timeout(Some(WAIT))?;
    let name = ServerName::try_from(HOST).map_err(io::Error::other)?;
    let connection = ClientConnection::new(config, name).map_err(io::Error::other)?;
    let mut stream = StreamOwned::new(connection, tcp);
    // HTTP/1.0, so the body comes whole and ends as the server closes.
    write!(
        stream,
        "GET {path} HTTP/1.0\r\nHost: {HOST}\r\nUser-Agent: foon\r\n\r\n"
    )?;
    stream.flush()?;
    let mut response = Vec::new();
    match stream.take(MOST).read_to_end(&mut response) {
        Ok(_) => {}
        // A server that closes without saying so, once all was read.
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {}
        Err(error) => return Err(error),
    }
    body(&response)
}

/// The body of a whole HTTP response, where it says 200 and is as long as it says.
fn body(response: &[u8]) -> io::Result<Vec<u8>> {
    let end = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| io::Error::other("the server's answer was cut short"))?;
    let head = String::from_utf8_lossy(&response[..end]);
    let mut lines = head.lines();
    let status = lines.next().unwrap_or_default();
    if status.split_whitespace().nth(1) != Some("200") {
        return Err(io::Error::other(format!("the server said {status:?}")));
    }
    let body = &response[end + 4..];
    let length = lines.find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())
            .flatten()
    });
    if length.is_some_and(|length| length != body.len()) {
        return Err(io::Error::other("the download was cut short"));
    }
    Ok(body.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_build_has_a_whole_hash() {
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("macos", "x86_64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            let (name, hash) = library_for(os, arch).unwrap();
            assert!(name.contains("2.7.0"), "{name}");
            assert_eq!(hash.len(), 64, "{name}");
            assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()), "{name}");
        }
        assert_eq!(library_for("freebsd", "x86_64"), None);
    }

    #[test]
    fn only_a_whole_answer_gives_its_body() {
        let ok = b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc";
        assert_eq!(body(ok).unwrap(), b"abc");
        let unsaid = b"HTTP/1.0 200 OK\r\nServer: x\r\n\r\nabcd";
        assert_eq!(body(unsaid).unwrap(), b"abcd");
        let short = b"HTTP/1.1 200 OK\r\ncontent-length: 5\r\n\r\nabc";
        assert!(body(short).is_err());
        let missing = b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n";
        assert!(body(missing).is_err());
        assert!(body(b"HTTP/1.1 200 OK\r\n").is_err());
    }
}
