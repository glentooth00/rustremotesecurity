
use netdev::get_interfaces;
use serde::Serialize;
use std::env;

#[derive(Debug, Serialize)]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub interface_type: String,
    pub ipv4_addresses: Vec<String>,
    pub ipv6_addresses: Vec<String>,
    pub is_default: bool,
}

#[derive(Debug, Serialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub username: String,
    pub operating_system: String,
    pub architecture: String,
    pub network_interfaces: Vec<NetworkInterfaceInfo>,
}

pub fn collect_system_info() -> SystemInfo {
    let network_interfaces = get_interfaces()
        .into_iter()
        .filter(|interface| {
            interface.is_up()
                && interface.is_running()
                && !interface.is_loopback()
                && (!interface.ipv4.is_empty() || !interface.ipv6.is_empty())
        })
        .map(|interface| {
            let interface_type = match interface.if_type {
                netdev::interface::types::InterfaceType::Wireless80211 => "Wi-Fi",
                netdev::interface::types::InterfaceType::Ethernet
                | netdev::interface::types::InterfaceType::GigabitEthernet
                | netdev::interface::types::InterfaceType::FastEthernetT
                | netdev::interface::types::InterfaceType::FastEthernetFx => "Ethernet",
                _ => "Other",
            };

            NetworkInterfaceInfo {
                name: interface
                    .friendly_name
                    .unwrap_or(interface.name),
                interface_type: interface_type.to_string(),
                ipv4_addresses: interface.ipv4
                    .iter()
                    .map(|address| address.to_string())
                    .collect(),
                ipv6_addresses: interface.ipv6
                    .iter()
                    .map(|address| address.to_string())
                    .collect(),
                is_default: interface.default,
            }
        })
        .collect();

    SystemInfo {
        hostname: env::var("COMPUTERNAME")
            .unwrap_or_else(|_| "Unknown".to_string()),

        username: env::var("USERNAME")
            .unwrap_or_else(|_| "Unknown".to_string()),

        operating_system: env::consts::OS.to_string(),

        architecture: env::consts::ARCH.to_string(),

        network_interfaces,
    }
}
