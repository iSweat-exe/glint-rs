//! `system` provider: CPU load, memory, battery, disk, network and temperature,
//! straight from Win32.

use std::time::Duration;

use parking_lot::Mutex;
use serde_json::{json, Value};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

use super::hardware;
use super::Provider;

pub struct SystemProvider {
    /// (idle, kernel, user) at the previous sample.
    prev: Mutex<Option<(u64, u64, u64)>>,
    net: hardware::Network,
    /// Temperature is slow to query: refreshed every few samples.
    temp: Mutex<(Option<f64>, u32)>,
}

fn ft(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}

impl SystemProvider {
    pub fn new() -> Self {
        Self { prev: Mutex::new(None), net: hardware::Network::new(), temp: Mutex::new((None, 0)) }
    }

    fn times() -> Option<(u64, u64, u64)> {
        let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
        Some((ft(idle), ft(kernel), ft(user)))
    }

    /// CPU usage since the previous call, 0..100. The first call primes the counters.
    fn cpu(&self) -> f64 {
        let mut prev = self.prev.lock();
        let before = match *prev {
            Some(p) => p,
            None => {
                let Some(t) = Self::times() else { return 0.0 };
                std::thread::sleep(Duration::from_millis(150));
                t
            }
        };
        let Some(after) = Self::times() else { return 0.0 };
        *prev = Some(after);
        let idle = after.0.saturating_sub(before.0) as f64;
        // Kernel time includes idle time.
        let total = (after.1.saturating_sub(before.1) + after.2.saturating_sub(before.2)) as f64;
        if total <= 0.0 { 0.0 } else { ((total - idle) / total * 100.0).clamp(0.0, 100.0) }
    }
}

fn memory() -> Value {
    let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut m) }.is_err() {
        return Value::Null;
    }
    let used = m.ullTotalPhys - m.ullAvailPhys;
    json!({
        "total": m.ullTotalPhys,
        "used": used,
        "percent": used as f64 / m.ullTotalPhys.max(1) as f64 * 100.0,
    })
}

fn battery() -> Value {
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_err() {
        return Value::Null;
    }
    // BatteryFlag 128 = no system battery, 255 = unknown.
    let present = s.BatteryFlag != 128 && s.BatteryFlag != 255;
    json!({
        "present": present,
        "percent": if s.BatteryLifePercent <= 100 { Some(s.BatteryLifePercent) } else { None },
        "charging": s.BatteryFlag & 8 != 0,
        "acOnline": s.ACLineStatus == 1,
        "saver": s.SystemStatusFlag == 1,
        "secondsLeft": if s.BatteryLifeTime == u32::MAX { None } else { Some(s.BatteryLifeTime) },
    })
}

impl Provider for SystemProvider {
    fn id(&self) -> &'static str {
        "system"
    }

    fn default_interval(&self) -> Duration {
        Duration::from_secs(2)
    }

    fn snapshot(&self) -> Result<Value, String> {
        let temp = {
            let mut t = self.temp.lock();
            if t.1 % 5 == 0 {
                t.0 = hardware::temperature();
            }
            t.1 = t.1.wrapping_add(1);
            t.0
        };
        Ok(json!({
            "cpu": self.cpu(),
            "memory": memory(),
            "battery": battery(),
            "disk": hardware::disk(),
            "net": self.net.rates(),
            "temp": temp,
        }))
    }
}
