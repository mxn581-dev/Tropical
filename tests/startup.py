"""Linux PTY benchmark. No provider probes or external accounts."""
import os, pty, time, tempfile, subprocess, select, struct, fcntl, termios, statistics
from pathlib import Path

exe = Path("target/release/tropical").resolve()
with tempfile.TemporaryDirectory() as home:
    project = Path(home)/"project"
    project.mkdir()
    def launch():
        master,slave=pty.openpty()
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',30,100,0,0))
        start=time.perf_counter()
        p=subprocess.Popen([exe],env=dict(HOME=home,PATH="/usr/bin:/bin"),cwd=project,
                           stdin=slave,stdout=slave,stderr=slave)
        os.close(slave)
        output=b""
        while b"Connect a provider" not in output:
            assert select.select([master],[],[],4)[0],output
            output+=os.read(master,65536)
        return (time.perf_counter()-start)*1000,p,master

    def stop(p,master):
        os.write(master,b"\x03")
        assert p.wait(3)==0
        os.close(master)

    cold,p,m=launch()
    print(f"first session {cold:.2f} ms")
    def cpu():
        fields=Path(f"/proc/{p.pid}/stat").read_text().split()
        return (int(fields[13])+int(fields[14]))/os.sysconf("SC_CLK_TCK")
    time.sleep(.2)
    start=cpu()
    time.sleep(5)
    print(f"idle cpu {(cpu()-start)/5*100:.2f}%")
    print(next(l for l in Path(f"/proc/{p.pid}/status").read_text().splitlines() if l.startswith("VmRSS")))
    stop(p,m)
    warm=[]
    for _ in range(20):
        ms,p,m=launch()
        warm.append(ms)
        stop(p,m)
    print(f"warm median {statistics.median(warm):.2f} ms, p95 {sorted(warm)[18]:.2f} ms")
