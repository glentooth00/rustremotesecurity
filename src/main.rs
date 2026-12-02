
mod identity;
mod service;
mod system;

use anyhow::{Context, Result};
use identity::device_id::load_or_create_identity;
use system::info::collect_system_info;

fn main() -> Result<()> {
    // Start as a Windows background service when requested.
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == "--service") {
        service::windows::run()
            .context("Unable to start Windows service dispatcher")?;

        return Ok(());
    }

    println!();
    println!("========================================");
    println!("       RUST REMOTE SECURITY");
    println!("          WINDOWS AGENT");
    println!("========================================");
    println!();

    // Load or generate device identity.
    let identity = load_or_create_identity()?;

    // Collect computer information.
    let system = collect_system_info();

    println!("[ DEVICE IDENTITY ]");
    println!("Device ID   : {}", identity.display_id());
    println!("Created     : {}", identity.created_at);
    println!();

    println!("[ SYSTEM INFORMATION ]");
    println!("Hostname    : {}", system.hostname);
    println!("Username    : {}", system.username);
    println!("OS          : {}", system.operating_system);
    println!("Architecture: {}", system.architecture);
    println!();

    println!("[ CONNECTION STATUS ]");
    println!("Management Server : Not configured");
    println!("Registration      : Pending");
    println!("Agent Status      : Running");
    println!();

    println!("========================================");
    println!("       AGENT INITIALIZED");
    println!("========================================");

    Ok(())
}
