use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use super::Seen;

const PROC_PIDFDSOCKETINFO: libc::c_int = 3;
const SOCKINFO_TCP: i32 = 2;
const TCPS_LISTEN: i32 = 1;
const TCPS_ESTABLISHED: i32 = 4;
const INI_IPV4: u8 = 1;
/* sys/proc_info.h: socket_fdinfo, read by offset */
const KIND: usize = 256;
const FPORT: usize = 264;
const LPORT: usize = 268;
const QLEN: usize = 194;
const VFLAG: usize = 288;
const FADDR: usize = 296;
const LADDR: usize = 312;
const STATE: usize = 344;
const SOCKET_INFO_BYTES: usize = 360;

fn word(buffer: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_ne_bytes(buffer.get(at..at + 4)?.try_into().ok()?))
}

/* the kernel leaves ports in network order */
fn port(buffer: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be(u16::try_from(word(buffer, at)?).ok()?))
}

fn address(buffer: &[u8], at: usize) -> Option<IpAddr> {
    let bytes: [u8; 16] = buffer.get(at..at + 16)?.try_into().ok()?;

    match buffer.get(VFLAG)? & INI_IPV4 {
        0 => Some(IpAddr::V6(Ipv6Addr::from(bytes))),
        _ => Some(IpAddr::V4(Ipv4Addr::new(
            bytes[12], bytes[13], bytes[14], bytes[15],
        ))),
    }
}

/* the established tcp connection one socket fd describes */
fn connection(buffer: &[u8]) -> Option<(SocketAddr, SocketAddr)> {
    if buffer.len() < SOCKET_INFO_BYTES
        || word(buffer, KIND)? != SOCKINFO_TCP
        || word(buffer, STATE)? != TCPS_ESTABLISHED
    {
        return None;
    }

    let local = SocketAddr::new(address(buffer, LADDR)?, port(buffer, LPORT)?);
    let remote = SocketAddr::new(address(buffer, FADDR)?, port(buffer, FPORT)?);

    Some((local, remote))
}

fn gone(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::ESRCH | libc::EBADF | libc::ENOTSOCK)
    )
}

fn socket_fds(pid: libc::c_int) -> Result<Vec<libc::c_int>, io::Error> {
    let unit = std::mem::size_of::<libc::proc_fdinfo>();
    /* SAFETY: null buffer only asks the size */
    let need =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0) };

    if need < 0 {
        return Err(io::Error::last_os_error());
    }

    let slots = usize::try_from(need).unwrap_or(0) / unit + 64;
    /* SAFETY: all-zero is a valid proc_fdinfo */
    let mut fds: Vec<libc::proc_fdinfo> = vec![unsafe { std::mem::zeroed() }; slots];
    let size = libc::c_int::try_from(slots * unit).map_err(io::Error::other)?;
    /* SAFETY: fds is a live buffer */
    let got =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, fds.as_mut_ptr().cast(), size) };

    if got < 0 {
        return Err(io::Error::last_os_error());
    }

    let filled = usize::try_from(got).unwrap_or(0) / unit;

    Ok(fds[..filled]
        .iter()
        .filter(|fd| i32::try_from(fd.proc_fdtype) == Ok(libc::PROX_FDTYPE_SOCKET))
        .map(|fd| fd.proc_fd)
        .collect())
}

fn socket_info(pid: libc::c_int, fd: libc::c_int) -> Result<Option<Vec<u8>>, io::Error> {
    let mut buffer = vec![0_u8; 1024];
    let size = libc::c_int::try_from(buffer.len()).map_err(io::Error::other)?;
    /* SAFETY: buffer is live for the call */
    let got = unsafe {
        libc::proc_pidfdinfo(
            pid,
            fd,
            PROC_PIDFDSOCKETINFO,
            buffer.as_mut_ptr().cast(),
            size,
        )
    };

    if got > 0 {
        buffer.truncate(usize::try_from(got).unwrap_or(0));

        return Ok(Some(buffer));
    }

    let error = io::Error::last_os_error();

    match gone(&error) {
        true => Ok(None),
        false => Err(error),
    }
}

