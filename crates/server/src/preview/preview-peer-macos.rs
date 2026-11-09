use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use super::Seen;

#[path = "preview-peer-macos-abi.rs"]
mod abi;

use abi::{InSockInfo, SocketFdInfo, TcpSockInfo};

const PROC_PIDFDSOCKETINFO: libc::c_int = 3;
const SOCKINFO_TCP: i32 = 2;
const TCPS_LISTEN: i32 = 1;
const TCPS_ESTABLISHED: i32 = 4;
const INI_IPV4: u8 = 1;

/* the kernel leaves ports in network order */
fn port(raw: i32) -> Option<u16> {
    Some(u16::from_be(u16::try_from(raw).ok()?))
}

fn address(ini: &InSockInfo, bytes: [u8; 16]) -> IpAddr {
    match ini.vflag & INI_IPV4 {
        0 => IpAddr::V6(Ipv6Addr::from(bytes)),
        _ => IpAddr::V4(Ipv4Addr::new(bytes[12], bytes[13], bytes[14], bytes[15])),
    }
}

/* the tcp half of a socket fd, if it is one */
fn tcp(info: &SocketFdInfo) -> Option<&TcpSockInfo> {
    /* SAFETY: kind says the union holds tcp_sockinfo */
    (info.psi.kind == SOCKINFO_TCP).then(|| unsafe { &*info.psi.proto.tcp })
}

/* the established tcp connection one socket fd describes */
fn connection(info: &SocketFdInfo) -> Option<(SocketAddr, SocketAddr)> {
    let tcp = tcp(info).filter(|tcp| tcp.state == TCPS_ESTABLISHED)?;
    let ini = &tcp.ini;
    let local = SocketAddr::new(address(ini, ini.local_addr), port(ini.local_port)?);
    let remote = SocketAddr::new(address(ini, ini.foreign_addr), port(ini.foreign_port)?);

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

/* a short read means the layout moved */
fn socket_info(pid: libc::c_int, fd: libc::c_int) -> Result<Option<Box<SocketFdInfo>>, io::Error> {
    let size = libc::c_int::try_from(size_of::<SocketFdInfo>()).map_err(io::Error::other)?;
    /* SAFETY: all-zero is valid for plain integers and arrays */
    let mut info: Box<SocketFdInfo> = Box::new(unsafe { std::mem::zeroed() });
    /* SAFETY: info is live and size_of bytes long */
    let got = unsafe {
        libc::proc_pidfdinfo(
            pid,
            fd,
            PROC_PIDFDSOCKETINFO,
            std::ptr::from_mut(&mut *info).cast(),
            size,
        )
    };

    if got == size {
        return Ok(Some(info));
    }

    if got > 0 {
        return Err(io::Error::other(format!(
            "socket_fdinfo is {got} bytes, expected {size}"
        )));
    }

    let error = io::Error::last_os_error();

    match gone(&error) {
        true => Ok(None),
        false => Err(error),
    }
}

/* completed connections the listener has not accepted yet */
fn queued_on(info: &SocketFdInfo, upstream: SocketAddr) -> bool {
    tcp(info).is_some_and(|tcp| {
        tcp.state == TCPS_LISTEN
            && port(tcp.ini.local_port) == Some(upstream.port())
            && info.psi.qlen > 0
    })
}

fn sees(pid: libc::c_int, ours: SocketAddr, upstream: SocketAddr) -> io::Result<Seen> {
    let fds = match socket_fds(pid) {
        Ok(fds) => fds,
        Err(error) if gone(&error) => return Ok(Seen::Absent),
        Err(error) => return Err(error),
    };
    let mut seen = Seen::Absent;

    for fd in fds {
        let Some(info) = socket_info(pid, fd)? else {
            continue;
        };

        if connection(&info).is_some_and(|(local, remote)| {
            local.ip().to_canonical() == upstream.ip().to_canonical()
                && local.port() == upstream.port()
                && remote.ip().to_canonical() == ours.ip().to_canonical()
                && remote.port() == ours.port()
        }) {
            return Ok(Seen::Held);
        }

        if queued_on(&info, upstream) {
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
#[path = "preview-peer-macos-tests.rs"]
mod tests;
