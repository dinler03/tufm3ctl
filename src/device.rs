// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

//! hidraw access: locates the device via sysfs and exchanges 64-byte request/response packets.

use crate::proto::{PACKET, Packet, check};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;

const VID_PID: &str = "0003:00000B05:00001A9B";
/// Vendor configuration interface (usage page 0xFF01, no report ID).
const CONFIG_IFACE: &str = ".2";
const TIMEOUT_MS: i32 = 1000;

pub struct Mouse {
    file: File,
    pub path: PathBuf,
}

/// Finds the /dev/hidrawN path of the configuration interface.
pub fn find() -> io::Result<PathBuf> {
    for entry in fs::read_dir("/sys/class/hidraw")? {
        let entry = entry?;
        let dev = entry.path().join("device");
        let uevent = fs::read_to_string(dev.join("uevent")).unwrap_or_default();
        if !uevent
            .lines()
            .any(|l| l.strip_prefix("HID_ID=") == Some(VID_PID))
        {
            continue;
        }
        // device/.. -> .../1-2:1.N (the USB interface); N is the interface number.
        let iface = fs::canonicalize(dev.join(".."))?;
        let name = iface.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.ends_with(CONFIG_IFACE) {
            return Ok(PathBuf::from("/dev").join(entry.file_name()));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "TUF Gaming M3 Gen II not found (0b05:1a9b)",
    ))
}

impl Mouse {
    pub fn open() -> io::Result<Self> {
        let path = find()?;
        let file = OpenOptions::new().read(true).write(true).open(&path).map_err(|e| {
            if e.kind() == io::ErrorKind::PermissionDenied {
                io::Error::new(
                    e.kind(),
                    format!("{}: permission denied. Install the udev rule with `sudo ./install.sh`.", path.display()),
                )
            } else {
                e
            }
        })?;
        Ok(Self { file, path })
    }

    fn drain(&mut self) {
        let mut buf = [0u8; PACKET];
        while self.wait_readable(0).unwrap_or(false) {
            if self.file.read(&mut buf).unwrap_or(0) == 0 {
                break;
            }
        }
    }

    fn wait_readable(&self, timeout_ms: i32) -> io::Result<bool> {
        let mut pfd = libc::pollfd {
            fd: self.file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `pfd` is valid and passed as a single-element array.
        let n = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
        if n < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(n > 0)
    }

    /// Like `query`, but also turns the device's error status into an error.
    pub fn xfer(&mut self, req: &Packet) -> io::Result<Packet> {
        let resp = self.query(req)?;
        check(&resp).map_err(io::Error::other)?;
        Ok(resp)
    }

    /// Sends a request and waits for a single response packet.
    pub fn query(&mut self, req: &Packet) -> io::Result<Packet> {
        self.drain();
        self.file.write_all(req)?;
        if !self.wait_readable(TIMEOUT_MS)? {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the mouse did not respond",
            ));
        }
        let mut resp = [0u8; PACKET];
        if self.file.read(&mut resp)? != PACKET {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "short response from the mouse",
            ));
        }
        Ok(resp)
    }
}
