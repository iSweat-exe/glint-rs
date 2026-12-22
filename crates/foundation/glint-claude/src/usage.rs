// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The text `claude -p /usage` prints. Its format is not documented, so this
//! only looks for a percentage next to "session" and to "week".

/// The percentage written in `line`, if any.
fn percentage(line: &str) -> Option<f32> {
    let end = line.find('%')?;
    let digits: String = line[..end]
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let value: f32 = digits.chars().rev().collect::<String>().parse().ok()?;
    (0.0..=100.0).contains(&value).then_some(value / 100.0)
}

/// The 5-hour (session) and weekly limits used, 0..1.
pub fn parse_usage(text: &str) -> Option<(f32, Option<f32>)> {
    let (mut session, mut week) = (None, None);
    // The heading a percentage belongs to: on its line, or above it.
    let mut under = None;
    for line in text.lines() {
        let low = line.to_lowercase();
        if low.contains("session") {
            under = Some(false);
        } else if low.contains("week") {
            under = Some(true);
        }
        if let (Some(weekly), Some(used)) = (under, percentage(line)) {
            let slot = if weekly { &mut week } else { &mut session };
            // The first of each: "all models" comes before the others.
            slot.get_or_insert(used);
            under = None;
        }
    }
    session.map(|s| (s, week))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_layouts() {
        let lines = "Current session: 45% used · resets 3pm\nCurrent week (all models): 12% used";
        assert_eq!(parse_usage(lines), Some((0.45, Some(0.12))));
        let blocks = "Current session\n ███ 45% used\n Resets 3pm\n\nCurrent week (all models)\n █ 12% used\n\nCurrent week (other)\n 90% used";
        assert_eq!(parse_usage(blocks), Some((0.45, Some(0.12))));
        assert_eq!(parse_usage("You are not signed in"), None);
    }
}
