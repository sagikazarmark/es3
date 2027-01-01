"""Verify one mkReleaseArtifacts output on an x86_64 Linux runner (Python 3.11+)."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib


def verify(directory, binary, target, version):
    if "-windows-" in target:
        binary += ".exe"
    name = f"{binary}_{version}_{target}.tar.gz"
    archive = directory / name
    checksum = directory / f"{name}.sha256"
    if set(directory.iterdir()) != {archive, checksum}:
        sys.exit(f"Expected only {name} and its checksum in {directory}")
    with archive.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    if checksum.read_bytes() != f"{digest}  {name}\n".encode():
        sys.exit(f"Checksum mismatch: {name}")

    with tarfile.open(archive, "r:gz") as bundle:
        expected = [binary, "README.md", "LICENSE-APACHE", "LICENSE-MIT"]
        if sorted(bundle.getnames()) != sorted(expected):
            sys.exit(f"Unexpected members in {name}: {bundle.getnames()}")
        if any(not entry.isfile() or not entry.size for entry in bundle):
            sys.exit(f"Empty or non-regular file in {name}")
        if not bundle.getmember(binary).mode & 0o111:
            sys.exit(f"Missing executable mode: {binary}")

        if target in {"x86_64-unknown-linux-gnu", "x86_64-unknown-linux-musl"}:
            with tempfile.TemporaryDirectory() as tmp:
                exe = Path(tmp) / binary
                with bundle.extractfile(binary) as src, exe.open("wb") as dst:
                    shutil.copyfileobj(src, dst)
                exe.chmod(0o700)
                output = subprocess.check_output([exe, "--version"], text=True, timeout=30)
                if version not in output.partition("\n")[0].split():
                    sys.exit(f"Expected {version}, got {output!r}")
    print(f"Verified {digest}  {name}")


if __name__ == "__main__":
    # Each job builds a distinct Nix attribute. Check the count once to catch
    # a new Nix target omitted from the Actions matrix.
    if os.environ["TARGET"] == "x86_64-unknown-linux-gnu":
        attr = "outputs.release.targets"
        targets = json.loads(subprocess.check_output(["devenv", "eval", attr]))[attr]
        if len(targets) != int(os.environ["TARGET_COUNT"]):
            sys.exit(f"Check the release matrix against {sorted(targets)}")
    workspace = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]
    verify(Path(os.environ["ARCHIVES"]), sys.argv[1], os.environ["TARGET"], workspace["package"]["version"])
