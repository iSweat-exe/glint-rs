// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! CPU, memory, GPU, battery, network, storage, temperatures.

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use glint_core::feed::Feed;
use glint_platform::registry;
use glint_platform::text::{pcwstr, wide};
use parking_lot::Mutex;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::System::WindowsProgramming::DRIVE_FIXED;

use crate::sensors::{self, GpuCounters, Sensor};

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// 0..1.
    pub cpu: f32,
    pub cpu_name: String,
    pub cpu_temp: Option<f32>,
    pub memory_used_gb: f32,
    pub memory_total_gb: f32,
    pub gpu: Option<Gpu>,
    pub battery: Option<Battery>,
    pub net_down_kbps: f32,
    pub net_up_kbps: f32,
    /// The Windows drive first.
    pub disks: Vec<Disk>,
    /// The last samples, the newest last: the CPU (0..1), the download and
    /// the upload (KB per second).
    pub cpu_history: Vec<f32>,
    pub net_history: Vec<(f32, f32)>,
    /// The last minute, a sample every `SAMPLE_SECS`, the newest last: the
    /// CPU, the memory and the GPU (0..1), the download plus the upload
    /// (KB per second).
    pub cpu_minute: Vec<f32>,
    pub memory_minute: Vec<f32>,
    pub gpu_minute: Vec<f32>,
    pub net_minute: Vec<f32>,
}

