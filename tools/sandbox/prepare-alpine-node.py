"""Verify Alpine's ARM64 Node APKs and build a guest-only initramfs supplement."""
import argparse
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import tarfile

spec = importlib.util.spec_from_file_location(
    "alpine", Path(__file__).with_name("prepare-alpine-python.py")
)
alpine = importlib.util.module_from_spec(spec)
spec.loader.exec_module(alpine)
MINI_HASH = "4b14c18f7e90a063b61462ea1462a5732c154bf6adad594974fe6487cd98a8de"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("miniroot", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--prepare", action="store_true")
    args = parser.parse_args()
    with args.miniroot.open("rb") as archive:
        if hashlib.file_digest(archive, "sha256").hexdigest() != MINI_HASH:
            raise ValueError("Unauthenticated Alpine minirootfs")
    args.output.mkdir(mode=0o700)
    key = args.output / "release-key.pub"
    with tarfile.open(args.miniroot) as root:
        key.write_bytes(root.extractfile(next(
            entry for entry in root if entry.name.endswith("/etc/apk/keys/" + alpine.KEY)
        )).read())
    index = alpine.fetch("APKINDEX.tar.gz")
    signature, signed, _ = alpine.member(index)
    alpine.check_signature(signature, signed, key)
    entries = list(alpine.fields(alpine.tar_entry(alpine.member(signed)[0], "APKINDEX").decode()))
    # The verified base provides the shell. Choose the minimal ICU data provider.
    entries = [dict(record, D=" ".join(d for d in record.get("D", "").split() if d != "/bin/sh"))
               for record in entries if record["P"] != "icu-data-full"]
    records = alpine.dependencies(entries, "nodejs")
    download = sum(int(record["S"]) for record in records)
    installed = sum(int(record["I"]) for record in records)
    print(f"Signed index estimate: {download} download bytes, {installed} extracted bytes", flush=True)
    if not args.prepare:
        return
    if download > 48 * 1024**2 or installed > 160 * 1024**2:
        raise ValueError("Node dependencies exceeded the preparation budget")
    root = args.output / "root"
    root.mkdir(mode=0o700)
    packages = [alpine.extract_package(record, key, root) for record in records]
    # APK installation and maintainer scripts never run. Normalize timestamps for stable archives.
    import os
    names = sorted(root.rglob("*"))
    for path in names:
        os.utime(path, (0, 0), follow_symlinks=False)
    listing = "".join(str(path.relative_to(root)) + "\n" for path in names).encode()
    output = args.output / "node.initramfs.gz"
    with output.open("xb") as file, gzip.GzipFile(filename="", mode="wb", fileobj=file, compresslevel=3, mtime=0) as packed:
        raw = subprocess.run(["/usr/bin/cpio", "-o", "--format=newc", "--owner=0:0"], cwd=root, input=listing, stdout=subprocess.PIPE, check=True).stdout
        packed.write(raw)
    manifest = {"repository": alpine.BASE, "index_sha256": hashlib.sha256(index).hexdigest(),
                "archive_sha256": hashlib.sha256(output.read_bytes()).hexdigest(), "archive_bytes": output.stat().st_size,
                "download_bytes": sum(package["bytes"] for package in packages), "packages": packages}
    (args.output / "node-packages.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(output.stat().st_size, manifest["archive_sha256"])


if __name__ == "__main__":
    main()
