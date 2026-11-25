// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The launcher's ranking (OLD/src/lib/launcherSearch.ts): the start of the
//! name matches best, then the start of a word in it, then initials, then any
//! part, then every word of the query, then one typo, then the letters in
//! order.

/// The most that letters in order are worth.
pub const LAST_RESORT: f32 = 100.0;

/// Lowercase, without accents.
fn plain(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            c => c,
        })
        .collect()
}

/// How well `name` (or a keyword, a little less) answers the query; 0: not.
pub fn score(query: &str, name: &str, keywords: &[String]) -> f32 {
    let q = plain(query.trim());
    if q.is_empty() {
        return 1.0;
    }
    keywords
        .iter()
        .map(|k| score_one(&q, k) * 0.9)
        .fold(score_one(&q, name), f32::max)
}

fn score_one(q: &str, text: &str) -> f32 {
    let t = plain(text);
    let words: Vec<&str> = t
        .split(|c: char| c.is_whitespace() || "-_.".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    let longer = t.chars().count().saturating_sub(q.chars().count()) as f32;
    if t == q {
        1000.0
    } else if t.starts_with(q) {
        800.0 - longer.min(100.0)
    } else if words.iter().any(|w| w.starts_with(q)) {
        600.0 - longer.min(100.0)
    } else if words
        .iter()
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .starts_with(q)
    {
        450.0
    } else if let Some(at) = t.find(q) {
        (300.0 - at as f32).max(1.0)
    } else if every_word(q, &t) {
        200.0 - longer.min(50.0)
    } else if words.iter().any(|w| typo(q, w)) {
        140.0 - longer.min(30.0)
    } else if in_order(q, &t) {
        LAST_RESORT - longer.min(90.0)
    } else {
        0.0
    }
}

/// "studio visual" in "visual studio code".
fn every_word(q: &str, t: &str) -> bool {
    let mut words = q.split_whitespace().peekable();
    words.peek().is_some() && q.contains(' ') && words.all(|w| t.contains(w))
}

/// One letter wrong, missing, added or swapped with the next, in what is typed
/// of a word (of four letters at least).
fn typo(q: &str, word: &str) -> bool {
    let (q, w): (Vec<char>, Vec<char>) = (q.chars().collect(), word.chars().collect());
    if q.len() < 4 || w.len() + 1 < q.len() {
        return false;
    }
    // The first letter is seldom wrong, and would match anything.
    if q[0] != w[0] {
        return false;
    }
    let same = q.iter().zip(&w).take_while(|(a, b)| a == b).count();
    let starts = |from: &[char], part: &[char]| from.starts_with(part);
    let (rest, left) = (&q[same..], &w[same..]);
    let swapped = rest.len() >= 2
        && left.len() >= 2
        && rest[0] == left[1]
        && rest[1] == left[0]
        && starts(&left[2..], &rest[2..]);
    let wrong = !rest.is_empty() && !left.is_empty() && starts(&left[1..], &rest[1..]);
    let added = !rest.is_empty() && starts(left, &rest[1..]);
    let missing = !left.is_empty() && starts(&left[1..], rest);
    swapped || wrong || added || missing
}

fn in_order(q: &str, t: &str) -> bool {
    let mut letters = t.chars();
    q.chars().all(|c| letters.any(|l| l == c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn best<'a>(query: &str, names: &[&'a str]) -> &'a str {
        names
            .iter()
            .max_by(|a, b| score(query, a, &[]).total_cmp(&score(query, b, &[])))
            .unwrap()
    }

    #[test]
    fn the_start_of_the_name_wins_then_of_a_word() {
        assert_eq!(best("code", &["Visual Studio Code", "Codex"]), "Codex");
        assert_eq!(
            best("code", &["Decoder", "Visual Studio Code"]),
            "Visual Studio Code"
        );
        assert_eq!(
            best("vsc", &["Visual Studio Code", "Voice Scanner"]),
            "Visual Studio Code"
        );
    }

    #[test]
    fn accents_and_case_do_not_matter() {
        assert!(score("reglages", "Réglages", &[]) > 900.0);
        assert!(score("ÉCRAN", "Écran", &[]) > 900.0);
    }

    #[test]
    fn keywords_count_a_little_less() {
        let keys = ["msedge.exe".to_string()];
        let by_key = score("msedge", "Microsoft Edge", &keys);
        assert!(by_key > 0.0 && by_key < score("msedge", "msedge tool", &[]));
    }

    #[test]
    fn one_typo_is_forgiven() {
        for q in [
            "discrod", "dicsord", "discorrd", "discrd", "discord", "dixcord",
        ] {
            assert!(score(q, "Discord", &[]) > 100.0, "{q}");
        }
        assert_eq!(best("discrod", &["Disk Cleanup", "Discord"]), "Discord");
        assert!(!typo("disk", "word") && !typo("abc", "abd"));
    }

    #[test]
    fn words_come_in_any_order() {
        assert_eq!(
            best("studio visual", &["Visual Studio Code", "Android Studio"]),
            "Visual Studio Code"
        );
        assert_eq!(score("studio zzz", "Visual Studio", &[]), 0.0);
    }

    #[test]
    fn letters_in_order_are_the_last_resort() {
        assert!(score("ntpd", "Notepad", &[]) > 0.0);
        assert_eq!(score("xyz", "Notepad", &[]), 0.0);
    }

    /// `cargo test -p glint-launcher live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        glint_apps::prepare_installed();
        while !glint_apps::installed_listed() {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let running = glint_apps::running_unpinned(&glint_apps::running_now(), &[]);
        let all = glint_apps::with_others(running);
        println!("{} apps", all.len());
        for q in ["Discord", "discrod", "dis", "code", "param", "term"] {
            let mut found: Vec<_> = all
                .iter()
                .map(|a| (score(q, &a.name, &a.matches), &a.name))
                .filter(|f| f.0 > 0.0)
                .collect();
            found.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("{q}: {:?}", &found[..found.len().min(4)]);
        }
    }
}
