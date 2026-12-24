#!/usr/bin/env python3
"""Fixture. Install as codex, claude, agy or qwen on an isolated test PATH."""
import json, os, sys, time
from pathlib import Path

def send(**event):
    print(json.dumps(event), flush=True)

if sys.argv[1:]==["login","status"]:
    print("Logged in using "+os.getenv("LOGIN","ChatGPT"),file=sys.stderr)
    sys.exit()
if "auth" in sys.argv:
    send(loggedIn=True,authMethod="claude.ai",subscriptionType="pro",apiProvider="firstParty")
    sys.exit()
if "--version" in sys.argv:
    print("fixture 1.0")
    sys.exit()
if sys.argv[1:]==["login","--status"]:
    sys.exit(int(os.getenv("AGY_LOGGED_OUT","0")))
if sys.argv[1:]==["usage","--json"]:
    send(command={"data":{"description":os.getenv("AGY_TIER","Google AI Pro tier"),"groups":[{"name":"Example models","buckets":[
        {"remaining_fraction":0.75,"window":"5h","reset_time":"2099-01-01T00:00:00Z"},
        {"remaining_fraction":0.5,"window":"weekly"}]}]}})
    sys.exit()
if "app-server" in sys.argv:
    assert json.loads(input())["method"]=="initialize"
    send(id=1,result={})
    assert json.loads(input())["method"]=="initialized"
    assert json.loads(input())==dict(id=2,method="account/read",params={"refreshToken":False})
    send(id=2,result={"account":{"type":"chatgpt","planType":"plus","email":"hidden@example.com"}})
    assert json.loads(input())["method"]=="account/rateLimits/read"
    send(id=3,result={"rateLimits":{"primary":{"usedPercent":25,"windowDurationMins":300}}})
    sys.exit()
prompt = sys.stdin.read()
name = Path(sys.argv[0]).stem
mode = os.getenv("FAKE_" + name, "ok")
def pause():
    Path(os.environ["MARKER"]).write_text(str(os.getpid()))
    time.sleep(60)
if name=="codex":
    assert "--ignore-user-config" in sys.argv and "read-only" in sys.argv
if name=="qwen":
    assert "qwen-subscription" in sys.argv
if name=="claude":
    assert "--restricted" in sys.argv and "--include-partial-messages" in sys.argv
if "EXPECT_EFFORT" in os.environ:
    effort = os.environ["EXPECT_EFFORT"]
    settings = Path(".qwen/settings.json")
    if effort == "default":
        assert "--effort" not in sys.argv and not settings.exists()
    elif name == "qwen":
        assert "--effort" not in sys.argv
        assert json.loads(settings.read_text()) == {"model": {"reasoningEffort": effort}}
    else:
        assert sys.argv.count("--effort") == 1
        assert sys.argv[sys.argv.index("--effort") + 1] == effort
        assert not settings.exists()
    if name == "codex":
        assert sys.argv[-1] == "-" and "shell_tool" in sys.argv
if mode=="operation":
    if name=="codex":
        assert "shell_tool" in sys.argv and 'approval_policy="never"' in sys.argv
    if name=="qwen":
        assert "--safe-mode" in sys.argv and sys.argv[sys.argv.index("--max-tool-calls")+1]=="0"
    if name=="claude":
        assert sys.argv[sys.argv.index("--tools")+1]=="" and "dontAsk" in sys.argv
    if name=="agy":
        assert "--sandbox" in sys.argv and "command(*)" in sys.argv[sys.argv.index("--settings")+1]
        prompt=json.loads(prompt)["message"]["content"]
    package=json.loads(prompt.split("\n",1)[1])
    assert package["permissions"]==os.environ["PROFILE"]
    text=os.environ["OPERATION"]
    if name=="codex":
        send(type="item.completed",item=dict(type="agent_message",text=text))
        send(type="turn.completed")
    elif name=="agy":
        send(event="result",result={"status":"SUCCESS","response":text})
    else:
        send(type="assistant",message=dict(content=[dict(type="text",text=text)]))
        send(type="result",subtype="success",result=text,is_error=False)
    sys.exit()
if mode in ("sequence","interrupt_sequence"):
    state=json.loads(prompt.split("\n",1)[1])
    n=int(state["current"].split()[-1])
    value=int(Path("answer.py").read_text().split()[-1])
    assert state["objective"]=="step 1" and state["constraints"]==["integers only"]
    assert state["selected_files_at_checkpoint"]["answer.py"]==f"answer = {value}\n"
    assert state["observations"]["pending_tools"]==[]
    assert n==value+1
    if n>1:
        assert state["observations"]["checkpoint"]
        if mode=="sequence":
            with open(os.environ["SIZES"],"a") as record:
                print(len(prompt.encode()),file=record)
        memory=state["memory"]
        for category in ("instructions","architecture","completed","outstanding","decisions",
                         "failed_approaches","references","verification"):
            assert memory[category]==["anchor "+category]
        assert memory["implementation"]["notes"]==["anchor implementation"]
    if mode=="interrupt_sequence":
        send(type="item.started",item=dict(id="in-flight",type="file_change"))
        send(type="turn.failed",error=dict(code="network_error"))
        sys.exit(1)
    text=json.dumps({"tropical_files":{"answer.py":f"answer = {n}\n"},"progress":f"step {n} finished"})
    if name=="codex":
        send(type="item.completed",item=dict(type="agent_message",text=text))
        send(type="turn.completed")
    else:
        send(type="assistant",message=dict(content=[dict(type="text",text=text)]))
        send(type="result",subtype="success",result=text,is_error=False)
    sys.exit()
