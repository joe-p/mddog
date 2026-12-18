use std::ops::Range;
use unicode_bidi::{BidiClass, BidiInfo, Direction, Level, bidi_class, get_base_direction_full};

pub const OBJECT: char = '\u{fffc}';
pub const PARAGRAPH: char = '\u{2029}';
pub const ISOLATE: char = '\u{2068}';
pub const END_ISOLATE: char = '\u{2069}';

pub fn starts_rtl(text: &str) -> Option<bool> {
    match get_base_direction_full(text) {
        Direction::Ltr => Some(false),
        Direction::Rtl => Some(true),
        Direction::Mixed => None,
    }
}

pub fn direction(text: &str) -> Option<bool> {
    starts_rtl(text).or_else(|| starts_rtl(&text.replace([ISOLATE, END_ISOLATE], "")))
}

pub fn is_rtl(c: char) -> bool {
    matches!(bidi_class(c), BidiClass::R | BidiClass::AL)
}

pub fn is_mark(c: char) -> bool {
    bidi_class(c) == BidiClass::NSM
}

pub fn has_rtl(text: &str) -> bool {
    text.chars().any(|c| c >= '\u{590}' && matches!(bidi_class(c), BidiClass::R | BidiClass::AL | BidiClass::AN | BidiClass::RLE | BidiClass::RLO | BidiClass::RLI))
}

pub fn lead(text: &str, level: u8) -> &'static str {
    let has = |f: fn(BidiClass) -> bool| text.chars().any(|c| f(bidi_class(c)));
    let rtl = has(|c| matches!(c, BidiClass::R | BidiClass::AL));
    if level.is_multiple_of(2) {
        return if rtl { "\u{200e}\u{202d}" } else { "" };
    }
    if has(|c| matches!(c, BidiClass::L | BidiClass::EN | BidiClass::AN)) {
        "\u{200f}\u{202e}"
    } else if rtl {
        ""
    } else {
        "\u{200f}"
    }
}

pub fn hidden(c: char) -> bool {
    matches!(c, '\u{202a}'..='\u{202e}')
}

pub fn levels(text: &str, rtl: bool) -> Vec<u8> {
    let base = if rtl { Level::rtl() } else { Level::ltr() };
    let mut out: Vec<u8> = BidiInfo::new(text, Some(base)).levels.iter().map(Level::number).collect();
    let mut before = base.number();
    let mut rest = text.char_indices().peekable();
    while let Some((i, c)) = rest.next() {
        if !hidden(c) {
            before = out[i];
            continue;
        }
        let mut end = i + c.len_utf8();
        while let Some((j, c)) = rest.next_if(|&(_, c)| hidden(c)) {
            end = j + c.len_utf8();
        }
        let after = out.get(end).copied().unwrap_or(base.number());
        out[i..end].fill(before.min(after));
    }
    out
}

pub fn runs(levels: &[u8]) -> Vec<(Range<usize>, u8)> {
    let mut start = 0;
    let run = |c: &[u8]| {
        let r = start..start + c.len();
        start = r.end;
        (r, c[0])
    };
    levels.chunk_by(|a, b| a == b).map(run).collect()
}

pub fn runs_apart_from_spaces(text: &str, levels: &[u8]) -> Vec<(Range<usize>, u8)> {
    let mut out = vec![];
    for (r, level) in runs(levels) {
        let s = &text[r.clone()];
        let (a, b) = (r.end - s.trim_start().len(), r.start + s.trim_end().len());
        let parts = if a >= b { [r, 0..0, 0..0] } else { [r.start..a, a..b, b..r.end] };
        out.extend(parts.into_iter().filter(|p| !p.is_empty()).map(|p| (p, level)));
    }
    out
}

pub fn visual_order(levels: &[u8]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    for l in (1..=levels.iter().copied().max().unwrap_or(0)).rev() {
        let mut i = 0;
        while i < order.len() {
            let n = order[i..].iter().take_while(|&&k| levels[k] >= l).count();
            order[i..i + n].reverse();
            i += n.max(1);
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_reverse_inside_the_line() {
        assert_eq!(visual_order(&[]), Vec::<usize>::new());
        assert_eq!(visual_order(&[0, 0, 0]), [0, 1, 2]);
        assert_eq!(visual_order(&[0, 1, 1, 0]), [0, 2, 1, 3]);
        assert_eq!(visual_order(&[1, 2, 2, 1]), [3, 1, 2, 0]);
    }

    #[test]
    fn a_run_ends_where_the_level_changes() {
        assert_eq!(runs(&[2, 2, 1]), [(0..2, 2), (2..3, 1)]);
        assert_eq!(runs(&[]), []);
    }

    #[test]
    fn spaces_at_the_ends_of_a_run_stand_alone() {
        assert_eq!(runs_apart_from_spaces(" a b  ", &[1; 6]), [(0..1, 1), (1..4, 1), (4..6, 1)]);
        assert_eq!(runs_apart_from_spaces("  ", &[1; 2]), [(0..2, 1)]);
    }

    #[test]
    fn the_first_strong_character_sets_the_direction() {
        assert_eq!(starts_rtl("1. «سلام» hello"), Some(true));
        assert_eq!(starts_rtl("hello سلام"), Some(false));
        assert_eq!(starts_rtl("\u{2068}code\u{2069} سلام"), Some(true));
        assert_eq!(starts_rtl("12 !"), None);
    }
}
