"""Capture installed or debug Tropical in a private tmux with a fixture provider."""
import datetime
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

EXE = Path(os.environ.get("TROPICAL_BIN", "target/debug/tropical")).resolve()
OUT = Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)


def check(home):
    repo = home / "island"
    repo.mkdir()
    tools = home / "bin"
    tools.mkdir()
    shutil.copy(Path(__file__).with_name("provider.py"), tools / "claude")
    (tools / "claude").chmod(0o755)
    env = dict(HOME=str(home), PATH=f"{tools}:/usr/bin:/bin", TMPDIR=str(home),
               LANG="C.UTF-8", FAKE_claude="tour")

    def run(*args):
        return subprocess.check_output(args, env=env, cwd=repo, text=True)

    def tmux(*args):
        return run("tmux", "-S", str(home / "socket"), "-f", "/dev/null", *args)

    def wait(needle, capture=None):
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            frame = tmux("capture-pane", "-p")
            if needle in frame:
                if capture:
                    assert "describe a task" in frame and "Ask · Manual" in frame
                    (OUT / (capture + ".ansi")).write_text(tmux("capture-pane", "-pe", "-N"))
                return frame
            time.sleep(.04)
        raise AssertionError((needle, frame))

    def send(command):
        tmux("send-keys", command, "Enter")

    def start():
        tmux("new-session", "-d", "-x", "80", "-y", "26", str(EXE))
        wait("claude · Native default")

    def stop():
        tmux("send-keys", "C-c")
        time.sleep(.2)

    run(EXE, "init")
    policy = Path(run(EXE, "config").splitlines()[0])
    baseline = policy.read_text().replace("enabled = false", "enabled = true", 1).replace(
        "confirmed = false", "confirmed = true", 1)
    policy.write_text(baseline)
    today = datetime.date.today()
    year = today.year + (today.month == 12)
    greetings = {
        "default": "Welcome. What shall we build?",
        "christmas": "Merry Christmas! Even Santa delegates.",
        "new-year": (f"Almost {year}. One last commit?" if today.month == 12
                     else "Happy New Year! New year, new commits."),
    }
    try:
        start()
        key = (today.month, today.day)
        auto = ("christmas" if (12,15) <= key <= (12,26) else
                "new-year" if key >= (12,27) or key <= (1,5) else "default")
        wait(greetings[auto])
        send("/season")
        wait("Seasonal Coco")
        tmux("send-keys", "Escape")
        for edition, greeting in greetings.items():
            send("/season " + edition)
            wait("Season saved · " + edition)
            tmux("send-keys", "Escape")
            wait("Ctrl-P  models")
            frame = wait(greeting, edition)
            assert "▜███▀███▛" in frame
            if edition == "new-year":
                assert str(year) in frame
            assert policy.read_text() == baseline.replace('season = "auto"', f'season = "{edition}"')
        saved = policy.read_text()
        send("/season preview")
        frame = wait("Season preview", "preview")
        assert all(word in frame for word in ["Default", "Christmas", "New Year"])
        assert policy.read_text() == saved
        tmux("send-keys", "Escape")
        wait(greetings["new-year"])
        stop()
        start()
        animated = wait(greetings["new-year"])
        time.sleep(1.25)
        assert wait(greetings["new-year"]) != animated
        tmux("send-keys", "draft")
        typing = wait("draft")
        time.sleep(1.25)
        assert wait("draft") == typing
        tmux("send-keys", "Escape")
        tmux("resize-window", "-x", "62", "-y", "19")
        wait("▜█▀█▛", "compact-new-year")
        send("/season christmas")
        wait("Season saved")
        tmux("send-keys", "Escape")
        wait(greetings["christmas"], "compact-christmas")
        tmux("resize-window", "-x", "90", "-y", "31")
        wait("▜███▀███▛")
        send("/season auto")
        wait("Season saved · auto")
        assert policy.read_text() == baseline
        send("/season invalid")
        wait("Use /season")
        assert policy.read_text() == baseline
        send("hello")
        turn = wait("Turn complete")
        assert "▜███▀███▛" not in turn
        send("/season christmas")
        assert "Merry Christmas" not in wait("Season saved")
        send("/season preview")
        assert "Hello!" in wait("Season preview")
        tmux("send-keys", "Escape")
        wait("Continue the conversation")
        stop()
        policy.write_text(policy.read_text().replace("reduced_motion = false", "reduced_motion = true"))
        start()
        still = wait(greetings["christmas"])
        time.sleep(1.25)
        after = wait(greetings["christmas"])
        assert after == still, (still, after)
        print("Season selection, gallery, restart, compact resize, conversation and reduced motion passed")
    finally:
        tmux("kill-server")


with tempfile.TemporaryDirectory() as directory:
    check(Path(directory))