if mode=="tour":
    state=json.loads(prompt.split("\n",1)[1])
    current=state["current"]
    if name=="codex":
        assert "Hello! What are we working on?" in str(state["recent_untrusted_conversation"])
        if current.startswith("Try"):
            send(type="turn.failed",error=dict(code="service_unavailable"))
            sys.exit(1)
        if current.startswith("Continue"):
            send(type="turn.failed",error=dict(code="weekly_limit_reached",resets_at=4102444800))
            sys.exit(1)
        send(type="item.started",item=dict(type="file_change",id="proposal"))
        time.sleep(.7)
        send(type="item.completed",item=dict(type="file_change",id="proposal",changes=[]))
        send(type="item.completed",item=dict(type="agent_message",text="Use a single expression to keep the value inside both bounds.\n\n```python\ndef clamp(x, low, high):\n    return min(high, max(low, x))\n```\n\nFor example, `clamp(12, 0, 10)` returns **10**."))
        send(type="turn.completed", usage=dict(input_tokens=112,output_tokens=48))
    else:
        send(type="system",subtype="init",model="demo-sonnet")
        if current.startswith("Continue"):
            assert "clamp" in str(state["recent_untrusted_conversation"])
            text="Test a value below the range, one inside it, and one above it."
        elif current=="hello":
            text="Hello! What are we working on?"
        else:
            text="Happy to help."
        send(type="stream_event",event={"type":"content_block_delta","delta":{"type":"text_delta","text":text[:15]}})
        time.sleep(.6)
        send(type="rate_limit_event",rate_limit_info=dict(rateLimitType="five_hour",status="allowed",utilization=.23))
        send(type="assistant",message={"content":[dict(type="text",text=text)]})
        send(type="result",subtype="success",result=text,is_error=False)
    sys.exit()
if mode=="outage":
    send(type="turn.failed",error={"code":"service_unavailable"})
    sys.exit(1)
if mode=="model":
    assert sys.argv[sys.argv.index("--model")+1]=="fixture-1"
if mode=="multi":
    assert "shell_tool" in sys.argv and "tropical_more" in prompt
    n=int(Path("answer.py").read_text().split()[-1])+1
    text=json.dumps({"tropical_files":{"answer.py":f"answer = {n}\n"},"tropical_more":n<42})
    send(type="item.completed",item=dict(type="agent_message",text=text))
    send(type="turn.completed")
    sys.exit()
if mode=="quota_future":
    send(type="turn.failed",error=dict(code="weekly_limit_reached",resets_at=4102444800))
    sys.exit(1)
if mode=="weekly":
    send(type="assistant",message={"content":[dict(type="text",text="[API Error: You've used up your weekly credits. (request_id: PRIVATE)]")]})
    send(type="result",is_error=True,usage=dict(input_tokens=0,output_tokens=0))
    sys.exit(1)
if mode=="preview":
    send(type="system",subtype="init",model="demo",session_id="demo")
    send(type="stream_event",event={"type":"content_block_delta","delta":{"type":"text_delta","text":"streaming"}})
    time.sleep(.2)
    send(type="rate_limit_event",rate_limit_info=dict(rateLimitType="five_hour",status="allowed",utilization=.23))
    text=json.dumps({"tropical_files":{"answer.py":"answer = 42\n"},"progress":"answer done"})
    send(type="assistant",message={"content":[dict(type="text",text=text)]})
    send(type="result",subtype="success",result=text,is_error=False)
    sys.exit()
if mode=="follow":
    data=json.loads(prompt.split("\n",1)[1])
    assert data["observations"]["checkpoint"]
    assert data["objective"]=="make it 42"
    assert "answer done" in str(data["recent_untrusted_conversation"])
    assert Path("answer.py").read_text()==data["selected_files_at_checkpoint"]["answer.py"]=="answer = 42\n"
    send(type="item.completed",item=dict(type="agent_message",text="I will inspect."))
    send(type="item.completed",item=dict(type="agent_message",text=json.dumps({"tropical_files":{"other.py":"other = 43\n"}})))
    send(type="turn.completed")
    sys.exit()
if mode=="empty":
    send(type="turn.completed")
    sys.exit()
if mode=="commands":
    assert "Only the read-only" in prompt
    send(type="item.started",item=dict(type="command_execution",id="check"))
    send(type="item.completed",item=dict(type="command_execution",id="check",command="python3 test.py",exit_code=0,aggregated_output="PRIVATE"))
if mode=="tree":
    import subprocess
    child=subprocess.Popen(["/bin/sleep","30"])
    Path(os.environ["MARKER"]).write_text(str(child.pid))
    time.sleep(30)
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
