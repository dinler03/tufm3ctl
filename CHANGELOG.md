# Changelog

## 0.2.1

### Removed

Options that do not work on this mouse, from both programs:

- the rainbow, custom and battery lighting effects (the mouse does not answer),
- the "back (right side)" and "forward (right side)" button actions (the mouse stores them as "disabled"). If you assigned one of these with 0.2.0, assign that button again.

### Verified

- The color cycle and reactive effects were checked on the mouse.

## 0.2.0

### Added

- Graphical interface (`tufm3ctl-gui`) in English and Turkish: mouse preview with live lighting, button remapping, DPI, polling rate, click response, angle snapping and profiles.
- Application menu entry and icon.
- `install.sh` also installs the programs, and can remove them with `--uninstall`.
- Automated tests on every push.

### Fixed

- A short response from the mouse is now reported as an error.

### Changed

- The release archive is now named `tufm3ctl-linux-x86_64.tar.gz`, so the download link stays the same across versions.

## 0.1.2

- Added third-party license notices.

## 0.1.1

- Relicensed under GPL-3.0-or-later; prebuilt binaries.

## 0.1.0

- First release of the command-line tool.
