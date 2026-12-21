#![allow(clippy::unwrap_used, reason = "a failed step should fail the test")]

//! Checks the parser's `Doc` for `fixtures/math` against `tests/math.golden`: one line per block that
//! holds math or a `$`, inline math as `⟨…⟩`, display math as `⟦…⟧`, code spans in backticks. Run with
//! `UPDATE_GOLDEN=1` to write the golden after a parser change, then read its diff.

use mddog::render::doc::{self, Block, Inline};

fn inl(v: &[Inline], out: &mut String, dollar: &mut bool, math: &mut bool) {
    for i in v {
        match i {
            Inline::Text(t, st) if st.code => {
                out.push('`');
                out.push_str(t);
                out.push('`');
            }
            Inline::Text(t, _) => {
                *dollar |= t.contains('$');
                out.push_str(t);
            }
            Inline::Math(t, _) => {
                *math = true;
                out.push('⟨');
                out.push_str(t);
                out.push('⟩');
            }
            Inline::FootRef(n, _) => out.push_str(&n.to_string()),
            Inline::Soft | Inline::Hard => out.push(' '),
            Inline::Img { .. } | Inline::Ruby { .. } => {}
        }
    }
}

fn line(v: &[Inline], out: &mut String) {
    let (mut s, mut dollar, mut math) = (String::new(), false, false);
    inl(v, &mut s, &mut dollar, &mut math);
    if dollar || math {
        out.push_str(&s.split_whitespace().collect::<Vec<_>>().join(" "));
        out.push('\n');
    }
}

fn blocks(bs: &[Block], out: &mut String) {
    for b in bs {
        match b {
            Block::Para(v, _) | Block::Text(v, _) | Block::Heading(_, v, _, _) => line(v, out),
            Block::Math(t, _) => {
                let s = format!("⟦$${t}$$⟧");
                out.push_str(&s.split_whitespace().collect::<Vec<_>>().join(" "));
                out.push('\n');
            }
            Block::Quote(c) | Block::Alert { body: c, .. } | Block::Align(_, c) => blocks(c, out),
            Block::Details { summary, body, .. } => {
                line(summary, out);
                blocks(body, out);
            }
            Block::List { items, .. } => items.iter().for_each(|i| blocks(&i.blocks, out)),
            Block::Table { head, rows, .. } => {
                for c in head.iter().chain(rows.iter().flatten()) {
                    line(c, out);
                }
            }
            Block::Footnotes(f) => f.iter().for_each(|f| blocks(&f.2, out)),
            _ => {}
        }
    }
}

#[test]
fn native_math_against_golden() {
    let mut fx: Vec<_> = std::fs::read_dir("fixtures/math").unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "md") && !p.ends_with("SOURCES.md")).collect();
    fx.sort();
    let mut out = String::new();
    for f in fx {
        out.push_str(&format!("=== {}\n", f.file_stem().unwrap().to_string_lossy()));
        blocks(&doc::parse(&std::fs::read_to_string(&f).unwrap()).blocks, &mut out);
    }
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write("tests/math.golden", &out).unwrap();
    }
    let want = std::fs::read_to_string("tests/math.golden").unwrap();
    if let Some((i, (w, o))) = want.lines().zip(out.lines()).enumerate().find(|(_, (w, o))| w != o) {
        panic!("line {} differs from tests/math.golden\ngolden: {w}\nnative: {o}", i + 1);
    }
    assert_eq!(want.lines().count(), out.lines().count(), "tests/math.golden has another number of lines");
}

/// GitHub reads `<y>` in `$x<y>z$` as HTML, so the dollars around it are text. `$a<b$` has no tag and stays math.
#[test]
fn inline_html_splits_math() {
    let d = doc::parse("Inline: $a<b$ and $x<y>z$ end.\n");
    let Block::Para(v, _) = &d.blocks[0] else { panic!("not a paragraph") };
    let math: Vec<_> = v.iter().filter_map(|i| if let Inline::Math(t, _) = i { Some(t.as_str()) } else { None }).collect();
    assert_eq!(math, ["$a<b$"]);
    let text: String = v.iter().filter_map(|i| if let Inline::Text(t, _) = i { Some(t.as_str()) } else { None }).collect();
    assert_eq!(text, "Inline:  and $xz$ end.");
}

