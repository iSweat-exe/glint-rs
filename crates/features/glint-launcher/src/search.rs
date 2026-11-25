// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The launcher's ranking (OLD/src/lib/launcherSearch.ts): the start of the
//! name matches best, then the start of a word in it, then initials, then any
//! part, then the letters in order.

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
    } else if in_order(q, &t) {
        100.0 - longer.min(90.0)
    } else {
        0.0
    }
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
    fn letters_in_order_are_the_last_resort() {
        assert!(score("ntpd", "Notepad", &[]) > 0.0);
        assert_eq!(score("xyz", "Notepad", &[]), 0.0);
    }
}
