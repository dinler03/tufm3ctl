#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 dinler03
#
# Installs the udev rule, plus the programs and the menu entry if they are present
# (release archive, or target/release after `cargo build --release --workspace`).
#
#   sudo ./install.sh               install
#   sudo ./install.sh --uninstall   remove everything this script installed
#
# PREFIX (default /usr/local) and DESTDIR (for packaging) can be overridden.
set -e
cd "$(dirname "$0")"

PREFIX="${PREFIX:-/usr/local}"
BIN="$DESTDIR$PREFIX/bin"
APPS="$DESTDIR$PREFIX/share/applications"
ICONS="$DESTDIR$PREFIX/share/icons/hicolor/scalable/apps"
RULE="$DESTDIR/etc/udev/rules.d/70-asus-tuf-m3-gen2.rules"

reload_udev() {
    [ -n "$DESTDIR" ] && return 0
    udevadm control --reload-rules
    udevadm trigger --subsystem-match=hidraw --action=change
}

if [ "$1" = "--uninstall" ]; then
    rm -f "$RULE" "$BIN/tufm3ctl" "$BIN/tufm3ctl-gui" \
        "$APPS/tufm3ctl-gui.desktop" "$ICONS/tufm3ctl-gui.svg"
    reload_udev
    echo "Removed."
    exit 0
fi

install -D -m 644 70-asus-tuf-m3-gen2.rules "$RULE"
reload_udev

for name in tufm3ctl tufm3ctl-gui; do
    for file in "./$name" "target/release/$name"; do
        if [ -f "$file" ]; then
            install -D -m 755 "$file" "$BIN/$name"
            echo "Installed $PREFIX/bin/$name"
            break
        fi
    done
done

if [ -f "$BIN/tufm3ctl-gui" ]; then
    install -D -m 644 packaging/tufm3ctl-gui.desktop "$APPS/tufm3ctl-gui.desktop"
    install -D -m 644 packaging/tufm3ctl-gui.svg "$ICONS/tufm3ctl-gui.svg"
    echo "Added \"TUF M3 Gen II\" to the application menu."
fi

echo "Done. If access is still denied, unplug and replug the mouse."
