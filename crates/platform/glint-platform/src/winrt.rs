// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Waiting for Windows Runtime operations, and the threads they run on.

use std::time::{Duration, Instant};

use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::{Interface, RuntimeType};
use windows_future::{AsyncStatus, IAsyncInfo, IAsyncOperation, IAsyncOperationWithProgress};

/// An operation `wait` can wait for.
pub trait Operation {
    type Output;
    fn info(&self) -> windows::core::Result<IAsyncInfo>;
    fn results(&self) -> windows::core::Result<Self::Output>;
}

impl<T: RuntimeType + 'static> Operation for IAsyncOperation<T> {
    type Output = T;
    fn info(&self) -> windows::core::Result<IAsyncInfo> {
        self.cast()
    }
    fn results(&self) -> windows::core::Result<T> {
        self.GetResults()
    }
}

impl<T: RuntimeType + 'static, P: RuntimeType + 'static> Operation
    for IAsyncOperationWithProgress<T, P>
{
    type Output = T;
    fn info(&self) -> windows::core::Result<IAsyncInfo> {
        self.cast()
    }
    fn results(&self) -> windows::core::Result<T> {
        self.GetResults()
    }
}

/// Its message, or its code when Windows has none.
fn describe(e: windows::core::Error) -> String {
    match e.message() {
        m if m.trim().is_empty() => format!("error 0x{:08X}", e.code().0),
        m => m,
    }
}

/// The operation's result; cancelled when it takes longer than `limit`.
pub fn wait<O: Operation>(op: &O, limit: Duration) -> Result<O::Output, String> {
    let info = op.info().map_err(describe)?;
    let start = Instant::now();
    let mut step = Duration::from_millis(1);
    while info.Status().map_err(describe)? == AsyncStatus::Started {
        if start.elapsed() > limit {
            let _ = info.Cancel();
            return Err("timed out".into());
        }
        std::thread::sleep(step);
        step = (step * 2).min(Duration::from_millis(25));
    }
    op.results().map_err(describe)
}

/// This thread may use COM objects, from any thread.
pub fn multithreaded() {
    // Already in an apartment is fine too.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

/// This thread uses COM objects of its own (the shell's, dialogs).
pub fn single_threaded() {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}
