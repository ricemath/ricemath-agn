"""Capture plain-call pins from the pre-fix library; run once before behavior edits."""
import os
import shutil
import subprocess

subprocess.run(
    [shutil.which("nice") or "/usr/bin/nice", "-n", "10", "cargo", "test", "--offline", "--locked", "-j", "2",
     "--test", "plain_api", "the_plain_calls_and_their_bits_are_unchanged"],
    env={**os.environ, "WRITE_PINS": "1"}, check=True,
)
