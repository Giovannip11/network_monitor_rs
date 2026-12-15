//! Raw unsafe bindings to `lowlevel/include/netcore.h`.
//! This is the ONLY file in the whole workspace allowed to contain
//! `unsafe` FFI declarations — everything above `scanner::lib` is safe Rust.

use std::os::raw::{c_char, c_int};

pub const NETCORE_MAX_PORTS: usize = 16;
pub const NETCORE_IP_LEN: usize = 16;
pub const NETCORE_MAC_LEN: usize = 18;
pub const NETCORE_IFACE_NAME_LEN: usize = 64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NetcoreIface {
    pub name: [c_char; NETCORE_IFACE_NAME_LEN],
    pub ip: [c_char; NETCORE_IP_LEN],
    pub mac: [c_char; NETCORE_MAC_LEN],
    pub prefix_len: c_int,
    pub ifindex: c_int,
}

impl Default for NetcoreIface {
    fn default() -> Self {
        // SAFETY: an all-zero byte pattern is a valid value for this
        // plain-old-data struct (fixed-size char arrays + ints).
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NetcoreHost {
    pub ip: [c_char; NETCORE_IP_LEN],
    pub mac: [c_char; NETCORE_MAC_LEN],
}

impl Default for NetcoreHost {
    fn default() -> Self {
        // SAFETY: see NetcoreIface::default.
        unsafe { std::mem::zeroed() }
    }
}

extern "C" {
    pub fn netcore_default_interface(out: *mut NetcoreIface) -> c_int;

    pub fn netcore_arp_discover(
        iface: *const NetcoreIface,
        cidr: *const c_char,
        out_hosts: *mut NetcoreHost,
        max_hosts: c_int,
        timeout_ms: c_int,
    ) -> c_int;

    pub fn netcore_syn_scan(
        iface: *const NetcoreIface,
        target_ip: *const c_char,
        ports: *const c_int,
        port_count: c_int,
        open_ports_out: *mut c_int,
        max_open_ports: c_int,
        timeout_ms: c_int,
    ) -> c_int;

    pub fn netcore_has_raw_socket_privileges() -> c_int;
}
