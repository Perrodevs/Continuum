from pathlib import Path
import unittest


class ReleaseSmoke(unittest.TestCase):
    def test_reviewed_marker_bytes(self):
        self.assertEqual(
            Path("release-smoke.txt").read_bytes(),
            b"Continuum release validation\n",
        )
