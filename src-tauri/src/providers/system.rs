//! `system` provider: CPU load, memory, battery, disk, network and temperature,
//! straight from Win32.

use std::time::Duration;

use parking_lot::Mutex;
use serde_json::{Value, json};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

use super::Provider;
use super::{hardware, sensors};

/// CPU °C and its source, hardware-monitor sensors, sample count.
type Temps = (Option<(f64, sensors::Source)>, Vec<sensors::Sensor>, u32);

pub struct SystemProvider {
    /// (idle, kernel, user) at the previous sample.
    prev: Mutex<Option<(u64, u64, u64)>>,
    net: hardware::Network,
    /// Temperatures are slow to query: refreshed every few samples.
    temp: Mutex<Temps>,
    /// GPU counters, opened on first use (`None` inside: no hardware GPU).
    gpu: Mutex<Option<Option<sensors::GpuCounters>>>,
}

fn ft(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}

impl SystemProvider {
    pub fn new() -> Self {
        Self {
            prev: Mutex::new(None),
            net: hardware::Network::new(),
            temp: Mutex::new((None, Vec::new(), 0)),
            gpu: Mutex::new(None),
        }
    }

    fn times() -> Option<(u64, u64, u64)> {
        let (mut idle, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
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
        let Some(after) = Self::times() else {
            return 0.0;
        };
        *prev = Some(after);
        let idle = after.0.saturating_sub(before.0) as f64;
        // Kernel time includes idle time.
        let total = (after.1.saturating_sub(before.1) + after.2.saturating_sub(before.2)) as f64;
        if total <= 0.0 {
            0.0
        } else {
            ((total - idle) / total * 100.0).clamp(0.0, 100.0)
        }
    }
}

fn memory() -> Value {
    let mut m = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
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
        let (temp, sensors) = {
            let mut t = self.temp.lock();
            if t.2.is_multiple_of(5) {
                t.1 = sensors::monitor_temperatures();
                t.0 = sensors::cpu_temperature(&t.1);
            }
            t.2 = t.2.wrapping_add(1);
            (t.0, t.1.clone())
        };
        let gpu = {
            let mut g = self.gpu.lock();
            g.get_or_insert_with(sensors::GpuCounters::new)
                .as_ref()
                .map(|c| c.read(&sensors))
        };
        Ok(json!({
            "cpu": self.cpu(),
            "memory": memory(),
            "battery": battery(),
            "disk": hardware::disk(),
            "net": self.net.rates(),
            "temp": temp.map(|t| (t.0 * 10.0).round() / 10.0),
            // "monitor" (LibreHardwareMonitor…), "acpi", or null: no trustworthy sensor.
            "tempSource": temp.map(|t| match t.1 {
                sensors::Source::Monitor => "monitor",
                sensors::Source::Acpi => "acpi",
            }),
            "gpu": gpu,
        }))
    }
}
