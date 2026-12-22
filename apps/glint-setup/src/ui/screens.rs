// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The screens: the rail of steps, then one screen per step.

use glint_i18n::{fmt, pick};
use glint_ui::{self as ui, Btn, Theme};
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _,
    px, rgb,
};

use super::Setup;
use crate::engine::Stage;
use crate::flow::{Kind, Mode, Step, rail_len};
use crate::paths;

/// "128 MB", "1.2 GB".
fn size_text(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else {
        format!("{:.0} MB", mb.max(1.0))
    }
}

impl Setup {
    /// The names of the rail's steps.
    fn rail_names(&self) -> Vec<&'static str> {
        match self.mode {
            Mode::Install => vec![
                pick("Welcome", "Bienvenue"),
                pick("Options", "Options"),
                pick("Installation", "Installation"),
                pick("Done", "Terminé"),
            ],
            Mode::Uninstall => vec![
                pick("Confirmation", "Confirmation"),
                pick("Uninstalling", "Désinstallation"),
                pick("Done", "Terminé"),
            ],
        }
    }

    /// The left side: the name, and where the user is.
    pub(super) fn rail(&self, th: &Theme) -> impl IntoElement + use<> {
        let at = self.step.rail_index(self.mode);
        let names = self.rail_names();
        debug_assert_eq!(names.len(), rail_len(self.mode));
        div()
            .w(px(214.0))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .px(px(26.0))
            .py(px(30.0))
            .gap(px(26.0))
            .bg(rgb(0x151517))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(ui::strong("Glint", 26.0, th.fg))
                    .child(ui::text(format!("v{}", self.version), 12.0, th.dim)),
            )
            .child(div().flex().flex_col().gap(px(14.0)).children(
                names.into_iter().enumerate().map(|(i, name)| {
                    let (dot, label) = if i < at {
                        (th.green, th.dim)
                    } else if i == at {
                        (th.accent, th.fg)
                    } else {
                        (th.strong, th.faint)
                    };
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .size(px(22.0))
                                .flex_none()
                                .rounded_full()
                                .bg(dot)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(if i < at {
                                    ui::glyph("check-bold", 11.0, rgb(0xffffff).into())
                                        .into_any_element()
                                } else {
                                    ui::strong((i + 1).to_string(), 11.5, rgb(0xffffff).into())
                                        .into_any_element()
                                }),
                        )
                        .child(ui::text(name, 13.5, label))
                }),
            ))
            .child(div().flex_1())
            .when(self.payload.is_none(), |d| {
                d.child(ui::text(
                    pick(
                        "Demonstration: nothing is written.",
                        "Démonstration : rien n'est écrit.",
                    ),
                    11.5,
                    th.orange,
                ))
            })
    }

    /// The screen of the step.
    pub(super) fn screen(&self, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        match (self.mode, self.step) {
            (Mode::Install, Step::Welcome) => self.welcome(th, cx),
            (Mode::Install, Step::Options) => self.options_screen(th, cx),
            (Mode::Uninstall, Step::Welcome | Step::Options) => self.confirm(th, cx),
            (_, Step::Progress) => self.working(th),
            (_, Step::Done) => self.done(th, cx),
            (_, Step::Error) => self.failed(th, cx),
        }
    }

    fn page(&self, title: impl Into<gpui::SharedString>, th: &Theme) -> Div {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(ui::strong(title, 24.0, th.fg))
    }

    /// Buttons at the foot of a screen, to the right.
    fn foot(&self, buttons: Vec<AnyElement>) -> Div {
        div()
            .mt_auto()
            .flex()
            .justify_end()
            .gap(px(8.0))
            .children(buttons)
    }

    fn welcome(&self, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let version = self.version.clone();
        let from = self
            .installed
            .as_ref()
            .map(|i| i.version.clone())
            .unwrap_or_default();
        let (title, body, go) = match self.kind {
            Kind::Fresh => (
                pick("Install Glint", "Installer Glint").to_string(),
                pick(
                    "A glass dock for Windows 11: your apps, widgets and panels in a bar that floats over the desktop.",
                    "Un dock en verre pour Windows 11 : tes applications, widgets et panneaux dans une barre qui flotte sur le bureau.",
                )
                .to_string(),
                pick("Install", "Installer"),
            ),
            Kind::Update => (
                pick("Update Glint", "Mettre à jour Glint").to_string(),
                fmt(
                    pick(
                        "Version {} is installed and will be replaced by {}. Your settings are kept.",
                        "La version {} est installée et sera remplacée par la {}. Tes réglages sont conservés.",
                    ),
                    &[&from, &version],
                ),
                pick("Update", "Mettre à jour"),
            ),
            Kind::Reinstall => (
                pick("Reinstall Glint", "Réinstaller Glint").to_string(),
                fmt(
                    pick(
                        "Version {} is already installed. Its files will be replaced; your settings are kept.",
                        "La version {} est déjà installée. Ses fichiers seront remplacés ; tes réglages sont conservés.",
                    ),
                    &[&from],
                ),
                pick("Reinstall", "Réinstaller"),
            ),
            Kind::Downgrade => (
                pick("Install an earlier version", "Installer une version antérieure").to_string(),
                fmt(
                    pick(
                        "Version {} is installed, but this installer carries the earlier {}. Your settings are kept, though an earlier version may not read what a newer one wrote.",
                        "La version {} est installée, mais cet installeur porte la {}, plus ancienne. Tes réglages sont conservés, mais une version antérieure peut ne pas lire ce qu'une plus récente a écrit.",
                    ),
                    &[&from, &version],
                ),
                pick("Install anyway", "Installer quand même"),
            ),
        };
        let size = self
            .payload
            .as_ref()
            .map_or_else(|| "—".to_string(), |p| size_text(p.unpacked_size()));
        let this = cx.entity().downgrade();
        let (a, b) = (this.clone(), this);
        self.page(title, th)
            .child(
                ui::text(body, 13.5, th.dim)
                    .whitespace_normal()
                    .line_height(px(20.0)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(10.0))
                    .mt(px(6.0))
                    .child(ui::stat(pick("Size", "Taille"), size, th))
                    .child(ui::stat(
                        pick("Duration", "Durée"),
                        pick("Under a minute", "Moins d'une minute"),
                        th,
                    ))
                    .child(ui::stat(
                        pick("Updates", "Mises à jour"),
                        pick("Automatic", "Automatiques"),
                        th,
                    )),
            )
            .child(
                div()
                    .mt(px(6.0))
                    .child(ui::text(pick("Folder", "Dossier"), 11.5, th.faint))
                    .child(ui::text(self.dir.clone(), 12.5, th.dim).truncate()),
            )
            .child(self.foot(vec![
                ui::button("cancel", pick("Cancel", "Annuler"), Btn::Secondary, th, |_, cx| {
                    cx.quit()
                })
                .into_any_element(),
                ui::button(
                    "customize",
                    pick("Customize", "Personnaliser"),
                    Btn::Secondary,
                    th,
                    move |_, cx| {
                        a.update(cx, |s, cx| s.go(Step::Options, cx)).ok();
                    },
                )
                .into_any_element(),
                ui::button("install", go, Btn::Primary, th, move |_, cx| {
                    b.update(cx, |s, cx| s.start(cx)).ok();
                })
                .into_any_element(),
            ]))
            .into_any_element()
    }

    /// A switch with its words.
    fn option_row(
        &self,
        id: &'static str,
        label: &'static str,
        hint: Option<&'static str>,
        on: bool,
        th: &Theme,
        set: impl Fn(&mut Setup, bool) + 'static,
        cx: &mut Context<Self>,
    ) -> Div {
        let this = cx.entity().downgrade();
        div()
            .h(px(40.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(ui::text(label, 13.5, th.fg))
                    .when_some(hint, |d, h| d.child(ui::text(h, 11.5, th.faint))),
            )
            .child(ui::toggle(id, on, th, move |value, _, cx| {
                this.update(cx, |s, cx| {
                    set(s, value);
                    cx.notify();
                })
                .ok();
            }))
    }

    fn options_screen(&self, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let issue = paths::check_folder(&self.dir);
        let this = cx.entity().downgrade();
        let (back, browse, go) = (this.clone(), this.clone(), this);
        let startup_hint = pick(
            "Glint is there when you sign in",
            "Glint est là dès l'ouverture de session",
        );
        self.page(pick("Options", "Options"), th)
            .child(ui::text(
                pick("Install folder", "Dossier d'installation"),
                12.0,
                th.dim,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h(px(32.0))
                            .px(px(12.0))
                            .rounded(px(10.0))
                            .bg(th.field)
                            .flex()
                            .items_center()
                            .child(ui::text(self.dir.clone(), 12.5, th.fg).truncate()),
                    )
                    .child(ui::button(
                        "browse",
                        pick("Browse…", "Parcourir…"),
                        Btn::Secondary,
                        th,
                        move |_, cx| {
                            browse.update(cx, |s, cx| s.browse(cx)).ok();
                        },
                    )),
            )
            .child(
                div()
                    .h(px(16.0))
                    .child(ui::text(issue.map_or("", |i| i.text()), 11.5, th.red)),
            )
            .child(self.option_row(
                "opt-desktop",
                pick("Desktop shortcut", "Raccourci sur le bureau"),
                None,
                self.desktop,
                th,
                |s, v| s.desktop = v,
                cx,
            ))
            .child(self.option_row(
                "opt-start",
                pick("Start menu shortcut", "Raccourci dans le menu Démarrer"),
                None,
                self.start_menu,
                th,
                |s, v| s.start_menu = v,
                cx,
            ))
            .when(!self.args.update, |d| {
                d.child(self.option_row(
                    "opt-startup",
                    pick(
                        "Launch when Windows starts",
                        "Lancer au démarrage de Windows",
                    ),
                    Some(startup_hint),
                    self.startup,
                    th,
                    |s, v| s.startup = v,
                    cx,
                ))
            })
            .child(self.option_row(
                "opt-launch",
                pick("Start Glint when done", "Lancer Glint à la fin"),
                None,
                self.launch,
                th,
                |s, v| s.launch = v,
                cx,
            ))
            .child(self.foot(vec![
                ui::button("back", pick("Back", "Retour"), Btn::Secondary, th, move |_, cx| {
                    back.update(cx, |s, cx| s.go(Step::Welcome, cx)).ok();
                })
                .into_any_element(),
                {
                    let ok = issue.is_none();
                    ui::button("go", pick("Install", "Installer"), Btn::Primary, th, move |_, cx| {
                        if ok {
                            go.update(cx, |s, cx| s.start(cx)).ok();
                        }
                    })
                    .opacity(if ok { 1.0 } else { 0.4 })
                    .into_any_element()
                },
            ]))
            .into_any_element()
    }

    fn confirm(&self, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let go = this;
        self.page(pick("Uninstall Glint", "Désinstaller Glint"), th)
            .child(
                ui::text(
                    pick(
                        "Glint will be removed from this PC. Your settings stay, unless you choose otherwise.",
                        "Glint sera retiré de ce PC. Tes réglages restent, sauf si tu choisis autrement.",
                    ),
                    13.5,
                    th.dim,
                )
                .whitespace_normal()
                .line_height(px(20.0)),
            )
            .child(self.option_row(
                "opt-purge",
                pick("Also delete my settings", "Supprimer aussi mes réglages"),
                Some(pick(
                    "Layout, widgets, screen time",
                    "Disposition, widgets, temps d'écran",
                )),
                self.purge,
                th,
                |s, v| s.purge = v,
                cx,
            ))
            .child(self.foot(vec![
                ui::button("cancel", pick("Cancel", "Annuler"), Btn::Secondary, th, |_, cx| {
                    cx.quit()
                })
                .into_any_element(),
                ui::button(
                    "uninstall",
                    pick("Uninstall", "Désinstaller"),
                    Btn::Danger,
                    th,
                    move |_, cx| {
                        go.update(cx, |s, cx| s.start(cx)).ok();
                    },
                )
                .into_any_element(),
            ]))
            .into_any_element()
    }

    fn working(&self, th: &Theme) -> AnyElement {
        let p = self.progress();
        let title = match self.mode {
            Mode::Install => pick("Installing…", "Installation…"),
            Mode::Uninstall => pick("Uninstalling…", "Désinstallation…"),
        };
        let what = match p.stage {
            Stage::Closing => pick("Closing Glint", "Fermeture de Glint"),
            Stage::Copying => pick("Copying files", "Copie des fichiers"),
            Stage::Integrating => pick("Setting up Windows", "Configuration de Windows"),
            Stage::Removing => pick("Removing files", "Suppression des fichiers"),
        };
        let fraction = p.fraction();
        self.page(title, th)
            .child(
                div()
                    .mt(px(40.0))
                    .child(ui::progress("install", fraction, th.accent, th)),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(ui::text(what, 12.5, th.dim))
                    .child(ui::text(format!("{:.0} %", fraction * 100.0), 12.5, th.dim)),
            )
            .into_any_element()
    }

    fn done(&self, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let (title, body) = match self.mode {
            Mode::Install => (
                pick("Glint is installed", "Glint est installé"),
                pick(
                    "Right-click the bar to open Settings, or press the Windows key and Glint's.",
                    "Fais un clic droit sur la barre pour ouvrir les réglages.",
                ),
            ),
            Mode::Uninstall => (
                pick("Glint is uninstalled", "Glint est désinstallé"),
                pick("Thank you for trying it.", "Merci de l'avoir essayé."),
            ),
        };
        self.page(title, th)
            .child(ui::text(body, 13.5, th.dim).whitespace_normal())
            .child(self.foot(vec![
                ui::button("finish", pick("Finish", "Terminer"), Btn::Primary, th, move |_, cx| {
                    this.update(cx, |s, cx| s.finish(cx)).ok();
                })
                .into_any_element(),
            ]))
            .into_any_element()
    }

    fn failed(&self, th: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let (back, retry) = (this.clone(), this);
        let message = self.error.clone().unwrap_or_else(|| {
            pick("Something went wrong.", "Un problème est survenu.").to_string()
        });
        let first = match self.mode {
            Mode::Install => (pick("Change folder", "Changer de dossier"), Step::Options),
            Mode::Uninstall => (pick("Close", "Fermer"), Step::Welcome),
        };
        self.page(
            match self.mode {
                Mode::Install => pick(
                    "The install did not finish",
                    "L'installation n'a pas abouti",
                ),
                Mode::Uninstall => pick(
                    "The uninstall did not finish",
                    "La désinstallation n'a pas abouti",
                ),
            },
            th,
        )
        .child(
            div().p(px(12.0)).rounded(px(10.0)).bg(th.fill).child(
                ui::text(message, 12.5, th.red)
                    .whitespace_normal()
                    .line_height(px(18.0)),
            ),
        )
        .child(self.foot(vec![
            ui::button("back", first.0, Btn::Secondary, th, move |_, cx| {
                back.update(cx, |s, cx| s.go(first.1, cx)).ok();
            })
            .into_any_element(),
            ui::button("retry", pick("Try again", "Réessayer"), Btn::Primary, th, move |_, cx| {
                retry.update(cx, |s, cx| s.start(cx)).ok();
            })
            .into_any_element(),
        ]))
        .into_any_element()
    }
}