/// Seconds between two samples.
pub const SAMPLE_SECS: u32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Gpu {
    pub name: String,
    /// 0..1.
    pub load: f32,
    pub temp: Option<f32>,
    /// Memory of its own in use and in all, GB (none for an integrated one).
    pub memory_gb: Option<(f32, f32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Battery {
    pub level: f32,
    pub charging: bool,
    /// Plugged in (charging or full).
    pub plugged: bool,
    /// Windows' battery saver is on.
    pub saver: bool,
    pub minutes_left: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Disk {
    pub name: String,
    pub used_gb: f32,
    pub total_gb: f32,
}

static FEED: Feed<Snapshot> = Feed::new("system", Duration::from_secs(2), read).releasing(release);

// The graphics card's counters and the temperatures cost memory to open: they
// are read only while a view asks for them, besides the rest.
static GPU_ASKED: Mutex<Option<Instant>> = Mutex::new(None);
static TEMPS_ASKED: Mutex<Option<Instant>> = Mutex::new(None);
/// Asked for within this: still shown.
const ASKED: Duration = Duration::from_secs(10);

/// The view shows the graphics card: read it too.
pub fn want_gpu() {
    want(&GPU_ASKED);
}

/// The view shows temperatures: read them too.
pub fn want_temperatures() {
    want(&TEMPS_ASKED);
}

fn want(asked: &Mutex<Option<Instant>>) {
    let new = !recent(asked);
    *asked.lock() = Some(Instant::now());
    if new {
        FEED.refresh();
    }
}

fn recent(asked: &Mutex<Option<Instant>>) -> bool {
    asked.lock().is_some_and(|at| at.elapsed() < ASKED)
}

/// Temperatures are slow to ask: every so often.
const TEMPS_EVERY: Duration = Duration::from_secs(10);
/// And seldom where nothing gives one (no monitoring program runs, and no
/// sensor of the board's is believable).
const TEMPS_ABSENT: Duration = Duration::from_secs(120);

struct Temps {
    read_at: Option<Instant>,
    cpu: Option<f32>,
    sensors: Vec<Sensor>,
}

impl Temps {
    fn due(&self) -> bool {
        let every = if self.cpu.is_none() && self.sensors.is_empty() {
            TEMPS_ABSENT
        } else {
            TEMPS_EVERY
        };
        self.read_at.is_none_or(|at| at.elapsed() >= every)
    }
}

static TEMPS: Mutex<Temps> = Mutex::new(Temps {
    read_at: None,
    cpu: None,
    sensors: Vec::new(),
});
/// Opened on first use (`None` inside: no hardware GPU).
static GPU: Mutex<Option<Option<GpuCounters>>> = Mutex::new(None);
/// The CPU's and the network's last samples.
static HISTORY: Mutex<(Vec<f32>, Vec<(f32, f32)>)> = Mutex::new((Vec::new(), Vec::new()));
/// The last minute: CPU, memory, GPU, network.
static MINUTE: Mutex<[Vec<f32>; 4]> = Mutex::new([Vec::new(), Vec::new(), Vec::new(), Vec::new()]);

/// Closes the graphics card's counters; its absence is remembered.
fn close_gpu() {
    let mut gpu = GPU.lock();
    if matches!(*gpu, Some(Some(_))) {
        *gpu = None;
    }
}

/// Nothing shows the PC any more: what was opened and collected goes.
fn release() {
    close_gpu();
    *HISTORY.lock() = (Vec::new(), Vec::new());
    *MINUTE.lock() = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
}

/// Whether the PC has a battery, asked once a minute: without one, nothing
/// needs reading for it.
pub fn has_battery() -> bool {
    static KNOWN: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    let mut known = KNOWN.lock();
    match *known {
        Some((at, has)) if at.elapsed() < Duration::from_secs(60) => has,
        _ => {
            let has = battery().is_some();
            *known = Some((Instant::now(), has));
            has
        }
    }
}

/// The PC now, read every two seconds while a view shows it.
pub fn snapshot() -> Option<Arc<Snapshot>> {
    FEED.get()
}

const GB: f64 = 1024.0 * 1024.0 * 1024.0;

fn read() -> Result<Snapshot, String> {
    let (cpu_temp, sensors) = if recent(&TEMPS_ASKED) {
        let mut t = TEMPS.lock();
        if t.due() {
            t.sensors = sensors::monitor_temperatures();
            t.cpu = sensors::cpu_temperature(&t.sensors).map(|c| c as f32);
            t.read_at = Some(Instant::now());
        }
        (t.cpu, t.sensors.clone())
    } else {
        (None, Vec::new())
    };
    let gpu = if recent(&GPU_ASKED) {
        GPU.lock()
            .get_or_insert_with(GpuCounters::new)
            .as_ref()
            .map(|g| g.read(&sensors))
    } else {
        close_gpu();
        None
    };
    let (memory_used_gb, memory_total_gb) = memory().ok_or("memory: no answer")?;
    let (net_down_kbps, net_up_kbps) = network();
    let cpu = cpu();
    let (cpu_history, net_history) = {
        let mut h = HISTORY.lock();
        push(&mut h.0, cpu, 24);
        push(&mut h.1, (net_down_kbps, net_up_kbps), 40);
        h.clone()
    };
    let minute = {
        let mut m = MINUTE.lock();
        let samples = (60 / SAMPLE_SECS) as usize;
        push(&mut m[0], cpu, samples);
        push(
            &mut m[1],
            memory_used_gb / memory_total_gb.max(0.1),
            samples,
        );
        match &gpu {
            Some(g) => push(&mut m[2], g.load, samples),
            // Not read: a graph with a hole would tell the wrong times.
            None => m[2].clear(),
        }
        push(&mut m[3], net_down_kbps + net_up_kbps, samples);
        m.clone()
    };
    let [cpu_minute, memory_minute, gpu_minute, net_minute] = minute;
    Ok(Snapshot {
        cpu,
        cpu_name: cpu_name(),
        cpu_temp,
        memory_used_gb,
        memory_total_gb,
        gpu,
        battery: battery(),
        net_down_kbps,
        net_up_kbps,
        disks: disks(),
        cpu_history,
        net_history,
        cpu_minute,
        memory_minute,
        gpu_minute,
        net_minute,
    })
}

/// Keeps the last `n` values.
fn push<T>(list: &mut Vec<T>, value: T, n: usize) {
    list.push(value);
    if list.len() > n {
        list.remove(0);
    }
}

pub(crate) fn ticks(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}

/// (idle, kernel, user) since Windows started.
fn times() -> Option<(u64, u64, u64)> {
    let (mut idle, mut kernel, mut user) = Default::default();
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    Some((ticks(idle), ticks(kernel), ticks(user)))
}

/// CPU use since the previous call (over a moment, the first time), 0..1.
fn cpu() -> f32 {
    static PREVIOUS: Mutex<Option<((u64, u64, u64), Instant)>> = Mutex::new(None);
    let mut previous = PREVIOUS.lock();
    // An old reading would average over the time nothing was shown.
    let recent = previous.filter(|p| p.1.elapsed() < Duration::from_secs(10));
    let before = match recent {
        Some((before, _)) => before,
        None => {
            let Some(t) = times() else { return 0.0 };
            std::thread::sleep(Duration::from_millis(150));
            t
        }
    };
    let Some(after) = times() else { return 0.0 };
    *previous = Some((after, Instant::now()));
    let idle = after.0.saturating_sub(before.0) as f64;
    // The kernel's time includes the idle time.
    let total = (after.1.saturating_sub(before.1) + after.2.saturating_sub(before.2)) as f64;
    if total <= 0.0 {
        0.0
    } else {
        ((total - idle) / total).clamp(0.0, 1.0) as f32
    }
}

fn cpu_name() -> String {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        registry::machine_string(
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "ProcessorNameString",
        )
        .unwrap_or_default()
        .trim()
        .to_string()
    })
    .clone()
}

/// (used, total).
fn memory() -> Option<(f32, f32)> {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    let used = m.ullTotalPhys - m.ullAvailPhys;
    Some((
        (used as f64 / GB) as f32,
        (m.ullTotalPhys.max(1) as f64 / GB) as f32,
    ))
}

fn battery() -> Option<Battery> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    // 128 = no battery, 255 = unknown.
    if s.BatteryFlag == 128 || s.BatteryFlag == 255 || s.BatteryLifePercent > 100 {
        return None;
    }
    Some(Battery {
        level: f32::from(s.BatteryLifePercent) / 100.0,
        charging: s.BatteryFlag & 8 != 0 || s.ACLineStatus == 1,
        plugged: s.ACLineStatus == 1,
        saver: s.SystemStatusFlag == 1,
        minutes_left: (s.BatteryLifeTime != u32::MAX).then_some(s.BatteryLifeTime / 60),
    })
}

