// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The two lists of widgets, the open drop's and the closed one's: adding,
//! taking away, and putting one where another is.

use glint_settings::DropWidget;

/// Each widget once, in the order first seen.
pub(crate) fn cleaned(list: &[DropWidget]) -> Vec<DropWidget> {
    let mut out = Vec::new();
    for w in list {
        if !out.contains(w) {
            out.push(*w);
        }
    }
    out
}

/// Added at the end, or taken away.
pub(crate) fn toggled(list: &[DropWidget], widget: DropWidget) -> Vec<DropWidget> {
    let mut out = cleaned(list);
    match out.iter().position(|w| *w == widget) {
        Some(i) => {
            out.remove(i);
        }
        None => out.push(widget),
    }
    out
}

/// `widget` put where `onto` is (past it when it comes from before), or at
/// the end; added if it was not there.
pub(crate) fn placed(
    list: &[DropWidget],
    widget: DropWidget,
    onto: Option<DropWidget>,
) -> Vec<DropWidget> {
    let mut out = cleaned(list);
    let from = out.iter().position(|w| *w == widget);
    let to = onto.and_then(|o| out.iter().position(|w| *w == o));
    if from.is_some() && from == to {
        return out;
    }
    if let Some(i) = from {
        out.remove(i);
    }
    match to {
        Some(i) => out.insert(i.min(out.len()), widget),
        None => out.push(widget),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use DropWidget::{Ai, Clock, Music};

    #[test]
    fn widgets_are_added_and_taken_away() {
        assert_eq!(cleaned(&[Ai, Ai, Music]), [Ai, Music]);
        assert_eq!(toggled(&[Ai, Music], Clock), [Ai, Music, Clock]);
        assert_eq!(toggled(&[Ai, Music], Ai), [Music]);
    }

    #[test]
    fn a_widget_goes_where_it_is_dropped() {
        let all = [Ai, Music, Clock];
        assert_eq!(placed(&all, Clock, Some(Ai)), [Clock, Ai, Music]);
        assert_eq!(placed(&all, Ai, Some(Clock)), [Music, Clock, Ai]);
        assert_eq!(placed(&all, Music, Some(Music)), all);
        assert_eq!(placed(&all, Ai, None), [Music, Clock, Ai]);
        assert_eq!(placed(&[Ai], Clock, Some(Ai)), [Clock, Ai]);
        assert_eq!(placed(&[], Clock, None), [Clock]);
    }
}
