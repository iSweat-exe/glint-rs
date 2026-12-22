// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Every setting: where it is, its name and what it does in a sentence. The
//! pages and the search read the same.

use glint_i18n::{pick, t};

use crate::Page;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Key {
    Theme,
    GlassLook,
    GlassTint,
    GlassRefraction,
    GlassFrost,
    GlassFringe,
    GlassRim,
    AccentFromWallpaper,
    AccentColor,
    Presets,
    BarSize,
    FullAlign,
    FullSplit,
    Spacing,
    Padding,
    WidgetBackgrounds,
    Height,
    Position,
    ReserveSpace,
    Wiggle,
    FrameRate,
    GlassFps,
    Magnification,
    MagnificationSize,
    RiseTime,
    SinkTime,
    HideDelay,
    Genie,
    GenieMethod,
    TopBar,
    BarBackground,
    DropTheme,
    Mascot,
    MascotSize,
    Claude,
    Language,
    Startup,
    HideTaskbar,
    FollowScreen,
    Launcher,
    WinS,
    Config,
    Updates,
    WhatsNew,
    Performance,
    Diagnostics,
}

impl Key {
    /// In the pages' order.
    pub const ALL: [Key; 46] = [
        Key::Theme,
        Key::GlassLook,
        Key::GlassTint,
        Key::GlassRefraction,
        Key::GlassFrost,
        Key::GlassFringe,
        Key::GlassRim,
        Key::AccentFromWallpaper,
        Key::AccentColor,
        Key::Presets,
        Key::BarSize,
        Key::FullAlign,
        Key::FullSplit,
        Key::Spacing,
        Key::Padding,
        Key::WidgetBackgrounds,
        Key::Height,
        Key::Position,
        Key::ReserveSpace,
        Key::Wiggle,
        Key::FrameRate,
        Key::GlassFps,
        Key::Magnification,
        Key::MagnificationSize,
        Key::RiseTime,
        Key::SinkTime,
        Key::HideDelay,
        Key::Genie,
        Key::GenieMethod,
        Key::TopBar,
        Key::BarBackground,
        Key::DropTheme,
        Key::Mascot,
        Key::MascotSize,
        Key::Claude,
        Key::Language,
        Key::Startup,
        Key::HideTaskbar,
        Key::FollowScreen,
        Key::Launcher,
        Key::WinS,
        Key::Config,
        Key::Updates,
        Key::WhatsNew,
        Key::Performance,
        Key::Diagnostics,
    ];

    pub fn page(self) -> Page {
        use Key as K;
        match self {
            K::Theme
            | K::GlassLook
            | K::GlassTint
            | K::GlassRefraction
            | K::GlassFrost
            | K::GlassFringe
            | K::GlassRim
            | K::AccentFromWallpaper
            | K::AccentColor => Page::Appearance,
            K::Presets
            | K::BarSize
            | K::FullAlign
            | K::FullSplit
            | K::Spacing
            | K::Padding
            | K::WidgetBackgrounds
            | K::Height
            | K::Position
            | K::ReserveSpace
            | K::Wiggle => Page::Dock,
            K::FrameRate
            | K::GlassFps
            | K::Magnification
            | K::MagnificationSize
            | K::RiseTime
            | K::SinkTime
            | K::HideDelay
            | K::Genie
            | K::GenieMethod => Page::Animations,
            K::TopBar | K::BarBackground | K::DropTheme => Page::TopBar,
            K::Mascot | K::MascotSize => Page::Mascot,
            K::Claude => Page::Claude,
            K::Language
            | K::Startup
            | K::HideTaskbar
            | K::FollowScreen
            | K::Launcher
            | K::WinS
            | K::Config => Page::General,
            K::Updates | K::WhatsNew | K::Performance | K::Diagnostics => Page::About,
        }
    }