/* completed connections the listener has not accepted yet */
fn queued_on(buffer: &[u8], upstream: SocketAddr) -> bool {
    let waiting = buffer
        .get(QLEN..QLEN + 2)
        .is_some_and(|bytes| i16::from_ne_bytes([bytes[0], bytes[1]]) > 0);

    buffer.len() >= SOCKET_INFO_BYTES
        && word(buffer, KIND) == Some(SOCKINFO_TCP)
        && word(buffer, STATE) == Some(TCPS_LISTEN)
        && port(buffer, LPORT) == Some(upstream.port())
        && waiting
}

fn sees(pid: libc::c_int, ours: SocketAddr, upstream: SocketAddr) -> io::Result<Seen> {
    let fds = match socket_fds(pid) {
        Ok(fds) => fds,
        Err(error) if gone(&error) => return Ok(Seen::Absent),
        Err(error) => return Err(error),
    };
    let mut seen = Seen::Absent;

    for fd in fds {
        let Some(buffer) = socket_info(pid, fd)? else {
            continue;
        };

        if connection(&buffer).is_some_and(|(local, remote)| {
            local.ip().to_canonical() == upstream.ip().to_canonical()
                && local.port() == upstream.port()
                && remote.ip().to_canonical() == ours.ip().to_canonical()
                && remote.port() == ours.port()
        }) {
            return Ok(Seen::Held);
        }

        if queued_on(&buffer, upstream) {
            seen = Seen::Queued;
        }
    }

    Ok(seen)
}

fn children(pid: libc::c_int) -> io::Result<Vec<libc::c_int>> {
    let mut found = vec![0 as libc::c_int; 256];
    let size = libc::c_int::try_from(found.len() * std::mem::size_of::<libc::c_int>())
        .map_err(io::Error::other)?;
    /* SAFETY: found is a live buffer */
    let got = unsafe { libc::proc_listchildpids(pid, found.as_mut_ptr().cast(), size) };

    if got < 0 {
        return Err(io::Error::last_os_error());
    }

    /* returns a pid count, not bytes */
    found.truncate(usize::try_from(got).unwrap_or(0));

    Ok(found)
}

/* held by approved process or its child */
pub fn peer_held(pid: u32, ours: SocketAddr, upstream: SocketAddr) -> Result<Seen, String> {
    let pid = libc::c_int::try_from(pid).map_err(|error| error.to_string())?;
    let read = |error: io::Error| format!("cannot read sockets of process {pid}: {error}");
    let mut seen = sees(pid, ours, upstream).map_err(read)?;

    if seen == Seen::Held {
        return Ok(seen);
    }

    for child in children(pid).map_err(read)? {
        match sees(child, ours, upstream).map_err(read)? {
            Seen::Held => return Ok(Seen::Held),
            Seen::Queued => seen = Seen::Queued,
            Seen::Absent => {}
        }
    }

    Ok(seen)
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_fd_reused_by_a_file_since_the_listing_is_skipped() {
        assert!(super::gone(&std::io::Error::from_raw_os_error(
            libc::ENOTSOCK
        )));
    }

    #[test]
    fn every_child_is_listed_not_a_quarter_of_them() {
        let mut kids: Vec<_> = (0..5)
            .map(|_| {
                std::process::Command::new("sleep")
                    .arg("5")
                    .spawn()
                    .unwrap()
            })
            .collect();
        let found = super::children(std::process::id().try_into().unwrap()).unwrap();

        for kid in &mut kids {
            kid.kill().unwrap();
            kid.wait().unwrap();
        }

        for kid in &kids {
            assert!(found.contains(&i32::try_from(kid.id()).unwrap()));
        }
    }
}
