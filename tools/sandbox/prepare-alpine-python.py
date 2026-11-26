"""Build an offline Python initramfs from a verified Alpine minirootfs and APK index."""
import argparse
import base64
import hashlib
import io
import json
import os
import posixpath
from pathlib import Path, PurePosixPath
import re
import subprocess
import tarfile
import tempfile
import urllib.request
import zlib
import shutil

BASE = "https://dl-cdn.alpinelinux.org/alpine/v3.24/main/aarch64/"
KEY = "alpine-devel@lists.alpinelinux.org-616ae350.rsa.pub"
PACKAGE = re.compile(r"^[a-zA-Z0-9+_.-]+$")
MAX_DOWNLOAD = 48 * 1024 * 1024


def fetch(name):
    if not PACKAGE.fullmatch(name):
        raise ValueError("Unexpected Alpine artifact name")
    with urllib.request.urlopen(BASE + name, timeout=30) as response:
        if response.geturl() != BASE + name:
            raise ValueError("Unexpected repository redirect")
        data = response.read(MAX_DOWNLOAD + 1)
    if len(data) > MAX_DOWNLOAD:
        raise ValueError("Alpine artifact too large")
    return data


def member(data):
    gzip = zlib.decompressobj(31)
    raw = gzip.decompress(data, 120 * 1024 * 1024)
    if not gzip.eof:
        raise ValueError("Invalid or oversized Alpine gzip member")
    return raw, gzip.unused_data, data[: len(data) - len(gzip.unused_data)]


def tar_entry(archive, name):
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:") as tar:
        with tar.extractfile(name) as file:
            return file.read()


def check_signature(signature_tar, signed, key):
    signature = tar_entry(signature_tar, ".SIGN.RSA." + KEY)
    with tempfile.NamedTemporaryFile() as file:
        file.write(signature)
        file.flush()
        subprocess.run(
            ["openssl", "dgst", "-sha1", "-verify", str(key), "-signature", file.name],
            input=signed, stdout=subprocess.DEVNULL, check=True,
        )


def fields(index):
    for block in index.split("\n\n"):
        if block:
            entries = dict(line.split(":", 1) for line in block.splitlines())
            if entries.get("A") == "aarch64" and "P" in entries:
                yield entries


def dependencies(records, name):
    by_name = {record["P"]: record for record in records}
    providers = {}
    for record in records:
        for provide in record.get("p", "").split():
            providers.setdefault(provide.split("=")[0], []).append(record["P"])
    chosen = {}
    remaining = [name]
    while remaining:
        needed = re.split("[<>=~]", remaining.pop(), maxsplit=1)[0]
        if needed.startswith("!"):
            continue
        if needed not in by_name:
            options = providers.get(needed, [])
            if len(options) != 1:
                raise ValueError(f"Ambiguous or missing dependency: {needed}")
            needed = options[0]
        if needed not in chosen:
            record = by_name[needed]
            chosen[needed] = record
            remaining.extend(record.get("D", "").split())
    return list(chosen.values())


def guest_tar_filter(entry, root):
    if entry.issym() and entry.linkname.startswith("/"):
        link = posixpath.relpath(entry.linkname.lstrip("/"), posixpath.dirname(entry.name) or ".")
        entry = entry.replace(linkname=link)
    return tarfile.data_filter(entry, root)


def extract_package(record, key, root):
    name = record["P"] + "-" + record["V"] + ".apk"
    data = fetch(name)
    signature, remaining, _ = member(data)
    control, payload, compressed = member(remaining)
    check_signature(signature, compressed, key)
    indexed = record["C"]
    if indexed[:2] != "Q1" or base64.b64decode(indexed[2:], validate=True) != hashlib.sha1(compressed).digest():
        raise ValueError("Package control does not match the signed index")
    pkginfo = tar_entry(control, ".PKGINFO").decode()
    metadata = dict(line.split(" = ", 1) for line in pkginfo.splitlines() if " = " in line)
    if metadata.get("datahash") != hashlib.sha256(payload).hexdigest():
        raise ValueError("Package payload hash mismatch")
    raw, trailing, _ = member(payload)
    if trailing:
        raise ValueError("Unexpected package payload members")
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r:") as tar:
        for entry in tar:
            path = PurePosixPath(entry.name)
            if path == PurePosixPath("."):
                continue
            if path.is_absolute() or ".." in path.parts or path.parts[0].startswith("."):
                raise ValueError(f"Unsafe package path for {name}")
            tar.extract(entry, root, filter=guest_tar_filter)
    return {"package": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "license": record["L"]}


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("verified_minirootfs", type=Path)
    cli.add_argument("empty_output_directory", type=Path)
    cli.add_argument("--verified-sha256", required=True)
    args = cli.parse_args()
    if args.empty_output_directory.exists():
        cli.error("Choose a new temporary output directory outside Git")
    with args.verified_minirootfs.open("rb") as release:
        if hashlib.file_digest(release, "sha256").hexdigest() != args.verified_sha256:
            cli.error("Base minirootfs does not match the authenticated release hash.")
    out = args.empty_output_directory.resolve()
    root = out / "root"
    root.mkdir(parents=True, mode=0o700)
    with tarfile.open(args.verified_minirootfs, mode="r:gz") as tar:
        tar.extractall(root, filter=guest_tar_filter)
    key = root / "etc/apk/keys" / KEY

    index = fetch("APKINDEX.tar.gz")
    signature, signed, _ = member(index)
    check_signature(signature, signed, key)
    entries = list(fields(tar_entry(member(signed)[0], "APKINDEX").decode()))
    package_log = [extract_package(record, key, root) for record in dependencies(entries, "python3")]
    (out / "packages.json").write_text(json.dumps({
        "index_sha256": hashlib.sha256(index).hexdigest(), "packages": package_log,
    }, indent=2) + "\n")
    # Avoid leaking host-specific metadata into the archive. The guest init script runs as PID 1.
    launcher = Path(__file__).with_name("alpine-test-init.sh")
    shutil.copyfile(launcher, root / "init")
    (root / "init").chmod(0o755)
    filesystem = out / "alpine-python.initramfs.gz"
    names = sorted(str(path.relative_to(root)) for path in root.rglob("*"))
    with filesystem.open("xb") as destination:
        archive = subprocess.Popen(["cpio", "-o", "--format=newc", "--owner=0:0"], cwd=root, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        compressor = subprocess.Popen(["gzip", "-n", "-3"], stdin=archive.stdout, stdout=destination)
        archive.stdout.close()
        archive.stdin.write(os.fsencode("\n".join(names) + "\n"))
        archive.stdin.close()
        if archive.wait() or compressor.wait():
            raise ValueError("Could not construct initramfs")
    print(f"{filesystem.stat().st_size} bytes; {len(package_log)} authenticated packages")


if __name__ == "__main__":
    main()
