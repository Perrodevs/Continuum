#!/usr/bin/env python3
"""Build or inspect Continuum locally. Apple submission is a separate action."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import subprocess
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[2]
VERSION = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text())["version"]
IDENTIFIER = "dev.posho.continuum"
MIN_MACOS = "13.0"
APPLE_BUILD_AUTH = (
    "APPLE_ID", "APPLE_PASSWORD", "APPLE_TEAM_ID",
    "APPLE_API_ISSUER", "APPLE_API_KEY", "APPLE_API_KEY_PATH",
    "APPLE_CERTIFICATE", "APPLE_CERTIFICATE_PASSWORD",
)


def command(*args, capture=False, env=None):
    output = subprocess.run(args, check=True, cwd=ROOT, env=env,
                            capture_output=capture)
    return output.stdout if capture else None


def team_requirement(team):
    if not re.fullmatch(r"[A-Z0-9]{10}", team):
        raise ValueError("Expected a ten-character Apple Team ID.")
    return (
        "anchor apple generic and "
        "certificate 1[field.1.2.840.113635.100.6.2.6] exists and "
        "certificate leaf[field.1.2.840.113635.100.6.1.13] exists and "
        f'certificate leaf[subject.OU] = "{team}"'
    )


def signing_identity(identity, team):
    team_requirement(team)
    if not identity.startswith("Developer ID Application: ") or not identity.endswith(f"({team})"):
        raise ValueError("Provide the complete Developer ID Application identity for the selected team.")
    identities = command("/usr/bin/security", "find-identity", "-v", "-p", "codesigning", capture=True)
    if f'"{identity}"'.encode() not in identities:
        raise ValueError("No valid matching Developer ID Application identity in this Keychain.")


def verify_versions(root=ROOT):
    package = json.loads((root / "package.json").read_text())
    npm_lock = json.loads((root / "package-lock.json").read_text())
    tauri = json.loads((root / "src-tauri/tauri.conf.json").read_text())
    rust = tomllib.loads((root / "src-tauri/Cargo.toml").read_text())["package"]
    cargo_lock = tomllib.loads((root / "src-tauri/Cargo.lock").read_text())
    cargo_versions = [item.get("version") for item in cargo_lock["package"]
                      if item["name"] == rust["name"] and "source" not in item]
    versions = {
        "package.json": package.get("version"),
        "package-lock.json": npm_lock.get("version"),
        "package-lock.json root": npm_lock.get("packages", {}).get("", {}).get("version"),
        "Cargo.toml": rust.get("version"),
        "Cargo.lock": cargo_versions[0] if len(cargo_versions) == 1 else None,
    }
    expected = tauri.get("version")
    if not isinstance(expected, str) or not expected:
        raise ValueError("Missing application version in tauri.conf.json.")
    mismatched = [filename for filename, version in versions.items() if version != expected]
    if mismatched:
        raise ValueError("Application version differs from tauri.conf.json in: " + ", ".join(mismatched))


def build(identity=None, team=None):
    if identity is not None:
        signing_identity(identity, team)
    env = {key: value for key, value in os.environ.items() if key not in APPLE_BUILD_AUTH}
    env["APPLE_SIGNING_IDENTITY"] = identity or "-"
    command("npm", "run", "tauri", "build", "--", "--target",
            "aarch64-apple-darwin", "--bundles", "app", env=env)


def verify_signature(path, team=None, deep=False):
    args = ["/usr/bin/codesign", "--verify", "--strict"]
    if deep:
        args.append("--deep")
    if team:
        args.extend(["-R", "=" + team_requirement(team)])
    command(*args, path)


def verify_deployment_target(path):
    load_info = command("/usr/bin/xcrun", "vtool", "-show-build", path, capture=True)
    platforms = re.findall(rb"^\s*platform[ \t]+(\S+)$", load_info, re.MULTILINE)
    minimums = re.findall(rb"^\s*minos[ \t]+(\d+\.\d+(?:\.\d+)?)$", load_info, re.MULTILINE)
    if platforms != [b"MACOS"] or len(minimums) != 1:
        raise ValueError(f"Could not verify one macOS deployment target for {path.name}.")
    target = tuple(int(part) for part in minimums[0].split(b"."))
    declared = tuple(int(part) for part in MIN_MACOS.split(".")) + (0,)
    if target > declared:
        raise ValueError(f"{path.name} requires macOS {minimums[0].decode()}, newer than {MIN_MACOS}.")


def inspect_executable(path, entitlements, team):
    verify_signature(path, team)
    cpu = command("/usr/bin/lipo", "-archs", path, capture=True).strip()
    if cpu != b"arm64":
        raise ValueError(f"Unexpected architecture for {path.name}.")
    verify_deployment_target(path)
    signature = subprocess.run(["/usr/bin/codesign", "-dv", "--verbose=4", path],
                               check=True, capture_output=True, text=True).stderr
    if not re.search(r"flags=0x[\da-f]+\([^\n)]*\bruntime\b", signature, re.IGNORECASE):
        raise ValueError(f"Hardened Runtime is missing from {path.name}.")
    if team and not re.search(r"^Timestamp=.+", signature, re.MULTILINE):
        raise ValueError(f"Secure signing timestamp is missing from {path.name}.")
    actual = command("/usr/bin/codesign", "-d", "--xml", "--entitlements", "-", path, capture=True)
    if plistlib.loads(actual) != entitlements:
        raise ValueError(f"Unexpected entitlements for {path.name}.")


def embedded_helper(main, build_dir):
    contents = main.read_bytes()
    for helper in sorted(build_dir.resolve(strict=True).rglob("out/continuum-vz")):
        if helper.is_file() and not helper.is_symlink():
            payload = helper.read_bytes()
            if payload and payload in contents:
                return helper
    raise ValueError("The supplied Cargo build directory has no byte-for-byte embedded VM helper.")


def inspect_app(app, build_dir, team=None):
    with (app / "Contents/Info.plist").open("rb") as file:
        info = plistlib.load(file)
    if (info.get("CFBundleIdentifier") != IDENTIFIER
            or info.get("CFBundleShortVersionString") != VERSION
            or info.get("LSMinimumSystemVersion") != MIN_MACOS
            or not info.get("NSMicrophoneUsageDescription")):
        raise ValueError("Expected the matching production identifier, version, OS minimum and microphone purpose.")
    verify_signature(app, team, deep=True)
    macos = app / "Contents/MacOS"
    main = macos / "continuum"
    audio = {"com.apple.security.device.audio-input": True}
    inspect_executable(main, audio, team)
    inspect_executable(macos / "continuum-audio", audio, team)
    inspect_executable(embedded_helper(main, build_dir), {"com.apple.security.virtualization": True}, team)


def verify_image(dmg, build_dir, team=None):
    command("/usr/bin/hdiutil", "verify", dmg)
    with tempfile.TemporaryDirectory(prefix="continuum-release-mount-") as mount:
        mountpoint = Path(mount) / "image"
        mountpoint.mkdir()
        command("/usr/bin/hdiutil", "attach", "-readonly", "-nobrowse", "-mountpoint", mountpoint, dmg)
        try:
            verify_image_layout(mountpoint)
            inspect_app(mountpoint / "Continuum.app", build_dir, team)
        finally:
            command("/usr/bin/hdiutil", "detach", mountpoint)


def verify_image_layout(mountpoint):
    if {entry.name for entry in mountpoint.iterdir()} != {"Applications", "Continuum.app"}:
        raise ValueError("Expected only Continuum.app and an Applications link in the DMG.")
    app = mountpoint / "Continuum.app"
    if app.is_symlink() or not app.is_dir():
        raise ValueError("Expected a real Continuum.app directory in the DMG.")
    link = mountpoint / "Applications"
    if not link.is_symlink() or link.readlink() != Path("/Applications"):
        raise ValueError("Expected an Applications link in the DMG.")


def sha256(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def write_checksum(path, destination):
    with destination.open("x") as file:
        file.write(f"{sha256(path)}  {path.name}\n")


def stage(args):
    if args.identity:
        signing_identity(args.identity, args.team)
    inspect_app(args.app, args.build_dir, args.team)
    output = args.output.parent.resolve(strict=True) / args.output.name
    if output.is_relative_to(ROOT):
        raise ValueError("Select a new output directory outside the repository.")
    output.mkdir(mode=0o700)
    suffix = "review-before-notarization" if args.team else "local-validation"
    dmg = output / f"Continuum-{VERSION}-AppleSilicon-{suffix}.dmg"
    with tempfile.TemporaryDirectory(prefix="continuum-release-stage-") as folder:
        source = Path(folder)
        command("/usr/bin/ditto", args.app, source / "Continuum.app")
        (source / "Applications").symlink_to("/Applications")
        command("/usr/bin/hdiutil", "create", "-format", "UDZO", "-volname",
                f"Continuum {VERSION} {suffix}", "-srcfolder", source, dmg)
    if args.identity:
        command("/usr/bin/codesign", "--sign", args.identity, "--identifier",
                f"{IDENTIFIER}.dmg", "--timestamp", dmg)
        verify_signature(dmg, args.team)
    verify_image(dmg, args.build_dir, args.team)
    write_checksum(dmg, output / "SHA256SUMS.txt")
    print(dmg)


def require_digest(dmg, expected, message):
    if not re.fullmatch(r"[a-f0-9]{64}", expected) or sha256(dmg) != expected:
        raise ValueError(message)


def verify_stapled(dmg, team):
    verify_signature(dmg, team)
    command("/usr/bin/xcrun", "stapler", "validate", dmg)
    command("/usr/sbin/spctl", "--assess", "--type", "open", "--context",
            "context:primary-signature", "-vv", dmg)


def verify_delivery(dmg, build_dir, team, expected):
    message = "The image does not match the reviewed final DMG SHA-256."
    require_digest(dmg, expected, message)
    verify_stapled(dmg, team)
    verify_image(dmg, build_dir, team)
    require_digest(dmg, expected, message)
    print(f"Delivery checks passed for {dmg.name}\nSHA-256: {expected}")


def notarize(args):
    verify_signature(args.dmg, args.team)
    verify_image(args.dmg, args.build_dir, args.team)
    require_digest(args.dmg, args.confirm_upload_sha256, "Upload requires the exact reviewed DMG SHA-256.")
    result = json.loads(command(
        "/usr/bin/xcrun", "notarytool", "submit", args.dmg, "--keychain-profile",
        args.keychain_profile, "--wait", "--output-format", "json", capture=True,
    ))
    print(f"Apple submission {result.get('id')}: {result.get('status')}")
    if result.get("status") != "Accepted":
        raise ValueError("Apple did not accept the submission. Review the submission log.")
    command("/usr/bin/xcrun", "stapler", "staple", args.dmg)
    verify_stapled(args.dmg, args.team)
    write_checksum(args.dmg, args.dmg.with_suffix(".notarized.sha256"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="mode", required=True)
    builder = commands.add_parser("build")
    stager = commands.add_parser("stage")
    for action in (builder, stager):
        action.add_argument("--identity")
        action.add_argument("--team")
    stager.add_argument("app", type=Path)
    stager.add_argument("output", type=Path)
    notary = commands.add_parser("notarize")
    notary.add_argument("dmg", type=Path)
    notary.add_argument("--team", required=True)
    notary.add_argument("--keychain-profile", required=True)
    notary.add_argument("--confirm-upload-sha256", required=True)
    verifier = commands.add_parser("verify-delivery", help="Verify a signed and stapled DMG without submitting it.")
    verifier.add_argument("dmg", type=Path)
    verifier.add_argument("--team", required=True)
    verifier.add_argument("--expected-sha256", required=True)
    for action in (stager, notary, verifier):
        action.add_argument("--build-dir", type=Path, required=True)
    args = parser.parse_args()
    if args.mode in ("build", "stage") and bool(args.identity) != bool(args.team):
        parser.error("--identity and --team must be provided together.")
    try:
        verify_versions()
        if args.mode == "build":
            build(args.identity, args.team)
        elif args.mode == "stage":
            args.app = args.app.resolve(strict=True)
            stage(args)
        elif args.mode == "notarize":
            args.dmg = args.dmg.resolve(strict=True)
            notarize(args)
        else:
            verify_delivery(args.dmg.resolve(strict=True), args.build_dir, args.team, args.expected_sha256)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        if isinstance(error, subprocess.CalledProcessError):
            parser.exit(1, f"{Path(error.cmd[0]).name} failed with code {error.returncode}.\n")
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
