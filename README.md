# tufm3ctl

[Türkçe](README.tr.md)

A command-line tool for configuring the **ASUS TUF Gaming M3 Gen II** mouse (USB `0b05:1a9b`) on Linux, written in Rust. It talks to the mouse directly through `hidraw`, so no kernel module or background daemon is needed.

## Features

- DPI presets (4 slots, 100–8000 in steps of 50)
- Polling rate (125 / 250 / 500 / 1000 Hz)
- Button debounce time and angle snapping
- RGB lighting: mode, color and brightness
- Button remapping (mouse buttons, keyboard keys, or disabled)
- Onboard profiles (3) and saving settings to the mouse's memory
- Raw packet access for protocol research

## Requirements

- Linux with `hidraw` and `udev`
- Rust toolchain (edition 2024) to build

## Installation

### Prebuilt binary

Download `tufm3ctl-<version>-linux-x86_64.tar.gz` from the [Releases](https://github.com/dinler03/tufm3ctl/releases) page. It is a static binary and runs on any x86_64 Linux distribution.

```bash
tar xzf tufm3ctl-*-linux-x86_64.tar.gz
cd tufm3ctl-*-linux-x86_64
sudo ./install.sh        # installs the udev rule (once)
./tufm3ctl info
```

### Build from source

```bash
git clone https://github.com/dinler03/tufm3ctl.git
cd tufm3ctl
cargo build --release
sudo ./install.sh
```

`install.sh` installs a udev rule that grants the logged-in user access to the mouse's configuration interface only (not the keyboard or pointer interfaces). If access is still denied afterwards, unplug and replug the mouse.

The binary is `target/release/tufm3ctl`.

## Usage

```bash
tufm3ctl info                                   # show all current settings
tufm3ctl dpi 2 1200                             # slot 1-4, 100-8000, multiple of 50
tufm3ctl rate 1000                              # 125 | 250 | 500 | 1000
tufm3ctl debounce 8                             # 4-32 ms, multiple of 4
tufm3ctl snapping on                            # on | off
tufm3ctl led --mode static --color ff0000 --brightness 80
tufm3ctl buttons                                # show current bindings
tufm3ctl buttons set back key:a                 # bind a keyboard key
tufm3ctl buttons set forward disabled
tufm3ctl buttons reset                          # restore default bindings
tufm3ctl profile 1                              # show or switch profile (0-2)
tufm3ctl save                                   # write settings to the mouse
```

By default every change is also saved to the mouse's memory. Pass `--no-save` to apply a change temporarily.

**LED modes:** `static`, `breathing`, `cycle`, `rainbow`, `reactive`, `custom`, `battery`. Brightness is 0–100 (percent).

**Buttons:** `left`, `right`, `middle`, `back`, `forward`, `dpi`, `wheel-up`, `wheel-down`.

**Binding targets:** `left`, `right`, `middle`, `back`, `forward`, `dpi-cycle`, `dpi-target`, `wheel-up`, `wheel-down`, `key:<name>` (letters, digits, `f1`–`f12`, `enter`, `esc`, `space`, arrow keys, …), `key:0xNN` for a raw HID usage code, or `disabled`.

> Avoid saving values you are unsure about. Bindings are stored in the mouse's own memory and persist across reboots and machines. Use `--no-save` first, and `buttons reset` to recover.

## Architecture

```
src/
  proto.rs    Pure protocol layer: builds and parses 64-byte packets, validates values. No I/O.
  device.rs   Finds the configuration interface via sysfs and exchanges packets over hidraw.
  main.rs     clap-based CLI that ties the two together.
70-asus-tuf-m3-gen2.rules   udev rule (uaccess) for the configuration interface
install.sh                  installs the udev rule
```

The mouse exposes three USB interfaces. Interfaces 0 and 1 are the standard keyboard and pointer; **interface 2** is a vendor-defined HID interface (usage page `0xFF01`, 64-byte reports, no report ID) used for configuration. `device.rs` locates it by matching the HID ID and the USB interface number.

Each request is a 64-byte packet: a little-endian 16-bit command followed by parameters. The mouse answers with one 64-byte packet; the code `0xAAFF` signals an error or a sleeping device. Setting commands change the live state, and a separate save command persists it to the mouse.

`proto.rs` has no side effects, so the whole protocol layer is covered by unit tests that run without hardware.

## Development

```bash
cargo build
cargo test            # unit tests, no mouse required
cargo test dpi_       # run a subset
```

The `raw` subcommand sends an arbitrary packet and prints the response, which is useful for exploring undocumented commands:

```bash
tufm3ctl raw 12,03,00
```

## Status

Verified on hardware: DPI, polling rate, debounce, angle snapping, button remapping, and static/breathing LED modes.
Not yet verified: the remaining LED modes and profile switching.
Not supported: macros.

## Disclaimer

This project is not affiliated with or endorsed by ASUSTeK Computer Inc. ASUS, TUF Gaming and Armoury Crate are trademarks of their respective owners. Use at your own risk.

## Acknowledgements

The device protocol is documented publicly by the [libratbag](https://github.com/libratbag/libratbag) project, which was a valuable reference.

## License

Licensed under the [GNU General Public License v3.0 or later](LICENSE) (GPL-3.0-or-later). A Turkish summary is available in [LICENSE.tr.md](LICENSE.tr.md); the English text is the legally binding one.

Licenses of the third-party code in the prebuilt binary are listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
