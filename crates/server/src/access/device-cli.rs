use std::path::PathBuf;

use clap::{Args, Subcommand, ValueEnum};

use crate::access::device_admin::{Outcome, revoke_as, set_owner};
use crate::access::device_capability::Capability;
use crate::access::device_hub::mint_hub_device;
use crate::access::device_rename::rename_device;
use crate::access::device_store::{list_devices, mint_device, set_device_capability};
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Subcommand)]
pub enum DeviceCommand {
    #[command(about = "Mint a device token and print it once, e.g. for a hub")]
    Add(DeviceAddArgs),
    #[command(about = "List devices allowed in (tokens are never shown)")]
    List(DeviceListArgs),
    #[command(about = "Revoke a device; its requests and streams stop (not the last owner)")]
    Revoke(DeviceRevokeArgs),
    #[command(about = "Rename a device shown by markhor device list")]
    Rename(DeviceRenameArgs),
    #[command(about = "Turn a shell in the browser on or off for one device (off by default)")]
    Terminal(DeviceSwitchArgs),
    #[command(about = "Let a device preview the host's local dev servers (new devices start off)")]
    Preview(DeviceSwitchArgs),
    #[command(about = "Mark a device as the hub that drives chat moves (off by default)")]
    Hub(DeviceSwitchArgs),
    #[command(
        about = "Let a device change devices and make pairing links (markhor pair devices are)"
    )]
    Owner(DeviceSwitchArgs),
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Switch {
    On,
    Off,
}

#[derive(Debug, Args)]
pub struct DeviceSwitchArgs {
    pub device_id: String,
    pub state: Switch,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct DeviceAddArgs {
    pub name: String,
    #[arg(long, help = "mint it as the hub that drives chat moves")]
    pub hub: bool,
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
    #[arg(long, help = "revoke even the last owner device, to recover a lockout")]
    pub force: bool,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct DeviceRenameArgs {
    pub device_id: String,
    pub name: String,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

pub fn run_device(command: DeviceCommand) -> Result<String, String> {
    match command {
        DeviceCommand::Add(args) => {
            let data_dir = resolve_data_dir(args.data_dir)?;
            let minted = match args.hub {
                true => mint_hub_device(&data_dir, &args.name),
                false => mint_device(&data_dir, &args.name),
            };

            minted.map(|minted| minted.token)
        }
        DeviceCommand::List(args) => {
            let devices = list_devices(&resolve_data_dir(args.data_dir)?)?;
            let lines: Vec<String> = devices
                .iter()
                .map(|device| {
                    format!(
                        "{}\t{}\tsince {}\tterminal {}\tpreview {}\thub {}\towner {}",
                        device.device_id,
                        device.name,
                        device.created_at_unix,
                        switch_word(device.capabilities.has(Capability::Terminal)),
                        switch_word(device.capabilities.has(Capability::Preview)),
                        switch_word(device.capabilities.has(Capability::Hub)),
                        switch_word(device.owner)
                    )
                })
                .collect();

            Ok(if lines.is_empty() {
                "no devices; the master token still works".to_owned()
            } else {
                lines.join("\n")
            })
        }
        DeviceCommand::Terminal(args) => switch_capability(args, Capability::Terminal, "terminal"),
        DeviceCommand::Preview(args) => switch_capability(args, Capability::Preview, "preview"),
        DeviceCommand::Hub(args) => switch_capability(args, Capability::Hub, "hub"),
        DeviceCommand::Owner(args) => owner_command(args),
        DeviceCommand::Rename(args) => rename_command(args),
        DeviceCommand::Revoke(args) => revoke_command(args),
    }
}

fn revoke_command(args: DeviceRevokeArgs) -> Result<String, String> {
    let data_dir = resolve_data_dir(args.data_dir)?;
    let id = &args.device_id;

    match revoke_as(&data_dir, None, id, args.force)? {
        Outcome::Done => Ok(format!("device {id} revoked")),
        Outcome::NotFound => Err(format!("no device with id {id}")),
        Outcome::LastOwner => Err(format!(
            "device {id} is the last owner; make another device an owner first, or add --force"
        )),
        Outcome::CleanupFailed => Err(format!(
            "device {id} revoked, but its phone notifications were not removed; run it again"
        )),
        Outcome::NotOwner => Err(format!("device {id} was not revoked: not permitted")),
    }
}

fn rename_command(args: DeviceRenameArgs) -> Result<String, String> {
    let data_dir = resolve_data_dir(args.data_dir)?;

    if rename_device(&data_dir, &args.device_id, &args.name)? {
        Ok(format!(
            "device {} renamed to {}",
            args.device_id,
            args.name.trim()
        ))
    } else {
        Err(format!("no device with id {}", args.device_id))
    }
}

fn owner_command(args: DeviceSwitchArgs) -> Result<String, String> {
    let enabled = matches!(args.state, Switch::On);
    let data_dir = resolve_data_dir(args.data_dir)?;

    match set_owner(&data_dir, &args.device_id, enabled)? {
        Outcome::Done => Ok(format!(
            "owner {} for device {}",
            switch_word(enabled),
            args.device_id
        )),
        Outcome::NotFound => Err(format!("no device with id {}", args.device_id)),
        Outcome::LastOwner => Err(format!(
            "device {} is the last owner; make another device an owner first",
            args.device_id
        )),
        Outcome::CleanupFailed | Outcome::NotOwner => Err(format!(
            "owner change for device {} was not saved",
            args.device_id
        )),
    }
}

fn switch_word(enabled: bool) -> &'static str {
    match enabled {
        true => "on",
        false => "off",
    }
}

fn switch_capability(
    args: DeviceSwitchArgs,
    capability: Capability,
    word: &str,
) -> Result<String, String> {
    let enabled = matches!(args.state, Switch::On);
    let data_dir = resolve_data_dir(args.data_dir)?;

    if set_device_capability(&data_dir, &args.device_id, capability, enabled)? {
        Ok(format!(
            "{word} {} for device {}",
            switch_word(enabled),
            args.device_id
        ))
    } else {
        Err(format!("no device with id {}", args.device_id))
    }
}
