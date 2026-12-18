use crate::render::bidi;
use crate::term;
use std::ops::Range;

const MIRRORED: &str = "()[]{}<>«»";
const SPLITS_AT_JOINERS: (u32, u32) = (0, 48);

#[derive(Clone, Copy)]
pub enum Panel {
    Chrome { status: u16 },
    List,
}

#[derive(Clone, Copy, PartialEq)]
enum Holds {
    Title,
    Path,
    Status,
}

impl Panel {
    fn holds(self, row: Option<u16>, column: usize) -> Holds {
        match self {
            Panel::Chrome { status } if row == Some(status) => Holds::Status,
            Panel::List if column == 0 => Holds::Path,
            _ => Holds::Title,
        }
    }
}

pub fn reorder(out: &mut String, from: usize, version: (u32, u32), panel: Panel) {
    if !affected(&out[from..]) {
        return;
    }
    let text = out.split_off(from);
    let mut rest = text.as_str();
    let mut style = String::new();
    let mut row = Row::default();
    let mut line = None;
    while let Some(c) = rest.chars().next() {
        if c != '\x1b' {
            if !(joiner(c) && version < SPLITS_AT_JOINERS && row.chars.last().is_some_and(|&p| script(p))) {
                row.push(c, &style);
            }
            rest = &rest[c.len_utf8()..];
            continue;
        }
        let n = escape(rest);
        let seq = &rest[..n];
        rest = &rest[n..];
        if !(seq.starts_with("\x1b[") && seq.ends_with('m')) {
            row.flush(out, panel, line);
            out.push_str(seq);
            if let Some(at) = seq.strip_prefix("\x1b[").and_then(|s| s.strip_suffix('H')) {
                line = at.split(';').next().and_then(|n| n.parse().ok());
            }
            continue;
        }
        if seq == "\x1b[0m" {
            style.clear();
        } else {
            style.push_str(seq);
        }
        row.raw.push_str(seq);
        row.end.clone_from(&style);
    }
    row.flush(out, panel, line);
}

fn affected(s: &str) -> bool {
    bidi::has_rtl(s) || s.chars().any(digit)
}

fn escape(s: &str) -> usize {
    let b = s.as_bytes();
    match b.get(1) {
        Some(b'[') => b[2..].iter().position(|c| (0x40..=0x7e).contains(c)).map_or(b.len(), |i| i + 3),
        Some(b'_' | b']' | b'P') => [s.find("\x1b\\").map(|i| i + 2), s.find('\x07').map(|i| i + 1)].into_iter().flatten().min().unwrap_or(b.len()),
        Some(_) => 1 + s[1..].chars().next().map_or(0, char::len_utf8),
        None => b.len(),
    }
}

#[derive(Default)]
struct Row {
    raw: String,
    end: String,
    chars: Vec<char>,
    styles: Vec<String>,
}

impl Row {
    fn push(&mut self, c: char, style: &str) {
        self.raw.push(c);
        self.chars.push(c);
        self.styles.push(style.to_string());
    }

    fn flush(&mut self, out: &mut String, panel: Panel, line: Option<u16>) {
        let row = std::mem::take(self);
        self.end.clone_from(&row.end);
        if !affected(&row.raw) {
            out.push_str(&row.raw);
            return;
        }
        let mut on: Option<&str> = None;
        for (i, c) in ordered(&row.chars, &row.styles, |column| panel.holds(line, column)) {
            if on != Some(&row.styles[i]) {
                out.push_str("\x1b[0m");
                out.push_str(&row.styles[i]);
                on = Some(&row.styles[i]);
            }
            out.push(c);
        }
        out.push_str("\x1b[0m");
        out.push_str(&row.end);
    }
}

