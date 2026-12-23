// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Temperatures and GPU load.
//!
//! Windows has no public, driver-free way to read a CPU's real temperature.
//! What Glint does, in order:
//! 1. A hardware monitor already running (LibreHardwareMonitor or
//!    OpenHardwareMonitor) publishes its sensors over WMI: the CPU package
//!    (or Tctl/Tdie on Ryzen) and GPU temperatures come from there.
//! 2. Otherwise the ACPI thermal zones, but only when the value is plausible
//!    for a CPU. Many desktop boards expose a fixed placeholder there (290 K
//!    = 16.85 °C, 300 K, …): showing it as the CPU temperature was wrong, so
//!    such values are dropped and the widget says it has no sensor instead.
//!
//! The GPU's load comes from the "GPU Engine" performance counters (any
//! vendor, no driver SDK), its name from DXGI.

use glint_platform::text::{from_wide, pcwstr, wide};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW,
};
use windows::Win32::System::Variant::{
    VARIANT, VariantClear, VariantToDouble, VariantToStringAlloc,
};
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WBEM_INFINITE, WbemLocator,
};
use windows::core::{BSTR, w};

use crate::hardware::Gpu;

const GB: f64 = 1024.0 * 1024.0 * 1024.0;

/// A CPU temperature outside this range is not a CPU temperature.
const PLAUSIBLE: std::ops::RangeInclusive<f64> = 28.0..=115.0;

/// One temperature sensor from a hardware monitor.
#[derive(Debug, Clone, PartialEq)]
pub struct Sensor {
    /// "/amdcpu/0/temperature/2", "/gpu-amd/0/temperature/0"…
    pub identifier: String,
    /// "Core (Tctl/Tdie)", "CPU Package", "GPU Core"…
    pub name: String,
    pub value: f64,
}

fn text(obj: &IWbemClassObject, field: windows::core::PCWSTR) -> Option<String> {
    unsafe {
        let mut v = VARIANT::default();
        obj.Get(field, 0, &mut v, None, None).ok()?;
        let s = VariantToStringAlloc(&v).ok().and_then(|p| {
            let s = p.to_string().ok();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
            s
        });
        let _ = VariantClear(&mut v);
        s
    }
}

fn number(obj: &IWbemClassObject, field: windows::core::PCWSTR) -> Option<f64> {
    unsafe {
        let mut v = VARIANT::default();
        obj.Get(field, 0, &mut v, None, None).ok()?;
        let n = VariantToDouble(&v).ok();
        let _ = VariantClear(&mut v);
        n
    }
}

/// Temperature sensors published by a running hardware monitor (empty if none runs).
pub fn monitor_temperatures() -> Vec<Sensor> {
    for ns in [r"root\LibreHardwareMonitor", r"root\OpenHardwareMonitor"] {
        let list = query_sensors(ns);
        if !list.is_empty() {
            return list;
        }
    }
    Vec::new()
}

fn query_sensors(namespace: &str) -> Vec<Sensor> {
    let mut out = Vec::new();
    unsafe {
        glint_platform::winrt::multithreaded();
        let Ok(locator) =
            CoCreateInstance::<_, IWbemLocator>(&WbemLocator, None, CLSCTX_INPROC_SERVER)
        else {
            return out;
        };
        let Ok(services) = locator.ConnectServer(
            &BSTR::from(namespace),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None,
        ) else {
            return out; // namespace absent: the monitor isn't running
        };
        let _ = CoSetProxyBlanket(
            &services,
            10,
            0,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        );
        let Ok(rows) = services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from(
                "SELECT Identifier, Name, Value FROM Sensor WHERE SensorType = 'Temperature'",
            ),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        ) else {
            return out;
        };
        loop {
            let mut row = [None];
            let mut got = 0u32;
            if rows.Next(WBEM_INFINITE, &mut row, &mut got).is_err() || got == 0 {
                break;
            }
            let Some(obj) = row[0].take() else { break };
            if let (Some(identifier), Some(name), Some(value)) = (
                text(&obj, w!("Identifier")),
                text(&obj, w!("Name")),
                number(&obj, w!("Value")),
            ) {
                out.push(Sensor {
                    identifier,
                    name,
                    value,
                });
            }
        }
    }
    out
}

/// The CPU temperature among a monitor's sensors: the package (Intel) or
/// Tctl/Tdie (AMD) when present, else the hottest CPU sensor.
pub fn cpu_from(sensors: &[Sensor]) -> Option<f64> {
    let cpu: Vec<&Sensor> = sensors
        .iter()
        .filter(|s| s.identifier.contains("cpu/") && PLAUSIBLE.contains(&s.value))
        .collect();
    let pick = |names: &[&str]| {
        cpu.iter()
            .find(|s| names.iter().any(|n| s.name.eq_ignore_ascii_case(n)))
            .map(|s| s.value)
    };
    pick(&[
        "CPU Package",
        "Core (Tctl/Tdie)",
        "Core (Tdie)",
        "Core (Tctl)",
        "Tdie",
        "Tctl",
    ])
    .or_else(|| cpu.iter().map(|s| s.value).reduce(f64::max))
}

