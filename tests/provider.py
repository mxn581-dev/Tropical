#!/usr/bin/env python3
"""Fixture. Install as codex, claude, agy or qwen on an isolated test PATH."""
import json, os, sys, time
from pathlib import Path

def send(**event):
    print(json.dumps(event), flush=True)

if "--version" in sys.argv:
    print("fixture 1.0")
    sys.exit()
if "app-server" in sys.argv:
    assert json.loads(input())["method"]=="initialize"
    send(id=1,result={})
    assert json.loads(input())["method"]=="initialized"
    assert json.loads(input())["method"]=="account/rateLimits/read"
    send(id=2,result={"rateLimits":{"primary":{"usedPercent":25,"windowDurationMins":300}}})
    sys.exit()
prompt = sys.stdin.read()
name = Path(sys.argv[0]).stem
mode = os.getenv("FAKE_" + name, "ok")
def pause():
    Path(os.environ["MARKER"]).write_text(str(os.getpid()))
    time.sleep(60)
if mode == "pause":
    pause()
if mode == "proposal":
    send(type="item.completed",item=dict(type="agent_message",text=json.dumps({"tropical_files":{"answer.py":"answer = 42\n"}})))
    send(type="turn.completed")
    sys.exit()
if mode == "hang":
    time.sleep(60)
if mode == "malformed":
    print("{oops")
    sys.exit()
if mode == "crash":
    os.kill(os.getpid(),9)
if mode == "permission":
    send(type="permission_request")
    sys.exit(1)
if mode == "partial":
    send(type="item.completed", item=dict(type="agent_message", text="partial"))
    sys.exit(1)
if mode in ("checkpoint","quota", "network", "rate", "edit", "interrupted"):
    if mode in ("checkpoint","edit", "interrupted"):
        send(type="item.started", item=dict(id="edit", type="file_change"))
        Path("answer.py").write_text("answer = 41\n")
        if mode in ("edit","checkpoint"):
            send(type="item.completed", item=dict(id="edit", type="file_change",changes=[{"path":"answer.py"}]))
    if mode == "checkpoint":
        pause()
    send(type="turn.failed", error={"code":{"network":"network_error","rate":"rate_limit_exceeded"}.get(mode,"usage_limit_reached")})
    sys.exit(1)
if mode == "finish":
    assert "answer = 41" in prompt and "answer = 41" in Path("answer.py").read_text()
    assert "make it 42" in prompt and "Quota" in prompt
    Path("answer.py").write_text("answer = 42\n")
if name == "codex":
    send(type="item.completed", item=dict(type="agent_message", text="hello"))
    send(type="turn.completed", usage=dict(input_tokens=4,output_tokens=1))
elif name == "agy":
    send(event="result",result={"status":"SUCCESS","response":"done"})
else:
    send(type="assistant",message=dict(content=[dict(type="text",text="done")]))
    send(type="result",subtype="success",result="done",is_error=False)
