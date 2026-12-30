//! One query per manager. No per-process enumeration or injection.
use super::*;
use windows::{
    Win32::{
        Foundation::FILETIME,
        System::{Performance::*, Power::*, SystemInformation::*, Threading::GetSystemTimes},
    },
    core::{PCWSTR, w},
};
pub fn now() -> u64 {
    // SAFETY: Reads the boot clock without pointers.
    unsafe { GetTickCount64() / 1000 }
}
struct Gpu(PDH_HQUERY, PDH_HCOUNTER);

#[cfg(test)]
pub(crate) fn measure_gpu(child: u32) -> impl Fn() -> Option<u32> {
    let query = Gpu::open();
    let prefixes = [
        format!("pid_{child}_"),
        format!("pid_{}_", std::process::id()),
    ];
    let sample = move || {
        query
            .as_ref()?
            .sample(|name| prefixes.iter().any(|p| name.starts_with(p)))
    };
    sample();
    sample
}
impl Drop for Gpu {
    fn drop(&mut self) {
        // SAFETY: This owner closes its unique query and all attached counters.
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}
impl Gpu {
    fn open() -> Option<Self> {
        let mut q = PDH_HQUERY::default();
        // SAFETY: Output slots are writable. The static counter path outlives the call.
        unsafe {
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut q) != 0 {
                return None;
            }
            let mut g = Self(q, PDH_HCOUNTER::default());
            (PdhAddEnglishCounterW(q, w!(r"\GPU Engine(*)\Utilization Percentage"), 0, &mut g.1)
                == 0)
                .then_some(g)
        }
    }
    fn sample(&self, include: impl Fn(&str) -> bool) -> Option<u32> {
        let (mut bytes, mut count) = (0, 0);
        // SAFETY: PDH owns the counter. Allocate the requested aligned buffer, including
        // trailing instance strings. Read only complete successful DOUBLE records.
        unsafe {
            if PdhCollectQueryData(self.0) != 0
                || PdhGetFormattedCounterArrayW(
                    self.1,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    None,
                ) != PDH_MORE_DATA
                || bytes > 4 * 1024 * 1024
            {
                return None;
            }
            let mut rows = vec![
                PDH_FMT_COUNTERVALUE_ITEM_W::default();
                (bytes as usize).div_ceil(size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>())
            ];
            if PdhGetFormattedCounterArrayW(
                self.1,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                Some(rows.as_mut_ptr()),
            ) != 0
            {
                return None;
            }
            // One engine can be busy on behalf of several processes. Group the
            // PDH instance suffix (adapter LUID, physical adapter, engine and type).
            let mut loads = BTreeMap::<String, f64>::new();
            for row in rows.get(..count as usize)? {
                if row.FmtValue.CStatus > 1 || row.szName.is_null() {
                    continue;
                }
                let Ok(name) = row.szName.to_string() else {
                    continue;
                };
                if include(&name)
                    && let Some((_, engine)) = name.split_once("_luid_")
                {
                    *loads.entry(engine.to_owned()).or_default() +=
                        row.FmtValue.Anonymous.doubleValue;
                }
            }
            loads
                .values()
                .map(|v| v.round().clamp(0., 100.) as u32)
                .max()
        }
    }
}
// A cold driver query can take seconds. Do not block the STA or build a queue
// of missed samples. Disconnection cancels pending work and drops the query.
struct GpuSource {
    worker: std::thread::JoinHandle<()>,
    request: std::sync::mpsc::SyncSender<()>,
    result: std::sync::mpsc::Receiver<Option<u32>>,
}
impl GpuSource {
    fn start() -> Option<Self> {
        let (request, rx) = std::sync::mpsc::sync_channel(1);
        let (tx, result) = std::sync::mpsc::sync_channel(1);
        let worker = std::thread::Builder::new()
            .name("gpu-pressure".into())
            .spawn(move || {
                let Some(query) = Gpu::open() else {
                    tracing::warn!("GPU pressure unavailable");
                    return;
                };
                while rx.recv().is_ok() {
                    if tx.send(query.sample(|_| true)).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self {
            request,
            result,
            worker,
        })
    }
}
#[derive(Default)]
pub struct Sampler {
    cpu: Option<(u64, u64)>,
    gpu: Option<GpuSource>,
    retiring: crate::lifecycle::Tasks,
    retry: u64,
}
impl Sampler {
    pub(crate) fn disconnect(&mut self) {
        self.cpu = None;
        self.retry = 0;
        if let Some(source) = self.gpu.take() {
            drop(source.request);
            drop(source.result);
            self.retiring.track(source.worker);
        }
    }
    pub(crate) fn finish_shutdown(&mut self) -> bool {
        self.disconnect();
        self.retiring.drain(std::time::Duration::from_millis(250))
    }
    pub(crate) fn drained(&mut self) -> bool {
        self.retiring.drain(std::time::Duration::ZERO)
    }

    pub fn sample(&mut self, f: &mut Facts, s: &Settings) {
        use frame_desktop_host::pause;
        let query_name = !s.apps.is_empty() || (s.game != Mode::Normal && !s.games.is_empty());
        let (window, name) = if s.fullscreen != Mode::Normal || query_name {
            pause::sample_foreground_window(&Default::default(), query_name)
        } else {
            (None, None)
        };
        f.exe = name.map(|v| v.to_lowercase());
        f.fullscreen = s.fullscreen != Mode::Normal
            && window.is_some_and(|(_, r)| {
                frame_desktop_host::enumerate_monitors()
                    .unwrap_or_default()
                    .iter()
                    .any(|m| m.bounds.is_covered_by(r, 2))
            });
        f.cpu = None;
        let mut power = SYSTEM_POWER_STATUS::default();
        let mut memory = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        let (mut idle, mut kernel, mut user) = Default::default();
        let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
        // SAFETY: All outputs are initialized local structs of the required ABI sizes.
        unsafe {
            if GetSystemPowerStatus(&mut power).is_ok() {
                f.saver = power.SystemStatusFlag == 1;
                f.battery = power.ACLineStatus == 0;
                f.charge = (power.BatteryLifePercent <= 100)
                    .then_some(u32::from(power.BatteryLifePercent));
            }
            if s.pressure == Mode::Normal {
                f.ram_mb = None;
                f.gpu = None;
                self.disconnect();
                self.retiring.reap();
                return;
            }
            f.ram_mb = GlobalMemoryStatusEx(&mut memory)
                .ok()
                .map(|()| (memory.ullAvailPhys >> 20) as u32);
            if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
                let total = ticks(kernel) + ticks(user);
                let idle = ticks(idle);
                f.cpu = self.cpu.replace((total, idle)).and_then(|(t, i)| {
                    let dt = total.saturating_sub(t);
                    (dt > 0).then(|| (dt.saturating_sub(idle.saturating_sub(i)) * 100 / dt) as u32)
                });
            } else {
                self.cpu = None;
            }
        }
        if self.gpu.is_none() && now() >= self.retry && self.drained() {
            self.gpu = GpuSource::start();
            self.retry = now() + 60;
            if self.gpu.is_none() {
                tracing::warn!("GPU pressure counter unavailable")
            }
        }
        f.gpu = None;
        if let Some(g) = self.gpu.as_ref() {
            f.gpu = g.result.try_recv().ok().flatten();
            if matches!(
                g.request.try_send(()),
                Err(std::sync::mpsc::TrySendError::Disconnected(_))
            ) {
                self.disconnect();
                self.retry = now() + 60;
            }
        }
    }
}

#[cfg(test)]
#[test]
fn retiring_query_remains_owned_until_completion() {
    use std::sync::mpsc;
    let (request, rx) = mpsc::sync_channel(1);
    let (_tx, result) = mpsc::sync_channel(1);
    let (release, done) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        assert!(rx.recv().is_err());
        done.recv().unwrap();
    });
    let mut sampler = Sampler {
        gpu: Some(GpuSource {
            request,
            result,
            worker,
        }),
        ..Default::default()
    };
    sampler.disconnect();
    sampler.disconnect();
    assert!(!sampler.drained());
    assert!(!sampler.finish_shutdown());
    assert!(!sampler.drained());
    release.send(()).unwrap();
    assert!(sampler.retiring.drain(std::time::Duration::from_secs(2)));
    assert!(sampler.finish_shutdown());
    assert!(sampler.drained());
}

#[cfg(test)]
#[test]
fn disabled_inputs_clear_stale_results_and_skip_query() {
    let settings = Settings {
        fullscreen: Mode::Normal,
        pressure: Mode::Normal,
        ..Default::default()
    };
    let mut sampler = Sampler {
        cpu: Some((1, 1)),
        ..Default::default()
    };
    let mut facts = Facts {
        cpu: Some(90),
        gpu: Some(99),
        ram_mb: Some(10),
        fullscreen: true,
        exe: Some("old.exe".into()),
        ..Default::default()
    };
    sampler.sample(&mut facts, &settings);
    assert!(sampler.gpu.is_none() && sampler.cpu.is_none());
    assert!(facts.cpu.is_none() && facts.gpu.is_none() && facts.ram_mb.is_none());
    assert!(!facts.fullscreen && facts.exe.is_none());
}
