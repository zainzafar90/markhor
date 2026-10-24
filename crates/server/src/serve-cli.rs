use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use zenro_adapter_fake::Barriers;

use crate::access::cors::parse_dev_origin;
use crate::adapter_select::{AdapterKind, select_adapter};
use crate::server_start::ServerConfig;

#[derive(Debug, Parser)]
#[command(name = "zenro", about = "Zenro server")]
pub struct Cli {
    #[command(subcommand)]
    pub command: CliCommand,
}

#[derive(Debug, Subcommand)]
pub enum CliCommand {
    Serve(ServeArgs),
}

#[derive(Debug, Args)]
pub struct ServeArgs {
    #[arg(long, default_value = "127.0.0.1:7420")]
    pub bind: SocketAddr,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long)]
    pub web_dir: Option<PathBuf>,
    #[arg(long = "dev-origin")]
    pub dev_origins: Vec<String>,
    #[arg(long, value_enum, default_value_t = AdapterKind::Fake)]
    pub adapter: AdapterKind,
}

/* validated once; fails fast */
pub fn serve_config(args: ServeArgs) -> Result<ServerConfig, String> {
    let data_dir = match args.data_dir {
        Some(dir) => dir,
        None => std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(".zenro"))
            .ok_or("HOME is not set; pass --data-dir")?,
    };

    if let Some(web_dir) = &args.web_dir
        && !web_dir.join("index.html").is_file()
    {
        return Err(format!("--web-dir {} has no index.html", web_dir.display()));
    }

    let dev_origins = args
        .dev_origins
        .iter()
        .map(|origin| parse_dev_origin(origin))
        .collect::<Result<Vec<_>, _>>()?;
    let barriers = Barriers::new();
    let selected = select_adapter(args.adapter, barriers.clone());

    Ok(ServerConfig {
        bind: args.bind,
        data_dir,
        web_dir: args.web_dir,
        dev_origins,
        adapter: selected.adapter,
        harness: selected.harness.to_owned(),
        barriers,
    })
}
