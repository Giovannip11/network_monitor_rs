//! Equivalent to `app/monitor.py`: diff between two device snapshots.

use crate::common::Device;
use std::collections::HashSet;

pub struct DeviceDiff {
    pub new_ips: HashSet<String>,
    pub removed_ips: HashSet<String>,
}

pub fn compare_devices(old: &[Device], new: &[Device]) -> DeviceDiff {
    let old_ips: HashSet<String> = old.iter().map(|d| d.ip.clone()).collect();
    let new_ips: HashSet<String> = new.iter().map(|d| d.ip.clone()).collect();

    let added = new_ips.difference(&old_ips).cloned().collect();
    let removed = old_ips.difference(&new_ips).cloned().collect();

    DeviceDiff {
        new_ips: added,
        removed_ips: removed,
    }
}
