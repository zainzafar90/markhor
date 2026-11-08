/* ported from T3 Code (MIT): apps/server/src/provider/antigravityRelease.ts */
/* Google's ACP server release; checksums from registry manifest */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub version: String,
    pub url: String,
    /* the executable inside the archive */
    pub entry: String,
    /* the sibling the entry launches */
    pub harness: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("no Antigravity ACP server is pinned for {os} {arch}")]
pub struct Unsupported {
    pub os: &'static str,
    pub arch: &'static str,
}

const VERSION: &str = "1.4.5";
const ENTRY: &str = "agy_acp_server.par";
const HARNESS: &str = "localharness_external";
const HOST: &str = "https://dl.google.com/agy-extensions/releases/";

struct Build {
    os: &'static str,
    arch: &'static str,
    file: &'static str,
    sha256: &'static str,
}

const BUILDS: [Build; 4] = [
    Build {
        os: "macos",
        arch: "aarch64",
        file: "macos/agy-acp-server-1.4.5-darwin-arm64.zip",
        sha256: "886fff7767d08994ca39eb02c3d01a7532c7325a94aa33aaf52d52068733284f",
    },
    Build {
        os: "macos",
        arch: "x86_64",
        file: "macos/agy-acp-server-1.4.5-darwin-x86_64.zip",
        sha256: "b39f3573c03b9acb9df028853f647527f1f3133f32bd77e78b796e48a205114a",
    },
    Build {
        os: "linux",
        arch: "x86_64",
        file: "linux/agy-acp-server-1.4.5-linux-x86_64.zip",
        sha256: "923923a0d7dc8073f66cc6f78647a3107e3a7ee2b7e1a24df8b3927b5188013b",
    },
    Build {
        os: "linux",
        arch: "aarch64",
        file: "linux/agy-acp-server-1.4.5-linux-arm64.zip",
        sha256: "7d64246633ae094f67e3bbcd2d679e89048f91346d5339313336e7483f40f056",
    },
];

pub fn pin_for(os: &'static str, arch: &'static str) -> Result<Pin, Unsupported> {
    BUILDS
        .iter()
        .find(|build| build.os == os && build.arch == arch)
        .map(|build| Pin {
            version: VERSION.to_owned(),
            url: format!("{HOST}{}", build.file),
            entry: ENTRY.to_owned(),
            harness: HARNESS.to_owned(),
            sha256: build.sha256.to_owned(),
        })
        .ok_or(Unsupported { os, arch })
}

pub fn current_pin() -> Result<Pin, Unsupported> {
    pin_for(std::env::consts::OS, std::env::consts::ARCH)
}

/* registry launches Linux builds with an empty uid */
pub fn launch_args(os: &str) -> Vec<String> {
    match os {
        "linux" => vec!["--uid=".to_owned()],
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "antigravity-pin-tests.rs"]
mod tests;
