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

fn kind_of(mode: u32) -> Kind {
    match mode & u32::from(libc::S_IFMT) {
        bits if bits == u32::from(libc::S_IFREG) => Kind::File,
        bits if bits == u32::from(libc::S_IFDIR) => Kind::Folder,
        bits if bits == u32::from(libc::S_IFLNK) => Kind::Symlink,
        _ => Kind::Other,
    }
}

impl Facts {
    pub fn from_stat(stat: &libc::stat) -> Self {
        let mode = u32::from(stat.st_mode);

        Self {
            kind: kind_of(mode),
            access: mode & 0o7777,
            links: u64::from(stat.st_nlink),
        }
    }
}