/// The GPU core temperature among a monitor's sensors.
pub fn gpu_from(sensors: &[Sensor]) -> Option<f64> {
    let gpu: Vec<&Sensor> = sensors
        .iter()
        .filter(|s| s.identifier.contains("/gpu") && (5.0..=120.0).contains(&s.value))
        .collect();
    gpu.iter()
        .find(|s| s.name.eq_ignore_ascii_case("GPU Core"))
        .map(|s| s.value)
        .or_else(|| gpu.iter().map(|s| s.value).reduce(f64::max))
}

/// ACPI thermal zone readings (°C) kept only when they can be a CPU's.
pub fn plausible_zone(readings: &[f64]) -> Option<f64> {
    readings
        .iter()
        .copied()
        .filter(|t| PLAUSIBLE.contains(t))
        .reduce(f64::max)
}

/// The CPU's temperature, or `None` when nothing trustworthy exists.
pub fn cpu_temperature(sensors: &[Sensor]) -> Option<f64> {
    if let Some(t) = cpu_from(sensors) {
        return Some(t);
    }
    plausible_zone(&thermal_zones())
}

/// Every ACPI thermal zone, °C (the "Thermal Zone Information" counters,
/// readable without admin rights).
fn thermal_zones() -> Vec<f64> {
    unsafe {
        let mut query = PDH_HQUERY::default();
        if PdhOpenQueryW(None, 0, &mut query) != 0 {
            return Vec::new();
        }
        let path = wide(r"\Thermal Zone Information(*)\Temperature");
        let mut counter = PDH_HCOUNTER::default();
        let mut zones = Vec::new();
        if PdhAddEnglishCounterW(query, pcwstr(&path), 0, &mut counter) == 0
            && PdhCollectQueryData(query) == 0
        {
            // In kelvins.
            zones = values(counter).iter().map(|(_, k)| k - 273.15).collect();
        }
        let _ = PdhCloseQuery(query);
        zones
    }
}

/// The instances of a counter, and their values.
fn values(counter: PDH_HCOUNTER) -> Vec<(String, f64)> {
    unsafe {
        let (mut size, mut count) = (0u32, 0u32);
        if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None)
            != PDH_MORE_DATA
        {
            return Vec::new();
        }
        let mut buf = vec![0u8; size as usize];
        let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(items))
            != 0
        {
            return Vec::new();
        }
        std::slice::from_raw_parts(items, count as usize)
            .iter()
            .map(|i| {
                (
                    i.szName.to_string().unwrap_or_default(),
                    i.FmtValue.Anonymous.doubleValue,
                )
            })
            .collect()
    }
}

// ---------------------------------------------------------------- GPU

/// The name of the main GPU (the one with the most memory of its own).
fn adapter() -> Option<(String, u64)> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
    };
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut best: Option<(String, u64)> = None;
        let mut i = 0;
        while let Ok(a) = factory.EnumAdapters1(i) {
            i += 1;
            let Ok(d) = a.GetDesc1() else { continue };
            if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let name = from_wide(&d.Description).trim().to_string();
            let mem = d.DedicatedVideoMemory as u64;
            // The adapter with the most dedicated memory is the discrete GPU.
            if best.as_ref().is_none_or(|(_, m)| mem > *m) {
                best = Some((name, mem));
            }
        }
        best
    }
}

/// The GPU performance counters, kept open between snapshots: utilisation
/// is a rate, so each reading compares with the previous one (no sleeping).
pub struct GpuCounters {
    query: PDH_HQUERY,
    util: PDH_HCOUNTER,
    /// Its memory in use (`Dedicated Usage`, bytes).
    memory: PDH_HCOUNTER,
    name: String,
    /// The memory of its own, bytes (none: it shares the PC's).
    dedicated: u64,
}

// PDH handles are plain numbers, used by one provider at a time (behind a Mutex).
unsafe impl Send for GpuCounters {}

