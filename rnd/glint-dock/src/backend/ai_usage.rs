//! Claude and Codex usage: Claude Code's local logs, and (connected) the
//! plan's 5-hour and weekly limits.
//! TODO(port): src-tauri/src/providers/ai_usage.rs (`claude_account`,
//! `claude_sign_in`, `ai_usage_set_live`).

use super::mock;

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

pub fn codex() -> Usage {
    Usage {
        five_hour: 0.12,
        five_hour_resets_min: 251,
        weekly: 0.05,
        weekly_resets_h: 120,
        tokens_today: 210_000,
        cost_today_usd: 1.10,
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
