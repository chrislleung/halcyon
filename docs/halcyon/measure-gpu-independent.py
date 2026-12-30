"""Independent Windows GPU observation and attribution.
Validates GPU counters on active workload, then observes suspended state.
Distinguishes absent counters from verified zero rendering."""
import ctypes as c
import json
import os
import sys
import threading
import time
import argparse


class Item(c.Structure):
    _fields_ = [('name', c.c_wchar_p), ('status', c.c_uint32), ('value', c.c_double)]


def run():
    parser = argparse.ArgumentParser(description='Independent GPU observer for Halcyon wallpaper workloads')
    parser.add_argument('--validate-active', action='store_true',
                        help='Validate observer on active workload (requires --pid)')
    parser.add_argument('--observe-suspended', action='store_true',
                        help='Observe suspended state (requires --pids)')
    parser.add_argument('--pid', type=int, help='Single PID to observe (for validation)')
    parser.add_argument('--pids', help='Comma-separated PIDs to observe (for suspended)')
    parser.add_argument('--duration', type=int, default=60, help='Observation duration in seconds')
    parser.add_argument('--interval', type=float, default=0.5, help='Sample interval in seconds')
    args = parser.parse_args()

    if args.validate_active and not args.pid:
        parser.error('--validate-active requires --pid')
    if args.observe_suspended and not args.pids:
        parser.error('--observe-suspended requires --pids')

    target_pids = set()
    if args.pid:
        target_pids.add(f'pid_{args.pid}')
    if args.pids:
        target_pids.update(f'pid_{pid.strip()}' for pid in args.pids.split(','))

    pdh = c.WinDLL('pdh')
    query = c.c_void_p()
    if pdh.PdhOpenQueryW(None, 0, c.byref(query)):
        print(json.dumps(dict(error='pdh_open_failed')), flush=True)
        sys.exit(1)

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
                print(json.dumps(dict(error=f'pdh_add_counter_failed_{key}')), flush=True)
            else:
                handles[key] = handle

        if not handles:
            print(json.dumps(dict(error='no_valid_counters')), flush=True)
            sys.exit(1)

        start = time.perf_counter()
        validated = False
        zero_confirmed = False

        print(json.dumps(dict(event='observer_start', target_pids=list(target_pids),
                            mode='validate' if args.validate_active else 'observe',
                            timestamp=0.0)), flush=True)

        while time.perf_counter() - start < args.duration:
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
                    if pid in target_pids:
                        sums[engine] = sums.get(engine, 0) + row.value
                values[key] = (max if key == 'engine' else sum)(sums.values()) if sums else None

            # Validation logic
            if args.validate_active and not validated:
                engine_val = values.get('engine')
                if engine_val is not None and engine_val > 0.1:
                    validated = True
                    print(json.dumps(dict(event='validation_passed', engine_pct=engine_val,
                                        timestamp=time.perf_counter()-start)), flush=True)
                elif engine_val is not None and engine_val == 0:
                    print(json.dumps(dict(event='validation_zero', engine_pct=0.0,
                                        timestamp=time.perf_counter()-start)), flush=True)
                else:
                    print(json.dumps(dict(event='validation_unavailable',
                                        timestamp=time.perf_counter()-start)), flush=True)

            # Suspended observation logic
            if args.observe_suspended:
                engine_val = values.get('engine')
                dedicated_val = values.get('dedicated')
                shared_val = values.get('shared')

                if engine_val is not None:
                    if engine_val > 0.1:
                        zero_confirmed = False
                        print(json.dumps(dict(event='gpu_active', engine_pct=engine_val,
                                            dedicated_mb=dedicated_val/1024/1024 if dedicated_val else None,
                                            shared_mb=shared_val/1024/1024 if shared_val else None,
                                            timestamp=time.perf_counter()-start)), flush=True)
                    elif engine_val == 0:
                        if not zero_confirmed:
                            zero_confirmed = True
                            print(json.dumps(dict(event='gpu_zero_confirmed',
                                                timestamp=time.perf_counter()-start)), flush=True)
                else:
                    print(json.dumps(dict(event='gpu_unavailable',
                                        timestamp=time.perf_counter()-start)), flush=True)

            time.sleep(args.interval)

        # Final summary
        if args.validate_active:
            print(json.dumps(dict(event='validation_complete', validated=validated)), flush=True)
        if args.observe_suspended:
            print(json.dumps(dict(event='observation_complete', zero_confirmed=zero_confirmed)), flush=True)

    finally:
        pdh.PdhCloseQuery(query)


if __name__ == '__main__':
    run()