impl GpuCounters {
    /// `None` without a hardware GPU.
    pub fn new() -> Option<Self> {
        let (name, dedicated) = adapter()?;
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let u = wide(r"\GPU Engine(*)\Utilization Percentage");
            let mut util = PDH_HCOUNTER::default();
            let _ = PdhAddEnglishCounterW(query, pcwstr(&u), 0, &mut util);
            let m = wide(r"\GPU Adapter Memory(*)\Dedicated Usage");
            let mut memory = PDH_HCOUNTER::default();
            let _ = PdhAddEnglishCounterW(query, pcwstr(&m), 0, &mut memory);
            let _ = PdhCollectQueryData(query);
            // A load is a rate: the first reading needs a moment behind it.
            std::thread::sleep(std::time::Duration::from_millis(150));
            Some(GpuCounters {
                query,
                util,
                memory,
                name,
                dedicated,
            })
        }
    }

    /// The GPU now.
    pub fn read(&self, sensors: &[Sensor]) -> Gpu {
        unsafe {
            let _ = PdhCollectQueryData(self.query);
        }
        Gpu {
            name: self.name.clone(),
            load: (gpu_load(&values(self.util)) / 100.0) as f32,
            temp: gpu_from(sensors).map(|t| t as f32),
            memory_gb: (self.dedicated > 0).then(|| {
                let used: f64 = values(self.memory).iter().map(|(_, v)| v).sum();
                (
                    (used / GB).min(self.dedicated as f64 / GB) as f32,
                    (self.dedicated as f64 / GB) as f32,
                )
            }),
        }
    }
}

impl Drop for GpuCounters {
    fn drop(&mut self) {
        unsafe {
            let _ = PdhCloseQuery(self.query);
        }
    }
}

/// GPU load from per-engine utilisation: engines of one type (3D, Copy,
/// VideoDecode…) are summed per adapter across processes, and the busiest
/// type is the GPU's load, as Task Manager shows it.
pub fn gpu_load(instances: &[(String, f64)]) -> f64 {
    use std::collections::HashMap;
    let mut by_type: HashMap<String, f64> = HashMap::new();
    for (name, v) in instances {
        // "pid_1234_luid_0x0000_0x0000D2A1_phys_0_eng_0_engtype_3D"
        let luid = name
            .split("_luid_")
            .nth(1)
            .and_then(|r| r.split("_phys").next())
            .unwrap_or("");
        let ty = name.split("engtype_").nth(1).unwrap_or("");
        *by_type.entry(format!("{luid}|{ty}")).or_default() += v;
    }
    by_type.values().copied().fold(0.0, f64::max).min(100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(identifier: &str, name: &str, value: f64) -> Sensor {
        Sensor {
            identifier: identifier.into(),
            name: name.into(),
            value,
        }
    }

    #[test]
    fn placeholder_thermal_zones_are_not_a_cpu_temperature() {
        // This PC's two zones: 290 K, a fixed placeholder.
        assert_eq!(plausible_zone(&[290.0 - 273.15, 290.0 - 273.15]), None);
        assert_eq!(
            plausible_zone(&[300.0 - 273.15]),
            None,
            "300 K is a placeholder too"
        );
        assert_eq!(plausible_zone(&[16.85, 48.0, 52.5]), Some(52.5));
        assert_eq!(plausible_zone(&[]), None);
    }

    #[test]
    fn ryzen_uses_tctl_tdie() {
        let list = [
            s("/amdcpu/0/temperature/0", "Core (Tctl/Tdie)", 51.5),
            s("/amdcpu/0/temperature/1", "CCD1 (Tdie)", 47.0),
            s("/gpu-amd/0/temperature/0", "GPU Core", 44.0),
        ];
        assert_eq!(cpu_from(&list), Some(51.5));
        assert_eq!(gpu_from(&list), Some(44.0));
    }

    #[test]
    fn intel_uses_the_package() {
        let list = [
            s("/intelcpu/0/temperature/0", "CPU Core #1", 60.0),
            s("/intelcpu/0/temperature/8", "CPU Package", 64.0),
            s("/intelcpu/0/temperature/9", "CPU Core #2", 66.0),
        ];
        assert_eq!(cpu_from(&list), Some(64.0));
    }

    #[test]
    fn hottest_cpu_sensor_when_no_known_name() {
        let list = [
            s("/amdcpu/0/temperature/0", "CCD1", 49.0),
            s("/amdcpu/0/temperature/1", "CCD2", 53.0),
            s("/lpc/nct6798d/temperature/0", "System", 70.0),
        ];
        assert_eq!(
            cpu_from(&list),
            Some(53.0),
            "motherboard sensors are not the CPU"
        );
    }

    #[test]
    fn gpu_load_is_the_busiest_engine_type() {
        let l = [
            (
                "pid_100_luid_0x0_0xD2A1_phys_0_eng_0_engtype_3D".to_string(),
                30.0,
            ),
            (
                "pid_200_luid_0x0_0xD2A1_phys_0_eng_0_engtype_3D".to_string(),
                25.0,
            ),
            (
                "pid_300_luid_0x0_0xD2A1_phys_0_eng_4_engtype_VideoDecode".to_string(),
                40.0,
            ),
            (
                "pid_100_luid_0x0_0xD2A1_phys_0_eng_1_engtype_Copy".to_string(),
                5.0,
            ),
        ];
        assert_eq!(gpu_load(&l), 55.0);
        assert_eq!(gpu_load(&[]), 0.0);
        assert_eq!(
            gpu_load(&[("pid_1_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), 160.0)]),
            100.0
        );
    }
}
