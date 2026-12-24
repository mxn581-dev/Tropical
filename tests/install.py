"""Linux installer tests using a disposable bin directory and fake release."""
from pathlib import Path
import os
import subprocess
import tempfile

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    source = root / "target/release/tropical"
    source.parent.mkdir(parents=True)
    source.write_text("first")
    source.chmod(0o755)
    destination = root / "bin/tropical"
    env = dict(os.environ, TROPICAL_BIN_DIR=str(destination.parent),
               CARGO_TARGET_DIR=str(root / "target"))

    def install(*flags, ok=True):
        result = subprocess.run(["./install.sh", "--from-release", *flags],
                                env=env, capture_output=True, text=True, timeout=5)
        assert (result.returncode == 0) == ok, result

    install()
    install()
    source.write_text("second")
    install(ok=False)
    assert destination.read_text() == "first"
    install("--upgrade")
    assert destination.read_text() == "second"
    assert next(destination.parent.glob(".tropical-backup.*/tropical")).read_text() == "first"
    destination.unlink()
    destination.symlink_to(source)
    install("--upgrade", ok=False)
    assert destination.is_symlink()
    print("Installation, reinstall, refusal, backed-up upgrade and symlink checks passed")
