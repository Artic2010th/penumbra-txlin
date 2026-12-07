/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2025-2026 Shomy
*/
use std::fs::{File, metadata};
use std::io::BufReader;
use std::path::PathBuf;

use anyhow::Result;
use clap::Args;
use log::info;
use penumbra::{Device, MtkPort};

use crate::cli::DeviceCommand;
use crate::cli::common::{CONN_DA, CommandMetadata};
use crate::cli::helpers::AntumbraProgress;
use crate::cli::state::PersistedDeviceState;

#[derive(Args, Debug)]
pub struct DownloadArgs {
    /// The partition to flash
    pub partition: String,
    /// The file to download
    pub file: PathBuf,
}

impl CommandMetadata for DownloadArgs {
    fn visible_aliases() -> &'static [&'static str] {
        &["dl", "write", "w"]
    }

    fn about() -> &'static str {
        "Download a file to a specified partition on the device."
    }

    fn long_about() -> &'static str {
        "Download (flash) a file to a specificed partition on the device.
        Use this command for flashing stock firmware on locked bootloader, or the device
        will return write data not allowed error."
    }
}

impl DeviceCommand for DownloadArgs {
    fn run<P: MtkPort>(&self, dev: &mut Device<P>, state: &mut PersistedDeviceState) -> Result<()> {
        dev.enter_da_mode()?;

        state.connection_type = CONN_DA;
        state.flash_mode = 1;

        let file = File::open(&self.file)?;
        let mut reader = BufReader::new(file);

        let file_size = metadata(&self.file)?.len();

        let pb = AntumbraProgress::new(file_size);

        let mut progress_callback = pb.get_callback("Downloading...", "Download complete!");

        info!("Downloading to partition '{}'...", self.partition);

        if let Err(e) =
            dev.write_partition(&self.partition, file_size, &mut reader, &mut progress_callback)
        {
            pb.abandon("Download failed!");
            Err(e)?;
        }

        info!("Download to partition '{}' completed.", self.partition);

        Ok(())
    }
}