    pub fn title(self) -> &'static str {
        use Key as K;
        let s = &t().s;
        match self {
            K::Theme => s.theme,
            K::GlassLook => pick("Glass look", "Aspect du verre"),
            K::GlassTint => s.tint,
            K::GlassRefraction => s.refraction,
            K::GlassFrost => s.frost,
            K::GlassFringe => s.fringe,
            K::GlassRim => s.rim,
            K::AccentFromWallpaper => s.accent_wallpaper,
            K::AccentColor => s.accent_color,
            K::Presets => s.presets,
            K::BarSize => s.bar_size,
            K::FullAlign => pick("Full width: alignment", "Pleine largeur : alignement"),
            K::FullSplit => pick(
                "Widgets opposite the icons",
                "Widgets à l'opposé des icônes",
            ),
            K::WidgetBackgrounds => pick("Widget backgrounds", "Fond des widgets"),
            K::Spacing => pick("Icon spacing", "Espacement des icônes"),
            K::Padding => pick("Dock padding", "Marge intérieure du dock"),
            K::Height => pick("Height above the edge", "Hauteur au-dessus du bord"),
            K::Position => s.position,
            K::Wiggle => s.wiggle,
            K::FrameRate => pick("Animation frame rate", "Fluidité des animations"),
            K::GlassFps => pick("Glass refresh rate", "Rafraîchissement du verre"),
            K::Magnification => s.magnification,
            K::MagnificationSize => pick("Magnification size", "Taille du grossissement"),
            K::RiseTime => pick("Time to come out", "Durée de sortie"),
            K::SinkTime => pick("Time to go away", "Durée de rangement"),
            K::HideDelay => pick("Delay before hiding", "Attente avant de se ranger"),
            K::Genie => pick("Genie effect", "Effet génie"),
            K::GenieMethod => pick("Genie method", "Méthode du génie"),
            K::TopBar => pick("Top bar", "Barre du haut"),
            K::BarBackground => pick("Bar background", "Fond de la barre"),
            K::DropTheme => pick("Drop theme", "Thème de la goutte"),
            K::Mascot => pick("Mascot", "Mascotte"),
            K::MascotSize => pick("Mascot size", "Taille de la mascotte"),
            K::Claude => "Claude",
            K::Language => s.language,
            K::Startup => s.startup,
            K::HideTaskbar => s.replace_taskbar,
            K::ReserveSpace => pick("Always visible", "Toujours visible"),
            K::FollowScreen => s.follow,
            K::Launcher => t().launcher,
            K::WinS => pick("Win+S opens the launcher", "Win+S ouvre le lanceur"),
            K::Config => s.config,
            K::Updates => s.updates,
            K::WhatsNew => t().whats_new.eyebrow,
            K::Performance => s.perf,
            K::Diagnostics => s.diag,
        }
    }

    /// What it does, for someone who has never seen it.
    pub fn hint(self) -> &'static str {
        use Key as K;
        let s = &t().s;
        match self {
            K::Theme => pick(
                "The colour of the dock, its panels and these settings.",
                "La couleur du dock, de ses panneaux et de ces réglages.",
            ),
            K::GlassLook => pick(
                "Clear shows what is behind as it is; tinted darkens it, to read more easily.",
                "Clair laisse voir le fond tel quel ; teinté l'assombrit, pour mieux lire.",
            ),
            K::GlassTint => s.tint_hint,
            K::GlassRefraction => s.refraction_hint,
            K::GlassFrost => s.frost_hint,
            K::GlassFringe => s.fringe_hint,
            K::GlassRim => s.rim_hint,
            K::AccentFromWallpaper => pick(
                "Glint takes its colour from your wallpaper.",
                "Glint prend sa couleur dans votre fond d'écran.",
            ),
            K::AccentColor => pick(
                "The colour of switches, sliders and selections.",
                "La couleur des interrupteurs, des curseurs et des sélections.",
            ),
            K::Presets => s.presets_hint,
            K::BarSize => pick(
                "Small saves room; full width stretches from one edge of the screen to the other.",
                "Petit gagne de la place ; pleine largeur va d'un bord à l'autre de l'écran.",
            ),
            K::Spacing => pick(
                "The room between two icons of the dock.",
                "L'écart entre deux icônes du dock.",
            ),
            K::Padding => pick(
                "The room between the icons and the edge of the dock, all round.",
                "L'espace entre les icônes et le bord du dock, tout autour.",
            ),
            K::Height => pick(
                "How far the dock stands from the edge of the screen.",
                "La distance entre le dock et le bord de l'écran.",
            ),
            K::Position => pick(
                "At the bottom or at the top of the screen.",
                "En bas ou en haut de l'écran.",
            ),
            K::Wiggle => s.wiggle_hint,
            K::FrameRate => pick(
                "How many pictures a second what moves is drawn with. VSync follows your screen; a limit spares the graphics card.",
                "Le nombre d'images par seconde de tout ce qui bouge. VSync suit votre écran ; une limite ménage la carte graphique.",
            ),
            K::GlassFps => s.refresh_hint,
            K::Magnification => s.magnification_hint,
            K::MagnificationSize => pick(
                "How much bigger the icon under the pointer gets.",
                "De combien grossit l'icône sous le pointeur.",
            ),
            K::RiseTime => pick(
                "How long the dock takes to come out. Less is quicker.",
                "Le temps que met le dock à sortir. Moins, c'est plus vif.",
            ),
            K::SinkTime => pick(
                "How long the dock takes to go away. Less is quicker.",
                "Le temps que met le dock à se ranger. Moins, c'est plus vif.",
            ),
            K::HideDelay => pick(
                "How long the dock waits once the pointer has left, before going.",
                "Le temps que le dock attend après le départ du pointeur, avant de se ranger.",
            ),
            K::Genie => pick(
                "Minimized windows are drawn into their icon in the dock.",
                "Les fenêtres réduites sont aspirées dans leur icône du dock.",
            ),
            K::GenieMethod => pick(
                "DLL is the smoothest but loads a small library into other programs, which antivirus or anti-cheat software may block. Standard loads nothing, with a short flash at times.",
                "DLL est le plus fluide mais charge une petite bibliothèque dans les autres programmes, qu'un antivirus ou un anti-triche peut bloquer. Standard ne charge rien, avec parfois un bref flash.",
            ),
            K::TopBar => pick(
                "A bar at the top of the screen: the app in front, the clock, sound, network and more.",
                "Une barre en haut de l'écran : l'app au premier plan, l'heure, le son, le réseau…",
            ),
            K::BarBackground => pick(
                "What is behind the bar's text and icons.",
                "Ce qu'il y a derrière le texte et les icônes de la barre.",
            ),
            K::DropTheme => pick(
                "The look of the drop in the middle of the bar: Claude's usage or what is playing.",
                "L'aspect de la goutte au milieu de la barre : l'usage de Claude ou la musique.",
            ),
            K::Mascot => pick(
                "A companion that walks on top of the dock.",
                "Un compagnon qui marche sur le dock.",
            ),
            K::MascotSize => pick(
                "How big it is drawn.",
                "La taille à laquelle il est dessiné.",
            ),
            K::Claude => s.claude_hint,
            K::Language => s.language_hint,
            K::Startup => s.startup_hint,
            K::HideTaskbar => s.replace_taskbar_hint,
            K::ReserveSpace => pick(
                "The dock never hides and maximized windows stop before it. Only a full screen app covers it.",
                "Le dock ne se range jamais et les fenêtres agrandies s'arrêtent avant lui. Seule une application en plein écran le couvre.",
            ),
            K::FullAlign => pick(
                "Where the icons are on a full-width dock.",
                "La place des icônes sur un dock en pleine largeur.",
            ),
            K::FullSplit => pick(
                "The widgets go away from the icons, to the other side. In the middle: those placed before your apps go left, the others right.",
                "Les widgets s'éloignent des icônes, de l'autre côté. Au centre : ceux placés avant vos apps vont à gauche, les autres à droite.",
            ),
            K::WidgetBackgrounds => pick(
                "A tile behind each widget, or nothing.",
                "Une tuile derrière chaque widget, ou rien.",
            ),
            K::FollowScreen => pick(
                "With several screens: push the pointer against a screen's edge to bring the dock there.",
                "Avec plusieurs écrans : poussez le pointeur contre le bord d'un écran pour y amener le dock.",
            ),
            K::Launcher => s.hotkey_hint,
            K::WinS => pick(
                "In place of Windows search. Not while an app run as administrator is in front.",
                "À la place de la recherche Windows. Sauf quand une app lancée en administrateur est au premier plan.",
            ),
            K::Config => s.config_hint,
            K::Updates => pick(
                "Glint updates itself; you can also look for a new version now.",
                "Glint se met à jour tout seul ; vous pouvez aussi chercher une version maintenant.",
            ),
            K::WhatsNew => pick(
                "What each version of Glint brought.",
                "Ce qu'a apporté chaque version de Glint.",
            ),
            K::Performance => s.perf_hint,
            K::Diagnostics => s.diag_hint,
        }
    }

    /// Other words someone may look for it with, in English and French.
    fn words(self) -> &'static str {
        use Key as K;
        match self {
            K::Theme => "dark light white clear glass sombre clair blanc verre couleur",
            K::GlassLook | K::GlassTint | K::GlassRefraction | K::GlassFrost => "glass verre",
            K::GlassFringe | K::GlassRim => "glass verre",
            K::AccentFromWallpaper | K::AccentColor => "color accent couleur",
            K::Presets => "layout widgets disposition",
            K::BarSize => "width full largeur taille pleine",
            K::FullAlign => "left center right gauche centre droite pleine largeur",
            K::FullSplit => "split opposite separate oppose separer pleine largeur",
            K::WidgetBackgrounds => "tile card tuile carte transparent",
            K::Spacing => "gap ecart",
            K::Padding => "margin marge padding",
            K::Height => "distance bottom hauteur bord",
            K::Position => "top bottom haut bas",
            K::Wiggle => "edit edition",
            K::FrameRate | K::GlassFps => "fps hz vsync 60 120 144 240 smooth fluide",
            K::Magnification | K::MagnificationSize => "zoom grossir magnification",
            K::RiseTime | K::SinkTime | K::HideDelay => "speed hide vitesse cacher masquer",
            K::Genie | K::GenieMethod => "minimize reduire animation",
            K::TopBar | K::BarBackground | K::DropTheme => "menu bar top goutte drop barre",
            K::Mascot | K::MascotSize => "pet clawd animal",
            K::Claude => "ai usage ia compte account hooks",
            K::Language => "langue francais english",
            K::Startup => "boot login demarrage",
            K::HideTaskbar => "taskbar windows barre des taches",
            K::ReserveSpace => "maximize space place agrandir reserve hide cacher ranger visible",
            K::FollowScreen => "monitor screen ecran",
            K::Launcher => "search alt space recherche",
            K::WinS => "win s search windows shortcut recherche raccourci",
            K::Config => "export import backup sauvegarde",
            K::Updates => "update version mise a jour",
            K::WhatsNew => "changelog notes nouveautes",
            K::Performance => "memory cpu memoire processeur",
            K::Diagnostics => "logs crash journal",
        }
    }
}

