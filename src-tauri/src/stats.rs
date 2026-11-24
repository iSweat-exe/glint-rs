//! What Glint itself costs: time to first paint, memory and CPU of the
//! app plus its WebView2 processes (they are children of ours, and most of
//! the memory is there). Shown in Settings › General, so the numbers can be
//! checked and quoted.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use serde::Serialize;
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

static BOOT: OnceLock<Instant> = OnceLock::new();
static VISIBLE_AFTER: OnceLock<Duration> = OnceLock::new();

/// Called first thing in `run()`.
pub fn mark_boot() {
    let _ = BOOT.set(Instant::now());
}

/// Recent dock reaction times (window covered or uncovered → dock hides or
/// shows), newest last.
static REACTIONS: parking_lot::Mutex<Vec<u32>> = parking_lot::Mutex::new(Vec::new());

pub fn record_reaction(took: Duration) {
    let ms = took.as_millis().min(u32::MAX as u128) as u32;
    log::debug!("dock reacted in {ms} ms");
    let mut r = REACTIONS.lock();
    if r.len() >= 32 {
        r.remove(0);
    }
    r.push(ms);
}

/// Median of the recent reaction times.
pub fn median(values: &[u32]) -> Option<u32> {
    let mut v = values.to_vec();
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

/// Called when the dock window is shown for the first time.
pub fn mark_visible() {
    if let Some(boot) = BOOT.get()
        && VISIBLE_AFTER.set(boot.elapsed()).is_ok()
    {
        log::info!(
            "[startup] dock visible after {} ms",
            boot.elapsed().as_millis()
        );
    }
}

/// Our process and every process below it (WebView2 browser, renderers, GPU).
fn family() -> Vec<u32> {
    let me = unsafe { GetCurrentProcessId() };
    let mut parent_of: HashMap<u32, u32> = HashMap::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return vec![me];
        };
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut e).is_ok() {
            loop {
                parent_of.insert(e.th32ProcessID, e.th32ParentProcessID);
                if Process32NextW(snap, &mut e).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    let mut out: HashSet<u32> = HashSet::from([me]);
    // Parents can be listed after their children: repeat until nothing is added.
    loop {
        let before = out.len();
        for (&pid, &parent) in &parent_of {
            if pid != parent && out.contains(&parent) {
                out.insert(pid);
            }
        }
        if out.len() == before {
            break;
        }
    }
    out.into_iter().collect()
}

fn ft(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}

/// (private bytes, cpu time in 100 ns) summed over `pids`.
fn sample(pids: &[u32]) -> (u64, u64) {
    let (mut bytes, mut cpu) = (0u64, 0u64);
    for &pid in pids {
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
                continue;
            };
            let mut mem = PROCESS_MEMORY_COUNTERS_EX {
                cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
                ..Default::default()
            };
            if GetProcessMemoryInfo(
                h,
                &mut mem as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
                mem.cb,
            )
            .is_ok()
            {
                bytes += mem.PrivateUsage as u64;
            }
            let (mut c, mut e, mut k, mut u) = (
                FILETIME::default(),
                FILETIME::default(),
                FILETIME::default(),
                FILETIME::default(),
            );
            if GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u).is_ok() {
                cpu += ft(k) + ft(u);
            }
            let _ = CloseHandle(h);
        }
    }
    (bytes, cpu)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStats {
    /// Process start to dock on screen, if it has been shown yet.
    startup_ms: Option<u64>,
    /// Private memory of the app and its WebView2 processes.
    memory_bytes: u64,
    /// Share of the whole machine (all cores), averaged over the sample window.
    cpu_percent: f64,
    processes: usize,
    /// Median time for the dock to hide or show after a window covered or
    /// uncovered it (recent events), if any happened yet.
    reaction_ms: Option<u32>,
}

const WINDOW: Duration = Duration::from_millis(1000);

#[tauri::command]
pub async fn app_stats() -> Result<AppStats, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let pids = family();
        let (_, cpu0) = sample(&pids);
        let t0 = Instant::now();
        std::thread::sleep(WINDOW);
        let (bytes, cpu1) = sample(&pids);
        let wall = t0.elapsed().as_secs_f64();
        let mut si = SYSTEM_INFO::default();
        unsafe { GetSystemInfo(&mut si) };
        let cores = si.dwNumberOfProcessors.max(1) as f64;
        let cpu = cpu1.saturating_sub(cpu0) as f64 / 1e7 / wall / cores * 100.0;
        AppStats {
            startup_ms: VISIBLE_AFTER.get().map(|d| d.as_millis() as u64),
            memory_bytes: bytes,
            cpu_percent: (cpu * 10.0).round() / 10.0,
            processes: pids.len(),
            reaction_ms: median(&REACTIONS.lock()),
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::median;

    #[test]
    fn median_of_reactions() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[90]), Some(90));
        assert_eq!(
            median(&[300, 85, 90]),
            Some(90),
            "one slow outlier does not move it"
        );
    }
}