/// The fixed drives, Windows' first.
fn disks() -> Vec<Disk> {
    let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let drives = unsafe { GetLogicalDrives() };
    let mut names: Vec<String> = (0..26u8)
        .filter(|i| drives & (1 << i) != 0)
        .map(|i| format!("{}:", (b'A' + i) as char))
        .collect();
    names.sort_by_key(|n| !n.eq_ignore_ascii_case(&system));
    names.into_iter().filter_map(disk).collect()
}

fn disk(name: String) -> Option<Disk> {
    let root = wide(&format!("{name}\\"));
    let (mut free, mut total) = (0u64, 0u64);
    unsafe {
        if GetDriveTypeW(pcwstr(&root)) != DRIVE_FIXED {
            return None;
        }
        GetDiskFreeSpaceExW(pcwstr(&root), Some(&mut free), Some(&mut total), None).ok()?;
    }
    (total > 0).then(|| Disk {
        name,
        used_gb: (total.saturating_sub(free) as f64 / GB) as f32,
        total_gb: (total as f64 / GB) as f32,
    })
}

/// Bytes received and sent so far by the physical adapters.
fn network_totals() -> Option<(u64, u64)> {
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return None;
        }
        let rows =
            std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let mut totals = (0u64, 0u64);
        for r in rows {
            let hardware = r.InterfaceAndOperStatusFlags._bitfield & 1 != 0;
            if hardware && r.OperStatus == IfOperStatusUp {
                totals.0 += r.InOctets;
                totals.1 += r.OutOctets;
            }
        }
        FreeMibTable(table as *const _);
        Some(totals)
    }
}

/// Download and upload since the previous call, KB per second.
fn network() -> (f32, f32) {
    static PREVIOUS: Mutex<Option<((u64, u64), Instant)>> = Mutex::new(None);
    let Some(now) = network_totals() else {
        return (0.0, 0.0);
    };
    let at = Instant::now();
    let Some((before, then)) = PREVIOUS.lock().replace((now, at)) else {
        return (0.0, 0.0);
    };
    let seconds = (at - then).as_secs_f64().max(0.2);
    let rate = |a: u64, b: u64| (a.saturating_sub(b) as f64 / 1024.0 / seconds) as f32;
    (rate(now.0, before.0), rate(now.1, before.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_pc_is_read() {
        let s = read().unwrap();
        assert!(s.memory_total_gb > 0.5 && s.memory_used_gb <= s.memory_total_gb);
        assert!((0.0..=1.0).contains(&s.cpu));
        assert!(!s.cpu_name.is_empty());
        assert!(s.disks[0].total_gb > 1.0);
    }
}
