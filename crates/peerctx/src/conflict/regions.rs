//! Align edits on common-ancestor line coordinates. Keep original terminators in every slice.
use serde::Serialize;
use similar::{ChangeTag, DiffTag, TextDiff};
use std::ops::Range;

#[derive(Debug, Serialize)]
pub(super) struct Region {
    pub changed: bool,
    pub left: Vec<Span>,
    pub right: Vec<Span>,
    pub base: String,
    pub local: String,
    pub upstream: String,
    pub local_line: usize,
    pub upstream_line: usize,
    // None requires an explicit decision, including for an empty result.
    pub result: Option<String>,
}

#[derive(Debug, Serialize)]
pub(super) struct Span {
    text: String,
    highlight: bool,
}

// Emit display-only runs. The editor always saves the original side strings.
fn panes(
    local: &str,
    upstream: &str,
    local_line: usize,
    upstream_line: usize,
) -> (Vec<Span>, Vec<Span>) {
    let diff = TextDiff::configure()
        .timeout(std::time::Duration::from_millis(100))
        .diff_words(local, upstream);
    let render = |mut number: usize, excluded: ChangeTag| {
        let mut spans = Vec::new();
        let mut line_start = true;
        for change in diff.iter_all_changes().filter(|c| c.tag() != excluded) {
            for part in change.value().split_inclusive('\n') {
                if line_start {
                    spans.push(Span {
                        text: format!("{number:>4}  "),
                        highlight: false,
                    });
                    number += 1;
                }
                line_start = part.ends_with('\n');
                spans.push(Span {
                    text: part.replace("\r\n", "\n"),
                    highlight: change.tag() != ChangeTag::Equal,
                });
            }
        }
        spans
    };
    (
        render(local_line, ChangeTag::Insert),
        render(upstream_line, ChangeTag::Delete),
    )
}

struct Edit {
    range: Range<usize>,
    replacement: String,
    upstream: bool,
}

fn edits(base: &[&str], side: &str, upstream: bool) -> Vec<Edit> {
    let side: Vec<_> = side.split_inclusive('\n').collect();
    let diff = TextDiff::configure()
        .timeout(std::time::Duration::from_secs(1))
        .diff_slices(base, &side);
    diff.ops()
        .iter()
        .filter(|op| op.tag() != DiffTag::Equal)
        .map(|op| Edit {
            range: op.old_range(),
            replacement: diff.new_slices()[op.new_range()].concat(),
            upstream,
        })
        .collect()
}

fn apply(base: &[&str], range: Range<usize>, group: &[Edit], upstream: bool) -> String {
    let mut pos = range.start;
    let mut text = String::new();
    for edit in group.iter().filter(|e| e.upstream == upstream) {
        text.push_str(&base[pos..edit.range.start].concat());
        text.push_str(&edit.replacement);
        pos = edit.range.end;
    }
    text.push_str(&base[pos..range.end].concat());
    text
}

pub(super) fn compare(base: &str, local: &str, upstream: &str) -> Vec<Region> {
    let lines: Vec<_> = base.split_inclusive('\n').collect();
    let mut changes = edits(&lines, local, false);
    changes.extend(edits(&lines, upstream, true));
    changes.sort_by_key(|e| (e.range.start, e.range.end));
    let mut regions = Vec::new();
    let (mut local_line, mut upstream_line) = (1, 1);
    let mut add = |range: Range<usize>, group: &[Edit]| {
        let local = apply(&lines, range.clone(), group, false);
        let upstream = apply(&lines, range.clone(), group, true);
        let base = lines[range].concat();
        let result = if local == upstream || upstream == base {
            Some(local.clone())
        } else if local == base {
            Some(upstream.clone())
        } else {
            None
        };
        let next_local = local_line + local.split_inclusive('\n').count();
        let next_upstream = upstream_line + upstream.split_inclusive('\n').count();
        let changed = !group.is_empty();
        let (left, right) = if changed {
            panes(&local, &upstream, local_line, upstream_line)
        } else {
            Default::default()
        };
        regions.push(Region {
            changed,
            left,
            right,
            base,
            local,
            upstream,
            result,
            local_line,
            upstream_line,
        });
        local_line = next_local;
        upstream_line = next_upstream;
    };
    let mut pos = 0;
    let mut rest = changes.as_slice();
    while let Some(first) = rest.first() {
        let start = first.range.start;
        if pos < start {
            add(pos..start, &[]);
        }
        let mut end = first.range.end;
        let mut count = 1;
        for next in &rest[1..] {
            if next.range.start >= end && !(start == end && next.range == first.range) {
                break;
            }
            end = end.max(next.range.end);
            count += 1;
        }
        add(start..end, &rest[..count]);
        rest = &rest[count..];
        pos = end;
    }
    if pos < lines.len() {
        add(pos..lines.len(), &[]);
    }
    regions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_overlapping_different_edits_need_a_decision() {
        let regions = compare("1\r\n2\r\n3\r\n4", "A\r\n2\r\nL\r\n4", "1\r\n2\r\nR\r\nZ");
        assert_eq!(regions.iter().filter(|r| r.result.is_none()).count(), 1);
        assert_eq!(
            regions
                .iter()
                .map(|r| r.result.as_ref().unwrap_or(&r.upstream).as_str())
                .collect::<String>(),
            "A\r\n2\r\nR\r\nZ"
        );
        assert_eq!(
            regions
                .iter()
                .find(|r| r.result.is_none())
                .unwrap()
                .local_line,
            3
        );
    }
    #[test]
    fn each_pane_reconstructs_its_input() {
        for (base, local, remote) in [
            ("", "left", "right"),
            ("old\n", "", "up"),
            ("q\n", "a\nq\n", "a\nq\n"),
            ("a\nb\n", "a\nl\nb\n", "a\nr\nb\n"),
            ("a", "a\n", "a"),
        ] {
            let r = compare(base, local, remote);
            assert_eq!(
                r.iter().map(|b| b.local.as_str()).collect::<String>(),
                local
            );
            assert_eq!(
                r.iter().map(|b| b.upstream.as_str()).collect::<String>(),
                remote
            );
            assert_eq!(r.iter().map(|b| b.base.as_str()).collect::<String>(), base);
        }
    }
}
