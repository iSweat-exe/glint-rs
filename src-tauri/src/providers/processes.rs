//! `processes` provider: the apps using the most CPU and memory right now,
//! grouped by executable and added up the way Task Manager groups an app's
//! processes (every chrome.exe counts as "Google Chrome").

use std::collections::HashMap;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde_json::{Value, json};
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::ProcessStatus::{
    EnumProcesses, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::SystemInformation::GetSystemInfo;
use windows::Win32::System::SystemInformation::SYSTEM_INFO;
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};

use super::Provider;
use crate::win;

/// When the previous sample was taken, and pid -> (exe path, cpu time in 100 ns) then.
type Sample = (Option<Instant>, HashMap<u32, (String, u64)>);

pub struct ProcessesProvider {
    prev: Mutex<Sample>,
    cores: f64,
}

impl ProcessesProvider {
    pub fn new() -> Self {
        let mut si = SYSTEM_INFO::default();
        unsafe { GetSystemInfo(&mut si) };
        Self {
            prev: Mutex::new((None, HashMap::new())),
            cores: si.dwNumberOfProcessors.max(1) as f64,
        }
    }
}

fn ft(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}

/// System and idle processes are not apps.
fn skip(key: &str) -> bool {
    matches!(
        key,
        "" | "system" | "registry" | "memory compression" | "secure system" | "idle"
    )
}

impl Provider for ProcessesProvider {
    fn id(&self) -> &'static str {
        "processes"
    }
    fn default_interval(&self) -> Duration {
        Duration::from_secs(2)
    }
    fn snapshot(&self) -> Result<Value, String> {
        let mut pids = vec![0u32; 4096];
        let mut needed = 0u32;
        unsafe { EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut needed) }
            .map_err(|e| e.to_string())?;
        pids.truncate(needed as usize / 4);

        let mut prev = self.prev.lock();
        let now = Instant::now();
        let wall = prev
            .0
            .map(|t| now.duration_since(t).as_secs_f64())
            .unwrap_or(0.0);
        let mut next: HashMap<u32, (String, u64)> = HashMap::with_capacity(pids.len());
        // exe key -> (path, cpu %, bytes)
        let mut apps: HashMap<String, (String, f64, u64)> = HashMap::new();

        for pid in pids.into_iter().filter(|&p| p > 4) {
            unsafe {
                let Ok(h) = OpenProcess(
                    PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
                    false,
                    pid,
                )
                .or_else(|_| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)) else {
                    continue;
                };
                let (mut c, mut e, mut k, mut u) = (
                    FILETIME::default(),
                    FILETIME::default(),
                    FILETIME::default(),
                    FILETIME::default(),
                );
                let cpu = GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u)
                    .ok()
                    .map(|_| ft(k) + ft(u));
                let mut mem = PROCESS_MEMORY_COUNTERS_EX {
                    cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
                    ..Default::default()
                };
                let bytes = GetProcessMemoryInfo(
                    h,
                    &mut mem as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
                    mem.cb,
                )
                .ok()
                .map(|_| mem.PrivateUsage as u64)
                .unwrap_or(0);
                let _ = CloseHandle(h);

                let path = match prev.1.get(&pid) {
                    Some((p, _)) => p.clone(),
                    None => win::process_exe(pid).unwrap_or_default(),
                };
                let key = win::file_key(&path).trim_end_matches(".exe").to_string();
                if skip(&key) {
                    continue;
                }
                let mut pct = 0.0;
                if let (Some(t), Some((_, before))) = (cpu, prev.1.get(&pid))
                    && wall > 0.0
                    && t >= *before
                {
                    pct = (t - before) as f64 / 1e7 / wall / self.cores * 100.0;
                }
                if let Some(t) = cpu {
                    next.insert(pid, (path.clone(), t));
                }
                let e = apps.entry(key).or_insert_with(|| (path, 0.0, 0));
                e.1 += pct;
                e.2 += bytes;
            }
        }
        *prev = (Some(now), next);

        let row = |key: &String, path: &String, value: Value| json!({ "key": key, "path": path, "name": win::exe_display_name(path), "value": value });
        let mut by_cpu: Vec<_> = apps.iter().collect();
        by_cpu.sort_by(|a, b| {
            b.1.1
                .partial_cmp(&a.1.1)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut by_ram: Vec<_> = apps.iter().collect();
        by_ram.sort_by_key(|a| std::cmp::Reverse(a.1.2));
        Ok(json!({
            "ready": wall > 0.0,
            "cpu": by_cpu.iter().take(3).map(|(k, v)| row(k, &v.0, json!((v.1 * 10.0).round() / 10.0))).collect::<Vec<_>>(),
            "ram": by_ram.iter().take(3).map(|(k, v)| row(k, &v.0, json!(v.2))).collect::<Vec<_>>(),
        }))
    }
}
