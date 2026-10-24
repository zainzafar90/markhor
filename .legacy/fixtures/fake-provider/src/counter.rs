use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub struct Counter {
    file: File,
    value: u64,
}

impl Counter {
    pub fn open(path: &Path) -> io::Result<Self> {
        let (mut file, created) = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(file) => (file, true),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                (OpenOptions::new().read(true).write(true).open(path)?, false)
            }
            Err(error) => return Err(error),
        };
        file.try_lock()
            .map_err(|error| io::Error::other(format!("counter ownership: {error}")))?;

        if created {
            file.write_all(b"0\n")?;
            file.sync_all()?;
            file.seek(SeekFrom::Start(0))?;
        }

        let mut contents = String::new();
        (&mut file).take(33).read_to_string(&mut contents)?;
        let value = contents
            .strip_suffix('\n')
            .and_then(|number| number.parse::<u64>().ok())
            .filter(|value| contents == format!("{value}\n"))
            .ok_or_else(|| io::Error::other("invalid counter contents"))?;
        Ok(Self { file, value })
    }

    pub fn increment(&mut self) -> io::Result<u64> {
        let next = self
            .value
            .checked_add(1)
            .ok_or_else(|| io::Error::other("counter overflow"))?;
        let contents = format!("{next}\n");
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(contents.as_bytes())?;
        self.file.set_len(contents.len() as u64)?;
        self.file.sync_all()?;
        self.value = next;
        Ok(next)
    }

    pub fn value(&self) -> u64 {
        self.value
    }
}
