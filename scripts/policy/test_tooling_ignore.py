# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]


class ToolingIgnoreTests(unittest.TestCase):
    def test_readiness_checkout_stays_out_of_publication_inventory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "--quiet", "--initial-branch=main", directory],
                           check=True)
            (root / ".gitignore").write_bytes((ROOT / ".gitignore").read_bytes())
            checkout = root / ".release-readiness"
            checkout.mkdir()
            subprocess.run(["git", "init", "--quiet", "--initial-branch=main", str(checkout)],
                           check=True)
            (checkout / "README.md").write_text("External tool documentation\n")
            (root / "README.md").write_text("Project documentation\n")
            paths = subprocess.check_output(
                ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
                cwd=root,
            ).decode().split("\0")
            self.assertIn("README.md", paths)
            self.assertFalse(any(path.startswith(".release-readiness") for path in paths))


if __name__ == "__main__":
    unittest.main()
