"""No external providers. Use with a built binary."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
import time

BINARY = Path(os.environ.get("TROPICAL_BIN", "target/debug/tropical")).resolve()


class Handoff(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.repo = root / "project"
        self.repo.mkdir()
        self.answer = self.repo / "answer.py"
        self.answer.write_text("answer = 40\n")
        (self.repo / "test.py").write_text("from answer import answer\nassert answer == 42\n")
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        self.bin = root / "bin"
        self.bin.mkdir()
        for name in ("codex", "claude", "agy", "qwen"):
            fixture = self.bin / name
            shutil.copy(Path(__file__).with_name("provider.py"), fixture)
            fixture.chmod(0o755)
        # No user PATH, credentials, or live agents.
        self.env = dict(PATH=str(self.bin)+":/usr/bin:/bin", HOME=str(root), FAKE_codex="edit", FAKE_claude="finish")
        self.env.update(TMPDIR=str(root))
        self.call("init")
        self.config = next(root.glob(".tropical/*/config.toml"))
        self.config.write_text(self.config.read_text().replace('files = []','files = ["answer.py"]').replace(
            '"manual"', '"auto"').replace('automatic_failover = false','automatic_failover = true').replace(
            'enabled = false','enabled = true',2).replace('confirmed = false','confirmed = true').replace(
            'handoff = false','handoff = true').replace("seconds = 300","seconds = 2"))

    def call(self,*args,ok=True):
        p = subprocess.run([BINARY,*args],env=self.env,cwd=self.repo,text=True,stdin=subprocess.DEVNULL,capture_output=True,timeout=8)
        self.assertEqual(p.returncode==0,ok,p.stderr+p.stdout)
        return p.stdout

    def start(self,ok=True):
        self.call("run","--provider","codex","make it 42",ok=ok)
        return json.loads(self.call("export"))

    def test_continuity(self):
        doc=self.start()
        state=doc["state"]
        self.assertEqual(state["runs"],["codex","claude"])
        events=[r["event"] for r in doc["history"]]
        i=next(i for i,e in enumerate(events) if "CheckpointCreated" in e)
        self.assertLess(i,events.index({"ProviderChanged":"claude"}))
        self.assertEqual(self.answer.read_text(),"answer = 40\n")
        approval=self.call("diff").split()[-1]
        args=["apply",state["id"],"answer.py","--approve",approval]
        self.answer.write_text("local edits")
        self.call(*args,ok=False)
        self.assertEqual(self.answer.read_text(),"local edits")
        self.answer.write_text("answer = 40\n")
        self.call(*args)
        self.call(*args,ok=False)
        subprocess.run([sys.executable,"test.py"],cwd=self.repo,check=True)

    def test_interrupted_edit(self):
        self.env.update(FAKE_codex="interrupted")
        state=self.start(False)["state"]
        self.assertEqual(state["status"],"interrupted")
        self.assertEqual(state["runs"],["codex"])
        self.call("resume",ok=False)

    def test_failure_classes(self):
        for mode in ("rate","network","malformed","permission","partial","crash","hang"):
            with self.subTest(mode=mode):
                self.env.update(FAKE_codex=mode)
                state=self.start(False)["state"]
                self.assertEqual(state["runs"],["codex"])
                self.assertNotEqual(state["status"],"complete")

    def test_all_exhausted(self):
        self.env.update(FAKE_codex="quota",FAKE_claude="quota")
        state=self.start(False)["state"]
        self.assertEqual(state["status"],"waiting")
        self.assertEqual(state["runs"],["codex","claude"])
        self.env.update(FAKE_codex="ok")
        self.call("resume","--provider","codex")
        self.assertIn("complete",self.call("status"))

    def test_other_streams(self):
        self.config.write_text(self.config.read_text().replace("enabled = false","enabled = true"))
        for provider in ("qwen","antigravity"):
            self.call("run","--provider",provider,"explain")
            self.assertIn("complete",self.call("status"))

    def kill_at(self,first,second):
        marker=self.bin/"waiting"
        self.env.update(FAKE_codex=first,FAKE_claude=second,MARKER=str(marker))
        with subprocess.Popen([BINARY,"run","--provider","codex","make it 42"],
                env=self.env,cwd=self.repo,stdout=subprocess.DEVNULL) as child:
            try:
                for _ in range(120):
                    if marker.exists() and "41" in self.call("diff"):
                        break
                    time.sleep(.02)
                else:
                    self.fail("missing checkpoint")
                self.call("run","another",ok=False)
            finally:
                child.kill()
                child.wait()
        self.call("resume",ok=False)
        state=json.loads(self.call("export"))["state"]
        self.assertEqual(state["status"],"interrupted")
        self.assertEqual(state["files"]["proposed"]["answer.py"],"answer = 41\n")
        self.env.update(FAKE_claude="ok")
        self.call("resume","--reviewed","--provider","claude")
        self.assertEqual(self.answer.read_text(),"answer = 40\n")

    def test_kill_after_first_tool(self):
        self.kill_at("checkpoint","ok")

    def test_kill_second_provider(self):
        self.kill_at("edit","pause")

    def test_exclusions(self):
        self.config.write_text(self.config.read_text().replace("answer.py","../outside"))
        self.call("run","test",ok=False)

    def test_proposal(self):
        self.env.update(FAKE_codex="proposal")
        self.assertEqual(self.start()["state"]["files"]["proposed"]["answer.py"],"answer = 42\n")

    def test_quota_query(self):
        self.assertIn("75%",self.call("usage","--codex"))
        self.assertIn("75%",self.call("usage"))
        self.env.update(FAKE_codex="ok")
        self.call("route","quota_aware")
        self.call("run","sample")
        self.assertIn("codex",self.call("status").lower())

    def test_switch_cap(self):
        self.config.write_text(self.config.read_text().replace("max_switches = 3","max_switches = 0"))
        self.assertEqual(self.start(False)["state"]["runs"],["codex"])

    def test_manual(self):
        self.call("route","codex")
        self.assertEqual(self.start(False)["state"]["runs"],["codex"])

    def test_policy_revocation(self):
        self.env.update(FAKE_codex="ok")
        self.start()
        self.config.write_text(self.config.read_text().replace('files = ["answer.py"]','files = []'))
        self.call("resume","--message","do something else",ok=False)

    def test_missing(self):
        (self.bin/"codex").unlink()
        self.assertEqual(self.start(False)["state"]["runs"],[])

    def test_no_sharing(self):
        self.config.write_text(self.config.read_text().replace("handoff = true","handoff = false"))
        state=self.start(False)["state"]
        self.assertEqual(state["runs"],["codex"])


    def test_controlled_switch(self):
        self.config.write_text(self.config.read_text().replace('["answer.py"]','["answer.py","other.py"]'))
        self.env.update(FAKE_claude="preview",FAKE_codex="follow")
        self.call("run","--provider","claude","make it 42")
        doc=json.loads(self.call("export"))
        self.assertEqual(doc["state"]["model"],"demo")
        self.assertIn("23% used",self.call("usage"))
        self.assertNotIn("streaming",str(doc))
        self.call("resume","--provider","codex","--message","finish")
        doc=json.loads(self.call("export"))
        self.assertEqual(doc["state"]["runs"],["claude","codex"])
        self.assertIsNone(doc["state"]["model"])
        self.assertEqual(doc["state"]["files"]["proposed"],{"answer.py":"answer = 42\n","other.py":"other = 43\n"})
        events=[r["event"] for r in doc["history"]]
        self.assertEqual(events.count({"FileModified":"answer.py"}),1)
        self.assertLess(next(i for i,e in enumerate(events) if "CheckpointCreated" in e),events.index({"ProviderChanged":"codex"}))
        self.assertFalse(doc["state"]["failures"])
        self.assertEqual(self.answer.read_text(),"answer = 40\n")

    def test_approval_after_policy_change(self):
        self.env.update(FAKE_codex="proposal")
        doc=self.start()
        approval=self.call("diff").split()[-1]
        self.config.write_text(self.config.read_text().replace("constraints = []",'constraints = ["no changes"]'))
        self.call("apply",doc["state"]["id"],"answer.py","--approve",approval,ok=False)
        self.assertEqual(self.answer.read_text(),"answer = 40\n")

    def test_known_reset_blocks_retry(self):
        self.call("route","codex")
        self.env.update(FAKE_codex="quota_future")
        self.start(False)
        self.env.update(FAKE_codex="ok")
        self.call("resume","--provider","codex",ok=False)
        self.assertEqual(json.loads(self.call("export"))["state"]["runs"],["codex"])

    def test_manual_consent_revoked(self):
        self.env.update(FAKE_codex="proposal",FAKE_claude="ok")
        self.start()
        section,tail=self.config.read_text().split("[providers.codex]")
        self.config.write_text(section+"[providers.codex]"+tail.replace("confirmed = true","confirmed = false",1))
        self.call("resume","--message","continue","--provider","claude",ok=False)
        self.assertEqual(json.loads(self.call("export"))["state"]["runs"],["codex"])

    def test_account_and_api_gate(self):
        self.env.update(FAKE_codex="ok",LOGIN="API key")
        self.assertEqual(self.start(False)["state"]["runs"],[])
        self.env.update(LOGIN="ChatGPT",OPENAI_API_KEY="synthetic-value")
        doc=self.start(False)
        self.assertEqual(doc["state"]["runs"],[])
        self.assertNotIn("synthetic-value",str(doc))

    def test_unconfirmed_antigravity_tier(self):
        self.config.write_text(self.config.read_text().replace("enabled = false","enabled = true"))
        self.env.update(AGY_TIER="Individual tier")
        self.call("run","--provider","antigravity","explain",ok=False)
        self.assertFalse(json.loads(self.call("export"))["state"]["runs"])

    def test_unknown_antigravity_login_or_billing(self):
        self.config.write_text(self.config.read_text().replace("enabled = false","enabled = true"))
        for tier,logout in [("Unknown", "0"), ("Google AI Pro tier","1"), ("Upgrade to Google AI Pro","0")]:
            self.env.update(AGY_TIER=tier,AGY_LOGGED_OUT=logout)
            self.call("run","--provider","antigravity","explain",ok=False)
            self.assertFalse(json.loads(self.call("export"))["state"]["runs"])

    def test_weekly_auto_and_next_session(self):
        self.config.write_text(self.config.read_text().replace("enabled = false","enabled = true"))
        self.env.update(FAKE_qwen="weekly",FAKE_claude="ok")
        self.call("route","qwen")
        self.call("route","auto")
        for expected in (["qwen","claude"],["claude"]):
            self.call("run","double")
            doc=json.loads(self.call("export"))
            self.assertEqual(doc["state"]["runs"],expected)
            self.assertNotIn("PRIVATE",str(doc))
            self.assertIn("exhaustion recorded",self.call("usage"))

    def test_dashboard(self):
        self.env.update(FAKE_claude="preview",FAKE_codex="quota")
        self.start()
        report=self.call("status","--refresh")
        for value in ("Native at","plan plus","plan pro","Quota at","last reported model demo","route cooldown","route off","weekly","23% used"):
            self.assertIn(value,report)
        self.assertNotIn("@example",report)
        self.assertIn("plan plus",self.call("status"))

    def test_filtered_usage(self):
        output=self.call("usage","--claude","--codex","--antigravity")
        for text in ("plan pro","plan plus","weekly","5h","reset unknown","50.0%"):
            self.assertIn(text,output)
        self.assertNotIn("@example",output)

    def test_qwen_weekly_redacted(self):
        self.config.write_text(self.config.read_text().replace("enabled = false","enabled = true"))
        self.call("route","qwen")
        self.env.update(FAKE_qwen="weekly")
        self.call("run","test",ok=False)
        doc=json.loads(self.call("export"))
        self.assertEqual(doc["state"]["failures"],["Weekly"])
        self.assertNotIn("PRIVATE",str(doc))

    def test_resume_completed_and_command_review(self):
        self.env.update(FAKE_codex="proposal")
        doc=self.start()
        self.assertIn(doc["state"]["id"],self.call("resume"))
        self.call("resume","--read-only-commands","--provider","codex","--message","test",ok=False)
        self.assertEqual(json.loads(self.call("export"))["state"]["runs"],["codex"])

    def test_command_opt_in(self):
        self.env.update(FAKE_codex="ok")
        self.start()
        self.env.update(FAKE_codex="commands")
        args=["resume","--read-only-commands","--message","test","--provider"]
        self.call(*args,"claude",ok=False)
        self.call(*args,"codex")
        doc=json.loads(self.call("export"))
        self.assertEqual(doc["state"]["commands"],["python3 test.py [exit 0]"])
        self.assertNotIn("PRIVATE",str(doc))
        self.env.update(FAKE_codex="quota")
        self.call(*args,"codex",ok=False)
        self.assertEqual(json.loads(self.call("export"))["state"]["runs"],["codex"]*3)

    def test_empty_result(self):
        self.env.update(FAKE_codex="empty")
        self.assertEqual(self.start(False)["state"]["status"],"interrupted")

    def test_cancel_tree(self):
        import signal
        marker=self.bin/"descendant"
        self.env.update(FAKE_codex="tree",MARKER=str(marker))
        with subprocess.Popen([BINARY,"run","--provider","codex","test"],env=self.env,cwd=self.repo,
                              stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL) as p:
            for _ in range(100):
                if marker.exists() and marker.read_text():
                    break
                time.sleep(.02)
            pid=int(marker.read_text())
            p.send_signal(signal.SIGINT)
            self.assertNotEqual(p.wait(4),0)
        self.assertEqual(json.loads(self.call("export"))["state"]["failures"],["Cancelled"])
        for _ in range(100):
            try:
                if Path(f"/proc/{pid}/stat").read_text().split()[2]=="Z":
                    break
            except FileNotFoundError:
                break
            time.sleep(.01)
        else:
            self.fail("descendant survived cancellation")

    def unattended(self,mode,ok=False,flag="--auto"):
        self.env.update(FAKE_codex=mode)
        output=self.call("run",flag,"--provider","codex","make it 42",ok=ok)
        self.assertIn("CompletionReport",output)
        self.assertEqual(self.answer.read_text(),"answer = 40\n")
        doc=json.loads(self.call("export"))
        self.assertTrue(doc["state"]["checkpoint"])
        return doc["state"]

    def test_autonomous(self):
        state=self.unattended("multi",True)
        self.assertEqual(state["runs"],["codex"]*2)
        self.assertEqual(len(state["checks"]),2)
        self.assertEqual(state["files"]["proposed"],{"answer.py":"answer = 42\n"})
        for mode in ("permission","commands","network","outage"):
            state=self.unattended(mode)
            self.assertEqual(len(state["runs"]),2 if mode=="outage" else 1)
            self.assertNotEqual(state["status"],"complete")
        self.env.update(FAKE_claude="ok")
        self.assertEqual(self.unattended("quota",True,"--overnight")["runs"],["codex","claude"])

    def test_autonomous_gates(self):
        policy=self.config.read_text().split("[automation]")[0]+"[automation]\n"
        for rules,mode,count in [('providers=["claude"]',"ok",0),('directories=["src"]',"ok",0),
            ('commands=["inspect","verify"]',"proposal",1),('require=["changed"]',"ok",1),
            ('max_turns=1',"multi",1),('stop_on=["proposal"]',"multi",1),('max_retries=0',"outage",1),
            ('max_seconds=1',"hang",1),('max_switches=0',"quota",1)]:
            with self.subTest(rules=rules):
                self.config.write_text(policy+rules+"\n")
                state=self.unattended(mode)
                self.assertEqual(len(state["runs"]),count)
                if mode=="multi":
                    self.call("resume",state["id"],"--provider","codex")
                    self.assertEqual(json.loads(self.call("export"))["state"]["status"],"complete")
                if count==0:
                    self.call("resume",state["id"],"--provider","codex",ok=False)

    def test_long_session(self):
        import statistics
        self.env.update(FAKE_codex="sequence",FAKE_claude="sequence",SIZES=str(self.bin/"sizes"))
        self.config.write_text(self.config.read_text().replace("constraints = []",'constraints = ["integers only"]'))
        self.answer.write_text("answer = 0\n")
        self.call("run","--provider","claude","step 1")
        sid=json.loads(self.call("export"))["state"]["id"]
        for key,target in (("constraint","instructions"),("architecture","architecture"),
                           ("completed","completed"),("outstanding","outstanding"),("decision","decisions"),
                           ("failure","failed_approaches"),("reference","references"),
                           ("test","verification"),("implementation","implementation")):
            self.call("note",sid,key,"anchor "+target)
        latency=[]
        for n in range(2,52):
            provider="codex" if n%2==0 else "claude"
            args=["resume",sid,"--provider",provider,"--message",f"step {n}"]
            if n%10==0:
                self.env.update(FAKE_codex="interrupt_sequence")
                self.call(*args,ok=False)
                self.env.update(FAKE_codex="sequence")
                self.call("resume",sid,ok=False)
                args=["resume",sid,"--provider",provider,"--reviewed"]
            start=time.perf_counter()
            self.call(*args)
            latency.append((time.perf_counter()-start)*1000)
            if n%11==0:
                self.call("compact",sid)
            package=self.call("handoff",sid).strip()
            payload=json.loads(package.split("\n",1)[1])
            self.assertEqual(payload["selected_files_at_checkpoint"]["answer.py"],f"answer = {n}\n")
        doc=json.loads(self.call("export",sid))
        events=[r["event"] for r in doc["history"]]
        self.assertEqual(sum("UserMessage" in e for e in events),51)
        self.assertEqual(sum("AssistantMessage" in e for e in events),51)
        self.assertEqual(events.count({"FileModified":"answer.py"}),51)
        self.assertEqual(events.count("SessionInterrupted"),5)
        self.assertTrue(doc["state"]["context"]["archive"])
        self.assertEqual(self.answer.read_text(),"answer = 0\n")
        sizes=[int(v) for v in Path(self.env["SIZES"]).read_text().splitlines()]
        self.assertEqual(len(sizes),50)
        self.assertLess(max(sizes),12000)
        print(f"50 transfers, 5 interruptions, {len(events)} events, handoff median/max {statistics.median(sizes)}/{max(sizes)} B, resume median/p95 {statistics.median(latency):.1f}/{sorted(latency)[47]:.1f} ms")

    def test_model_and_search(self):
        self.env.update(FAKE_codex="model")
        args=["run","--provider","codex","--model","fixture-1","Needle"]
        self.call(*args,ok=False)
        self.config.write_text(self.config.read_text().replace("[providers.codex]",'[providers.codex]\nmodels=["fixture-1"]'))
        self.call(*args)
        self.assertIn("Needle",self.call("sessions","needle"))
        self.assertNotIn("Needle",self.call("sessions","other"))
        self.call("run","--provider","claude","--model","fixture-1","test",ok=False)

    def test_concurrent_roots_and_recovery(self):
        import sqlite3
        other=self.repo.parent/"other"
        other.mkdir()
        (other/"answer.py").write_text("answer = 7\n")
        def invoke(*args):
            return subprocess.check_output([BINARY,*args],env=self.env,cwd=other,timeout=8,text=True)
        invoke("init")
        other_config=Path(invoke("config").splitlines()[0])
        other_config.write_text(self.config.read_text())
        self.env.update(FAKE_codex="proposal")
        with subprocess.Popen([BINARY,"run","--provider","codex","left"],env=self.env,
                              cwd=self.repo,stdout=subprocess.DEVNULL) as proc:
            invoke("run","--provider","codex","right")
            self.assertEqual(proc.wait(5),0)
        left=json.loads(self.call("export"))["state"]
        right=json.loads(invoke("export"))["state"]
        self.assertEqual((left["objective"],right["objective"]),("left","right"))
        self.assertEqual(right["files"]["base"]["answer.py"],"answer = 7\n")
        self.call("export",right["id"],ok=False)
        db=self.config.with_name("sessions.sqlite")
        crash=subprocess.run([sys.executable,"-c","import os,sys,sqlite3; c=sqlite3.connect(sys.argv[1]); c.execute('BEGIN IMMEDIATE'); c.execute('UPDATE sessions SET state=NULL'); os._exit(77)",str(db)],check=False)
        self.assertEqual(crash.returncode,77)
        with sqlite3.connect(db) as conn:
            self.assertEqual(conn.execute("pragma integrity_check").fetchone(),("ok",))
        self.assertEqual(json.loads(self.call("export"))["state"],left)

    def test_terminal_switch(self):
        import pty, select, struct, fcntl, termios
        self.env.update(FAKE_codex="ok",FAKE_claude="preview",TERM="xterm-256color")
        self.config.write_text(self.config.read_text().replace("enabled = false","enabled = true"))
        master,slave=pty.openpty()
        slave_name=os.ttyname(slave)
        self.addCleanup(os.close,master)
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack("HHHH",30,104,0,0))
        p=subprocess.Popen([BINARY],stdin=slave,stdout=slave,stderr=slave,env=self.env,cwd=self.repo)
        os.close(slave)
        def wait_for(word):
            data=b""
            deadline=time.monotonic()+6
            while word not in data:
                if time.monotonic()>deadline:
                    self.fail(f"Missing {word} in {data[-400:]}")
                if select.select([master],[],[],.1)[0]:
                    data+=os.read(master,65536)
        try:
            wait_for(b"/help")
            os.write(master,b"\x10")
            wait_for(b"Provider and model")
            os.write(master,b"codex\r")
            wait_for(b"selected")
            for name in ("antigravity","qwen","claude"):
                os.write(master,f"/provider {name}\r".encode())
                wait_for(b"selected")
            os.write(master,b"\x1b[200~line1\r\nline2\x1b[201~\r")
            wait_for(b"streaming")
            wait_for(b"Turn complete")
            os.write(master,b"/provider codex\r")
            wait_for(b"selected")
            os.write(master,b"next\r")
            wait_for(b"Turn complete")
            os.write(master,b"/exit\r")
            self.assertEqual(p.wait(4),0)
            slave=os.open(slave_name,os.O_RDWR|os.O_NOCTTY)
            p=subprocess.Popen([BINARY,"resume"],stdin=slave,stdout=slave,stderr=slave,env=self.env,cwd=self.repo)
            os.close(slave)
            wait_for(b"Previous turn completed")
            os.write(master,b"\x12")
            wait_for(b"Session history")
            os.write(master,b"line1\r")
            wait_for(b"Session loaded")
            os.write(master,b"/cont\t\r")
            wait_for(b"utilization")
            os.write(master,b"/memory decision keep tests\r")
            wait_for(b"Note saved")
            os.write(master,b"/exit\r")
            self.assertEqual(p.wait(4),0)
        finally:
            if p.poll() is None:
                p.kill()
                p.wait()
        state=json.loads(self.call("export"))["state"]
        self.assertEqual(state["runs"],["claude","codex"])
        self.assertEqual(state["notes"]["decision"],["keep tests"])
        self.assertEqual(state["objective"],"line1\nline2")
        self.assertEqual(state["current"],"next")


if __name__ == "__main__":
    unittest.main()
