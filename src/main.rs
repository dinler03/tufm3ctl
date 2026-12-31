// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

use clap::{Parser, Subcommand};
use std::error::Error;
use tufm3ctl::device::Mouse;
use tufm3ctl::proto::*;

type R<T = ()> = Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(
    name = "tufm3ctl",
    version,
    about = "Linux configuration tool for the ASUS TUF Gaming M3 Gen II mouse"
)]
struct Cli {
    /// Do not write changes to the mouse's memory (temporary only)
    #[arg(long, global = true)]
    no_save: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show all current settings
    Info,
    /// Set a DPI slot (slot 1-4, value 100-8000, multiple of 50)
    Dpi { slot: usize, value: u32 },
    /// Polling rate: 125, 250, 500, 1000
    Rate { hz: u32 },
    /// Button debounce time: 4..=32 ms, multiple of 4
    Debounce { ms: u32 },
    /// Angle snapping
    Snapping { state: OnOff },
    /// Lighting; with no options, shows the current state
    Led {
        /// static, breathing, cycle, rainbow, reactive, custom, battery
        #[arg(long)]
        mode: Option<String>,
        /// RRGGBB (e.g. ff0000)
        #[arg(long)]
        color: Option<String>,
        /// 0 (off) .. 100 (brightest), percent
        #[arg(long)]
        brightness: Option<u8>,
    },
    /// Button bindings
    Buttons {
        #[command(subcommand)]
        action: Option<ButtonCmd>,
    },
    /// Profile: show or switch (0-2)
    Profile { index: Option<u8> },
    /// Write the current settings to the mouse's memory
    Save,
    /// Research: send a raw 64-byte request (hex) and print the response
    Raw { hex: Vec<String> },
}

#[derive(Subcommand)]
enum ButtonCmd {
    /// Rebind a button
    Set {
        /// left right middle back forward dpi wheel-up wheel-down
        button: String,
        /// left right middle back forward dpi-cycle dpi-target wheel-up wheel-down
        /// | key:<a..z,0-9,f1-f12,enter,esc,...> | key:0xNN | disabled
        target: String,
    },
    /// Restore all buttons to their defaults
    Reset,
}

#[derive(Clone, clap::ValueEnum)]
enum OnOff {
    On,
    Off,
}

fn main() {
    // Exit quietly when stdout is closed early (e.g. `tufm3ctl info | head`).
    // SAFETY: restoring the default SIGPIPE disposition is always sound.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn xfer(m: &mut Mouse, req: Packet) -> R<Packet> {
    Ok(m.xfer(&req)?)
}

fn commit(m: &mut Mouse, no_save: bool) -> R {
    if !no_save {
        xfer(m, req_save())?;
    }
    Ok(())
}

