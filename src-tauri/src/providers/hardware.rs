//! Extra readings for the `system` provider: disk space, network throughput
//! and temperature.

use std::time::Instant;

use parking_lot::Mutex;
use serde_json::{Value, json};

use crate::win;

/// Free / total bytes of the Windows drive (usually C:).
pub fn disk() -> Value {
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let root = win::wide(&format!("{drive}\\"));
    let (mut free, mut total) = (0u64, 0u64);
    let ok =
        unsafe { GetDiskFreeSpaceExW(win::pcwstr(&root), Some(&mut free), Some(&mut total), None) };
    if ok.is_err() || total == 0 {
        return Value::Null;
    }
    json!({ "drive": drive, "free": free, "total": total })
}

/// Bytes received / sent so far on physical adapters.
fn net_totals() -> Option<(u64, u64)> {
    use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return None;
        }
        let rows =
            std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let (mut rx, mut tx) = (0u64, 0u64);
        for r in rows {
            let hardware = r.InterfaceAndOperStatusFlags._bitfield & 1 != 0;
            if hardware && r.OperStatus == IfOperStatusUp {
                rx += r.InOctets;
                tx += r.OutOctets;
            }
        }
        FreeMibTable(table as *const _);
        Some((rx, tx))
    }
}

pub struct Network {
    prev: Mutex<Option<(u64, u64, Instant)>>,
}

impl Network {
    pub fn new() -> Self {
        Self {
            prev: Mutex::new(None),
        }
    }

    /// Download / upload speed since the previous call, bytes per second.
    pub fn rates(&self) -> Value {
        let Some((rx, tx)) = net_totals() else {
            return Value::Null;
        };
        let now = Instant::now();
        let mut prev = self.prev.lock();
        let out = match *prev {
            Some((prx, ptx, at)) => {
                let dt = now.duration_since(at).as_secs_f64().max(0.2);
                json!({ "down": rx.saturating_sub(prx) as f64 / dt, "up": tx.saturating_sub(ptx) as f64 / dt })
            }
            None => json!({ "down": 0.0, "up": 0.0 }),
        };
        *prev = Some((rx, tx, now));
        out
    }
}

/// Every ACPI thermal zone, °C (the "Thermal Zone Information" counters,
/// readable without admin rights). Many are fixed placeholders: `sensors`
/// decides which readings can be a CPU's.
pub fn thermal_zones() -> Vec<f64> {
    temperature_list().unwrap_or_default()
}

fn temperature_list() -> Option<Vec<f64>> {
    use windows::Win32::System::Performance::{
        PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    };
    unsafe {
        let mut q = PDH_HQUERY::default();
        if windows::Win32::System::Performance::PdhOpenQueryW(None, 0, &mut q) != 0 {
            return None;
        }
        let path = win::wide(r"\Thermal Zone Information(*)\Temperature");
        let mut c = PDH_HCOUNTER::default();
        let result = (|| {
            if PdhAddEnglishCounterW(q, win::pcwstr(&path), 0, &mut c) != 0
                || PdhCollectQueryData(q) != 0
            {
                return None;
            }
            let (mut size, mut count) = (0u32, 0u32);
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, None)
                != PDH_MORE_DATA
            {
                return None;
            }
            let mut buf = vec![0u8; size as usize];
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, Some(items))
                != 0
            {
                return None;
            }
            let list = std::slice::from_raw_parts(items, count as usize);
            Some(
                list.iter()
                    .map(|i| i.FmtValue.Anonymous.doubleValue - 273.15)
                    .collect(),
            ) // Kelvin
        })();
        let _ = PdhCloseQuery(q);
        result
    }
}
