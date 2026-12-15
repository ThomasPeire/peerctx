"""Generate WinGet manifests from a published stable Windows release."""

import argparse
import hashlib
import io
import re
from pathlib import Path
from urllib.request import urlopen
from zipfile import ZipFile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag", help="Stable release tag, for example v0.6.0")
    parser.add_argument("output", type=Path, help="Directory for the three YAML files")
    args = parser.parse_args()
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", args.tag):
        parser.error("Expected a stable vMAJOR.MINOR.PATCH tag")

    name = f"peerctx-{args.tag}-x86_64-pc-windows-msvc.zip"
    url = f"https://github.com/ThomasPeire/peerctx/releases/download/{args.tag}/{name}"
    with urlopen(url, timeout=60) as response:
        archive = response.read()
    with urlopen(f"{url}.sha256", timeout=60) as response:
        checksum = response.read().decode().split()

    digest = hashlib.sha256(archive).hexdigest()
    if checksum not in ([digest, name], [digest, f"*{name}"]):
        parser.error(f"Published checksum does not match {name}")
    with ZipFile(io.BytesIO(archive)) as package:
        if package.namelist().count("peerctx.exe") != 1:
            parser.error("Expected peerctx.exe at the root of the Windows archive")

    args.output.mkdir(parents=True, exist_ok=True)
    for template in Path(__file__).parent.glob("*.yaml.in"):
        content = template.read_text(encoding="utf-8")
        content = content.replace("@VERSION@", args.tag[1:])
        content = content.replace("@URL@", url).replace("@SHA256@", digest.upper())
        (args.output / template.stem).write_text(content, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
