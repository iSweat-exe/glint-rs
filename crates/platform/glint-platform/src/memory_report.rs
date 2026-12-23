// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the process's memory is made of, for the log: the pages of its working
//! set that are its own (what Task Manager's "Memory" column counts), by the
//! program's own allocations, by library, and by mapped file.

use std::collections::BTreeMap;
use std::ffi::c_void;

use windows::Win32::System::Memory::{
    MEM_IMAGE, MEM_MAPPED, MEMORY_BASIC_INFORMATION, VirtualQuery,
};
use windows::Win32::System::ProcessStatus::{
    GetMappedFileNameW, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    QueryWorkingSet,
};
use windows::Win32::System::Threading::GetCurrentProcess;

const PAGE: u64 = 4096;
/// The libraries named: the heaviest.
const NAMED: usize = 12;

/// What a resident page belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Owner {
    /// Allocated by the program or a library: heaps, stacks, graphics buffers.
    Own,
    Mapped,
    /// A library or the program, by where it is loaded.
    Image(usize),
}

/// The addresses of the working set's pages that no other process shares.
fn private_pages() -> Option<Vec<usize>> {
    // A count, then one word per page: its flags and its number.
    let mut words = vec![0usize; 1 << 16];
    for _ in 0..3 {
        let bytes = u32::try_from(size_of_val(words.as_slice())).ok()?;
        // SAFETY: the buffer is as long as said.
        let done =
            unsafe { QueryWorkingSet(GetCurrentProcess(), words.as_mut_ptr().cast(), bytes) };
        let count = words[0];
        if done.is_ok() {
            let pages = words.get(1..=count)?;
            return Some(pages.iter().filter_map(|&w| private_page(w)).collect());
        }
        // Too short: it says how many there are.
        words = vec![0; count.checked_add(count / 8 + 64)?];
    }
    None
}

/// The address of a working set entry's page, if the page is private: the
/// entry's ninth bit says shared, the bits from the thirteenth the page.
fn private_page(entry: usize) -> Option<usize> {
    (entry & 0x100 == 0).then_some(entry & !0xfff)
}

/// Each page's owner. `region` tells what is at an address, and where the
/// region that holds it ends.
fn tally(
    mut pages: Vec<usize>,
    mut region: impl FnMut(usize) -> Option<(Owner, usize)>,
) -> (u64, u64, BTreeMap<usize, u64>) {
    pages.sort_unstable();
    let (mut own, mut mapped, mut images) = (0, 0, BTreeMap::new());
    let mut known: Option<(Owner, usize)> = None;
    for page in pages {
        if known.is_none_or(|(_, end)| page >= end) {
            known = region(page);
        }
        match known.map(|(owner, _)| owner) {
            Some(Owner::Own) => own += PAGE,
            Some(Owner::Mapped) => mapped += PAGE,
            Some(Owner::Image(base)) => *images.entry(base).or_insert(0) += PAGE,
            None => {}
        }
    }
    (own, mapped, images)
}

fn region(address: usize) -> Option<(Owner, usize)> {
    let mut info = MEMORY_BASIC_INFORMATION::default();
    // SAFETY: a query of this process's own address space.
    let got = unsafe {
        VirtualQuery(
            Some(address as *const c_void),
            &mut info,
            size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if got == 0 {
        return None;
    }
    let owner = match info.Type {
        MEM_IMAGE => Owner::Image(info.AllocationBase as usize),
        MEM_MAPPED => Owner::Mapped,
        _ => Owner::Own,
    };
    Some((owner, info.BaseAddress as usize + info.RegionSize))
}

fn file_name(base: usize) -> String {
    let mut path = [0u16; 1024];
    // SAFETY: the address of a mapping of this process, and a buffer.
    let len = unsafe { GetMappedFileNameW(GetCurrentProcess(), base as *const c_void, &mut path) };
    let path = String::from_utf16_lossy(&path[..len as usize]);
    match path.rsplit('\\').next() {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => "?".into(),
    }
}

/// Everything the process committed for itself, resident or not.
fn committed() -> u64 {
    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    // SAFETY: the extended structure starts as the plain one, and its size is
    // told.
    let done = unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&raw mut counters).cast::<PROCESS_MEMORY_COUNTERS>(),
            size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        )
    };
    done.map_or(0, |()| counters.PrivateUsage as u64)
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

/// Writes the report to the log, two lines.
pub(crate) fn log() {
    let Some(pages) = private_pages() else {
        log::warn!("memory: the working set cannot be read");
        return;
    };
    let (own, mapped, images) = tally(pages, region);
    let mut by_name: BTreeMap<String, u64> = BTreeMap::new();
    for (base, bytes) in images {
        *by_name.entry(file_name(base)).or_insert(0) += bytes;
    }
    let modules: u64 = by_name.values().sum();
    log::info!(
        "memory: {:.1} MB in use ({:.1} own, {:.1} in libraries, {:.1} mapped), {:.1} MB committed",
        mb(own + modules + mapped),
        mb(own),
        mb(modules),
        mb(mapped),
        mb(committed()),
    );
    let mut heaviest: Vec<(String, u64)> = by_name.into_iter().collect();
    heaviest.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    let list: Vec<String> = heaviest
        .iter()
        .take(NAMED)
        .map(|(name, bytes)| format!("{name} {:.1}", mb(*bytes)))
        .collect();
    log::info!("memory: libraries (MB): {}", list.join(", "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_pages_are_not_counted() {
        assert_eq!(private_page(0x7000_0004), Some(0x7000_0000));
        assert_eq!(private_page(0x7000_0104), None);
    }

    #[test]
    fn pages_are_told_apart_by_their_region() {
        let mut asked = 0;
        let (own, mapped, images) = tally(vec![0x3000, 0x1000, 0x2000, 0x9000], |a| {
            asked += 1;
            Some(match a {
                0..0x3000 => (Owner::Own, 0x3000),
                0x3000..0x4000 => (Owner::Image(0x3000), 0x4000),
                _ => (Owner::Mapped, 0xa000),
            })
        });
        assert_eq!((own, mapped), (2 * PAGE, PAGE));
        assert_eq!(images.get(&0x3000), Some(&PAGE));
        assert_eq!(asked, 3, "a region is asked about once");
    }

    #[test]
    fn this_process_can_be_read() {
        let (own, ..) = tally(private_pages().unwrap(), region);
        assert!(own > 0);
        assert!(committed() > 0);
    }
}