fn ordered(chars: &[char], styles: &[String], holds: impl Fn(usize) -> Holds) -> Vec<(usize, char)> {
    let colored = |k: usize| styles[k].contains("38;2");
    let gap = |k: usize| chars[k] == ' ' && (chars.get(k + 1) == Some(&' ') || (k > 0 && colored(k - 1) && !colored(k)));
    let mut out = Vec::with_capacity(chars.len());
    let (mut i, mut column) = (0, 0);
    while i < chars.len() {
        if frame(chars[i]) || chars[i] == ' ' {
            out.push((i, chars[i]));
            i += 1;
            continue;
        }
        let end = (i..chars.len()).find(|&k| frame(chars[k]) || gap(k)).unwrap_or(chars.len());
        parts(chars, styles, i..end, holds(column), &mut out);
        (i, column) = (end, column + 1);
    }
    out
}

fn parts(chars: &[char], styles: &[String], at: Range<usize>, mut holds: Holds, out: &mut Vec<(usize, char)>) {
    let mut i = at.start;
    while i < at.end {
        let divides = |c: char| match holds {
            Holds::Title => false,
            Holds::Path => matches!(c, '/' | '>'),
            Holds::Status => matches!(c, '/' | '"' | '·' | '›'),
        };
        if divides(chars[i]) || chars[i] == ' ' {
            if chars[i] == '›' {
                holds = Holds::Title;
            }
            out.push((i, chars[i]));
            i += 1;
            continue;
        }
        let end = (i..at.end).find(|&k| divides(chars[k])).unwrap_or(at.end);
        let last = i + chars[i..end].iter().rposition(|&c| c != ' ').map_or(0, |k| k + 1);
        phrase(&chars[i..last], &styles[i..last], i, holds != Holds::Title, out);
        i = last;
    }
}

fn frame(c: char) -> bool {
    matches!(c, '•' | '\u{2500}'..='\u{259f}')
}

#[derive(Clone, Copy, PartialEq)]
enum Class {
    Letter,
    Digit,
    Other,
}

fn phrase(chars: &[char], styles: &[String], at: usize, names: bool, out: &mut Vec<(usize, char)>) {
    let text: String = chars.iter().collect();
    let keep = |out: &mut Vec<(usize, char)>| out.extend(chars.iter().enumerate().map(|(i, &c)| (at + i, c)));
    if !affected(&text) {
        return keep(out);
    }
    let file = names && text.rsplit_once('.').is_some_and(|(_, e)| !e.is_empty() && e.chars().all(|c| c.is_ascii_alphanumeric()));
    let by_byte = bidi::levels(&text, !file && bidi::starts_rtl(&text) == Some(true));
    let mut units: Vec<(usize, usize, u8, Class)> = vec![];
    let mut whole: Vec<bool> = vec![];
    for (i, (b, &c)) in text.char_indices().map(|(b, _)| b).zip(chars).enumerate() {
        let before = i.checked_sub(1).map(|k| chars[k]);
        let class = if digit(c) {
            Class::Digit
        } else if bidi::is_rtl(c) {
            Class::Letter
        } else {
            Class::Other
        };
        let in_word = units.last().is_some_and(|u| u.3 == Class::Letter);
        let flag = regional(c) && before.is_some_and(regional) && whole.last() == Some(&false);
        let joins = i > 0 && (joiner(c) || bidi::is_mark(c) || tone(c) || flag || (!in_word && before == Some('\u{200d}')));
        whole.push(joins);
        let apart = i > 0 && (styles[i] != styles[i - 1] || (class == Class::Letter && (before.is_some_and(joiner) || chars.get(i + 1).is_some_and(|&n| joiner(n)))));
        match units.last_mut() {
            Some(u) if joins || (!apart && (u.2, u.3) == (by_byte[b], class)) => u.1 = i + 1,
            _ => units.push((i, i + 1, by_byte[b], class)),
        }
    }
    let levels: Vec<u8> = units.iter().map(|u| u.2).collect();
    for u in bidi::visual_order(&levels) {
        let (a, b, level, class) = units[u];
        match class {
            Class::Digit => out.extend((a..b).rev().map(|i| (at + i, chars[i]))),
            Class::Other if level % 2 == 1 => {
                let mut end = b;
                for start in (a..b).rev().filter(|&i| !whole[i] || i == a) {
                    out.extend((start..end).map(|i| (at + i, if end - start == 1 { mirror(chars[i]) } else { chars[i] })));
                    end = start;
                }
            }
            _ => out.extend((a..b).map(|i| (at + i, chars[i]))),
        }
    }
}

