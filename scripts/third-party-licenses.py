#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 dinler03
"""Regenerates THIRD-PARTY-LICENSES.md from the crates linked into the two release binaries.

Run from the repository root after dependencies change:  python3 scripts/third-party-licenses.py
The musl libc section at the end of the existing file is kept as it is.
"""

import json
import os
import subprocess
import sys

BINARIES = [("tufm3ctl", "x86_64-unknown-linux-musl"), ("tufm3ctl-gui", "x86_64-unknown-linux-gnu")]
OUTPUT = "THIRD-PARTY-LICENSES.md"
MUSL_HEADING = "## musl libc"

MIT_BODY = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""

# AccessKit contains code derived from Chromium; its source files refer to this license.
CHROMIUM = """Copyright 2015 The Chromium Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE."""


def cargo(*args):
    return subprocess.check_output(["cargo", *args], text=True)


def linked_crates():
    crates = set()
    for package, target in BINARIES:
        tree = cargo("tree", "--locked", "-p", package, "-e", "normal,no-proc-macro",
                     "--target", target, "--prefix", "none", "--format", "{p}")
        for line in tree.splitlines():
            if line.strip():
                name, version = line.split()[:2]
                if not name.startswith("tufm3ctl"):
                    crates.add((name, version.lstrip("v")))
    return sorted(crates)


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read().replace("\r\n", "\n").strip()


def license_files(directory, *prefixes):
    return sorted(f for f in os.listdir(directory)
                  if f.upper().startswith(prefixes) and os.path.isfile(os.path.join(directory, f)))


def texts_for(crate, apache):
    """The license and notice texts to reproduce for one crate."""
    directory = os.path.dirname(crate["manifest_path"])
    expression = crate["license"] or ""
    files = license_files(directory, "LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "UNLICENSE", "NOTICE")
    notices = [f for f in files if f.upper().startswith(("NOTICE", "COPYRIGHT"))]
    others = [f for f in files if f not in notices]
    texts = [read(os.path.join(directory, f)) for f in notices]

    # "A AND B" requires both; where there is a choice ("OR"), use MIT.
    if expression == "Apache-2.0 AND MIT":
        texts += [read(os.path.join(directory, f)) for f in others] or [apache, MIT_BODY]
    elif "MIT" in expression:
        chosen = [f for f in others if "MIT" in f.upper()]
        if not chosen and len(others) == 1 and "APACHE" not in others[0].upper():
            chosen = others
        if chosen:
            texts += [read(os.path.join(directory, f)) for f in chosen]
        else:
            authors = ", ".join(a.split(" <")[0] for a in crate["authors"]) or f"the {crate['name']} authors"
            texts.append(f"Copyright (c) {authors}\n\n{MIT_BODY}")
        if "AND Unicode-3.0" in expression:
            texts += [read(os.path.join(directory, f)) for f in others if "UNICODE" in f.upper()]
    elif others:
        texts += [read(os.path.join(directory, f)) for f in others]
    elif "Apache-2.0" in expression:
        texts.append(apache)
    else:
        sys.exit(f"no license text for {crate['name']} ({expression})")
    return texts


def font_texts(crate):
    fonts = os.path.join(os.path.dirname(crate["manifest_path"]), "fonts")
    return [(name, read(os.path.join(fonts, name)))
            for name in ("Hack-Regular.txt", "UFL.txt", "OFL.txt", "emoji-icon-font-mit-license.txt")]


def main():
    metadata = json.loads(cargo("metadata", "--locked", "--format-version", "1"))
    packages = {(p["name"], p["version"]): p for p in metadata["packages"]}
    crates = [packages[key] for key in linked_crates()]

    apache = next(read(os.path.join(os.path.dirname(p["manifest_path"]), "LICENSE-APACHE"))
                  for p in crates
                  if os.path.isfile(os.path.join(os.path.dirname(p["manifest_path"]), "LICENSE-APACHE")))

    # Identical texts are printed once, under all the crates that share them.
    groups = {}
    for crate in crates:
        for text in texts_for(crate, apache):
            groups.setdefault(text, []).append(f"{crate['name']} {crate['version']}")

    old = read(OUTPUT)
    musl = old[old.index(MUSL_HEADING):]

    out = [
        "# Third-party licenses",
        "The prebuilt `tufm3ctl` and `tufm3ctl-gui` binaries contain code and fonts from the projects below. "
        "Their copyright and license notices are reproduced here as their licenses require. "
        "tufm3ctl itself is licensed under GPL-3.0-or-later, see [LICENSE](LICENSE).",
        "Where a project offers a choice that includes MIT, it is used here under the MIT license.",
        "- Rust crates: listed first.\n- Fonts built into the graphical interface: listed after the crates.\n"
        "- Rust standard library (MIT OR Apache-2.0): see `COPYRIGHT-library.html`, included in the release archive.\n"
        "- musl libc (MIT), in the command-line binary: see the last section.",
        "## Crates",
        "\n".join(f"- {p['name']} {p['version']}: {p['license']}" for p in crates),
    ]
    for text, names in sorted(groups.items(), key=lambda item: item[1][0]):
        out += [f"## {', '.join(dict.fromkeys(names))}", f"```text\n{text}\n```"]
    if any(p["name"].startswith("accesskit") for p in crates):
        out += ["## Chromium code in AccessKit", f"```text\n{CHROMIUM}\n```"]
    for crate in crates:
        if crate["name"] == "epaint_default_fonts":
            for name, text in font_texts(crate):
                out += [f"## Font license: {name}", f"```text\n{text}\n```"]
    out.append(musl)

    with open(OUTPUT, "w", encoding="utf-8") as f:
        f.write("\n\n".join(out) + "\n")
    print(f"{OUTPUT}: {len(crates)} crates, {len(groups)} license texts")


if __name__ == "__main__":
    main()
