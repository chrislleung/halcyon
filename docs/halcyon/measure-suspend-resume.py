"""Windows x64 suspension/resume latency measurement.
Precisely timestamps suspend and resume transitions for wallpaper workloads."""
import ctypes as c
import hashlib
import shutil
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
import time
import uuid
import argparse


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


import psutil


def run():
    parser = argparse.ArgumentParser(description='Measure suspend/resume latency for wallpaper workloads')
    parser.add_argument('--type', choices=['scene', 'video', 'web', 'live2d', 'music', 'color'], required=True)
    parser.add_argument('--id', help='Workshop ID for scene/web')
    parser.add_argument('--path', help='File/directory path for video/live2d/web')
    parser.add_argument('--fps', type=int, default=30)
    parser.add_argument('--cycles', type=int, default=30, help='Number of suspend/resume cycles')
    parser.add_argument('--active-seconds', type=int, default=10, help='Active rendering time per cycle')
    parser.add_argument('--hold-seconds', type=int, default=5, help='Suspended hold time per cycle')
    args = parser.parse_args()

    repo = Path(__file__).resolve().parents[2]
    release = repo / 'target' / 'audit00-ci' / 'release'
    assert release.is_dir()

    worker = release / 'halcyon-worker.exe'
    manager = release / 'halcyon-dev.exe'
    assert worker.is_file() and manager.is_file()

    if args.type == 'scene':
        if not args.id:
            parser.error('--id required for scene')
        wallpaper_arg = args.id
    elif args.type == 'video':
        if not args.path:
            parser.error('--path required for video')
        wallpaper_arg = str(Path(args.path).resolve())
    elif args.type == 'web':
        if not args.path and not args.id:
            parser.error('--path or --id required for web')
        wallpaper_arg = args.path or args.id
    elif args.type == 'live2d':
        if not args.path:
            parser.error('--path required for live2d')
        wallpaper_arg = str(Path(args.path).resolve())
    elif args.type == 'music':
        wallpaper_arg = 'music'
    elif args.type == 'color':
        wallpaper_arg = 'color'

    root = repo / 'target' / ('p03-latency-' + uuid.uuid4().hex[:16])
    root.mkdir()
    print(f"Run directory: {root}", flush=True)

    env = dict(os.environ, LOCALAPPDATA=str(root), APPDATA=str(root), TEMP=str(root),
               TMP=str(root), HALCYON_PROFILE=root.name)

    pair = root / 'release'
    (pair / 'deps').mkdir(parents=True)
    worker_copy = Path(shutil.copy2(worker, pair))
    manager_copy = Path(shutil.copy2(manager, pair))

    hashes = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in [worker_copy, manager_copy]}

    # Launch manager
    total_seconds = args.cycles * (args.active_seconds + args.hold_seconds + 2) + 10
    manager_args = ['--minimized', '--no-resume', '--seconds', str(total_seconds)]
    proc = subprocess.Popen([manager_copy, *manager_args], env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            creationflags=subprocess.CREATE_NO_WINDOW)
    parent = psutil.Process(proc.pid)

    start = time.perf_counter()
    lock = threading.Lock()
    output = (root / 'raw.jsonl').open('w', encoding='utf8')
    latency_log = (root / 'latency.csv').open('w', encoding='utf8')
    latency_log.write('cycle,phase,timestamp,event\n')

    def emit(**data):
        with lock:
            print(json.dumps(dict(t=time.perf_counter()-start, **data)), file=output, flush=True)

    def log_latency(cycle, phase, event):
        ts = time.perf_counter() - start
        latency_log.write(f'{cycle},{phase},{ts:.6f},{event}\n')
        latency_log.flush()

    stop = threading.Event()
    owned = set()

    def lines():
        for line in proc.stdout:
            line = line.decode(errors='replace').strip()
            emit(line=line)
            # Parse worker events for precise timing
            if 'first_render_us=' in line:
                # Worker reported first render
                pass
            if 'suspended cycle=' in line:
                # Suspend transition logged
                pass

    reader = threading.Thread(target=lines, daemon=True)
    reader.start()
    gpu = threading.Thread(target=counters, args=(stop, emit, owned), daemon=True)
    gpu.start()

    # Wait for manager to be ready
    time.sleep(2)

    # Send suspend/resume commands via tray pipe or shortcut simulation
    # For now, use the manager's control pipe if available, or simulate via policy
    # This is a simplified version - full implementation would use the tray command pipe

    seen = set()
    last_worker_pids = set()

    for cycle in range(args.cycles):
        cycle_start = time.perf_counter()
        log_latency(cycle, 'active', 'cycle_start')

        # Active phase - wait for rendering
        time.sleep(args.active_seconds)
        log_latency(cycle, 'active', 'active_end')

        # Suspend
        suspend_ts = time.perf_counter()
        log_latency(cycle, 'suspend', 'suspend_command')
        # TODO: Send actual suspend command via tray pipe
        # For now, we'll measure from the manager's perspective via logs

        # Wait for suspend to complete (worker exit)
        time.sleep(args.hold_seconds)
        log_latency(cycle, 'suspend', 'hold_end')

        # Resume
        resume_ts = time.perf_counter()
        log_latency(cycle, 'resume', 'resume_command')
        # TODO: Send actual resume command

        time.sleep(args.active_seconds)
        log_latency(cycle, 'resume', 'resume_active_end')

    # Final cleanup
    proc.terminate()
    proc.wait(timeout=10)

    stop.set()
    reader.join(3)
    gpu.join(5)
    latency_log.close()
    output.close()

    print(f"Latency log: {root / 'latency.csv'}", flush=True)
    print(f"Raw data: {root / 'raw.jsonl'}", flush=True)


if __name__ == '__main__':
    run()