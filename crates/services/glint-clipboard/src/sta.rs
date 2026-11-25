// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The thread every `Clipboard` call runs on: it is a single-threaded (STA)
//! class. The thread pumps the messages its events arrive with.

use std::sync::{OnceLock, mpsc};
use std::time::Duration;

use windows::ApplicationModel::DataTransfer::Clipboard;
use windows::Foundation::EventHandler;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::{RO_INIT_SINGLETHREADED, RoInitialize};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    TranslateMessage, WM_APP,
};

type Job = Box<dyn FnOnce() + Send>;

struct Worker {
    jobs: mpsc::Sender<Job>,
    thread: u32,
}

/// Started on first use.
fn worker() -> Option<&'static Worker> {
    static W: OnceLock<Option<Worker>> = OnceLock::new();
    W.get_or_init(|| {
        let (jobs, inbox) = mpsc::channel::<Job>();
        let (ready, started) = mpsc::channel();
        std::thread::Builder::new()
            .name("clipboard-sta".into())
            .spawn(move || unsafe {
                if RoInitialize(RO_INIT_SINGLETHREADED).is_err() {
                    let _ = ready.send(None);
                    return;
                }
                let mut msg = MSG::default();
                // Creates this thread's message queue before anyone posts to it.
                let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                hook();
                let _ = ready.send(Some(GetCurrentThreadId()));
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    if msg.hwnd.is_invalid() && msg.message == WM_APP {
                        while let Ok(job) = inbox.try_recv() {
                            // A failing job must not take the thread (and every later call) with it.
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                        }
                        continue;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            })
            .ok()?;
        let thread = started.recv().ok()??;
        Some(Worker { jobs, thread })
    })
    .as_ref()
}

/// Runs `f` on the clipboard thread and waits for it (None if it can't run
/// or takes too long). Never call it from that thread itself.
pub(crate) fn run<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let w = worker()?;
    let (tx, rx) = mpsc::channel();
    w.jobs
        .send(Box::new(move || {
            let _ = tx.send(f());
        }))
        .ok()?;
    unsafe { PostThreadMessageW(w.thread, WM_APP, WPARAM(0), LPARAM(0)).ok()? };
    rx.recv_timeout(Duration::from_secs(10)).ok()
}

/// Windows tells us when an item is copied, removed or pasted from Win+V,
/// and when the user turns the history on or off. Runs on the STA thread,
/// whose message loop delivers these events.
fn hook() {
    let _ = Clipboard::HistoryChanged(&EventHandler::new(|_, _| {
        crate::FEED.refresh();
        Ok(())
    }));
    let _ = Clipboard::HistoryEnabledChanged(&EventHandler::new(|_, _| {
        crate::FEED.refresh();
        Ok(())
    }));
}
