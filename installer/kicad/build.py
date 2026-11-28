#!/usr/bin/env python3
"""Builds the symbol library of OpenECraft as a package of KiCad's Plugin and Content
Manager (PCM), which KiCad users install from KiCad itself:

  python installer/kicad/build.py package --library <OpenECraft.kicad_sym>
  python installer/kicad/build.py metadata <package.zip> [--repository <owner/name>] [--output <file>]

`package` writes target/installer/OpenECraft-KiCad-Symbols-<version>.zip: metadata.json
(installer/kicad/metadata.json with the version), the library as
symbols/OpenECraft.kicad_sym and the icon as resources/icon.png. The library is the
symbols/kicad/OpenECraft.kicad_sym the website build writes.

`metadata` writes target/installer/kicad-metadata.json, the entry of the package in
KiCad's repository of packages (gitlab.com/kicad/addons/metadata): the metadata with
the version as a file of the GitHub release v<version>, its SHA-256 and sizes. It is
handed in there as a merge request once the release is public (docs/releasing.md).

Needs Python 3.8 or newer and nothing else.
"""

import argparse
import hashlib
import json
import os
import re
import sys
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "target" / "installer"
LIBRARY = "OpenECraft"


def die(message):
    sys.exit(f"error: {message}")


def version():
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    found = re.search(r'^\[workspace\.package\][^\[]*?^version\s*=\s*"([^"]+)"', cargo, re.M | re.S)
    if not found:
        die("no version in [workspace.package] of Cargo.toml")
    return found.group(1)


def metadata(version_entry):
    data = json.loads((HERE / "metadata.json").read_text(encoding="utf-8"))
    data["versions"] = [version_entry]
    return data


def package_name(v):
    return f"OpenECraft-KiCad-Symbols-{v}.zip"


def library_text(path):
    if not path:
        die("--library: the symbols/kicad/OpenECraft.kicad_sym of a website build (cd website && trunk build --release)")
    text = Path(path).read_text(encoding="utf-8")
    if not text.startswith("(kicad_symbol_lib "):
        die("not a KiCad symbol library")
    return text


def package(args):
    v = version()
    text = library_text(args.library)
    count = text.count("\n  (symbol ")
    if count < 100:
        die(f"the library has only {count} symbols")
    OUT.mkdir(parents=True, exist_ok=True)
    zip_path = OUT / package_name(v)
    # The version of a package inside the archive has no download: KiCad takes those
    # facts from the repository.
    data = metadata({"version": v, "status": "stable", "kicad_version": "6.0"})
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("metadata.json", json.dumps(data, indent=2, ensure_ascii=False) + "\n")
        archive.writestr(f"symbols/{LIBRARY}.kicad_sym", text)
        archive.write(HERE / "icon.png", "resources/icon.png")
    print(f"{zip_path} ({count} symbols)")


def repository_entry(args):
    zip_path = Path(args.package)
    if not zip_path.is_file():
        die(f"{zip_path}: no such file")
    v = version()
    if zip_path.name != package_name(v):
        die(f"{zip_path.name} is not the package of version {v}")
    data = zip_path.read_bytes()
    with zipfile.ZipFile(zip_path) as archive:
        install_size = sum(info.file_size for info in archive.infolist())
    entry = metadata({
        "version": v,
        "status": "stable",
        "kicad_version": "6.0",
        "download_url": f"https://github.com/{args.repository}/releases/download/v{v}/{zip_path.name}",
        "download_sha256": hashlib.sha256(data).hexdigest(),
        "download_size": len(data),
        "install_size": install_size,
    })
    output = Path(args.output) if args.output else OUT / "kicad-metadata.json"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(entry, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("package", help="write the package of the Plugin and Content Manager")
    p.add_argument("--library", help="a .kicad_sym of the whole library instead of the export of the command line")
    p.set_defaults(run=package)
    m = sub.add_parser("metadata", help="write the entry of the package in KiCad's repository")
    m.add_argument("package")
    m.add_argument("--repository", default=os.environ.get("GITHUB_REPOSITORY", "nilres/OpenECraft"))
    m.add_argument("--output")
    m.set_defaults(run=repository_entry)
    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
