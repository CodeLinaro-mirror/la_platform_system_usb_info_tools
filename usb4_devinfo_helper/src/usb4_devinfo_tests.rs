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

#[cfg(test)]
mod tests {
    use crate::usb4_devinfo::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_get_tbt_controller_type_alpine_ridge() {
        let reg_dump = "\
# offset relative_offset cap_id vs_cap_id value
0x0000    0 0x00 0x00 0x15758086
0x0001    1 0x00 0x00 0x06134305";
        assert_eq!(get_tbt_controller_type_from_regs(reg_dump), Some("Alpine Ridge"));
    }

    #[test]
    fn test_get_tbt_controller_type_titan_ridge() {
        let reg_dump = "\
# offset relative_offset cap_id vs_cap_id value
0x0000    0 0x00 0x00 0x15ef8086
0x0001    1 0x00 0x00 0x06134305";
        assert_eq!(get_tbt_controller_type_from_regs(reg_dump), Some("Titan Ridge"));
    }

    #[test]
    fn test_get_tbt_controller_type_uppercase_hex() {
        let reg_dump = "\
# offset relative_offset cap_id vs_cap_id value
0X0000    0 0X00 0X00 0X15EF8086";
        assert_eq!(get_tbt_controller_type_from_regs(reg_dump), Some("Titan Ridge"));
    }

    #[test]
    fn test_get_tbt_controller_type_maple_ridge() {
        let reg_dump = "\
# offset relative_offset cap_id vs_cap_id value
0x0000    0 0x00 0x00 0x11378086";
        assert_eq!(get_tbt_controller_type_from_regs(reg_dump), Some("Maple Ridge"));
    }

    #[test]
    fn test_get_tbt_controller_type_goshen_ridge() {
        let reg_dump = "\
# offset relative_offset cap_id vs_cap_id value
0x0000    0 0x00 0x00 0x0b268086";
        assert_eq!(get_tbt_controller_type_from_regs(reg_dump), Some("Goshen Ridge"));
    }

    #[test]
    fn test_get_tbt_controller_type_unknown_device_id() {
        let reg_dump = "\
# offset relative_offset cap_id vs_cap_id value
0x0000    0 0x00 0x00 0x99998086";
        assert_eq!(get_tbt_controller_type_from_regs(reg_dump), None);
    }

    #[test]
    fn test_get_tbt_controller_type_nonzero_offset_first() {
        let reg_dump = "\
# offset relative_offset cap_id vs_cap_id value
0x0001    1 0x00 0x00 0x06134305
0x0000    0 0x00 0x00 0x15e78086";
        assert_eq!(get_tbt_controller_type_from_regs(reg_dump), Some("Titan Ridge"));
    }

    #[test]
    fn test_process_usb4_devices_mock_sysfs() {
        let temp_dir = tempdir().unwrap();
        let sysfs = temp_dir.path().join("sysfs");
        let debugfs = temp_dir.path().join("debugfs");

        fs::create_dir_all(&sysfs).unwrap();
        fs::create_dir_all(&debugfs).unwrap();

        // Host devices and domains (0-0, 1-0, domain0, domain1) - should all be skipped
        fs::create_dir_all(sysfs.join("0-0")).unwrap();
        fs::create_dir_all(sysfs.join("1-0")).unwrap();
        fs::create_dir_all(sysfs.join("domain0")).unwrap();
        fs::create_dir_all(sysfs.join("domain1")).unwrap();

        // Device 0-1
        let dev1 = sysfs.join("0-1");
        fs::create_dir_all(&dev1).unwrap();
        fs::write(dev1.join("authorized"), "1\n").unwrap();
        fs::write(dev1.join("generation"), "4\n").unwrap();
        fs::write(dev1.join("rx_lanes"), "2\n").unwrap();
        fs::write(dev1.join("rx_speed"), "20.0 Gb/s\n").unwrap();

        let debugfs_dev1 = debugfs.join("0-1");
        fs::create_dir_all(&debugfs_dev1).unwrap();
        fs::write(debugfs_dev1.join("regs"), "0x0000    0 0x00 0x00 0x15ef8086\n").unwrap();

        let mut output = Vec::new();
        process_usb4_devices(&sysfs, &debugfs, &mut output).unwrap();
        let out_str = String::from_utf8(output).unwrap();

        assert!(out_str.contains("device bus name: 0-1"));
        assert!(out_str.contains("authorized: 1"));
        assert!(out_str.contains("generation: 4"));
        assert!(out_str.contains("rx_lanes: 2"));
        assert!(out_str.contains("rx_speed: 20.0 Gb/s"));
        assert!(out_str.contains("Thunderbolt controller type: Titan Ridge"));
        assert!(!out_str.contains("device bus name: 0-0"));
        assert!(!out_str.contains("device bus name: 1-0"));
        assert!(!out_str.contains("device bus name: domain0"));
        assert!(!out_str.contains("device bus name: domain1"));
    }
}
