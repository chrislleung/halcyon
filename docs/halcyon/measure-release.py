"""Windows x64 release fixture observer. Requires Python 3 and psutil."""
import ctypes as c
import hashlib
import shutil
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import threading
import time
import uuid

import psutil


class Item(c.Structure):
    _fields_ = [('name', c.c_wchar_p), ('status', c.c_uint32), ('value', c.c_double)]


def counters(stop, emit, owned):
    pdh = c.WinDLL('pdh')
    query = c.c_void_p()
    if pdh.PdhOpenQueryW(None, 0, c.byref(query)):
        emit(gpu_error='open')
        return
    try:
        paths = {
            'engine': r'\GPU Engine(*)\Utilization Percentage',
            'dedicated': r'\GPU Process Memory(*)\Dedicated Usage',
            'shared': r'\GPU Process Memory(*)\Shared Usage',
        }
        handles = {}
        for key, path in paths.items():
            handle = c.c_void_p()
            if pdh.PdhAddEnglishCounterW(query, path, 0, c.byref(handle)):
                emit(gpu_error=key)
            else:
                handles[key] = handle
        while not stop.is_set():
            status = pdh.PdhCollectQueryData(query)
            values = {}
            for key, handle in handles.items():
                size, count = c.c_uint32(), c.c_uint32()
                pdh.PdhGetFormattedCounterArrayW(handle, 512, c.byref(size), c.byref(count), None)
                if not 0 < size.value <= 16777216:
                    continue
                data = c.create_string_buffer(size.value)
                if pdh.PdhGetFormattedCounterArrayW(handle, 512, c.byref(size), c.byref(count), data):
                    continue
                rows = c.cast(data, c.POINTER(Item))
                sums = {}
                for i in range(count.value):
                    row = rows[i]
                    if row.status > 1 or not row.name:
                        continue
                    pid, _, engine = row.name.partition('_luid_')
                    if pid in owned:
                        sums[engine] = sums.get(engine, 0) + row.value
                values[key] = (max if key == 'engine' else sum)(sums.values()) if sums else None
            emit(gpu=values, status=status, ids=list(owned))
            stop.wait(0.5)
    finally:
        pdh.PdhCloseQuery(query)


def pages(pid, modules=False):
    # QueryWorkingSet reports resident pages. Bit 8 denotes shareable pages.
    kernel = c.WinDLL('kernel32')
    kernel.OpenProcess.restype = c.c_void_p
    handle = c.c_void_p(kernel.OpenProcess(0x410, False, pid))
    if not handle:
        return None
    try:
        buf = (c.c_size_t * 65536)()
        if kernel.K32QueryWorkingSet(handle, buf, c.sizeof(buf)):
            entries = buf[1:1+buf[0]]
            if modules:
                import bisect
                addresses = sorted(p >> 12 for p in entries)
                files = {}
                for region in psutil.Process(pid).memory_maps(grouped=False):
                    lo = int(region.addr, 16) >> 12
                    hi = lo + region.rss // 4096
                    name = Path(region.path).name.lower()
                    if not name.endswith(('.dll', '.exe')):
                        continue
                    size = (bisect.bisect_left(addresses, hi)-bisect.bisect_left(addresses, lo))*4096
                    files[name] = files.get(name, 0) + size
                return files
            return sum(bool(p & 256) for p in entries) * 4096
    finally:
        kernel.CloseHandle(handle)