fn items(tex: &str) -> Vec<mddog::render::math::MItem> {
    use mddog::render::{math, text::Fonts};
    let b = math::layout(&mut Fonts::new(), tex, 32.0, false);
    // An unknown command shows as its own source text.
    assert!(!texts(&b.items).iter().any(|t| t.starts_with('\\')), "unknown commands in {tex}");
    b.items
}

fn texts(v: &[mddog::render::math::MItem]) -> Vec<String> {
    v.iter().filter_map(|i| if let mddog::render::math::MItem::Text { s, .. } = i { Some(s.clone()) } else { None }).collect()
}

#[test]
fn tex_commands_from_the_fixtures_draw() {
    use mddog::render::math::MItem;
    for tex in [r"\underbrace{a+b}_{n}", r"\overrightarrow{AB}", r"\overleftarrow{AB}", r"\underset{x}{\min}", r"\xrightarrow{d}", r"\KaTeX"] {
        items(tex);
    }
    // \binom has no bar; \tfrac13 is 1 over 3
    assert!(!items(r"\binom{n}{k}").iter().any(|i| matches!(i, MItem::Rule { .. })));
    let v = items(r"\tfrac13");
    assert!(v.iter().any(|i| matches!(i, MItem::Rule { .. })));
    assert_eq!(texts(&v), ["1", "3"]);
    assert_eq!(texts(&items(r"a \not\in B")), ["a", "∉", "B"]);
    assert_eq!(texts(&items(r"n \nmid (p - 1)")), ["n", "∤", "(", "p", "−", "1", ")"]);
    for (tex, sym) in [
        (r"\cong", "≅"),
        (r"\parallel", "∥"),
        (r"\nparallel", "∦"),
        (r"\coloneqq", "≔"),
        (r"\coloneq", ":−"),
        (r"\eqqcolon", "≕"),
        (r"\therefore", "∴"),
        (r"\checkmark", "✓"),
        (r"\square", "◻"),
        (r"\blacksquare", "◼"),
        (r"\bullet", "∙"),
        (r"\hookrightarrow", "↪"),
        (r"\subsetneq", "⊊"),
        (r"\models", "⊧"),
        (r"\vDash", "⊨"),
        (r"\lneq", "⪇"),
        (r"\gneq", "⪈"),
        (r"\preceq", "⪯"),
        (r"\succeq", "⪰"),
        (r"\Diamond", "◊"),
        (r"\triangleleft", "◃"),
        (r"\triangleright", "▹"),
        (r"\colon", ":"),
        (r"\varkappa", "ϰ"),
        (r"\digamma", "ϝ"),
        (r"\degree", "°"),
    ] {
        assert_eq!(texts(&items(tex)), [sym], "{tex}");
    }
    assert!(!texts(&items(r"\bigodot_{i} a_i")).iter().any(|t| t.starts_with('\\')));
    assert!(!texts(&items(r"\coth x")).iter().any(|t| t.starts_with('\\')));
    for cmd in [r"\sech x", r"\csch x", r"\arcsinh x", r"\arccosh x", r"\arctanh x", r"\arccot x", r"\arcsec x", r"\arccsc x", r"\medspace", r"\thickspace"] {
        let b = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), cmd, 32.0, false);
        assert_eq!(texts(&b.items)[0], cmd.split(' ').next().unwrap(), "commands GitHub doesn't define stay as source");
    }
    for (tex, sym) in [
        (r"\not\parallel", "∦"),
        (r"\not\vdash", "⊬"),
        (r"\not\cong", "≇"),
        (r"\not\asymp", "≭"),
        (r"\not\prec", "⊀"),
        (r"\not\succ", "⊁"),
        (r"\not\sqsubseteq", "⋢"),
        (r"\not\sqsupseteq", "⋣"),
        (r"\not\preceq", "⪯\u{338}"),
        (r"\not\succeq", "⪰\u{338}"),
        (r"\not\models", "⊧\u{338}"),
        (r"\not\vDash", "⊭"),
    ] {
        assert_eq!(texts(&items(tex)), [sym], "{tex}");
    }
    assert_eq!(texts(&items(r"a \equiv 0 \pmod p")), ["a", "≡", "0", "(", "mod", "p", ")"]);
    assert_eq!(texts(&items(r"a \equiv 0 \pmod{pq}")), ["a", "≡", "0", "(", "mod", "p", "q", ")"]);
    assert_eq!(texts(&items(r"a \bmod b")), ["a", "mod", "b"]);
    assert_eq!(texts(&items(r"\pod{pq}")), ["(", "p", "q", ")"]);
    assert_eq!(texts(&items(r"\mod b")), ["mod", "b"]);
    assert_eq!(texts(&items(r"a \equiv b \mod 12")), ["a", "≡", "b", "mod", "12"]);
    assert_eq!(texts(&items(r"\left(a \mod\right)")), ["(", "a", "mod", ")"]);
    assert_eq!(texts(&items(r"\frac{\pmod p}{x}")), ["(", "mod", "p", ")", "x"]);
    assert_eq!(texts(&items(r"\frac{a\mod b}{c}")), ["a", "mod", "b", "c"]);
    // \imath and \jmath render italic like variables
    for tex in [r"\imath", r"\jmath"] {
        let v = items(tex);
        assert!(matches!(v.as_slice(), [MItem::Text { f, .. }] if f.style & mddog::render::text::ITALIC != 0), "{tex} should be italic");
    }
    // spacing classes and widths follow GitHub
    let width = |tex: &str, display: bool| mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), tex, 32.0, display).w;
    assert_eq!(width(r"x\triangledown y", false), width(r"x\mathord{\triangledown}y", false));
    assert_ne!(width(r"x\triangledown y", false), width(r"x\bigtriangledown y", false));
    assert_eq!(width(r"x\bigtriangledown y", false), width(r"x\mathbin{\bigtriangledown}y", false));
    assert_eq!(width(r"x\therefore y", false), width(r"x\mathrel{\therefore}y", false));
    assert_eq!(width(r"x\triangle y", false), width(r"x\mathop{\triangle}y", false));
    assert_ne!(width(r"x\triangle y", false), width(r"x\bigtriangleup y", false));

    let gap = |cmd: &str, em: f32| {
        let got = width(&format!("a{cmd} b"), false) - width("a", false) - width("b", false);
        assert!((got - em * 32.0).abs() < 0.01, "{cmd}: got {got}, want {}", em * 32.0);
    };
    for (cmd, em) in [(r"\space", 0.24), (r"\ ", 0.24), ("~", 0.24), (r"\thinspace", 0.17), (r"\enspace", 0.5), (r"\negthinspace", -0.17), (r"\negmedspace", -0.22), (r"\negthickspace", -0.28)] {
        gap(cmd, em);
    }
    let delta = |tex: &str| width(tex, true) - width(tex, false);
    assert!((delta(r"a\equiv 0\pmod p") - 0.56 * 32.0).abs() < 0.01);
    assert!((delta(r"a\equiv 0\pod{pq}") - 0.56 * 32.0).abs() < 0.01);
    assert!((delta(r"a\mod b") - 0.33 * 32.0).abs() < 0.01);
    assert_eq!(width(r"a\bmod b", true), width(r"a\bmod b", false));
    // \mod doesn't swallow the next token, and \bmod acts as a binary operator before unary signs
    assert_eq!(width(r"a \equiv b \mod (-1)", false), width(r"a \equiv b \mod ({-1})", false));
    assert!((width(r"a \equiv b \mod \sin x", false) - width(r"a \equiv b \mod \sin", false) - width("x", false) - 0.167 * 32.0).abs() < 0.01);
    assert_eq!(width(r"a \bmod -b", false), width(r"a \bmod {-b}", false));
    let prod_mod = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"a \equiv b \mod \prod_{i=1}^n p_i", 32.0, true);
    let prod_plain = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"\prod_{i=1}^n p_i", 32.0, true);
    assert!((prod_mod.asc - prod_plain.asc).abs() < 0.01 && (prod_mod.desc - prod_plain.desc).abs() < 0.01, "display limits on \\prod after \\mod");
    // an escaped brace in a text argument is a character, and the argument ends at its own brace
    assert_eq!(texts(&items(r"\textbf{\{}+x")), ["{", "+", "x"]);
    // the column spec sets alignment and is not drawn
    assert_eq!(texts(&items(r"\begin{array}{rl} a & b \end{array}")), ["a", "b"]);
}