fn parse_color(s: &str) -> R<[u8; 3]> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return Err("color must be in RRGGBB format".into());
    }
    let v = u32::from_str_radix(s, 16)?;
    Ok([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

fn find_button(name: &str) -> R<(usize, u8)> {
    BUTTONS
        .iter()
        .enumerate()
        .find(|(_, (n, _))| *n == name)
        .map(|(i, (_, c))| (i, *c))
        .ok_or_else(|| format!("unknown button: {name}").into())
}

fn show_buttons(m: &mut Mouse) -> R {
    let b = parse_buttons(&xfer(m, req_get_buttons())?)?;
    for (i, (name, _)) in BUTTONS.iter().enumerate() {
        println!("  {:<11} -> {}", name, describe(b[i]));
    }
    Ok(())
}

fn run() -> R {
    let cli = Cli::parse();
    let mut m = Mouse::open()?;
    let ns = cli.no_save;
    match cli.cmd {
        Cmd::Info => {
            let p = parse_profile(&xfer(&mut m, req_get_profile())?)?;
            let s = parse_settings(&xfer(&mut m, req_get_settings())?)?;
            let l = parse_led(&xfer(&mut m, req_get_led())?)?;
            println!("Device     : {}", m.path.display());
            println!(
                "Profile    : {}  (active DPI slot: {})",
                p.profile,
                p.dpi_slot.map_or("?".into(), |s| (s + 1).to_string())
            );
            let f = |v: (u8, u8, u8)| format!("{}.{}.{}", v.0, v.1, v.2);
            println!("Firmware   : {} / {}", f(p.fw_primary), f(p.fw_secondary));
            for (i, d) in s.dpi.iter().enumerate() {
                println!("DPI {}      : {}", i + 1, d);
            }
            println!("Polling    : {} Hz", s.rate_hz);
            println!("Debounce   : {} ms", s.debounce_ms);
            println!("Snapping   : {}", if s.snapping { "on" } else { "off" });
            println!(
                "LED        : {} brightness={} color=#{:02x}{:02x}{:02x}",
                l.mode.name(),
                l.brightness,
                l.rgb[0],
                l.rgb[1],
                l.rgb[2]
            );
            println!("Buttons:");
            show_buttons(&mut m)?;
        }
        Cmd::Dpi { slot, value } => {
            if slot == 0 {
                return Err("slot must be 1..=4".into());
            }
            xfer(&mut m, req_set_dpi(slot - 1, value)?)?;
            commit(&mut m, ns)?;
            println!("DPI {slot} = {value}");
        }
        Cmd::Rate { hz } => {
            xfer(&mut m, req_set_rate(hz)?)?;
            commit(&mut m, ns)?;
            println!("polling rate = {hz} Hz");
        }
        Cmd::Debounce { ms } => {
            xfer(&mut m, req_set_debounce(ms)?)?;
            commit(&mut m, ns)?;
            println!("debounce = {ms} ms");
        }
        Cmd::Snapping { state } => {
            let on = matches!(state, OnOff::On);
            xfer(&mut m, req_set_snapping(on))?;
            commit(&mut m, ns)?;
            println!("angle snapping = {}", if on { "on" } else { "off" });
        }
        Cmd::Led {
            mode,
            color,
            brightness,
        } => {
            let mut led = parse_led(&xfer(&mut m, req_get_led())?)?;
            if mode.is_none() && color.is_none() && brightness.is_none() {
                println!(
                    "{} brightness={} color=#{:02x}{:02x}{:02x}",
                    led.mode.name(),
                    led.brightness,
                    led.rgb[0],
                    led.rgb[1],
                    led.rgb[2]
                );
                return Ok(());
            }
            if let Some(mo) = mode {
                led.mode = LedMode::from_name(&mo).ok_or("unknown LED mode")?;
            }
            if let Some(c) = color {
                led.rgb = parse_color(&c)?;
            }
            if let Some(b) = brightness {
                led.brightness = b;
            }
            xfer(&mut m, req_set_led(&led)?)?;
            commit(&mut m, ns)?;
            println!("LED updated");
        }
        Cmd::Buttons { action: None } => show_buttons(&mut m)?,
        Cmd::Buttons {
            action: Some(ButtonCmd::Set { button, target }),
        } => {
            let (_, code) = find_button(&button)?;
            let dst = parse_target(&target).ok_or("unknown target")?;
            xfer(&mut m, req_set_button(code, dst))?;
            commit(&mut m, ns)?;
            println!("{button} -> {}", describe(dst));
        }
        Cmd::Buttons {
            action: Some(ButtonCmd::Reset),
        } => {
            for (_, code) in BUTTONS {
                let dst = Binding {
                    code,
                    kind: ActionKind::Button,
                };
                xfer(&mut m, req_set_button(code, dst))?;
            }
            commit(&mut m, ns)?;
            println!("buttons restored to defaults");
        }
        Cmd::Profile { index: None } => {
            let p = parse_profile(&xfer(&mut m, req_get_profile())?)?;
            println!("profile {}", p.profile);
        }
        Cmd::Profile { index: Some(i) } => {
            xfer(&mut m, req_set_profile(i)?)?;
            println!("profile {i} active");
        }
        Cmd::Save => {
            xfer(&mut m, req_save())?;
            println!("saved");
        }
        Cmd::Raw { hex } => {
            let mut p = [0u8; PACKET];
            let bytes: Vec<u8> = hex
                .iter()
                .flat_map(|h| h.split(','))
                .map(|h| u8::from_str_radix(h.trim_start_matches("0x"), 16))
                .collect::<Result<_, _>>()?;
            if bytes.len() > PACKET {
                return Err("at most 64 bytes".into());
            }
            p[..bytes.len()].copy_from_slice(&bytes);
            let r = m.query(&p)?;
            for row in r.chunks(16) {
                println!(
                    "{}",
                    row.iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
        }
    }
    Ok(())
}
