#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 dinler03
# Installs the udev rule and re-triggers hidraw devices. Requires root: sudo ./install.sh
set -e
cd "$(dirname "$0")"
install -m 644 70-asus-tuf-m3-gen2.rules /etc/udev/rules.d/70-asus-tuf-m3-gen2.rules
udevadm control --reload-rules
udevadm trigger --subsystem-match=hidraw --action=change
echo "Done. If access is still denied, unplug and replug the mouse."
