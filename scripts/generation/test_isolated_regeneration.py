# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""The release runner must not regenerate in a working checkout."""

from pathlib import Path
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().with_name("regenerate-isolated.sh")


class IsolatedRegenerationTests(unittest.TestCase):
    def test_rejects_untrusted_generation_roots_before_running_tools(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            tools = root / "tools"
            tools.mkdir()
            stage = root / "stage"
            stage.mkdir()
            environment = dict(HOME=str(stage), TMPDIR=str(stage), REALLYME_PROVENANCE_ISOLATED="1")
            for arguments, changes in [
                ([], {}),
                (["../tools"], {}),
                ([stage], {}),
                ([tools], dict(HOME=str(root))),
                ([tools], dict(TMPDIR=str(root))),
                ([tools], dict(REALLYME_PROVENANCE_ISOLATED="0")),
            ]:
                with self.subTest(arguments=arguments, changes=changes):
                    result = subprocess.run(
                        ["/bin/bash", SCRIPT, *arguments], cwd=stage, env=environment | changes,
                        capture_output=True, check=False,
                    )
                    self.assertEqual(result.returncode, 2)
                    self.assertEqual(list(stage.iterdir()), [])

            # Even a correctly scoped job must fail closed on incomplete tools.
            result = subprocess.run(
                ["/bin/bash", SCRIPT, tools], cwd=stage, env=environment,
                capture_output=True, check=False,
            )
            self.assertEqual(result.returncode, 1)
            self.assertIn(b"missing approved generation tool", result.stderr)
            self.assertEqual(list(stage.iterdir()), [])
