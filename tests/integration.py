"""No external providers. Use with a built binary."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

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
        for mode in ("rate","network","malformed","permission","partial","hang"):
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

    def test_no_sharing(self):
        self.config.write_text(self.config.read_text().replace("handoff = true","handoff = false"))
        state=self.start(False)["state"]
        self.assertEqual(state["runs"],["codex"])


if __name__ == "__main__":
    unittest.main()
