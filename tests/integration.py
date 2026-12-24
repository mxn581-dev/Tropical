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
        p = subprocess.run([BINARY,*args],env=self.env,cwd=self.repo,text=True,capture_output=True,timeout=8)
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


if __name__ == "__main__":
    unittest.main()
