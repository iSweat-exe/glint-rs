// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › General › Claude.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};

use glint_i18n::{fmt, percent, pick, t};
use glint_online::ai_usage::{self, Account};
use glint_settings::{CLAUDE_CONSENT_VERSION, DockSettings};
use glint_ui::{self as ui, Btn, Theme};

use super::{SettingsPanel, me, on};

/// Why the live usage failed, in plain words; true when a new sign-in fixes it.
fn explain(err: &str) -> (String, bool) {
    let low = err.to_lowercase();
    if low.contains("429") || low.contains("rate") {
        (
            pick(
                "Anthropic is limiting usage checks right now. Glint tries again in 10 minutes; the widgets show Claude Code's last reading meanwhile.",
                "Anthropic limite les lectures d'utilisation pour l'instant. Glint réessaie dans 10 minutes ; les widgets montrent entre-temps la dernière lecture de Claude Code.",
            )
            .into(),
            false,
        )
    } else if ["refused", "expired", "401", "403"]
        .iter()
        .any(|k| low.contains(k))
    {
        (
            pick(
                "Anthropic refused the sign-in. Renew it in Claude Code.",
                "Anthropic a refusé la connexion. Renouvelez-la dans Claude Code.",
            )
            .into(),
            true,
        )
    } else if low.contains("request failed") {
        (
            pick(
                "Couldn't reach Anthropic. Check your connection; Glint tries again every 2 minutes.",
                "Impossible de joindre Anthropic. Vérifiez votre connexion ; Glint réessaie toutes les 2 minutes.",
            )
            .into(),
            false,
        )
    } else {
        let mut c = err.chars();
        (
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect())
                .unwrap_or_default(),
            false,
        )
    }
}

/// Glint's place in Claude Code's settings, looked at now and then.
static BRIDGE: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
/// Why the last install or removal failed.
static BRIDGE_ERROR: Mutex<Option<String>> = Mutex::new(None);

fn bridge_installed() -> bool {
    let mut seen = BRIDGE.lock().unwrap_or_else(|e| e.into_inner());
    match *seen {
        Some((at, installed)) if at.elapsed() < Duration::from_secs(2) => installed,
        _ => {
            let installed = glint_claude::installed();
            *seen = Some((Instant::now(), installed));
            installed
        }
    }
}

/// The official way: hooks and status line, one button to put or remove them.
fn bridge_row(th: &Theme) -> AnyElement {
    let installed = bridge_installed();
    let error = BRIDGE_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let status: SharedString = match error {
        Some(e) => e.into(),
        None if installed => pick(
            "On: Claude Code tells Glint what it is doing and what is left of your plan.",
            "Activé : Claude Code dit à Glint ce qu'il fait et ce qui reste de votre forfait.",
        )
        .into(),
        None => pick(
            "Adds hooks and a status line to Claude Code's settings (a copy is kept, your status line stays).",
            "Ajoute des hooks et une ligne de statut aux réglages de Claude Code (copie conservée, votre ligne reste).",
        )
        .into(),
    };
    let label = if installed {
        pick("Remove", "Retirer")
    } else {
        pick("Install", "Installer")
    };
    let button = ui::button("claude-bridge", label, Btn::Secondary, th, move |w, _| {
        let done = if installed {
            glint_claude::uninstall()
        } else {
            std::env::current_exe()
                .map_err(|e| e.to_string())
                .and_then(|exe| glint_claude::install(&exe))
        };
        *BRIDGE_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = done.err();
        *BRIDGE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        w.refresh();
    })
    .into_any_element();
    ui::row(
        pick("Hooks and status line", "Hooks et ligne de statut"),
        Some(status),
        th,
        button,
    )
    .into_any_element()
}

/// The unofficial way without the token: `claude -p /usage`.
fn command_row(
    s: &DockSettings,
    th: &Theme,
    set: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on = s.claude_usage_command;
    let status: SharedString = if ai_usage::usage_command_failed() {
        pick(
            "`claude -p /usage` gave nothing readable. Glint tries again in 6 hours.",
            "`claude -p /usage` n'a rien donné de lisible. Glint réessaie dans 6 heures.",
        )
        .into()
    } else {
        pick(
            "Unofficial: runs `claude -p /usage` every 5 minutes and reads its text. It may break.",
            "Non officiel : lance `claude -p /usage` toutes les 5 minutes et lit son texte. Peut cesser de marcher.",
        )
        .into()
    };
    let label = if on {
        pick("Turn off", "Désactiver")
    } else {
        pick("Turn on", "Activer")
    };
    let button = ui::button(
        "claude-usage-command",
        label,
        Btn::Secondary,
        th,
        move |w, cx| set(!on, w, cx),
    )
    .into_any_element();
    ui::row(
        pick("/usage command", "Commande /usage"),
        Some(status),
        th,
        button,
    )
    .into_any_element()
}

/// Claude Desktop's cache: what it was last shown.
fn desktop_row(
    s: &DockSettings,
    th: &Theme,
    set: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on = s.claude_desktop_cache;
    let status: SharedString = pick(
        "Unofficial: reads the limits Claude Desktop last showed, from its cache, once Desktop has quit. No sign-in, no request.",
        "Non officiel : lit les dernières limites affichées par Claude Desktop, dans son cache, une fois Desktop quitté. Ni connexion ni requête.",
    )
    .into();
    let label = if on {
        pick("Turn off", "Désactiver")
    } else {
        pick("Turn on", "Activer")
    };
    let button = ui::button("claude-desktop", label, Btn::Secondary, th, move |w, cx| {
        set(!on, w, cx)
    })
    .into_any_element();
    ui::row("Claude Desktop", Some(status), th, button).into_any_element()
}

