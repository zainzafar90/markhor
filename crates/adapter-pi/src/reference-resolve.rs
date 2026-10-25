use std::collections::VecDeque;
use std::ffi::OsString;
use std::io;
use std::path::{Component, Path, PathBuf};

/* Linux MAXSYMLINKS */
const MAX_LINKS: usize = 40;

/* lexical first, like pi's path.resolve; then physical */
pub fn resolved(path: &Path) -> io::Result<PathBuf> {
    physical(&lexical(path))
}

/* where writeFile lands, dangling links included */
fn physical(path: &Path) -> io::Result<PathBuf> {
    if !path.is_absolute() {
        return Err(io::Error::other("the turn folder is not absolute"));
    }

    let mut pending: VecDeque<OsString> = names(path).collect();
    let mut out = PathBuf::from("/");
    let mut links = 0;
    let mut missing = false;

    while let Some(name) = pending.pop_front() {
        if name == ".." {
            out.pop();

            continue;
        }

        let candidate = out.join(&name);

        if missing {
            out = candidate;

            continue;
        }

        match std::fs::symlink_metadata(&candidate) {
            Ok(meta) if meta.file_type().is_symlink() => {
                links += 1;

                if links > MAX_LINKS {
                    return Err(io::Error::other("too many symlinks"));
                }

                let target = std::fs::read_link(&candidate)?;

                if target.is_absolute() {
                    out = PathBuf::from("/");
                }

                for part in names(&target).collect::<Vec<_>>().into_iter().rev() {
                    pending.push_front(part);
                }
            }
            Ok(_) => out = candidate.canonicalize()?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                missing = true;
                out = candidate;
            }
            Err(error) => return Err(error),
        }
    }

    Ok(out)
}

fn names(path: &Path) -> impl Iterator<Item = OsString> + '_ {
    path.components().filter_map(|component| match component {
        Component::Normal(name) => Some(name.to_owned()),
        Component::ParentDir => Some(OsString::from("..")),
        Component::RootDir | Component::CurDir | Component::Prefix(_) => None,
    })
}

fn lexical(path: &Path) -> PathBuf {
    path.components()
        .fold(PathBuf::new(), |mut out, component| {
            match component {
                Component::ParentDir => {
                    out.pop();
                }
                Component::CurDir => {}
                other => out.push(other),
            }

            out
        })
}
