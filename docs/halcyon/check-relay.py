"""Offline Windows x64 crash fixture for the release helper gate."""
import ctypes as c
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import time
import uuid

import psutil


def owner(worker, phase):
    kernel = c.WinDLL("kernel32", use_last_error=True)
    kernel.CreateJobObjectW.restype = c.c_void_p
    job = c.c_void_p(kernel.CreateJobObjectW(None, None))
    assert job
    # JOBOBJECT_EXTENDED_LIMIT_INFORMATION on Windows x64.
    info = c.create_string_buffer(144)
    c.c_uint32.from_buffer(info, 16).value = 0x2000
    assert kernel.SetInformationJobObject(job, 9, info, len(info))
    start = time.perf_counter()
    relay = sp.Popen([worker, "managed-ytdlp", "-I", "-S", "-c",
                      "import time; print('started',flush=True); time.sleep(10)"],
                     env=dict(os.environ, HALCYON_MANAGED="helper", FRAME_YTDLP_PATH=sys.executable),
                     stdin=sp.PIPE, stdout=sp.PIPE, creationflags=sp.CREATE_NO_WINDOW)
    root = psutil.Process(relay.pid)
    if phase == "before":
        time.sleep(.15)
        assert relay.poll() is None
        assert all(p.name() == "conhost.exe" for p in root.children())
    else:
        assert kernel.AssignProcessToJobObject(job, c.c_void_p(int(relay._handle)))
        relay.stdin.write(b"\x01")
        relay.stdin.flush()
        assert relay.stdout.readline().strip() == b"started"
        child = next(p for p in root.children() if p.name().lower() == Path(sys.executable).name.lower())
        kernel.OpenProcess.restype = c.c_void_p
        handle = c.c_void_p(kernel.OpenProcess(0x1000, False, child.pid))
        assert handle
        try:
            member = c.c_int()
            assert kernel.IsProcessInJob(handle, job, c.byref(member)) and member.value
        finally:
            kernel.CloseHandle(handle)
    print(json.dumps(dict(phase=phase, pid=root.pid, rss=root.memory_info().rss,
                          private=root.memory_info().private, handles=root.num_handles(),
                          ms=1000*(time.perf_counter()-start))), flush=True)
    sys.stdin.readline()
    os._exit(17)  # Deliberately bypass cleanup in this disposable parent only.


def check():
    target = Path(__file__).resolve().parents[2] / "target"
    worker = (target / "audit00-ci/release/halcyon-worker.exe").resolve(strict=True)
    assert worker.is_relative_to(target)
    base = target / ("p02-" + uuid.uuid4().hex[:16])
    base.mkdir()
    print(base)
    for phase in ["before", "after"] * 3:
        proc = sp.Popen([sys.executable, __file__, worker, phase],
                        env=dict(os.environ, PYTHONPATH=str(Path(psutil.__file__).parents[1]),
                                 HALCYON_PROFILE=base.name, TEMP=str(base),
                                 TMP=str(base), LOCALAPPDATA=str(base), APPDATA=str(base)),
                        stdin=sp.PIPE, stdout=sp.PIPE, creationflags=sp.CREATE_NO_WINDOW)
        record = json.loads(proc.stdout.readline())
        relay = psutil.Process(record["pid"])
        children = [relay, *relay.children(recursive=True)]
        assert relay.ppid() == proc.pid
        start = time.perf_counter()
        proc.stdin.close()
        assert proc.wait(5) == 17
        _, alive = psutil.wait_procs(children, timeout=5)
        record.update(exit_ms=1000*(time.perf_counter()-start), survivors=len(alive))
        with (base / "relay.jsonl").open("a") as log:
            print(json.dumps(record), file=log)
        print(record)
        assert not alive


if __name__ == "__main__":
    if len(sys.argv) == 3:
        owner(*sys.argv[1:])
    else:
        check()
