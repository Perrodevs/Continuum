"""Prepare the lockfile-pinned TypeScript compiler without npm hooks or installation."""
import argparse
import base64
import gzip
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import subprocess
import tarfile
import urllib.request

VERSION = "5.9.3"
URL = f"https://registry.npmjs.org/typescript/-/typescript-{VERSION}.tgz"
DIGEST = "jl1vZzPDinLr9eUt3J/t7V6FgNEw9QjvBPdysz9KfQDD41fQrC2Y4vKQdiaUpFT4bXlb1RHhLpp8wtm6M5TgSw=="


def prepare(out):
    with urllib.request.urlopen(URL, timeout=20) as response:
        if response.geturl() != URL:
            raise ValueError("Unexpected registry redirect")
        data = response.read(8 * 1024**2 + 1)
    if len(data) > 8 * 1024**2 or hashlib.sha512(data).digest() != base64.b64decode(DIGEST):
        raise ValueError("TypeScript archive does not match the lockfile integrity")
    out.mkdir(mode=0o700)
    root = out / "stage"
    compiler = root / "continuum-typescript"
    compiler.mkdir(parents=True)
    total = 0
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as package:
        for entry in package:
            path = PurePosixPath(entry.name)
            if path.parts[:2] != ("package", "lib"):
                continue
            if len(path.parts) != 3:
                continue
            if not entry.isfile() or path.name in ("..", "."):
                raise ValueError("Unexpected compiler member")
            total += entry.size
            if total > 26 * 1024**2:
                raise ValueError("Compiler exceeds extraction budget")
            dest = compiler / path.name
            with dest.open("xb") as file:
                file.write(package.extractfile(entry).read())
            os.utime(dest, (0, 0))
    os.utime(compiler, (0, 0))
    members = "\n".join(["continuum-typescript", *sorted(str(path.relative_to(root)) for path in compiler.iterdir())]) + "\n"
    raw = subprocess.run(["/usr/bin/cpio", "-o", "--format=newc", "--owner=0:0"],
                         cwd=root, input=members.encode(), stdout=subprocess.PIPE, check=True).stdout
    asset = out / "typescript.initramfs.gz"
    payload = gzip.compress(raw, compresslevel=3, mtime=0)
    asset.write_bytes(payload)
    (out / "typescript-package.json").write_text(json.dumps({
        "source": URL, "version": VERSION, "license": "Apache-2.0", "sha512": DIGEST,
        "download_bytes": len(data), "archive_bytes": len(payload),
        "archive_sha256": hashlib.sha256(payload).hexdigest(),
    }, indent=2) + "\n")
    print(f"{len(data)} downloaded, {total} extracted, {len(payload)} packed, SHA-256 {hashlib.sha256(payload).hexdigest()}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    prepare(parser.parse_args().output)
