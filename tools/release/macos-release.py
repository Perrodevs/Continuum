#!/usr/bin/env python3
"""Build or inspect Continuum locally. Apple submission is a separate action."""

import argparse
from contextlib import suppress
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import stat
import subprocess
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[2]
VERSION = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text())["version"]
IDENTIFIER = "dev.posho.continuum"
MIN_MACOS = "13.0"
SOURCE_COMMIT_KEY = "ContinuumSourceCommit"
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


def source_commit_sha(value):
    if not re.fullmatch(r"[a-f0-9]{40}", value):
        raise ValueError("Provide the full reviewed Git commit SHA.")
    return value


def verify_source_checkout(source_commit):
    actual = command("git", "rev-parse", "--verify", "HEAD", capture=True).decode().strip()
    if actual != source_commit_sha(source_commit):
        raise ValueError("The checkout does not match the reviewed Git commit.")
    status = command("git", "status", "--porcelain", "--untracked-files=all",
                     "--ignore-submodules=none", capture=True)
    if status:
        raise ValueError("Build the reviewed Git commit from a clean checkout.")


def build(identity=None, team=None, source_commit=None):
    if identity is not None:
        signing_identity(identity, team)
    env = {key: value for key, value in os.environ.items() if key not in APPLE_BUILD_AUTH}
    env["APPLE_SIGNING_IDENTITY"] = identity or "-"
    args = ["npm", "run", "tauri", "build", "--", "--target",
            "aarch64-apple-darwin", "--bundles", "app"]
    if source_commit is None:
        command(*args, env=env)
        return
    verify_source_checkout(source_commit)
    with tempfile.TemporaryDirectory(prefix="continuum-source-plist-") as folder:
        source_plist = Path(folder) / "Info.plist"
        with (ROOT / "src-tauri/Info.plist").open("rb") as file:
            info = plistlib.load(file)
        info[SOURCE_COMMIT_KEY] = source_commit
        with source_plist.open("wb") as file:
            plistlib.dump(info, file)
        config = {"bundle": {"macOS": {"infoPlist": str(source_plist)}}}
        command(*args, "--config", json.dumps(config), env=env)
    verify_source_checkout(source_commit)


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


def inspect_app(app, build_dir, team=None, source_commit=None):
    with (app / "Contents/Info.plist").open("rb") as file:
        info = plistlib.load(file)
    if (info.get("CFBundleIdentifier") != IDENTIFIER
            or info.get("CFBundleShortVersionString") != VERSION
            or info.get("LSMinimumSystemVersion") != MIN_MACOS
            or not info.get("NSMicrophoneUsageDescription")):
        raise ValueError("Expected the matching production identifier, version, OS minimum and microphone purpose.")
    if source_commit is not None and info.get(SOURCE_COMMIT_KEY) != source_commit_sha(source_commit):
        raise ValueError("The app does not match the reviewed source commit.")
    verify_signature(app, team, deep=True)
    macos = app / "Contents/MacOS"
    main = macos / "continuum"
    audio = {"com.apple.security.device.audio-input": True}
    inspect_executable(main, audio, team)
    inspect_executable(macos / "continuum-audio", audio, team)
    inspect_executable(embedded_helper(main, build_dir), {"com.apple.security.virtualization": True}, team)


def verify_image(dmg, build_dir, team=None, source_commit=None, installed_app=None):
    command("/usr/bin/hdiutil", "verify", dmg)
    with tempfile.TemporaryDirectory(prefix="continuum-release-mount-") as mount:
        mountpoint = Path(mount) / "image"
        mountpoint.mkdir()
        command("/usr/bin/hdiutil", "attach", "-readonly", "-nobrowse", "-mountpoint", mountpoint, dmg)
        try:
            verify_image_layout(mountpoint)
            mounted_app = mountpoint / "Continuum.app"
            inspect_app(mounted_app, build_dir, team, source_commit)
            if installed_app is not None:
                verify_app_copy(mounted_app, installed_app)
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


def verify_app_copy(mounted, installed):
    def compare(source, local):
        source_mode = source.lstat().st_mode
        local_mode = local.lstat().st_mode
        if stat.S_IFMT(source_mode) != stat.S_IFMT(local_mode):
            matches = False
        elif stat.S_ISDIR(source_mode):
            names = {entry.name for entry in source.iterdir()}
            unmatched = names ^ {entry.name for entry in local.iterdir()}
            if unmatched:
                entry = (local / min(unmatched)).relative_to(installed)
                raise ValueError(f"The installed bundle has a missing or extra entry at {entry}.")
            for name in sorted(names):
                compare(source / name, local / name)
            return
        elif stat.S_ISLNK(source_mode):
            matches = source.readlink() == local.readlink()
        elif stat.S_ISREG(source_mode):
            same_executable_bits = (source_mode & 0o111) == (local_mode & 0o111)
            matches = same_executable_bits and sha256(source) == sha256(local)
        else:
            matches = False
        if not matches:
            raise ValueError(f"The installed bundle differs from the DMG at {local.relative_to(installed)}.")

    compare(mounted, installed)