/// Lower case and without accents, to compare what is typed.
fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Every word of `query` is somewhere in `text`.
fn matches(query: &str, text: &str) -> bool {
    let text = fold(text);
    fold(query).split_whitespace().all(|w| text.contains(w))
}

/// The settings `query` finds: those whose name it is in first.
pub(crate) fn search(query: &str, page_name: impl Fn(Page) -> &'static str) -> Vec<Key> {
    let (mut named, others): (Vec<Key>, Vec<Key>) = Key::ALL
        .into_iter()
        .partition(|k| matches(query, k.title()));
    named.extend(others.into_iter().filter(|k| {
        let all = format!(
            "{} {} {} {}",
            k.title(),
            k.hint(),
            k.words(),
            page_name(k.page())
        );
        matches(query, &all)
    }));
    named
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_and_case_do_not_matter() {
        assert!(matches("ecran HAUTEUR", "Hauteur au-dessus de l'écran"));
        assert!(!matches("hauteur dock", "Hauteur de la barre"));
    }

    #[test]
    fn a_setting_is_found_by_its_name_first() {
        let found = search("mascot", |_| "");
        assert_eq!(found.first(), Some(&Key::Mascot));
        assert!(found.contains(&Key::MascotSize));
        assert!(search("zzzz", |_| "").is_empty());
    }
}
