// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude and Codex usage: Claude Code's local logs, and (connected) the
//! plan's 5-hour and weekly limits.
//! TODO(port): OLD/src-tauri/src/providers/ai_usage.rs (`claude_account`,
//! `claude_sign_in`, `ai_usage_set_live`).

use glint_core::mock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Account {
    NotInstalled,
    NotSignedIn,
    Expired,
    SignedIn { plan: &'static str },
}

#[derive(Clone, Debug)]
pub struct Usage {
    /// 0..1 of the 5-hour window.
    pub five_hour: f32,
    pub five_hour_resets_min: u32,
    /// 0..1 of the week.
    pub weekly: f32,
    pub weekly_resets_h: u32,
    pub tokens_today: u64,
    pub cost_today_usd: f32,
}

pub fn account() -> Account {
    Account::SignedIn { plan: "Claude Max" }
}

pub fn claude() -> Usage {
    Usage {
        five_hour: 0.42,
        five_hour_resets_min: 133,
        weekly: 0.27,
        weekly_resets_h: 81,
        tokens_today: 1_840_000,
        cost_today_usd: 12.40,
    }
}

/// What the panel shows besides the plan's limits.
#[derive(Clone, Debug)]
pub struct Activity {
    /// The model used the most this week.
    pub top_model: &'static str,
    /// Tokens.
    pub session: u64,
    pub session_peak: u64,
    pub week: u64,
    pub last_week: u64,
    pub cost: Cost,
}

/// Claude's estimated API cost, in US dollars.
#[derive(Clone, Debug)]
pub struct Cost {
    pub today: f32,
    pub week: f32,
    pub month: f32,
    pub all: f32,
    /// The last 30 days, today last.
    pub days: [f32; 30],
    /// (model, cost), the costliest first.
    pub models: Vec<(&'static str, f32)>,
}

pub fn claude_activity() -> Activity {
    Activity {
        top_model: "Opus 5.5",
        session: 0,
        session_peak: 149_000_000,
        week: 1_600_000_000,
        last_week: 287_000_000,
        cost: Cost {
            today: 38.89,
            week: 51.32,
            month: 692.0,
            all: 1324.0,
            days: [
                12.5, 11.4, 10.2, 32.9, 20.4, 60.1, 27.2, 0.0, 0.0, 15.9, 48.7, 28.3, 0.0, 0.0,
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 27.2, 56.7, 134.0, 83.8, 95.2, 60.1, 63.5,
                12.43, 38.89,
            ],
            models: vec![
                ("Sonnet 5.5", 706.0),
                ("Opus 5.5", 594.0),
                ("Sonnet 5", 14.47),
                ("Opus 4.8", 8.01),
                ("Haiku 5.5", 2.25),
            ],
        },
    }
}

/// Codex's plan and its weekly limit.
#[derive(Clone, Debug)]
pub struct CodexPlan {
    pub plan: &'static str,
    /// 0..1 of the week.
    pub weekly: f32,
    /// When it resets: the day of the month, and the weekday (0 = Monday).
    pub weekly_resets: (u32, usize),
}

pub fn codex_plan() -> CodexPlan {
    CodexPlan {
        plan: "free",
        weekly: 0.46,
        weekly_resets: (2, 2),
    }
}

/// Opens Claude Code to sign in.
pub fn sign_in() {
    mock("claude sign in");
}

/// Reads the plan's limits from Anthropic every 2 minutes (consent given).
pub fn set_live(on: bool) {
    mock(format_args!("claude live usage: {on}"));
}
