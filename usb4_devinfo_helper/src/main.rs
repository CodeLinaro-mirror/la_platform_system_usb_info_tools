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

//! Command-line helper to query USB4 and Thunderbolt device information.

use anyhow::{Result, bail};
use std::{env, io::stdout, path::Path};
use usb4_devinfo_helper::usb4_devinfo::{USB4_DEBUGFS_PATH, USB4_SYSFS_PATH, process_usb4_devices};

fn main() -> Result<()> {
    logger::init(
        logger::Config::default()
            .with_tag_on_device("usb_info")
            .with_max_level(log::LevelFilter::Info),
    );

    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        bail!("usb4_devinfo_helper does not accept any arguments.");
    }

    let mut stdout_writer = stdout();
    process_usb4_devices(
        Path::new(USB4_SYSFS_PATH),
        Path::new(USB4_DEBUGFS_PATH),
        &mut stdout_writer,
    )
}
