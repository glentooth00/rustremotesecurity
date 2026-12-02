
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceIdentity {
    pub device_id: Uuid,
    pub created_at: u64,
    pub version: u32,
}

impl DeviceIdentity {
    pub fn display_id(&self) -> String {
        format!("RR-{}", self.device_id.simple().to_string().to_uppercase())
    }
}

fn identity_path() -> Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .context("LOCALAPPDATA environment variable not found")?;

    let directory = PathBuf::from(local_app_data)
        .join("RustRemoteSecurity");

    fs::create_dir_all(&directory)?;

    Ok(directory.join("agent.json"))
}

pub fn load_or_create_identity() -> Result<DeviceIdentity> {
    let path = identity_path()?;

    // Reuse existing identity.
    if path.exists() {
        let contents = fs::read_to_string(&path)
            .context("Unable to read device identity")?;

        let identity: DeviceIdentity =
            serde_json::from_str(&contents)
                .context("Invalid device identity file. Refusing to generate a replacement.")?;

        if identity.version != 1 {
            anyhow::bail!("Unsupported identity file version");
        }

        return Ok(identity);
    }

    // Generate a new random UUID.
    let identity = DeviceIdentity {
        device_id: Uuid::new_v4(),
        created_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_secs(),
        version: 1,
    };

    // Save identity.
    let contents = serde_json::to_string_pretty(&identity)?;

    let temporary_path = path.with_extension("tmp");

    fs::write(&temporary_path, contents)?;

    // Atomic creation: do not overwrite an existing identity.
    match fs::hard_link(&temporary_path, &path) {
        Ok(()) => {}
        Err(_error) if path.exists() => {
            fs::remove_file(&temporary_path)?;
            let existing = fs::read_to_string(&path)?;
            return Ok(serde_json::from_str(&existing)
                .context("Existing identity file is invalid")?);
        }
        Err(error) => {
            let _ = fs::remove_file(&temporary_path);
            return Err(error).context("Unable to save device identity");
        }
    }

    fs::remove_file(&temporary_path)?;

    Ok(identity)
}
