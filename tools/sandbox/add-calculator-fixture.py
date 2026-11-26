"""Append the two reviewed calculator files to a private initramfs for the developer diagnostic."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    for field in ("base", "reviewed_fixture", "out"):
        cli.add_argument(field, type=Path)
    args = cli.parse_args()
    names = ["calculator.py", "test_calculator.py"]
    manifest = json.loads((args.reviewed_fixture / "manifest.json").read_text())
    if [entry["path"] for entry in manifest["files"]] != names:
        cli.error("Only the reviewed calculator fixture is supported.")
    with tempfile.TemporaryDirectory() as staging:
        root = Path(staging)
        (root / "fixture").mkdir(mode=0o755)
        for entry in manifest["files"]:
            path = args.reviewed_fixture / entry["path"]
            if path.is_symlink() or not path.is_file() or path.stat().st_size > 96 * 1024:
                cli.error("Only regular, bounded fixture files are allowed.")
            data = path.read_bytes()
            if len(data) > 96 * 1024 or len(data) != entry["bytes"] or hashlib.sha256(data).hexdigest() != entry["sha256"]:
                cli.error("The calculator fixture changed after review.")
            (root / "fixture" / path.name).write_bytes(data)
        packed = subprocess.run(["cpio", "-o", "--format=newc", "--owner=0:0"],
                                input=b"fixture\nfixture/calculator.py\nfixture/test_calculator.py\n",
                                cwd=root, check=True, capture_output=True).stdout
        extra = subprocess.run(["gzip", "-n", "-3"], input=packed, check=True, capture_output=True).stdout
        with args.out.open("xb") as output, args.base.open("rb") as source:
            shutil.copyfileobj(source, output)
            output.write(extra)
    print(manifest["fingerprint"])


if __name__ == "__main__":
    main()