pub fn caret(typed: &str, panel: Panel) -> usize {
    let chars: Vec<char> = typed.trim_end().chars().collect();
    let Some(last) = chars.len().checked_sub(1).filter(|_| affected(typed)) else { return term::width(typed) };
    let mut shown = vec![];
    let holds = match panel {
        Panel::Chrome { .. } => Holds::Status,
        Panel::List => Holds::Path,
    };
    parts(&chars, &vec![String::new(); chars.len()], 0..chars.len(), holds, &mut shown);
    let at = shown.iter().position(|&(i, _)| i == last).unwrap_or(last);
    let cells = |to: usize| term::width(&shown[..to].iter().map(|s| s.1).collect::<String>());
    if digit(chars[last]) {
        return cells(at + shown[at..].iter().take_while(|s| digit(s.1)).count());
    }
    if script(chars[last]) {
        let word = shown[..at].iter().rev().take_while(|s| script(s.1) && !digit(s.1)).count();
        return cells(at - word);
    }
    let goes_left = chars[..last].iter().rposition(|&c| c != ' ').and_then(|p| shown.iter().position(|s| s.0 == p)).is_some_and(|p| p > at);
    cells(if goes_left { at } else { at + 1 })
}

fn script(c: char) -> bool {
    bidi::is_rtl(c) || digit(c) || (bidi::is_mark(c) && ('\u{590}'..'\u{900}').contains(&c))
}

fn tone(c: char) -> bool {
    ('\u{1f3fb}'..='\u{1f3ff}').contains(&c)
}

fn regional(c: char) -> bool {
    ('\u{1f1e6}'..='\u{1f1ff}').contains(&c)
}

fn joiner(c: char) -> bool {
    matches!(c, '\u{200c}' | '\u{200d}')
}

fn digit(c: char) -> bool {
    matches!(c, '\u{660}'..='\u{669}' | '\u{6f0}'..='\u{6f9}')
}

