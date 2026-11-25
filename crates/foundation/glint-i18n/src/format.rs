// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Putting values in texts.

use crate::t;

/// Puts `args` in the `{}` of `s`, in order.
pub fn fmt(s: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let mut args = args.iter();
    let mut rest = s;
    while let Some(i) = rest.find("{}") {
        out.push_str(&rest[..i]);
        if let Some(a) = args.next() {
            out.push_str(&a.to_string());
        }
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    out
}

/// Minutes as "2h 13m" / "13m".
pub fn duration(min: u32) -> String {
    if min >= 60 {
        fmt(t().common.hours_minutes, &[&(min / 60), &(min % 60)])
    } else {
        fmt(t().common.minutes, &[&min])
    }
}

/// How long ago, in minutes: "just now", "5 min ago", "3 h ago".
pub fn ago(min: u32) -> String {
    let t = t();
    match min {
        0 => t.x.ago_now.into(),
        1..60 => fmt(t.common.minutes_ago, &[&min]),
        60..1440 => fmt(t.x.ago_hours, &[&(min / 60)]),
        _ => fmt(t.x.ago_days, &[&(min / 1440)]),
    }
}

/// "46%".
pub fn percent(n: impl std::fmt::Display) -> String {
    fmt(t().common.percent, &[&n])
}

#[cfg(test)]
mod tests {
    use super::fmt;

    #[test]
    fn values_go_in_order() {
        assert_eq!(fmt("{} of {}", &[&1, &"two"]), "1 of two");
    }

    #[test]
    fn a_missing_value_leaves_nothing() {
        assert_eq!(fmt("a {} b", &[]), "a  b");
    }
}
