"""Extract the direct-boot ARM64 Image and initramfs from a verified Alpine Virtual ISO."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import zlib

LIMIT = 128 * 1024 * 1024


def raw_arm64(data):
    if data[56:60] == b"ARM\x64":
        return data
    search_from = 0
    while (offset := data.find(b"\x1f\x8b\x08", search_from)) >= 0:
        search_from = offset + 1
        try:
            stream = zlib.decompressobj(31)
            raw = stream.decompress(data[offset:], LIMIT)
        except zlib.error:
            continue
        if stream.eof and raw[56:60] == b"ARM\x64":
            return raw
    raise ValueError("No bounded raw ARM64 Image in the Alpine kernel")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("verified_iso", type=Path)
    cli.add_argument("out", type=Path)
    cli.add_argument("--verified-sha256", required=True)
    args = cli.parse_args()
    with args.verified_iso.open("rb") as iso:
        if hashlib.file_digest(iso, "sha256").hexdigest() != args.verified_sha256:
            cli.error("ISO does not match its authenticated release hash")
    args.out.mkdir(mode=0o700)
    for source, target in (("boot/vmlinuz-virt", "Image"), ("boot/initramfs-virt", "initramfs")):
        with subprocess.Popen(["bsdtar", "-xOf", str(args.verified_iso), source], stdout=subprocess.PIPE) as archive:
            candidate = archive.stdout.read(LIMIT + 1)
            if len(candidate) > LIMIT:
                archive.kill()
                cli.error("Unexpected Alpine boot artifact size")
            if archive.wait() or not candidate:
                cli.error("Could not extract the required Alpine boot artifact")
        output = raw_arm64(candidate) if target == "Image" else candidate
        (args.out / target).write_bytes(output)
        print(target, len(output), hashlib.sha256(output).hexdigest())


if __name__ == "__main__":
    main()