fn mirror(c: char) -> char {
    MIRRORED.chars().position(|m| m == c).and_then(|i| MIRRORED.chars().nth(i ^ 1)).unwrap_or(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(s: &str, row: u16, panel: Panel) -> String {
        let mut out = format!("\x1b[{row};1H{s}");
        reorder(&mut out, 0, (0, 48), panel);
        let re = regex::Regex::new("\x1b\\[[0-9;]*[mH]").unwrap();
        re.replace_all(&out, "").into_owned()
    }

    fn cells(s: &str) -> String {
        drawn(s, 3, Panel::Chrome { status: 9 })
    }

    fn status(s: &str) -> String {
        drawn(s, 9, Panel::Chrome { status: 9 })
    }

    fn list(s: &str) -> String {
        drawn(s, 4, Panel::List)
    }

    #[test]
    fn words_sit_in_display_order() {
        assert_eq!(cells(" بخش دوم از متن  "), " متن از دوم بخش  ");
        assert_eq!(cells("راهنمای نصب mddog"), "mddog نصب راهنمای");
        assert_eq!(cells("hello سلام دنیا there"), "hello دنیا سلام there");
        assert_eq!(cells("سلام (دنیا)، بعد!"), "!بعد ،(دنیا) سلام");
        assert_eq!(cells("ویژگی\u{200c}ها"), "های\u{200c}ویژگ");
        assert_eq!(list(" > سلام دنیا"), " > دنیا سلام");
    }

    #[test]
    fn digits_are_sent_backwards_since_kitty_flips_them() {
        assert_eq!(status("\"۰۹۱۲ ۳۴۵\" 1/9"), "\"۲۱۹۰ ۵۴۳\" 1/9");
        assert_eq!(cells("فصل ۱۲ و 34"), "34 و ۲۱ فصل");
    }

    #[test]
    fn columns_and_path_parts_stay_in_place() {
        assert_eq!(list(" ▌docs/سلام دنیا.md  فایل دیگر  1m"), " ▌docs/دنیا سلام.md  دیگر فایل  1m");
        assert_eq!(status(" a.md  \"سلام دنیا\" 1/9 "), " a.md  \"دنیا سلام\" 1/9 ");
        assert_eq!(cells("بخش یک…   │"), "…یک بخش   │");
        assert_eq!(status(" سلام دنیا.md › نصب / اجرا "), " دنیا سلام.md › اجرا / نصب ");
        assert_eq!(list(" a.md  نصب / اجرا Node.js  1m"), " a.md  Node.js اجرا / نصب  1m");
    }

    #[test]
    fn a_heading_is_one_phrase_whatever_it_holds() {
        assert_eq!(cells(" راهنمای نصب Node.js  │"), " Node.js نصب راهنمای  │");
        assert_eq!(cells(" راهنمای \"نصب\" برنامه  │"), " برنامه \"نصب\" راهنمای  │");
        assert_eq!(cells(" نصب / اجرا  │"), " اجرا / نصب  │");
    }

    #[test]
    fn colors_follow_their_characters_and_other_text_is_untouched() {
        let mut out = String::from("\x1b[1;1H\x1b[0m\x1b[31mسلام \x1b[32mدنیا\x1b[0m\x1b[2;1H\x1b[1mplain\x1b[0m\x1b_Ga=p,i=1\x1b\\");
        reorder(&mut out, 0, (0, 48), Panel::List);
        assert_eq!(out, "\x1b[1;1H\x1b[0m\x1b[31m\x1b[32mدنیا\x1b[0m\x1b[31m سلام\x1b[0m\x1b[2;1H\x1b[1mplain\x1b[0m\x1b_Ga=p,i=1\x1b\\");
        let mut hit = String::from("\x1b[1mراهنما\x1b[0mی");
        reorder(&mut hit, 0, (0, 48), Panel::List);
        assert_eq!(hit, "\x1b[0mی\x1b[0m\x1b[1mراهنما\x1b[0m");
        let plain = "\x1b[1;1Hplain \x1b[1mtext\x1b[0m".to_string();
        let mut same = plain.clone();
        reorder(&mut same, 0, (0, 48), Panel::List);
        assert_eq!(same, plain);
    }

    #[test]
    fn an_older_kitty_gets_no_joiners() {
        let mut out = String::from("ویژگی\u{200c}ها دوم");
        reorder(&mut out, 0, (0, 47), Panel::List);
        assert_eq!(out, "\x1b[0mدوم ویژگیها\x1b[0m");
    }

    #[test]
    fn a_full_title_stays_clear_of_the_age() {
        let mut out = String::from("\x1b[0m\x1b[38;2;1;2;3mبخش یک…\x1b[0m \x1b[38;2;1;2;3m1m \x1b[0m");
        reorder(&mut out, 0, (0, 48), Panel::List);
        assert_eq!(out, "\x1b[0m\x1b[38;2;1;2;3m…یک بخش\x1b[0m \x1b[0m\x1b[38;2;1;2;3m1m \x1b[0m");
    }

    #[test]
    fn emoji_stay_whole() {
        for emoji in ["⚙\u{fe0f}", "👍🏽", "👨\u{200d}💻", "🇮🇷", "1\u{fe0f}\u{20e3}"] {
            assert_eq!(cells(&format!("سلام {emoji} دنیا")), format!("دنیا {emoji} سلام"));
            assert_eq!(cells(&format!("سلام {emoji}{emoji}")), format!("{emoji}{emoji} سلام"));
        }
        let mut out = String::from("👨\u{200d}💻 ویژگی\u{200c}ها");
        reorder(&mut out, 0, (0, 40), Panel::List);
        assert_eq!(out, "\x1b[0mویژگیها 👨\u{200d}💻\x1b[0m");
    }

    #[test]
    fn the_caret_sits_where_the_next_letter_goes() {
        assert_eq!(
            ["", "abc", "سلام", "سلام دنیا", "سلام abc", "abc سلام", "سلام/دنیا نو", "سلام ۱۲", "۱۲", "سلام!", "سلام دنیا.", "abc سلام!", "abc!"].map(|s| caret(s, Panel::List)),
            [0, 3, 0, 0, 3, 4, 5, 2, 2, 0, 0, 9, 4]
        );
    }
}
