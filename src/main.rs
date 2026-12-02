
mod identity;
mod service;
mod system;
mod logging;

use anyhow::{Context, Result};
use identity::device_id::load_or_create_identity;
use system::info::collect_system_info;

fn main() -> Result<()> {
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

    let identity = load_or_create_identity()?;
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

    println!("[ NETWORK INTERFACES ]");

    if system.network_interfaces.is_empty() {
        println!("No active network interfaces detected.");
    }

    for interface in &system.network_interfaces {
        println!();
        println!("Interface   : {}", interface.name);
        println!("Type        : {}", interface.interface_type);
        println!("Default     : {}", interface.is_default);

        for address in &interface.ipv4_addresses {
            println!("IPv4        : {}", address);
        }

        for address in &interface.ipv6_addresses {
            println!("IPv6        : {}", address);
        }
    }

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
