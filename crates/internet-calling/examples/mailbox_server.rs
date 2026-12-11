//! Runs a mailbox service on this computer, for trying calls without the real one, at the address given or 127.0.0.1:8787.

#[path = "../tests/support/server.rs"]
// The tests' switches go unused here.
#[allow(dead_code)]
mod server;

fn main() {
    let address = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:8787".into());
    let server = match server::Server::start(&address) {
        Ok(server) => server,
        Err(error) => {
            eprintln!("mailbox server: {address}: {error}");
            std::process::exit(1);
        }
    };
    eprintln!("mailbox server: running as {}", server.service());
    loop {
        std::thread::park();
    }
}
