import importlib.util
from pathlib import Path
import tempfile
import unittest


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


if __name__ == "__main__":
    unittest.main()