def write_checksum(path, destination):
    with destination.open("x") as file:
        file.write(f"{sha256(path)}  {path.name}\n")


def stage(args):
    if args.identity:
        signing_identity(args.identity, args.team)
    inspect_app(args.app, args.build_dir, args.team, args.source_commit)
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
    verify_image(dmg, args.build_dir, args.team, args.source_commit)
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


def verify_delivery(dmg, build_dir, team, expected, source_commit, installed_app=None):
    message = "The image does not match the reviewed final DMG SHA-256."
    require_digest(dmg, expected, message)
    verify_stapled(dmg, team)
    verify_image(dmg, build_dir, team, source_commit, installed_app)
    if installed_app is not None:
        verify_signature(installed_app, team, deep=True)
        command("/usr/sbin/spctl", "--assess", "--type", "execute", "-vv", installed_app)
    require_digest(dmg, expected, message)
    print(f"Delivery checks passed for {dmg.name}\nSHA-256: {expected}\nSource commit: {source_commit}")
    if installed_app is not None:
        print(f"Installed bundle matched the DMG and passed Gatekeeper assessment: {installed_app}")


def notarize(args):
    output = args.dmg.with_name(f"{args.dmg.stem}-notarized")
    if output.is_relative_to(ROOT):
        raise ValueError("Keep distribution artifacts outside the repository.")
    if output.exists() or output.is_symlink():
        raise ValueError("The notarized output directory already exists.")
    if not args.dmg.is_file():
        raise ValueError("Expected a signed DMG file.")

    expected = args.confirm_upload_sha256
    message = "Upload requires the exact reviewed DMG SHA-256."
    with tempfile.TemporaryDirectory(prefix=".continuum-notary-", dir=output.parent) as folder:
        staged = Path(folder) / args.dmg.name
        shutil.copyfile(args.dmg, staged)
        require_digest(staged, expected, message)
        verify_signature(staged, args.team)
        verify_image(staged, args.build_dir, args.team, args.source_commit)
        require_digest(staged, expected, message)
        output.mkdir(mode=0o700)
        try:
            result = json.loads(command(
                "/usr/bin/xcrun", "notarytool", "submit", staged, "--keychain-profile",
                args.keychain_profile, "--wait", "--output-format", "json", capture=True,
            ))
            print(f"Apple submission {result.get('id')}: {result.get('status')}", flush=True)
            if result.get("status") != "Accepted":
                raise ValueError("Apple did not accept the submission. Review the submission log.")
            require_digest(staged, expected, "The submitted copy changed before stapling.")
            command("/usr/bin/xcrun", "stapler", "staple", staged)
            verify_stapled(staged, args.team)
            verify_image(staged, args.build_dir, args.team, args.source_commit)

            final = output / f"{args.dmg.stem}.notarized.dmg"
            os.link(staged, final)
            write_checksum(final, final.with_suffix(".sha256"))
        except BaseException:
            with suppress(OSError):
                output.rmdir()
            raise
        print(final)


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
    verifier.add_argument("--installed-app", type=Path,
                          help="Also compare a copied app bundle and assess it under the local Gatekeeper policy.")
    for action in (builder, stager):
        action.add_argument("--source-commit", type=source_commit_sha,
                            help="Full reviewed Git commit. Required for Developer ID distribution.")
    for action in (notary, verifier):
        action.add_argument("--source-commit", type=source_commit_sha, required=True)
    for action in (stager, notary, verifier):
        action.add_argument("--build-dir", type=Path, required=True)
    args = parser.parse_args()
    if args.mode in ("build", "stage") and bool(args.identity) != bool(args.team):
        parser.error("--identity and --team must be provided together.")
    if args.team and not args.source_commit:
        parser.error("--source-commit is required for Developer ID distribution.")
    try:
        verify_versions()
        if args.mode == "build":
            build(args.identity, args.team, args.source_commit)
        elif args.mode == "stage":
            args.app = args.app.resolve(strict=True)
            stage(args)
        elif args.mode == "notarize":
            args.dmg = args.dmg.resolve(strict=True)
            notarize(args)
        else:
            if args.installed_app is not None:
                if args.installed_app.is_symlink() or not args.installed_app.is_dir():
                    raise ValueError("Select the installed Continuum.app directory itself.")
                args.installed_app = args.installed_app.resolve(strict=True)
            verify_delivery(args.dmg.resolve(strict=True), args.build_dir, args.team,
                            args.expected_sha256, args.source_commit, args.installed_app)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        if isinstance(error, subprocess.CalledProcessError):
            parser.exit(1, f"{Path(error.cmd[0]).name} failed with code {error.returncode}.\n")
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
