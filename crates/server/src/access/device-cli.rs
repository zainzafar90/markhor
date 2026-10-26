use std::path::PathBuf;

use clap::{Args, Subcommand, ValueEnum};

use crate::access::device_capability::Capability;
use crate::access::device_store::{
    list_devices, mint_device, revoke_device, set_device_capability,
};
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Subcommand)]
pub enum DeviceCommand {
    #[command(about = "Mint a device token and print it once, e.g. for a hub")]
    Add(DeviceAddArgs),
    #[command(about = "List devices allowed in (tokens are never shown)")]
    List(DeviceListArgs),
    #[command(about = "Revoke a device; its requests and streams stop")]
    Revoke(DeviceRevokeArgs),
    #[command(about = "Turn a shell in the browser on or off for one device (off by default)")]
    Terminal(DeviceTerminalArgs),
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Switch {
    On,
    Off,
}

#[derive(Debug, Args)]
pub struct DeviceTerminalArgs {
    pub device_id: String,
    pub state: Switch,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct DeviceAddArgs {
    pub name: String,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct DeviceListArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct DeviceRevokeArgs {
    pub device_id: String,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

pub fn run_device(command: DeviceCommand) -> Result<String, String> {
    match command {
        DeviceCommand::Add(args) => {
            mint_device(&resolve_data_dir(args.data_dir)?, &args.name).map(|minted| minted.token)
        }
        DeviceCommand::List(args) => {
            let devices = list_devices(&resolve_data_dir(args.data_dir)?)?;
            let lines: Vec<String> = devices
                .iter()
                .map(|device| {
                    format!(
                        "{}\t{}\tsince {}\tterminal {}",
                        device.device_id,
                        device.name,
                        device.created_at_unix,
                        if device.capabilities.has(Capability::Terminal) {
                            "on"
                        } else {
                            "off"
                        }
                    )
                })
                .collect();

            Ok(if lines.is_empty() {
                "no devices; the master token still works".to_owned()
            } else {
                lines.join("\n")
            })
        }
        DeviceCommand::Terminal(args) => {
            let enabled = matches!(args.state, Switch::On);
            let data_dir = resolve_data_dir(args.data_dir)?;

            if set_device_capability(&data_dir, &args.device_id, Capability::Terminal, enabled)? {
                Ok(format!(
                    "terminal {} for device {}",
                    if enabled { "on" } else { "off" },
                    args.device_id
                ))
            } else {
                Err(format!("no device with id {}", args.device_id))
            }
        }
        DeviceCommand::Revoke(args) => {
            if revoke_device(&resolve_data_dir(args.data_dir)?, &args.device_id)? {
                Ok(format!("device {} revoked", args.device_id))
            } else {
                Err(format!("no device with id {}", args.device_id))
            }
        }
    }
}
