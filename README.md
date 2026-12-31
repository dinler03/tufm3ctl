# tufm3ctl

[Türkçe](README.tr.md)

Configure the **ASUS TUF Gaming M3 Gen II** mouse (USB `0b05:1a9b`) on Linux, with a graphical interface or from the command line. Written in Rust. It talks to the mouse directly through `hidraw`, so no kernel module or background daemon is needed.

<a href="https://github.com/dinler03/tufm3ctl/releases/latest/download/tufm3ctl-linux-x86_64.tar.gz"><img src="docs/download-en.svg" alt="Download for Linux" width="300" height="56"></a>

x86_64. See [Installation](#installation) for the three commands that follow the download.

## Screenshots

![Lighting page](docs/screenshots/en-lighting.png)

![Button assignment page](docs/screenshots/en-buttons.png)

![Performance page](docs/screenshots/en-performance.png)

## Features

- DPI levels (4 slots, 100–8000 in steps of 50)
- Polling rate (125 / 250 / 500 / 1000 Hz)
- Click response time (debounce) and angle snapping
- RGB lighting: effect, color and brightness, previewed on screen
- Button remapping: mouse actions, keyboard keys, or disabled
- Onboard profiles (3) and saving settings to the mouse's memory
- Graphical interface in English and Turkish
- Command-line tool, including raw packet access for protocol research

## Requirements

- x86_64 Linux with `hidraw` and `udev`
- Graphical interface: glibc 2.35 or newer (Ubuntu 22.04 and later, or similar), OpenGL, and a Wayland or X11 desktop
- Command-line tool: no further requirements (statically linked)

## Installation

### Prebuilt download

[Download the latest release](https://github.com/dinler03/tufm3ctl/releases/latest/download/tufm3ctl-linux-x86_64.tar.gz), then:

```bash
tar xzf tufm3ctl-linux-x86_64.tar.gz
cd tufm3ctl-*-linux-x86_64
sudo ./install.sh
```

This installs the udev rule, both programs (in `/usr/local/bin`) and the **TUF M3 Gen II** entry in your application menu. To remove them again, run `sudo ./install.sh --uninstall`.

The udev rule grants the logged-in user access to the mouse's configuration interface only, not to the keyboard or pointer interfaces. If access is still denied afterwards, unplug and replug the mouse.

### Build from source

Needs a current stable Rust toolchain.

```bash
git clone https://github.com/dinler03/tufm3ctl.git
cd tufm3ctl
cargo build --release --workspace
sudo ./install.sh
```

## Graphical interface

Start **TUF M3 Gen II** from the application menu, or run `tufm3ctl-gui`.

- Click a button on the mouse drawing to change what it does.
- Changes are sent only when you press **Apply** (or Ctrl+S).
- **Keep after unplugging** stores them in the mouse's own memory.
- At least one button always has to remain a left click.

The interface follows your system language (Turkish or English) and can be switched at the top right. Profiles are numbered 1–3 here and 0–2 on the command line.

## Command line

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

**LED modes:** `static`, `breathing`, `cycle`, `reactive`. Brightness is 0–100 (percent).

**Buttons:** `left`, `right`, `middle`, `back`, `forward`, `dpi`, `wheel-up`, `wheel-down`.

**Binding targets:** `left`, `right`, `middle`, `back`, `forward`, `dpi-cycle`, `dpi-target`, `wheel-up`, `wheel-down`, `key:<name>` (letters, digits, `f1`–`f12`, `enter`, `esc`, `space`, arrow keys, …), `key:0xNN` for a raw HID usage code, or `disabled`.

> Avoid saving values you are unsure about. Bindings are stored in the mouse's own memory and persist across reboots and machines. Use `--no-save` first, and `buttons reset` to recover.

## Architecture

```
src/
  proto.rs    Pure protocol layer: builds and parses 64-byte packets, validates values. No I/O.
  device.rs   Finds the configuration interface via sysfs and exchanges packets over hidraw.
  config.rs   Reads a whole profile and writes back only what changed.
  lib.rs      The library shared by both programs.
  main.rs     Command-line interface (clap).
gui/          Graphical interface (egui), a separate crate so the CLI stays small.
packaging/    Application menu entry and icon.
70-asus-tuf-m3-gen2.rules   udev rule (uaccess) for the configuration interface
install.sh                  installs the rule, the programs and the menu entry
```

The mouse exposes three USB interfaces. Interfaces 0 and 1 are the standard keyboard and pointer; **interface 2** is a vendor-defined HID interface (usage page `0xFF01`, 64-byte reports, no report ID) used for configuration. `device.rs` locates it by matching the HID ID and the USB interface number.

Each request is a 64-byte packet: a little-endian 16-bit command followed by parameters. The mouse answers with one 64-byte packet; the code `0xAAFF` signals an error or a sleeping device. Setting commands change the live state, and a separate save command persists it to the mouse.

`proto.rs` has no side effects, and the change planning in `config.rs` is pure as well, so both are covered by unit tests that run without hardware.

## Development

```bash
cargo build --workspace
cargo test --workspace   # unit tests, no mouse required
cargo run -p tufm3ctl-gui
cargo test dpi_       # run a subset
```

The `raw` subcommand sends an arbitrary packet and prints the response, which is useful for exploring undocumented commands:

```bash
tufm3ctl raw 12,03,00
```

## Status

Verified on hardware: DPI, polling rate, debounce, angle snapping, button remapping, all four lighting effects, and profile switching.
Not supported: macros. The mouse also ignores the protocol's rainbow, custom and battery effects and the right-side back/forward actions, so they are not offered.

See [CHANGELOG.md](CHANGELOG.md) for what changed between versions.

## Disclaimer

This project is not affiliated with or endorsed by ASUSTeK Computer Inc. ASUS, TUF Gaming and Armoury Crate are trademarks of their respective owners. Use at your own risk.

## Acknowledgements

The device protocol is documented publicly by the [libratbag](https://github.com/libratbag/libratbag) project, which was a valuable reference.

## License

Licensed under the [GNU General Public License v3.0 or later](LICENSE) (GPL-3.0-or-later). A Turkish summary is available in [LICENSE.tr.md](LICENSE.tr.md); the English text is the legally binding one.

Licenses of the third-party code and fonts in the prebuilt binaries are listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