def run():
    repo = Path(__file__).resolve().parents[2]
    exe = Path(sys.argv[1]).resolve(strict=True)
    live = exe.name == 'halcyon-dev.exe'
    release = next(parent for parent in exe.parents if parent.name == 'release')
    assert release.is_relative_to(repo / 'target')
    if live:
        assert exe.parent == release
    else:
        assert exe.parent == release / 'deps' or exe.is_relative_to(release / 'build' / 'frame-ui')
        assert re.fullmatch(r'frame_ui-[0-9a-f]+\.exe', exe.name)
    assert (release / 'halcyon-worker.exe').is_file()
    root = repo / 'target' / ('p02-' + uuid.uuid4().hex[:16])
    root.mkdir()
    print(root, flush=True)
    env = dict(os.environ, LOCALAPPDATA=str(root), APPDATA=str(root), TEMP=str(root),
               TMP=str(root), HALCYON_PROFILE=root.name)
    env.pop('HALCYON_SOAK', None)
    if '--soak' in sys.argv:
        env['HALCYON_SOAK'] = '1'
    # Pin both files while Cargo can refresh the build cache.
    pair = root / 'release'
    (pair / 'deps').mkdir(parents=True)
    worker = Path(shutil.copy2(release / 'halcyon-worker.exe', pair))
    exe = Path(shutil.copy2(exe, pair if live else pair / 'deps'))
    if live:
        mode = sys.argv[2]
        assert mode in ('Normal', 'Eco', 'Suspended')
        profile = root / ('halcyon-dev-' + root.name)
        profile.mkdir()
        policy = dict(base='Eco' if mode == 'Eco' else 'Normal', apps={}, games=[], key='',
                      background='Enabled', shortcuts='Disabled', wallpaper='Enabled',
                      game='Normal', fullscreen='Normal', battery='Normal', saver='Normal',
                      pressure='Suspended' if mode == 'Suspended' else 'Eco',
                      cpu=100, gpu=100, ram_mb=1048576 if mode == 'Suspended' else 0,
                      low_battery=15, margin=5, ram_margin_mb=512, cooldown=15,
                      dwell=0 if mode == 'Suspended' else 3600)
        doc = dict(profileId=root.name, schemaVersion=1, resume=False, performance=policy,
                   wallpaper=dict(version=1, sync_windows_wallpaper=False,
                                  sync_windows_lockscreen=False, hide_desktop_icons_minutes=0))
        (profile / 'profile.json').write_text(json.dumps(doc))
    hashes = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in [exe, worker]}
    start = time.perf_counter()
    lock = threading.Lock()
    output = (root / 'raw.jsonl').open('w', encoding='utf8')

    def emit(**data):
        with lock:
            print(json.dumps(dict(t=time.perf_counter()-start, **data)), file=output, flush=True)

    args = ['--minimized', '--no-resume', '--seconds', '16'] if live else [
        '--ignored', '--exact', 'app::orchestration::release_measurement', '--nocapture']
    proc = subprocess.Popen([exe, *args], env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, creationflags=subprocess.CREATE_NO_WINDOW)
    parent = psutil.Process(proc.pid)
    emit(root=proc.pid, hashes=hashes, cpus=os.cpu_count(), soak='HALCYON_SOAK' in env)
    stop = threading.Event()
    owned = set()

    def lines():
        for line in proc.stdout:
            emit(line=line.decode(errors='replace').strip())

    reader = threading.Thread(target=lines, daemon=True)
    reader.start()
    gpu = threading.Thread(target=counters, args=(stop, emit, owned), daemon=True)
    gpu.start()
    seen = set()
    last_map = -10
    ready = False
    while proc.poll() is None:
        try:
            if live and not ready:
                log = profile / "logs" / (profile.name + ".log")
                if log.is_file() and 'development smoke transition' in log.read_text():
                    emit(transition=mode)
                    ready = True
            tree = [parent, *parent.children(recursive=True)]
            seen.update(tree[1:])
            rows = []
            for p in tree:
                with p.oneshot():
                    mem = p.memory_info()
                    cpu = p.cpu_times()
                    rows.append(dict(pid=p.pid, name=p.name(), ws=mem.rss, private=mem.private, commit=mem.pagefile,
                                     cpu=cpu.user+cpu.system, threads=p.num_threads(), handles=p.num_handles()))
            owned.clear()
            owned.update('pid_'+str(p.pid) for p in tree)
            emit(tree=rows, shareable=pages(proc.pid) if len(tree)<=2 else None)
            if len(tree) <= 2 and time.perf_counter()-start-last_map > 10:
                last_map = time.perf_counter()-start
                emit(modules=pages(proc.pid, True))
        except psutil.Error as e:
            emit(gap=type(e).__name__)
        stop.wait(0.1)
    stop.set()
    reader.join(3)
    gpu.join(5)
    alive = [p.pid for p in seen if p.is_running()]
    emit(code=proc.returncode, alive=alive, gpu_pending=gpu.is_alive())
    if live:
        lines = [line for log in profile.rglob('*.log') for line in log.read_text().splitlines()
                 if 'development smoke transition' in line]
        print(lines)
        if not lines or not all('mode='+mode in line and 'failed=false' in line for line in lines):
            raise SystemExit('effective mode unverified')
    if proc.returncode or alive or reader.is_alive():
        raise SystemExit(1)


if __name__ == '__main__':
    run()
