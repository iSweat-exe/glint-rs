// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Settings › General › Claude.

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
        ui::section(tt.claude, Some(tt.claude_hint.into()), th, rows).into_any_element()
    }
}
