"""Drive an installed Tropical in private tmux PTYs. Only fixture CLIs on PATH."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

EXE = Path(os.environ.get("TROPICAL_BIN","target/debug/tropical")).resolve()
OUT = Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)


def tour(root, width, height):
    project = root / "island"
    project.mkdir()
    binary = root / "bin"
    binary.mkdir()
    for tool in ["claude", "codex", "agy", "qwen"]:
        path = binary / tool
        shutil.copy(Path(__file__).with_name("provider.py"), path)
        path.chmod(0o755)
    env = dict(HOME=str(root), PATH=f"{binary}:/usr/bin:/bin", TMPDIR=str(root),
               LANG="C.UTF-8", FAKE_claude="tour", FAKE_codex="tour", AGY_TIER="Individual tier")

    def tmux(*args, check=True):
        return subprocess.run(["tmux","-S",str(root/"socket"),"-f","/dev/null",*args],
                              cwd=project,env=env,check=check,capture_output=True,text=True).stdout

    def send(*keys):
        tmux("send-keys",*keys)

    def wait(needle, shot=None):
        deadline=time.monotonic()+6
        while time.monotonic()<deadline:
            frame=tmux("capture-pane","-p")
            if needle in frame:
                assert all(msg not in frame.lower() for msg in
                           ("no active session","session not found","no eligible provider","private"))
                if shot:
                    (OUT/f"{width}x{height}-{shot}.ansi").write_text(tmux("capture-pane","-pe","-N"))
                return frame
            time.sleep(.02)
        raise AssertionError((needle,frame))

    def start():
        tmux("new-session","-d","-x",str(width),"-y",str(height),str(EXE))

    start()
    try:
        wait("Connect a provider","setup")
        send("Escape")
        wait("Choose provider")
        for cmd in ("/status","/resume","/switch","/history"):
            send(cmd,"Enter")
            time.sleep(.08)
        send("hello","Enter")
        wait("Connect a provider")
        assert not list(root.glob(".tropical/*/config.toml"))
        send("cld","Enter")
        wait("Project permission","permission")
        send("y")
        assert "hello" in wait("claude selected")
        send("Escape")
        wait("describe a task","welcome")
        send("/effort","Enter")
        wait("Reasoning effort","effort-picker")
        send("high","Enter")
        wait("High effort · model dependent")
        send("/permissions","Enter")
        wait("Isolated commands","profiles")
        send("Escape")
        wait("describe a task")
        send("/plan","Enter")
        wait("Plan · Shift-Tab","plan")
        send("BTab")
        wait("Ask · Shift-Tab")
        send("BTab")
        wait("Trust ")
        send("y")
        wait("Auto-edit enabled","auto-edit")
        send("BTab")
        wait("Auto · Shift-Tab","auto")
        send("/permissions full","Enter")
        wait("Full access for this conversation","confirm-full")
        send("y")
        wait("Full access enabled","full")
        send("BTab")
        wait("Plan · Shift-Tab")
        send("/permissions reset","Enter")
        wait("Ask · Shift-Tab")
        send("hello","Enter")
        wait("Hello! What","streaming")
        wait("Turn complete")
        send("C-p")
        wait("Provider and model")
        send("F5")
        wait("75% left","picker")
        send("cdx","Enter")
        assert "handoffs" in wait("Project permission")
        send("y")
        wait("codex selected")
        send("Show me a Python clamp function.","Enter")
        wait("Running tool")
        send("C-t")
        wait("Started","tools")
        wait("clamp(12")
        send("C-t")
        assert "High effort" in wait("Turn complete","conversation")
        send("/effort medium","Enter")
        wait("Medium effort · model dependent","effort-conversation")
        send("/")
        wait("/sessions","commands")
        send("Escape")
        send("Try a different example.","Enter")
        wait("Outage","recovery")
        send("/route auto","Enter")
        wait("Auto routing")
        send("C-p")
        wait("Provider and model")
        send("codex","Enter")
        wait("codex selected")
        send("Continue with test cases.","Enter")
        wait("Switching","failover")
        wait("Turn complete","continued")
        state=json.loads(subprocess.check_output([EXE,"export"],cwd=project,env=env))["state"]
        assert state["effort"]=="medium"
        assert state["runs"]==["claude","codex","codex","codex","claude"] and state["status"]=="complete"
        for msg in ("Review the argument parser","Explain the cache policy"):
            send("/new","Enter")
            assert "Default effort" in wait("Recent")
            send(msg,"Enter")
            wait("Turn complete")
        send("/new","Enter")
        recent = wait("Recent","recent")
        assert "hello" in recent and "Explain the cache policy" in recent and "Review the argument parser" in recent
        send("C-c")
        time.sleep(.15)
        start()
        wait("describe a task")
        send("C-p")
        assert "Limit" in wait("Provider and model")
        send("Escape")
        send("/switch " + state["id"], "Enter")
        assert "Medium effort" in wait("Session loaded")
        send("/effort reset", "Enter")
        wait("Default effort · model dependent")
        send("C-c")
        if width==100:
            time.sleep(.2)
            project=root/"papaya"
            project.mkdir()
            (project/"answer.py").write_text("answer = 40\n")
            subprocess.run(["git","init","-q"],cwd=project,env=env,check=True)
            subprocess.run([EXE,"init"],env=env,cwd=project,check=True,capture_output=True)
            policy=Path(subprocess.check_output([EXE,"config"],env=env,cwd=project,text=True).splitlines()[0])
            policy.write_text(policy.read_text().replace('files = []','files = ["answer.py"]').replace("enabled = false","enabled = true",1).replace("confirmed = false","confirmed = true",1))
            env.update(FAKE_claude="preview")
            start()
            wait("describe a task")
            send("Set the answer to 42.","Enter")
            wait("/approve to review")
            send("/approve","Enter")
            wait("Allow once","review")
            send("5")
            wait("Reject with instructions · Enter")
            send("Keep the original.","Enter")
            wait("Request rejected")
            send("Now make the change.","Enter")
            wait("/approve to review")
            send("/approve","Enter")
            wait("Allow once")
            send("1")
            wait("Operation approved")
            assert (project/"answer.py").read_text()=="answer = 42\n"
            send("/undo","Enter")
            wait("Restored 1 Tropical")
            assert (project/"answer.py").read_text()=="answer = 40\n"
            send("C-c")
        if width==80:
            # A new all-disabled project with a non-first manual choice.
            time.sleep(.15)
            project=root/"another"
            project.mkdir()
            env.update(FAKE_codex="ok",ANTHROPIC_API_KEY="fixture-override")
            start()
            assert "override" in wait("Connect a provider")
            send("cld","Enter")
            wait("override")
            send("Escape","C-p")
            wait("Provider and model")
            send("codex","Enter")
            wait("manual default")
            send("Escape")
            wait("Choose provider")
            assert len(list(root.glob(".tropical/*/config.toml")))==1
            send("C-p")
            wait("Provider and model")
            send("cdx","Enter")
            wait("manual default")
            send("y")
            wait("codex selected")
            send("C-c")
            time.sleep(.15)
            start()
            wait("codex · Native default")
            send("hello","Enter")
            wait("Turn complete")
            send("C-c")
            state=json.loads(subprocess.check_output([EXE,"export"],cwd=project,env=env))["state"]
            assert state["runs"]==["codex"]
            assert len(subprocess.check_output([EXE,"sessions"],cwd=project,env=env).splitlines())==1
        print(f"{width}x{height} passed")
    finally:
        tmux("kill-server",check=False)


for dimensions in [(80,24),(100,30),(120,40),(160,50)]:
    with tempfile.TemporaryDirectory() as directory:
        tour(Path(directory),*dimensions)
