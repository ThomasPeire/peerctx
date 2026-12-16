//! Unified line diff. Both numbers are present for context shared by the two sides.
use serde::Serialize;
use similar::TextDiff;

#[derive(Serialize)]
pub(super) struct Line {
    pub local: Option<usize>,
    pub upstream: Option<usize>,
    pub text: String,
}

pub(super) fn compare(local: &str, upstream: &str) -> Vec<Line> {
    let diff = TextDiff::configure()
        .timeout(std::time::Duration::from_secs(1))
        .diff_lines(local, upstream);
    diff.iter_all_changes()
        .map(|change| Line {
            local: change.old_index().map(|n| n + 1),
            upstream: change.new_index().map(|n| n + 1),
            text: change.value().to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_numbers_reconstruct_both_originals_exactly() {
        for (local, upstream) in [
            ("same\r\nold\nend", "same\r\nnew\nmore\nend"),
            ("hello\n", ""),
            ("", "🌿"),
            ("a\na\nb\n", "a\nb\nb"),
            ("same", "same\n"),
        ] {
            let rows = compare(local, upstream);
            for (original, local_side) in [(local, true), (upstream, false)] {
                let mut selected = String::new();
                let mut next = 1;
                for line in &rows {
                    if let Some(number) = if local_side {
                        line.local
                    } else {
                        line.upstream
                    } {
                        assert_eq!(number, next);
                        next += 1;
                        selected.push_str(&line.text);
                    }
                }
                assert_eq!(selected, original);
            }
        }
        let rows = compare("a\nb\n", "a\nc\n");
        assert_eq!((rows[0].local, rows[0].upstream), (Some(1), Some(1)));
    }
}
