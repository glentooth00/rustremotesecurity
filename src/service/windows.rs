
use std::ffi::OsString;
use std::sync::mpsc;
use std::time::Duration;

use windows_service::define_windows_service;
use windows_service::service::{
    ServiceControl,
    ServiceControlAccept,
    ServiceExitCode,
    ServiceState,
    ServiceStatus,
    ServiceType,
};
use windows_service::service_control_handler::{
    self,
    ServiceControlHandlerResult,
};
use windows_service::service_dispatcher;

use crate::identity::device_id::load_or_create_identity;
use crate::system::info::collect_system_info;
use crate::logging::logger;

const SERVICE_NAME: &str = "RustRemoteSecurityAgent";

define_windows_service!(ffi_service_main, service_main);

pub fn run() -> windows_service::Result<()> {
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)
}

fn service_main(_arguments: Vec<OsString>) {
    if let Err(error) = run_service() {
        eprintln!("Rust Remote Security service error: {error}");
    }
}

fn run_service() -> windows_service::Result<()> {
    let (shutdown_tx, shutdown_rx) = mpsc::channel();

    let status_handle = service_control_handler::register(
        SERVICE_NAME,
        move |control| match control {
            ServiceControl::Stop | ServiceControl::Shutdown => {
                let _ = shutdown_tx.send(());
                ServiceControlHandlerResult::NoError
            }
            _ => ServiceControlHandlerResult::NotImplemented,
        },
    )?;

    // Initialize the agent's machine identity.
    match load_or_create_identity() {
        Ok(identity) => {
            let system = collect_system_info();
            logger::log("Rust Remote Security Agent initialized successfully.");
            logger::log(&format!("Device ID: {}", identity.display_id()));
            logger::log(&format!("Hostname: {}", system.hostname));
            logger::log(&format!("Operating System: {}", system.operating_system));

            for interface in &system.network_interfaces {
                logger::log(&format!(
                    "Network Interface: {} ({})",
                    interface.name,
                    interface.interface_type
                ));

                for address in &interface.ipv4_addresses {
                    logger::log(&format!("IPv4 Address: {}", address));
                }

                for address in &interface.ipv6_addresses {
                    logger::log(&format!("IPv6 Address: {}", address));
                }
            }


            println!("Rust Remote Security Agent initialized.");
            println!("Device ID: {}", identity.display_id());
            println!("Hostname: {}", system.hostname);
            println!("OS: {}", system.operating_system);
        }
        Err(error) => {
            eprintln!("Agent initialization failed: {error}");

            status_handle.set_service_status(ServiceStatus {
                service_type: ServiceType::OWN_PROCESS,
                current_state: ServiceState::Stopped,
                controls_accepted: ServiceControlAccept::empty(),
                exit_code: ServiceExitCode::Win32(1),
                checkpoint: 0,
                wait_hint: Duration::default(),
                process_id: None,
            })?;

            return Ok(());
        }
    }

    // Report that the service is running.
    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP
            | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    // Wait until Windows requests a stop.
    // Wait until Windows requests a stop.
    let _ = shutdown_rx.recv();

    logger::log("Agent shutdown requested by Windows.");

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    logger::log("Rust Remote Security Agent stopped.");

    Ok(())
}
