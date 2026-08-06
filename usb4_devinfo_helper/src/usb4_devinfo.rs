// Copyright 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Helper functions for parsing USB4 device info and Thunderbolt controller registers.

use regex::Regex;
use std::{fs, io::Write, path::Path};

/// Default sysfs path for USB4 / Thunderbolt devices.
pub const USB4_SYSFS_PATH: &str = "/sys/bus/thunderbolt/devices";
/// Default debugfs path for USB4 / Thunderbolt devices.
pub const USB4_DEBUGFS_PATH: &str = "/sys/kernel/debug/thunderbolt";

/// PCI CS Device ID offset.
pub const PCI_CS_DEVICE_ID_OFFSET: u32 = 0;

/// Set of Device IDs for Alpine Ridge docks/controllers.
pub const ALPINE_RIDGE_IDS: &[u16] = &[
    0x1575, 0x1576, 0x1577, 0x1578, 0x15b5, 0x15b6, 0x15bf, 0x15c0, 0x15c1, 0x15d2, 0x15d3, 0x15d4,
    0x15d9, 0x15da, 0x15db, 0x15dc, 0x15dd, 0x15de,
];

/// Set of Device IDs for Titan Ridge docks/controllers.
pub const TITAN_RIDGE_IDS: &[u16] = &[0x15e7, 0x15e8, 0x15ea, 0x15eb, 0x15ef, 0x15f0];

/// Set of Device IDs for Maple Ridge controllers (Intel JHL8540/8340).
pub const MAPLE_RIDGE_IDS: &[u16] = &[0x1137, 0x1138];

/// Set of Device IDs for Goshen Ridge docks/hubs (Intel JHL8440).
pub const GOSHEN_RIDGE_IDS: &[u16] = &[0x0b26, 0x0b27, 0x0b28, 0x0b00];

/// Set of Device IDs for Barlow Ridge controllers (Intel JHL9580/9480/9380).
pub const BARLOW_RIDGE_IDS: &[u16] = &[0x5780, 0x5781, 0x5782];

/// Parse the register dump content from debugfs to determine the Thunderbolt controller type.
///
/// The reg dump format is:
/// # offset relative_offset cap_id vs_cap_id value
/// 0x0000    0 0x00 0x00 0x15ef8086
/// 0x0001    1 0x00 0x00 0x06134305
///
/// Returns `Some(...)` if a known device ID is found at offset 0.
/// Returns `None` if offset 0 has an unknown device ID or cannot be parsed.
pub fn get_tbt_controller_type_from_regs(regs_content: &str) -> Option<&'static str> {
    let re = Regex::new(
        r"^(0[xX][0-9a-fA-F]+)\s+\d+\s+0[xX][0-9a-fA-F]+\s+0[xX][0-9a-fA-F]+\s+(0[xX][0-9a-fA-F]+)",
    )
    .ok()?;

    for line in regs_content.lines() {
        let line = line.trim_end();
        if let Some(caps) = re.captures(line) {
            let offset_raw = caps.get(1)?.as_str();
            let vid_did_raw = caps.get(2)?.as_str();

            let offset_str = offset_raw
                .strip_prefix("0x")
                .or_else(|| offset_raw.strip_prefix("0X"))
                .unwrap_or(offset_raw);
            let vid_did_str = vid_did_raw
                .strip_prefix("0x")
                .or_else(|| vid_did_raw.strip_prefix("0X"))
                .unwrap_or(vid_did_raw);

            let offset = u32::from_str_radix(offset_str, 16).ok()?;
            let vid_did = u32::from_str_radix(vid_did_str, 16).ok()?;

            if offset != PCI_CS_DEVICE_ID_OFFSET {
                continue;
            }

            let device_id = (vid_did >> 16) as u16;

            if ALPINE_RIDGE_IDS.contains(&device_id) {
                return Some("Alpine Ridge");
            }
            if TITAN_RIDGE_IDS.contains(&device_id) {
                return Some("Titan Ridge");
            }
            if MAPLE_RIDGE_IDS.contains(&device_id) {
                return Some("Maple Ridge");
            }
            if GOSHEN_RIDGE_IDS.contains(&device_id) {
                return Some("Goshen Ridge");
            }
            if BARLOW_RIDGE_IDS.contains(&device_id) {
                return Some("Barlow Ridge");
            }

            // Return None if this is a controller family which isn't in our known list.
            // We don't want to print out device IDs for unknown controller families
            // since we don't know how privacy-sensitive those identifiers might be.
            return None;
        }
    }

    None
}

/// Print a sysfs node entry if the file can be read.
pub fn print_sysfs_node<W: Write>(
    dev_path: &Path,
    node_name: &str,
    writer: &mut W,
) -> std::io::Result<()> {
    let node_path = dev_path.join(node_name);
    if let Ok(content) = fs::read_to_string(&node_path) {
        let trimmed = content.trim_end();
        writeln!(writer, "{}: {}", node_name, trimmed)?;
    }
    Ok(())
}

/// Print the Thunderbolt controller version if debugfs `regs` file is readable.
pub fn print_tbt_controller_version<W: Write>(
    dev_name: &str,
    debugfs_base: &Path,
    writer: &mut W,
) -> std::io::Result<()> {
    let regs_path = debugfs_base.join(dev_name).join("regs");
    if let Ok(content) = fs::read_to_string(&regs_path) {
        if let Some(family) = get_tbt_controller_type_from_regs(&content) {
            writeln!(writer, "Thunderbolt controller type: {}", family)?;
        }
    }
    Ok(())
}

/// Print device info for a single USB4 / Thunderbolt device directory.
pub fn print_device_info<W: Write>(
    dev_path: &Path,
    debugfs_base: &Path,
    writer: &mut W,
) -> std::io::Result<()> {
    let dev_name = match dev_path.file_name().and_then(|n| n.to_str()) {
        Some(name) => name,
        None => return Ok(()),
    };

    writeln!(writer, "device bus name: {}", dev_name)?;
    print_sysfs_node(dev_path, "authorized", writer)?;
    print_sysfs_node(dev_path, "generation", writer)?;
    print_sysfs_node(dev_path, "rx_lanes", writer)?;
    print_sysfs_node(dev_path, "rx_speed", writer)?;
    print_tbt_controller_version(dev_name, debugfs_base, writer)?;
    writeln!(writer)?;

    Ok(())
}

/// Process all USB4 device directories in sysfs and output details.
pub fn process_usb4_devices<W: Write>(
    sysfs_base: &Path,
    debugfs_base: &Path,
    writer: &mut W,
) -> anyhow::Result<()> {
    let entries = match fs::read_dir(sysfs_base) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    let mut dev_paths: Vec<_> =
        entries.filter_map(Result::ok).filter(|entry| entry.path().is_dir()).collect();

    // Sort paths for deterministic output ordering.
    dev_paths.sort_by_key(|e| e.path());

    for entry in dev_paths {
        let dev_name = entry.file_name();
        let name_str = match dev_name.to_str() {
            Some(s) => s,
            None => continue,
        };

        // Skip host domains (e.g. domain0, domain1) and host routers (e.g. 0-0, 1-0).
        if name_str.starts_with("domain") || name_str.ends_with("-0") {
            continue;
        }

        print_device_info(&entry.path(), debugfs_base, writer)?;
    }

    Ok(())
}
