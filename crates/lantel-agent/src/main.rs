//! Lantel host agent.
//!
//! Phase 2 will collect CPU / memory / disk / network / temperature / uptime
//! on each host and expose a small read-only endpoint over the EasyTier mesh.
//! The hub keeps the panel API stable, so this crate can grow without
//! changing the frontend.

fn main() {
    let version = env!("CARGO_PKG_VERSION");
    if std::env::args().any(|arg| arg == "--version" || arg == "-V") {
        println!("lantel-agent {version}");
        return;
    }
    println!("lantel-agent {version}");
    println!("The host agent is not implemented yet; it arrives in phase 2.");
}
