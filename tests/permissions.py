"""Native-shaped fixtures only. Git, sandboxed jobs, workspace edits and SQLite are real."""
import json
import os
import pty
import sqlite3
import subprocess
import unittest
import integration

EDIT = {"tropical_files": {"answer.py": "answer = 42\n"}}
CHECK = {"tropical_command": ["python3", "-B", "test.py"]}


class Permissions(unittest.TestCase):
    call = integration.Handoff.call

    def setUp(self):
        integration.Handoff.setUp(self)
        self.config.write_text(self.config.read_text().replace(
            "enabled = false", "enabled = true").replace('["answer.py"]', '["answer.py", "test.py"]') + """
[[automation.tasks]]
category="test"
argv=["python3","-B","test.py"]
[[automation.tasks]]
category="format"
argv=["python3","-B","answer.py"]
""")
        self.git("add", ".")
        self.git("-c", "user.name=test", "-c", "user.email=local@example.test", "commit", "-qm", "base")
        for name in ["codex", "claude", "qwen", "agy"]:
            self.env["FAKE_" + name] = "operation"
        self.call("trust")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.repo, env=self.env, check=True)

    def state(self):
        return json.loads(self.call("export"))["state"]

    def request(self, mode, operation, provider="codex", ok=True):
        self.env.update(OPERATION=json.dumps(operation), PROFILE=mode)
        args = ["--permissions", mode, "run", "--provider", provider, "demo"]
        if mode == "full":
            master, slave = pty.openpty()
            try:
                with subprocess.Popen([integration.BINARY, *args], cwd=self.repo, env=self.env,
                                      stdin=slave, stdout=slave, stderr=slave) as proc:
                    os.write(master, b"FULL\n")
                    self.assertEqual(proc.wait(8) == 0, ok, os.read(master, 4000))
            finally:
                os.close(master)
                os.close(slave)
        else:
            self.call(*args, ok=ok)
        return self.state()

    def decide(self, choice, *args, ok=True):
        key = self.call("review").split()[-1]
        self.call("review", "--decision", choice, "--digest", key, *args, ok=ok)

    def test_effort_all_adapters(self):
        # The adapters must use the requested native interface and keep Plan intact.
        self.env.update(PROFILE="plan", OPERATION="Plan in prose")
        settings = self.repo / ".qwen/settings.json"
        settings.parent.mkdir()
        settings.write_text('{"model":{"reasoningEffort":"medium"}}')
        for name in ("codex", "claude", "qwen", "antigravity"):
            for level in ("default", "low", "medium", "high", "xhigh", "max"):
                with self.subTest(provider=name, effort=level):
                    self.env.update(EXPECT_EFFORT=level)
                    self.call("--plan", "run", "--provider", name, "--effort", level, "demo")
                    state = self.state()
                    self.assertEqual(state["effort"], level)
                    self.assertEqual(state["permissions"]["mode"], "plan")
        self.assertEqual(settings.read_text(), '{"model":{"reasoningEffort":"medium"}}')
        self.assertFalse((self.repo.parent / ".qwen").exists())
        self.env.update(EXPECT_EFFORT="high", OPERATION=json.dumps(EDIT))
        self.call("--effort", "high", "run", "--provider", "qwen", "attempt edit", ok=False)
        self.assertFalse(self.state()["files"]["proposed"])
        self.assertIn("40", self.answer.read_text())

    def test_effort_continuity(self):
        self.env.update(EXPECT_EFFORT="high", PROFILE="auto", FAKE_codex="quota",
                        OPERATION=json.dumps(EDIT))
        self.call("--effort", "high", "--auto", "run", "--provider", "codex", "demo")
        state = self.state()
        self.assertEqual(state["runs"], ["codex", "claude"])
        self.assertIn("42", self.answer.read_text())
        self.assertEqual(state["effort"], "high")
        self.env.update(OPERATION="Review only")
        self.call("resume", "--message", "continue", "--provider", "qwen")
        self.assertIn("High effort", self.call("status"))
        self.env.update(EXPECT_EFFORT="low")
        self.call("resume", "--effort", "low", "--message", "shorter", "--provider", "claude")
        self.assertEqual(self.state()["effort"], "low")
        self.env.update(EXPECT_EFFORT="default")
        self.call("resume", "--effort", "reset", "--message", "reset", "--provider", "qwen")
        doc = json.loads(self.call("export"))
        levels = [r["event"]["EffortSelected"] for r in doc["history"] if "EffortSelected" in r["event"]]
        self.assertEqual(levels, ["high", "low", "default"])
        self.call("--effort", "high --yolo", "run", "invalid", ok=False)
        self.assertEqual(self.state()["id"], state["id"])

    def test_profiles(self):
        for provider in ("codex", "claude", "qwen", "antigravity"):
            with self.subTest(provider=provider):
                self.assertFalse(self.request("plan", EDIT, provider, False)["files"]["proposed"])
                self.assertEqual(self.request("ask", EDIT, provider)["files"]["proposed"], EDIT["tropical_files"])
                self.assertEqual(self.answer.read_text(), "answer = 40\n")
                self.decide("once")
                self.assertIn("42", self.answer.read_text())
                self.call("undo")
                for mode in ("auto-edit", "auto", "full"):
                    state = self.request(mode, EDIT, provider)
                    self.assertTrue(state["checkpoint"])
                    self.assertIn("42", self.answer.read_text())
                    self.assertIn("+answer = 42", self.call("diff"))
                    self.call("undo")
                    self.assertIn("40", self.answer.read_text())
                self.assertNotIn("Full access", self.call("status"))
                for mode in ("ask", "auto-edit", "auto"):
                    s = self.request(mode, {"tropical_command": ["true"]}, provider, False)
                    self.assertEqual(s["status"], "paused")
                    self.assertFalse(s["commands"])
                    self.decide("reject", "--instructions", "stop")
                    self.assertEqual(self.state()["notes"]["rejected"], ["stop"])
                self.assertTrue(self.request("full", {"tropical_command": ["true"]}, provider)["commands"])
                self.request("plan", CHECK, provider, False)
                self.request("auto", {"tropical_files": {"outside": "no"}}, provider, False)
                self.assertFalse((self.repo / "outside").exists())

    def test_isolation(self):
        marker = self.repo.parent / "external"
        (self.repo / "test.py").write_text(f"""
import os, socket, subprocess
from pathlib import Path
assert os.getcwd() == "/work"
assert not os.getenv("PROFILE")
assert subprocess.run(["/usr/bin/touch", "{marker}"]).returncode != 0
try: socket.socket()
except PermissionError: pass
else: raise AssertionError()
Path("answer.py").write_text("modified in scratch")
""")
        s = self.request("auto", CHECK)
        self.assertTrue(s["commands"])
        self.assertFalse(marker.exists())
        self.assertIn("40", self.answer.read_text())
        self.assertFalse(s["files"]["proposed"])

    def test_format_and_build(self):
        self.answer.write_text("from pathlib import Path\nPath('test.py').write_text('print(42)  # formatted by test fixture\\n')\n")
        self.git("add", "answer.py")
        self.git("-c", "user.name=test", "-c", "user.email=local@example.test", "commit", "-qm", "formatter")
        self.config.write_text(self.config.read_text() + """
[[automation.tasks]]
category="build"
argv=["python3","-m","compileall","."]
[[automation.tasks]]
category="lint"
argv=["python3","-m","tabnanny","."]
""")
        self.call("--auto-edit","run","untrusted policy",ok=False)
        self.call("trust")
        self.request("auto", {"tropical_command": ["python3","-B","answer.py"]})
        self.assertEqual((self.repo / "test.py").read_text(),"print(42)  # formatted by test fixture\n")
        for module in ("compileall", "tabnanny"):
            s = self.request("auto", {"tropical_command": ["python3","-m",module,"."]})
            self.assertTrue(s["commands"])
        self.assertFalse((self.repo / "__pycache__").exists())

    def test_new_file_and_destruction(self):
        self.config.write_text(self.config.read_text().replace('files = ["answer.py", "test.py"]',
            'files = ["answer.py", "test.py", "new.py"]'))
        self.call("trust")
        self.request("auto-edit", {"tropical_files":{"new.py":"print(42)\n"}})
        self.assertTrue((self.repo/"new.py").exists())
        self.call("undo")
        self.assertFalse((self.repo/"new.py").exists())
        self.request("full", {"tropical_files":{"answer.py":""}}, ok=False)
        self.assertIn("40",self.answer.read_text())
        self.request("full", {"tropical_command":["rm","answer.py"]}, ok=False)
        self.assertIn("40",self.answer.read_text())
        self.decide("reject")
        self.call("--permissions","full","run","demo",ok=False)
        self.env.update(PROFILE="ask",OPERATION=json.dumps(EDIT))
        self.call("resume","--message","continue","--provider","codex")
        self.assertIn("40",self.answer.read_text())

    def test_dirty(self):
        self.answer.write_text("user edit\n")
        self.request("auto-edit", EDIT, ok=False)
        self.assertEqual(self.answer.read_text(), "user edit\n")
        self.decide("workspace", ok=False)
        self.decide("once")
        self.answer.write_text("newer\n")
        self.call("undo", ok=False)
        self.assertEqual(self.answer.read_text(), "newer\n")
        self.answer.write_text("answer = 42\n")
        (self.repo / "test.py").write_text("other change\n")
        self.call("restore")
        self.assertEqual(self.answer.read_text(), "user edit\n")
        self.assertEqual((self.repo / "test.py").read_text(), "other change\n")

    def test_symlink_and_shell(self):
        for syntax in (";", "&&", "|", ">", "$(id)", "../other"):
            self.request("auto", {"tropical_command": ["true", syntax, "false"]}, ok=False)
            self.assertFalse(self.state()["commands"])
        self.request("ask", EDIT)
        self.answer.rename(self.repo / "backup")
        self.answer.symlink_to(self.repo / "backup")
        self.decide("once", ok=False)
        self.assertIn("40", self.answer.read_text())
        self.call("--auto-edit", "run", "demo", ok=False)

    def test_rules(self):
        cmd = {"tropical_command": ["true"]}
        self.request("ask", cmd, ok=False)
        self.decide("session")
        self.call("resume", "--provider", "codex", "--message", "again")
        self.assertEqual(len(self.state()["commands"]), 2)
        self.request("ask", cmd, ok=False)
        self.decide("workspace")
        self.assertTrue(self.request("ask", cmd)["commands"])
        self.request("ask", cmd, "qwen", ok=False)
        self.request("ask", {"tropical_command": ["true","extra"]}, ok=False)
        self.request("ask", {"tropical_get":"https://example.invalid/"}, ok=False)
        self.assertIn("Network access", self.call("review"))
        self.decide("reject")
        self.call("reset")
        self.request("ask", cmd, ok=False)
        self.call("--auto-edit", "run", "demo", ok=False)
        self.call("--permissions", "full", "run", "demo", ok=False)

    def test_failover_and_pause(self):
        self.env.update(PROFILE="auto", FAKE_codex="quota", OPERATION=json.dumps(EDIT))
        self.call("--auto", "run", "--provider", "codex", "demo")
        self.assertEqual(self.state()["runs"], ["codex", "claude"])
        self.assertIn("42", self.answer.read_text())
        self.env.update(OPERATION=json.dumps({"tropical_command":["true"]}))
        self.call("--auto", "run", "--provider", "claude", "demo", ok=False)
        s = self.state()
        self.assertTrue(s["checkpoint"])
        self.assertEqual(s["status"], "paused")
        self.assertFalse(s["commands"])
        self.call("resume", ok=False)
        self.decide("reject")
        self.env.update(PROFILE="plan",OPERATION=json.dumps(EDIT))
        self.call("--plan", "resume", "--message", "demo", ok=False)
        self.assertEqual(self.state()["permissions"]["mode"], "plan")

    def test_crash_window(self):
        self.request("ask", EDIT)
        with sqlite3.connect(self.config.with_name("sessions.sqlite")) as db:
            db.execute("""CREATE TRIGGER fail_commit BEFORE INSERT ON history
                WHEN json_type(new.record,'$.event.Applied') IS NOT NULL
                BEGIN SELECT RAISE(ABORT,'fixture'); END;""")
        self.decide("once", ok=False)
        self.assertTrue(self.state()["permissions"]["writing"])
        self.assertIn("42", self.answer.read_text())
        with sqlite3.connect(self.config.with_name("sessions.sqlite")) as db:
            db.execute("DROP TRIGGER fail_commit")
        self.call("recover")
        self.call("undo")
        self.assertIn("40", self.answer.read_text())


if __name__ == "__main__":
    unittest.main()
