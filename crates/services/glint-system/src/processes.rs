// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The apps using the most of the PC, grouped by exe as Task Manager groups
//! an app's processes (OLD/src-tauri/src/providers/processes.rs).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use glint_core::feed::Feed;
use glint_platform::process;
use parking_lot::Mutex;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::hardware::ticks;

#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub name: String,
    /// Its exe.
    pub path: String,
    /// Of the whole PC, 0..1.
    pub cpu: f32,
    pub memory_mb: f32,
}

/// How many are kept.
const TOP: usize = 5;

/// The apps using the most.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Top {
    /// The busiest first (those with the most memory, when none is busy).
    pub cpu: Vec<Process>,
    pub memory: Vec<Process>,
}

static FEED: Feed<Top> = Feed::new("processes", Duration::from_secs(2), read);

pub fn top() -> Option<Arc<Top>> {
    FEED.get()
}

/// The private memory and the CPU time (100 ns) of a process.
pub(crate) fn cost(pid: u32) -> Option<(u64, u64)> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut c, mut e, mut k, mut u) = Default::default();
        let cpu = GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u)
            .map(|()| ticks(k) + ticks(u))
            .unwrap_or(0);
        let mut mem = PROCESS_MEMORY_COUNTERS_EX {
            cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            ..Default::default()
        };
        let bytes = GetProcessMemoryInfo(
            h,
            &mut mem as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
            mem.cb,
        )
        .map(|()| mem.PrivateUsage as u64)
        .unwrap_or(0);
        let _ = CloseHandle(h);
        Some((bytes, cpu))
    }
}

pub(crate) fn cores() -> f64 {
    std::thread::available_parallelism().map_or(1.0, |n| n.get() as f64)
}

/// When, and each process's exe and CPU time then.
type Sample = (Instant, HashMap<u32, (String, u64)>);

fn read() -> Result<Top, String> {
    static PREVIOUS: Mutex<Option<Sample>> = Mutex::new(None);
    let mut previous = PREVIOUS.lock();
    // An old sample would average over the time nothing was shown.
    if previous
        .as_ref()
        .is_none_or(|p| p.0.elapsed() > Duration::from_secs(10))
    {
        *previous = Some(sample(&HashMap::new()).0);
        std::thread::sleep(Duration::from_millis(400));
    }
    let Some((then, before)) = previous.take() else {
        return Err("no sample".into());
    };
    let (now, memory) = sample(&before);
    let wall = (now.0 - then).as_secs_f64().max(0.1);
    let mut apps: HashMap<String, (String, f64, u64)> = HashMap::new();
    for (pid, (path, time)) in &now.1 {
        let used = before.get(pid).map_or(0, |(_, t)| time.saturating_sub(*t));
        let app = apps
            .entry(process::file_key(path))
            .or_insert_with(|| (path.clone(), 0.0, 0));
        app.1 += used as f64 / 1e7 / wall / cores();
        app.2 += memory.get(pid).copied().unwrap_or(0);
    }
    *previous = Some(now);
    let mut apps: Vec<_> = apps.into_values().collect();
    let keep = |apps: &[(String, f64, u64)]| {
        apps.iter()
            .take(TOP)
            .map(|(path, cpu, bytes)| Process {
                name: process::display_name(path),
                cpu: (*cpu as f32).min(1.0),
                memory_mb: *bytes as f32 / 1024.0 / 1024.0,
                path: path.clone(),
            })
            .collect()
    };
    // To the whole percent, then by memory: rows at rest do not jump.
    apps.sort_by_key(|(_, cpu, bytes)| std::cmp::Reverse(((cpu * 100.0).round() as u64, *bytes)));
    let cpu = keep(&apps);
    apps.sort_by_key(|(_, _, bytes)| std::cmp::Reverse(*bytes));
    Ok(Top {
        cpu,
        memory: keep(&apps),
    })
}

/// Every process now, and its memory.
fn sample(before: &HashMap<u32, (String, u64)>) -> (Sample, HashMap<u32, u64>) {
    let mut now = HashMap::new();
    let mut memory = HashMap::new();
    for p in process::all().into_iter().filter(|p| p.pid > 4) {
        let Some((bytes, time)) = cost(p.pid) else {
            continue;
        };
        let path = match before.get(&p.pid) {
            Some((path, _)) => path.clone(),
            None => process::exe(p.pid).unwrap_or_default(),
        };
        // System processes are not apps.
        if path.to_lowercase().ends_with(".exe") {
            now.insert(p.pid, (path, time));
            memory.insert(p.pid, bytes);
        }
    }
    ((Instant::now(), now), memory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_pc_runs_something() {
        let top = read().unwrap();
        assert_eq!(top.cpu.len(), TOP);
        assert!(
            top.memory
                .iter()
                .all(|p| !p.name.is_empty() && p.memory_mb > 0.0)
        );
        assert!(top.cpu.windows(2).all(|w| w[0].cpu + 0.011 >= w[1].cpu));
    }
}
