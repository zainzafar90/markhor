#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    Symlink,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts {
    pub kind: Kind,
    pub access: u32,
    pub links: u64,
}

fn kind_of(mode: libc::mode_t) -> Kind {
    match mode & libc::S_IFMT {
        libc::S_IFREG => Kind::File,
        libc::S_IFDIR => Kind::Folder,
        libc::S_IFLNK => Kind::Symlink,
        _ => Kind::Other,
    }
}

impl Facts {
    /* nlink_t width differs by platform */
    #[allow(clippy::useless_conversion)]
    pub fn from_stat(stat: &libc::stat) -> Self {
        #[cfg(target_os = "linux")]
        let access = stat.st_mode & 0o7777;
        #[cfg(target_os = "macos")]
        let access = u32::from(stat.st_mode & 0o7777);

        Self {
            kind: kind_of(stat.st_mode),
            access,
            links: u64::from(stat.st_nlink),
        }
    }
}
