use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
pub enum Fallback {
    Mac,
    Linux,
}

impl Fallback {
    pub fn here() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Linux
        }
    }

    fn shell(self) -> &'static str {
        match self {
            Self::Mac => "/bin/zsh",
            Self::Linux => "/bin/bash",
        }
    }
}

/* the user's login shell; never a client's choice */
pub fn pick_shell(
    user_shell: Option<&OsStr>,
    fallback: Fallback,
    exists: impl Fn(&Path) -> bool,
) -> PathBuf {
    let preferred = user_shell
        .map(Path::new)
        .filter(|path| path.is_absolute() && exists(path));

    match preferred {
        Some(path) => path.to_path_buf(),
        None => PathBuf::from(fallback.shell()),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use super::*;

    fn exists(path: &Path) -> bool {
        path == Path::new("/usr/bin/fish") || path == Path::new("/bin/zsh")
    }

    #[test]
    fn the_users_shell_is_used_when_it_is_an_existing_absolute_path() {
        let shell = Some(OsString::from("/usr/bin/fish"));

        assert_eq!(
            pick_shell(shell.as_deref(), Fallback::Mac, exists),
            PathBuf::from("/usr/bin/fish")
        );
    }

    #[test]
    fn a_relative_or_missing_shell_falls_back_to_the_platform_default() {
        for shell in ["fish", "/nowhere/sh", "/usr/bin/fish -x"] {
            let shell = Some(OsString::from(shell));

            assert_eq!(
                pick_shell(shell.as_deref(), Fallback::Mac, exists),
                PathBuf::from("/bin/zsh")
            );
        }
    }

    #[test]
    fn linux_falls_back_to_bash_and_an_unset_shell_does_too() {
        assert_eq!(
            pick_shell(None, Fallback::Linux, exists),
            PathBuf::from("/bin/bash")
        );
    }
}
