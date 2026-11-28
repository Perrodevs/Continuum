import importlib.util
import json
from pathlib import Path
import plistlib
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import call, patch


spec = importlib.util.spec_from_file_location(
    "macos_release", Path(__file__).with_name("macos-release.py")
)
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)


class ReleaseChecks(unittest.TestCase):
    def test_version_mismatch_blocks_packaging(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src-tauri").mkdir()
            files = {
                "package.json": '{"version":"1.0.0"}',
                "package-lock.json": '{"version":"1.0.0","packages":{"":{"version":"1.0.0"}}}',
                "src-tauri/tauri.conf.json": '{"version":"1.0.0"}',
                "src-tauri/Cargo.toml": '[package]\nname="continuum"\nversion="1.0.0"',
                "src-tauri/Cargo.lock": '[[package]]\nname="continuum"\nversion="1.0.0"',
            }
            for name, contents in files.items():
                (root / name).write_text(contents)
            release.verify_versions(root)
            (root / "package-lock.json").write_text(files["package-lock.json"].replace(
                '"":{"version":"1.0.0"}', '"":{"version":"0.9.5"}'
            ))
            with self.assertRaisesRegex(ValueError, r"package-lock.json root"):
                release.verify_versions(root)

    def test_image_rejects_extra_items_and_linked_app(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            app = root / "Continuum.app"
            app.mkdir()
            (root / "Applications").symlink_to("/Applications")
            release.verify_image_layout(root)
            extra = root / "extra.command"
            extra.touch()
            with self.assertRaisesRegex(ValueError, "Expected only"):
                release.verify_image_layout(root)
            extra.unlink()
            app.rmdir()
            app.symlink_to("/Applications/Continuum.app")
            with self.assertRaisesRegex(ValueError, "real Continuum.app"):
                release.verify_image_layout(root)

    def test_delivery_requires_exact_bytes_and_checks_ticket_without_an_upload(self):
        with tempfile.TemporaryDirectory() as directory:
            dmg = Path(directory) / "fixture.dmg"
            dmg.write_bytes(b"synthetic delivery")
            expected = release.sha256(dmg)
            build = Path(directory) / "build"
            commit = "a" * 40
            with patch.object(release, "verify_signature") as signature, \
                    patch.object(release, "command") as command, \
                    patch.object(release, "verify_image") as image, \
                    patch("builtins.print") as output:
                with self.assertRaisesRegex(ValueError, "final DMG SHA-256"):
                    release.verify_delivery(dmg, build, "TEAMID1234", "0" * 64, commit)
                signature.assert_not_called()
                command.assert_not_called()
                image.assert_not_called()
                release.verify_delivery(dmg, build, "TEAMID1234", expected, commit)
                signature.assert_called_once_with(dmg, "TEAMID1234")
                self.assertEqual(command.call_args_list, [
                    call("/usr/bin/xcrun", "stapler", "validate", dmg),
                    call("/usr/sbin/spctl", "--assess", "--type", "open", "--context",
                         "context:primary-signature", "-vv", dmg),
                ])
                image.assert_called_once_with(dmg, build, "TEAMID1234", commit, None)
                self.assertIn(expected, output.call_args.args[0])
            with patch.object(release, "verify_stapled"), patch.object(release, "verify_image",
                    side_effect=lambda *_: dmg.write_bytes(b"changed on disk")):
                with self.assertRaisesRegex(ValueError, "final DMG SHA-256"):
                    release.verify_delivery(dmg, build, "TEAMID1234", expected, commit)

    def test_installed_bundle_must_match_before_gatekeeper_assessment(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            dmg = root / "fixture.dmg"
            dmg.write_bytes(b"synthetic delivery")
            installed = root / "Continuum.app"
            build = root / "build"
            commit = "a" * 40
            expected = release.sha256(dmg)
            with patch.object(release, "verify_stapled"), \
                    patch.object(release, "verify_image") as image, \
                    patch.object(release, "verify_signature") as signature, \
                    patch.object(release, "command") as command, \
                    patch("builtins.print") as output:
                image.side_effect = ValueError("The installed bundle differs")
                with self.assertRaisesRegex(ValueError, "differs"):
                    release.verify_delivery(dmg, build, "TEAMID1234", expected, commit, installed)
                signature.assert_not_called()
                command.assert_not_called()
                output.assert_not_called()

                image.reset_mock(side_effect=True)
                release.verify_delivery(dmg, build, "TEAMID1234", expected, commit, installed)
                image.assert_called_once_with(dmg, build, "TEAMID1234", commit, installed)
                signature.assert_called_once_with(installed, "TEAMID1234", deep=True)
                command.assert_called_once_with("/usr/sbin/spctl", "--assess", "--type", "execute",
                                                "-vv", installed)

    def test_installed_bundle_comparison_checks_bytes_links_and_executable_bits(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            mounted = root / "mounted" / "Continuum.app"
            installed = root / "installed" / "Continuum.app"
            for bundle in (mounted, installed):
                bundle.mkdir(parents=True)
                binary = bundle / "continuum"
                binary.write_bytes(b"approved")
                binary.chmod(0o755)
                (bundle / "link").symlink_to("continuum")

            release.verify_app_copy(mounted, installed)
            binary = installed / "continuum"
            binary.write_bytes(b"modified")
            with self.assertRaisesRegex(ValueError, "differs from the DMG at continuum"):
                release.verify_app_copy(mounted, installed)
            binary.write_bytes(b"approved")
            binary.chmod(0o644)
            with self.assertRaisesRegex(ValueError, "differs from the DMG at continuum"):
                release.verify_app_copy(mounted, installed)
            binary.chmod(0o755)
            link = installed / "link"
            link.unlink()
            link.symlink_to(mounted / "continuum")
            with self.assertRaisesRegex(ValueError, "differs from the DMG at link"):
                release.verify_app_copy(mounted, installed)
            link.unlink()
            link.symlink_to("continuum")
            extra = installed / "extra"
            extra.touch()
            with self.assertRaisesRegex(ValueError, "missing or extra entry at extra"):
                release.verify_app_copy(mounted, installed)

    def notarization_fixture(self, root):
        dmg = root / "reviewed.dmg"
        dmg.write_bytes(b"reviewed fixture bytes")
        return SimpleNamespace(
            dmg=dmg, build_dir=root / "build", team="TEAMID1234",
            source_commit="a" * 40, keychain_profile="test-profile",
            confirm_upload_sha256=release.sha256(dmg),
        )

    def test_notarization_uses_a_private_copy_when_the_source_path_changes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            args = self.notarization_fixture(root)
            reviewed = args.dmg.read_bytes()
            received = []

            def simulate_apple(_binary, tool, action, submitted, *_, **__):
                self.assertNotEqual(submitted, args.dmg)
                self.assertEqual(submitted.parent.stat().st_mode & 0o777, 0o700)
                self.assertEqual(submitted.read_bytes(), reviewed)
                received.append((tool, action, submitted))
                if tool == "notarytool":
                    with self.assertRaisesRegex(ValueError, "output directory already exists"):
                        release.notarize(args)
                    args.dmg.write_bytes(b"another file at the original path")
                    return b'{"id":"fixture-id","status":"Accepted"}'
                submitted.write_bytes(reviewed + b" synthetic ticket")

            with patch.object(release, "verify_signature") as signature, \
                    patch.object(release, "verify_image") as image, \
                    patch.object(release, "verify_stapled") as stapled, \
                    patch.object(release, "command", side_effect=simulate_apple), \
                    patch("builtins.print"):
                release.notarize(args)

            submitted = received[0][2]
            self.assertEqual(received, [
                ("notarytool", "submit", submitted),
                ("stapler", "staple", submitted),
            ])
            signature.assert_called_once_with(submitted, args.team)
            stapled.assert_called_once_with(submitted, args.team)
            self.assertEqual(image.call_args_list, [
                call(submitted, args.build_dir, args.team, args.source_commit),
                call(submitted, args.build_dir, args.team, args.source_commit),
            ])
            self.assertEqual(args.dmg.read_bytes(), b"another file at the original path")
            final = root / "reviewed-notarized" / "reviewed.notarized.dmg"
            self.assertEqual(final.read_bytes(), reviewed + b" synthetic ticket")
            self.assertEqual(final.with_suffix(".sha256").read_text(),
                             f"{release.sha256(final)}  {final.name}\n")
            self.assertFalse(submitted.parent.exists())

    def test_notarization_rejects_unreviewed_bytes_and_existing_output_before_upload(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            args = self.notarization_fixture(root)
            args.dmg.write_bytes(b"changed before snapshot")
            with patch.object(release, "command") as command:
                with self.assertRaisesRegex(ValueError, "exact reviewed DMG"):
                    release.notarize(args)
                self.assertEqual(list(root.iterdir()), [args.dmg])
                (root / "reviewed-notarized").symlink_to(root / "absent")
                with self.assertRaisesRegex(ValueError, "output directory already exists"):
                    release.notarize(args)
                command.assert_not_called()

    def test_notarization_stops_before_stapling_if_the_snapshot_changes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            args = self.notarization_fixture(root)
            reviewed = args.dmg.read_bytes()

            def simulate_changed_snapshot(_binary, _tool, _action, submitted, *_, **__):
                submitted.write_bytes(b"changed while submitting")
                return b'{"id":"fixture-id","status":"Accepted"}'

            with patch.object(release, "verify_signature"), patch.object(release, "verify_image"), \
                    patch.object(release, "command", side_effect=simulate_changed_snapshot) as command, \
                    patch("builtins.print"):
                with self.assertRaisesRegex(ValueError, "submitted copy changed before stapling"):
                    release.notarize(args)
                command.assert_called_once()
            self.assertEqual(args.dmg.read_bytes(), reviewed)
            self.assertEqual(list(root.iterdir()), [args.dmg])

    def test_reviewed_commit_requires_matching_clean_checkout(self):
        commit = "a" * 40
        with patch.object(release, "command", side_effect=[commit.encode(), b""]):
            release.verify_source_checkout(commit)
        with patch.object(release, "command", return_value=("b" * 40).encode()):
            with self.assertRaisesRegex(ValueError, "checkout does not match"):
                release.verify_source_checkout(commit)
        with patch.object(release, "command", side_effect=[commit.encode(), b"?? extra\n"]):
            with self.assertRaisesRegex(ValueError, "clean checkout"):
                release.verify_source_checkout(commit)

    def test_build_seals_source_commit_without_rewriting_project_plist(self):
        commit = "a" * 40
        original = (release.ROOT / "src-tauri/Info.plist").read_bytes()

        def inspect_config(*args, **_):
            self.assertEqual(args[-2], "--config")
            override = Path(json.loads(args[-1])["bundle"]["macOS"]["infoPlist"])
            expected = {**plistlib.loads(original), release.SOURCE_COMMIT_KEY: commit}
            self.assertEqual(plistlib.loads(override.read_bytes()), expected)

        with patch.object(release, "verify_source_checkout") as checkout, \
                patch.object(release, "command", side_effect=inspect_config) as command:
            release.build(source_commit=commit)
            self.assertEqual(checkout.call_args_list, [call(commit), call(commit)])
            command.assert_called_once()
        self.assertEqual((release.ROOT / "src-tauri/Info.plist").read_bytes(), original)

    def test_staged_app_rejects_missing_or_different_source_commit(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            app = root / "Continuum.app"
            contents = app / "Contents"
            contents.mkdir(parents=True)
            info = {
                "CFBundleIdentifier": release.IDENTIFIER,
                "CFBundleShortVersionString": release.VERSION,
                "LSMinimumSystemVersion": release.MIN_MACOS,
                "NSMicrophoneUsageDescription": "Test purpose",
            }
            file = contents / "Info.plist"
            with patch.object(release, "verify_signature") as signature:
                for identity in (None, "b" * 40):
                    if identity is not None:
                        info[release.SOURCE_COMMIT_KEY] = identity
                    file.write_bytes(plistlib.dumps(info))
                    with self.assertRaisesRegex(ValueError, "reviewed source commit"):
                        release.inspect_app(app, root, source_commit="a" * 40)
                signature.assert_not_called()

    def test_codesign_team_requirement_is_passed_as_inline_source(self):
        with patch.object(release, "command") as command:
            release.verify_signature(Path("app"), "TEAMID1234", deep=True)
            command.assert_called_once_with(
                "/usr/bin/codesign", "--verify", "--strict", "--deep", "-R",
                "=" + release.team_requirement("TEAMID1234"), Path("app"),
            )

    def test_macho_target_cannot_exceed_the_declared_macos_floor(self):
        binary = Path("continuum-audio")
        cases = [
            (b" platform MACOS\n    minos 13.0\n      sdk 27.2\n", None),
            (b" platform MACOS\n    minos 12.0\n", None),
            (b" platform MACOS\n    minos 13.0.1\n", "newer than 13.0"),
            (b" platform IOS\n    minos 13.0\n", "macOS deployment target"),
            (b" platform MACOS\n      sdk 27.2\n", "macOS deployment target"),
        ]
        for load_info, diagnostic in cases:
            with self.subTest(load_info=load_info), patch.object(release, "command", return_value=load_info):
                if diagnostic is None:
                    release.verify_deployment_target(binary)
                else:
                    with self.assertRaisesRegex(ValueError, diagnostic):
                        release.verify_deployment_target(binary)


if __name__ == "__main__":
    unittest.main()
