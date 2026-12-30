"""Reduce completed measure-release.py output to per-cycle CSV."""
import csv
import json
from pathlib import Path
import re
import sys

root = Path(sys.argv[1])
data = [json.loads(line) for line in (root / "raw.jsonl").read_text().splitlines()]
meta = data[0]
assert data[-1]["code"] == 0 and not data[-1]["alive"]
soak = meta["soak"]
events = [(r["t"], r["line"]) for r in data if "line" in r]
live = "halcyon-dev.exe" in meta["hashes"]
assert live or any("1 passed" in line for _, line in events)
samples = [r for r in data if "tree" in r]
output = []


def window(lo, hi, count):
    rows = [r for r in samples if lo <= r["t"] < hi]
    assert rows, (lo, hi)
    if 'name' in rows[0]['tree'][0]:
        roles = [p['name'] for p in rows[0]['tree'] if p['name'].lower() != 'conhost.exe']
        assert len(roles) == count and (count == 1 or 'halcyon-worker.exe' in roles)
        count = len(rows[0]['tree'])
    else:
        # First soak recorded one console per root without image names.
        count *= 2
    assert all(len(r['tree']) == count for r in rows)
    assert len({tuple(p["pid"] for p in r["tree"]) for r in rows}) == 1
    def total(r, key):
        return sum(p[key] for p in r["tree"])
    def peak(key):
        return max(total(r, key) for r in rows)
    dt = rows[-1]["t"] - rows[0]["t"]
    cpu = 100*(total(rows[-1], "cpu")-total(rows[0], "cpu"))/dt if dt else None
    ids = {"pid_"+str(p["pid"]) for p in rows[0]["tree"]}
    gpu = [r["gpu"] for r in data if "gpu" in r and lo <= r["t"] < hi
           and r["status"] == 0 and set(r["ids"]) == ids]
    stats = dict(samples=len(rows), seconds=dt, cpu=cpu, system=cpu/meta["cpus"] if dt else None,
                 processes=count, shareable=rows[-1]["shareable"])
    for k in ("ws", "private", "commit", "threads", "handles"):
        stats[k] = peak(k)
    for k in ("engine", "dedicated", "shared"):
        valid = [r[k] for r in gpu if r.get(k) is not None]
        stats[k+"_n"] = len(valid)
        stats[k] = sum(valid)/len(valid) if valid else None
    return stats


if live:
    transition = next(r for r in data if 'transition' in r)
    mode = transition['transition']
    assert transition['t'] < 4
    logs = [l for p in root.glob("halcyon-dev-*/logs/*.log") for l in p.read_text().splitlines()
            if 'development smoke transition' in l]
    assert logs and all('mode='+mode in l and 'failed=false' in l for l in logs)
    output.append(dict(mode=mode, observed_s=transition['t'], **window(4, 14, 1)))

for i in range(0 if live else 100 if soak else 10):
    def event(prefix):
        return next((t, line) for t, line in events if line.startswith(prefix))
    t0, mode = event(f"cycle={i} ")
    first, latency = next((t, l) for t, l in events if t >= t0 and l.startswith("first_render_us="))
    hold, unload = event(f"suspended cycle={i} ")
    end, _ = event(f"end={i}")
    base = dict(cycle=i, mode=mode.split('"')[1], first_us=int(latency.split("=")[1]),
                unload_us=int(unload.split("=")[-1]))
    if not soak:
        lo, hi = first+2, first+10
        draws = [list(map(int, re.findall(r"\d+", l))) for t, l in events
                 if lo <= t < hi and l.startswith("delivery ")]
        assert len(draws) >= 2
        rate = (draws[-1][1]-draws[0][1])*1e6/(draws[-1][0]-draws[0][0])
        output.append(dict(**base, state="active", draws_s=rate, **window(lo, hi, 2)))
    lo, hi = (hold+.04, end) if soak else (hold+1, hold+5)
    output.append(dict(**base, state="hold", draws_s=None, **window(lo, hi, 1)))

with (root / "cycles.csv").open("w", newline="") as f:
    writer = csv.DictWriter(f, fieldnames=output[0])
    writer.writeheader()
    writer.writerows(output)
