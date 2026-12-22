// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A bar across the whole screen: where the room its content leaves goes.

/// Where the content is gathered: the start (left), the middle or the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Middle,
    End,
}

/// The room put before the content, then before and after the apps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread {
    pub left: f32,
    pub before: f32,
    pub after: f32,
}

/// `area`: the screen's width. `content`: the row's at rest, `grown` wider
/// now (the apps, magnified). `apps`: where they start in the row and their
/// width at rest. `split`: the widgets go away from the apps, which keep to
/// `align`; else everything stays together there.
pub fn spread(
    area: f32,
    content: f32,
    grown: f32,
    apps: Option<(f32, f32)>,
    align: Align,
    split: bool,
) -> Spread {
    let free = (area - content - grown).max(0.0);
    let Some((from, width)) = apps.filter(|_| split) else {
        let left = match align {
            Align::Start => 0.0,
            Align::Middle => free / 2.0,
            Align::End => free,
        };
        return Spread {
            left,
            ..Spread::default()
        };
    };
    let before = match align {
        Align::Start => 0.0,
        // The apps in the middle of the screen, if the sides leave room.
        Align::Middle => (area / 2.0 - (width + grown) / 2.0 - from).clamp(0.0, free),
        Align::End => free,
    };
    Spread {
        left: 0.0,
        before,
        after: free - before,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APPS: Option<(f32, f32)> = Some((8.0, 200.0));

    #[test]
    fn together_it_moves_as_one() {
        let at = |a| spread(1000.0, 600.0, 0.0, APPS, a, false).left;
        assert_eq!(at(Align::Start), 0.0);
        assert_eq!(at(Align::Middle), 200.0);
        assert_eq!(at(Align::End), 400.0);
    }

    #[test]
    fn split_in_the_middle_centres_the_apps_and_fills_the_width() {
        let s = spread(1000.0, 600.0, 0.0, APPS, Align::Middle, true);
        assert_eq!(s.before + 8.0 + 100.0, 500.0);
        assert_eq!(s.before + s.after, 400.0);
    }

    #[test]
    fn split_on_a_side_leaves_the_widgets_where_they_are() {
        // The apps grow into the room between them and the widgets.
        for grown in [0.0, 40.0] {
            let start = spread(1000.0, 600.0, grown, APPS, Align::Start, true);
            assert_eq!((start.before, start.after), (0.0, 400.0 - grown));
            let end = spread(1000.0, 600.0, grown, APPS, Align::End, true);
            assert_eq!((end.before, end.after), (400.0 - grown, 0.0));
        }
    }

    #[test]
    fn a_crowded_bar_has_no_room_to_share() {
        let s = spread(500.0, 600.0, 0.0, APPS, Align::Middle, true);
        assert_eq!(s, Spread::default());
    }
}
