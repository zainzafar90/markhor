/* sys/proc_info.h: mirror of socket_fdinfo, sizes asserted */
#![allow(dead_code)]

#[repr(C)]
pub struct ProcFileInfo {
    open_flags: u32,
    status: u32,
    offset: i64,
    kind: i32,
    guard_flags: u32,
}

#[repr(C)]
pub struct SockbufInfo {
    cc: u32,
    hiwat: u32,
    mbcnt: u32,
    mbmax: u32,
    lowat: u32,
    flags: i16,
    timeo: i16,
}

#[repr(C)]
pub struct V4 {
    tos: u8,
}

#[repr(C)]
pub struct V6 {
    hlim: u8,
    cksum: i32,
    ifindex: u16,
    hops: i16,
}

#[repr(C)]
pub struct InSockInfo {
    pub foreign_port: i32,
    pub local_port: i32,
    gencnt: u64,
    flags: u32,
    flow: u32,
    pub vflag: u8,
    ttl: u8,
    reserved: u32,
    pub foreign_addr: [u8; 16],
    pub local_addr: [u8; 16],
    v4: V4,
    v6: V6,
}

#[repr(C)]
pub struct TcpSockInfo {
    pub ini: InSockInfo,
    pub state: i32,
    timer: [i32; 4],
    mss: i32,
    flags: u32,
    reserved: u32,
    tp: u64,
}

/* widest member is the unix socket info */
#[repr(C)]
pub union SocketProto {
    pub tcp: std::mem::ManuallyDrop<TcpSockInfo>,
    widest: [u64; 66],
}

#[repr(C)]
pub struct SocketInfo {
    stat: [u64; 17],
    so: u64,
    pcb: u64,
    socket_type: i32,
    protocol: i32,
    family: i32,
    options: i16,
    linger: i16,
    state: i16,
    /* completed connections not yet accepted */
    pub qlen: i16,
    incqlen: i16,
    qlimit: i16,
    timeo: i16,
    error: u16,
    oobmark: u32,
    rcv: SockbufInfo,
    snd: SockbufInfo,
    pub kind: i32,
    reserved: u32,
    pub proto: SocketProto,
}

#[repr(C)]
pub struct SocketFdInfo {
    pfi: ProcFileInfo,
    pub psi: SocketInfo,
}

const _: () = assert!(size_of::<ProcFileInfo>() == 24);
const _: () = assert!(size_of::<InSockInfo>() == 80);
const _: () = assert!(size_of::<TcpSockInfo>() == 120);
const _: () = assert!(size_of::<SocketInfo>() == 768);
const _: () = assert!(size_of::<SocketFdInfo>() == 792);
const _: () = assert!(std::mem::offset_of!(SocketInfo, qlen) == 170);
const _: () = assert!(std::mem::offset_of!(SocketInfo, kind) == 232);
const _: () = assert!(std::mem::offset_of!(InSockInfo, vflag) == 24);
const _: () = assert!(std::mem::offset_of!(InSockInfo, foreign_addr) == 32);
const _: () = assert!(std::mem::offset_of!(InSockInfo, local_addr) == 48);
const _: () = assert!(std::mem::offset_of!(TcpSockInfo, state) == 80);