impl SettingsPanel {
    /// Settings › General › Claude: the account, connecting (with consent).
    pub(super) fn claude(
        &mut self,
        s: &DockSettings,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tt = &t().s;
        let st = &self.ctx.settings;
        let x = &t().x;
        let connect = |cx: &Context<Self>| {
            ui::button("claude-connect", tt.claude_connect, Btn::Secondary, th, {
                let f = me(cx, |p, _: (), _| p.consent_open = true);
                move |w, cx| f((), w, cx)
            })
            .into_any_element()
        };
        let sign_in = || {
            ui::button(
                "claude-sign-in",
                tt.claude_sign_in,
                Btn::Secondary,
                th,
                |_, _| ai_usage::sign_in(),
            )
            .into_any_element()
        };
        let account = ai_usage::account();
        let (status, control): (SharedString, AnyElement) = match account.as_deref() {
            None => (x.loading.into(), div().into_any_element()),
            Some(Account::SignedIn { plan }) if s.claude_live => {
                let usage = ai_usage::usage();
                let limits = usage
                    .as_ref()
                    .and_then(|u| u.claude.as_ref()?.limits.as_ref());
                let used = |w: Option<&ai_usage::Window>| {
                    w.map_or("—".to_string(), |w| percent((w.used * 100.0).round()))
                };
                let error = usage
                    .as_ref()
                    .and_then(|u| u.claude.as_ref()?.live_error.clone());
                let (error, renew) = match error {
                    Some(e) => {
                        let (text, renew) = explain(&e);
                        (Some(text), renew)
                    }
                    None => (None, false),
                };
                let status = match error {
                    Some(e) => e,
                    None => fmt(
                        tt.claude_usage,
                        &[
                            &plan.as_deref().unwrap_or("Claude"),
                            &used(limits.map(|l| &l.five_hour)),
                            &used(limits.and_then(|l| l.seven_day.as_ref())),
                        ],
                    ),
                };
                let set = on(st, |d, _: ()| d.claude_live = false);
                let control = if renew {
                    ui::button(
                        "claude-renew",
                        pick("Renew…", "Renouveler…"),
                        Btn::Secondary,
                        th,
                        |_, _| ai_usage::sign_in(),
                    )
                    .into_any_element()
                } else {
                    ui::button(
                        "claude-disconnect",
                        tt.claude_disconnect,
                        Btn::Secondary,
                        th,
                        move |w, cx| set((), w, cx),
                    )
                    .into_any_element()
                };
                (status.into(), control)
            }
            Some(Account::SignedIn { .. }) => (tt.claude_connect_to_show.into(), connect(cx)),
            Some(Account::Expired) => (x.ai_expired.into(), sign_in()),
            Some(Account::NotInstalled) => (x.ai_not_installed.into(), div().into_any_element()),
            Some(Account::NotSignedIn) => (
                format!("{} · {}", tt.claude_not_signed, tt.claude_sign_in_once).into(),
                sign_in(),
            ),
        };
        let mut rows = vec![ui::row("Claude Code", Some(status), th, control).into_any_element()];
        if self.consent_open {
            let allow = {
                let set = on(st, |d, _: ()| {
                    d.claude_consent = CLAUDE_CONSENT_VERSION;
                    d.claude_live = true;
                });
                let close = me(cx, |p, _: (), _| p.consent_open = false);
                move |w: &mut Window, cx: &mut App| {
                    set((), w, cx);
                    close((), w, cx);
                }
            };
            let cancel = me(cx, |p, _: (), _| p.consent_open = false);
            rows.push(
                div()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(ui::strong(tt.consent_title, 13.0, th.fg))
                    .child(ui::hint(tt.consent_token, th))
                    .child(ui::hint(tt.consent_send, th))
                    .child(ui::hint(tt.consent_never, th))
                    .child(ui::hint(
                        pick(
                            "Anthropic's rules say third-party apps must not use the Claude sign-in. Turning this on is at your own risk for your account.",
                            "Les règles d'Anthropic interdisent aux applications tierces d'utiliser la connexion Claude. L'activer se fait aux risques de votre compte.",
                        ),
                        th,
                    ))
                    .child(ui::hint(
                        pick(
                            "This is the usage endpoint Claude Code itself calls. Anthropic doesn't document it publicly: it may stop working, and Anthropic's terms apply to your account.",
                            "C'est le point d'accès d'utilisation qu'appelle Claude Code lui-même. Anthropic ne le documente pas publiquement : il peut cesser de fonctionner, et les conditions d'Anthropic s'appliquent à votre compte.",
                        ),
                        th,
                    ))
                    .child(
                        div()
                            .pt(px(6.0))
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(ui::button(
                                "consent-cancel",
                                t().common.cancel,
                                Btn::Secondary,
                                th,
                                move |w, cx| cancel((), w, cx),
                            ))
                            .child(ui::button(
                                "consent-allow",
                                tt.allow,
                                Btn::Primary,
                                th,
                                allow,
                            )),
                    )
                    .into_any_element(),
            );
        }
        rows.push(bridge_row(th));
        rows.push(command_row(s, th, {
            let set = on(st, |d, on: bool| d.claude_usage_command = on);
            move |on, w, cx| set(on, w, cx)
        }));
        rows.push(desktop_row(s, th, {
            let set = on(st, |d, on: bool| d.claude_desktop_cache = on);
            move |on, w, cx| set(on, w, cx)
        }));
        ui::section(tt.claude, Some(tt.claude_hint.into()), th, rows).into_any_element()
    }
}
