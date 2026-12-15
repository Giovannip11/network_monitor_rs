//! Safe wrapper around the C low-level engine (`lowlevel/`).
//! Equivalent to `app/scanner.py`, minus the `nmap3` dependency: discovery
//! and port scanning are done with our own raw sockets + libpcap.

mod ffi;

use common::concurrency::CancelToken;
use common::{Device, DeviceStatus};
use rayon::prelude::*;
use std::ffi::{CStr, CString};
use std::os::raw::c_int;

/// Ports checked on every host, mirroring `scanner.py::NETWORK_PORTS`.
pub const NETWORK_PORTS: [i32; 9] = [22, 53, 80, 135, 139, 443, 445, 3389, 9100];

const ARP_TIMEOUT_MS: i32 = 2000;
const SYN_TIMEOUT_MS: i32 = 800;
const MAX_HOSTS: usize = 1024;

pub struct Interface {
    pub name: String,
    pub ip: String,
    pub mac: String,
    pub prefix_len: i32,
    pub ifindex: i32,
}

fn cstr_to_string(chars: &[std::os::raw::c_char]) -> String {
    // SAFETY: `chars` always comes from a NUL-terminated buffer written by
    // the C side (snprintf/memset-zeroed), so from_ptr never walks past it.
    unsafe { CStr::from_ptr(chars.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

pub fn has_raw_socket_privileges() -> bool {
    // SAFETY: no arguments, no pointers — just an int return.
    unsafe { ffi::netcore_has_raw_socket_privileges() == 1 }
}

pub fn default_interface() -> Result<Interface, String> {
    let mut raw = ffi::NetcoreIface::default();
    // SAFETY: `raw` is a valid, zeroed, properly sized out-param.
    let ok = unsafe { ffi::netcore_default_interface(&mut raw as *mut _) };
    if ok != 0 {
        return Err("could not determine the default network interface".into());
    }

    Ok(Interface {
        name: cstr_to_string(&raw.name),
        ip: cstr_to_string(&raw.ip),
        mac: cstr_to_string(&raw.mac),
        prefix_len: raw.prefix_len,
        ifindex: raw.ifindex,
    })
}

pub struct ArpHost {
    pub ip: String,
    pub mac: String,
}

/// Equivalent to `scanner.py::discover_hosts`: ARP sweep of the CIDR.
pub fn discover_hosts(iface: &Interface, cidr: &str) -> Vec<ArpHost> {
    let raw_iface = to_raw_iface(iface);
    let cidr_c = match CString::new(cidr) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };

    let mut hosts = vec![ffi::NetcoreHost::default(); MAX_HOSTS];
    // SAFETY: `hosts` buffer length matches `max_hosts`; the C side never
    // writes past `max_hosts` entries (bounds-checked in arp.c).
    let found = unsafe {
        ffi::netcore_arp_discover(
            &raw_iface as *const _,
            cidr_c.as_ptr(),
            hosts.as_mut_ptr(),
            MAX_HOSTS as c_int,
            ARP_TIMEOUT_MS,
        )
    };

    if found <= 0 {
        return Vec::new();
    }

    hosts[..found as usize]
        .iter()
        .map(|h| ArpHost {
            ip: cstr_to_string(&h.ip),
            mac: cstr_to_string(&h.mac),
        })
        .collect()
}

/// Equivalent to `scanner.py::scan_host`: SYN scan of NETWORK_PORTS on one host.
pub fn scan_host(iface: &Interface, ip: &str, mac: &str) -> Option<Device> {
    let raw_iface = to_raw_iface(iface);
    let ip_c = CString::new(ip).ok()?;
    let ports: Vec<c_int> = NETWORK_PORTS.iter().map(|p| *p as c_int).collect();
    let mut open_ports = vec![0 as c_int; NETWORK_PORTS.len()];

    // SAFETY: `ports`/`open_ports` lengths match what's passed as counts;
    // sockets.c never writes past `max_open_ports` entries.
    let found = unsafe {
        ffi::netcore_syn_scan(
            &raw_iface as *const _,
            ip_c.as_ptr(),
            ports.as_ptr(),
            ports.len() as c_int,
            open_ports.as_mut_ptr(),
            open_ports.len() as c_int,
            SYN_TIMEOUT_MS,
        )
    };

    if found < 0 {
        return None;
    }

    let open_ports: Vec<u16> = open_ports[..found as usize]
        .iter()
        .map(|p| *p as u16)
        .collect();

    Some(Device {
        ip: ip.to_string(),
        mac: mac.to_string(),
        hostname: String::new(),
        vendor: String::new(),
        os: String::new(),
        open_ports,
        status: DeviceStatus::Online,
    })
}

/// Equivalent to `scanner.py::scan_network`: discover, then SYN-scan each
/// host in parallel, bailing out early if `cancel` fires.
pub fn scan_network(cidr: &str, cancel: &CancelToken) -> Result<Vec<Device>, String> {
    let iface = default_interface()?;
    let hosts = discover_hosts(&iface, cidr);
    eprintln!("[debug] discovered {} host(s): {:?}", hosts.len(), hosts.iter().map(|h| &h.ip).collect::<Vec<_>>());

    if cancel.is_cancelled() {
        return Ok(Vec::new());
    }

    let devices: Vec<Device> = hosts
        .par_iter()
        .filter_map(|host| {
            if cancel.is_cancelled() {
                return None;
            }
            scan_host(&iface, &host.ip, &host.mac)
        })
        .collect();

    Ok(devices)
}

fn to_raw_iface(iface: &Interface) -> ffi::NetcoreIface {
    let mut raw = ffi::NetcoreIface::default();
    write_cstr(&mut raw.name, &iface.name);
    write_cstr(&mut raw.ip, &iface.ip);
    write_cstr(&mut raw.mac, &iface.mac);
    raw.prefix_len = iface.prefix_len;
    raw.ifindex = iface.ifindex;
    raw
}

fn write_cstr(dst: &mut [std::os::raw::c_char], src: &str) {
    let bytes = src.as_bytes();
    let max = dst.len().saturating_sub(1);
    let n = bytes.len().min(max);
    for (i, b) in bytes[..n].iter().enumerate() {
        dst[i] = *b as std::os::raw::c_char;
    }
    dst[n] = 0;
}
