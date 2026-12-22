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
        (r"\coloneqq", "∶="),
        (r"\coloneq", "∶="),
        (r"\eqqcolon", "=∶"),
        (r"\eqcolon", "=∶"),
        (r"\dashcolon", "−∶"),
        (r"\Coloneq", "∷="),
        (r"\Eqcolon", "=∷"),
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
        (r"\varGamma", "Γ"),
        (r"\varOmega", "Ω"),
        (r"\omicron", "ο"),
        (r"\bot", "⊥"),
        (r"\perp", "⟂"),
        (r"\mid", "∣"),
        (r"\owns", "∋"),
        (r"\lt", "<"),
        (r"\gt", ">"),
        (r"\surd", "√"),
        (r"\smallint", "∫"),
        (r"\intop", "∫"),
        (r"\ointop", "∮"),
        (r"\oiint", "∯"),
        (r"\oiiint", "∰"),
        (r"\iiiint", "⨌"),
        (r"\diamond", "⋄"),
        (r"\oslash", "⊘"),
        (r"\bigcirc", "◯"),
        (r"\smile", "⌣"),
        (r"\frown", "⌢"),
        (r"\And", "&"),
        (r"\S", "§"),
        (r"\Longleftarrow", "⟸"),
        (r"\cdots", "⋯"),
        (r"\dotsb", "⋯"),
        (r"\dotsm", "⋯"),
        (r"\dotsi", "⋯"),
        (r"\dotsc", "…"),
        (r"\dotso", "…"),
        (r"\ldotp", "."),
        (r"\cdotp", "⋅"),
        (r"\iddots", "⋰"),
        (r"\backprime", "‵"),
        (r"\nexists", "∄"),
        (r"\smallsetminus", "∖"),
        (r"\doublecap", "⋒"),
        (r"\doublecup", "⋓"),
        (r"\llless", "⋘"),
        (r"\gggtr", "⋙"),
        (r"\unlhd", "⊴"),
        (r"\unrhd", "⊵"),
        (r"\varsubsetneq", "⊊"),
        (r"\varsupsetneq", "⊋"),
        (r"\nleqslant", "⪇"),
        (r"\ngeqslant", "⪈"),
        (r"\Doteq", "≑"),
        (r"\eqcirc", "≖"),
        (r"\curvearrowleft", "↶"),
        (r"\Lsh", "↰"),
        (r"\nvdash", "⊬"),
        (r"\nVDash", "⊯"),
        (r"\Coloneqq", "∷="),
        (r"\Eqqcolon", "=∷"),
        (r"\lmoustache", "⎰"),
        (r"\rmoustache", "⎱"),
        (r"\lgroup", "⟮"),
        (r"\rgroup", "⟯"),
        (r"\arrowvert", "⏐"),
        (r"\Arrowvert", "‖"),
        (r"\bracevert", "⎪"),
        (r"\ohm", "Ω"),
        (r"\celsius", "℃"),
        (r"\perthousand", "‰"),
        (r"\micro", "µ"),
        (r"\implies", "⟹"),
        (r"\impliedby", "⟸"),
        (r"\iff", "⟺"),
        (r"\degree", "°"),
    ] {
        assert_eq!(texts(&items(tex)), [sym], "{tex}");
    }
    assert_eq!(texts(&items(r"\bigodot_{i} a_i")), ["⨀", "i", "a", "i"]);
    assert_eq!(texts(&items(r"\coth x")), ["coth", "x"]);
    assert_eq!(texts(&items(r"\liminf x")), ["lim", "inf", "x"]);
    assert_eq!(texts(&items(r"\limsup x")), ["lim", "sup", "x"]);
    assert_eq!(texts(&items(r"\injlim x")), ["inj", "lim", "x"]);
    assert_eq!(texts(&items(r"\projlim x")), ["proj", "lim", "x"]);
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
        (r"\not\Vdash", "⊮"),
        (r"\not\trianglelefteq", "⋬"),
        (r"\not\trianglerighteq", "⋭"),
        (r"\not\lessgtr", "≸"),
        (r"\not\gtrless", "≹"),
        (r"\not\leftarrow", "↚"),
        (r"\not\rightarrow", "↛"),
        (r"\not\leftrightarrow", "↮"),
        (r"\not\Leftarrow", "⇍"),
        (r"\not\Rightarrow", "⇏"),
        (r"\not\Leftrightarrow", "⇎"),
        (r"\not\exists", "∄"),
        (r"\not\mid", "∤"),
        (r"\not\lesssim", "≴"),
        (r"\not\gtrsim", "≵"),
        (r"\not\preccurlyeq", "⋠"),
        (r"\not\succcurlyeq", "⋡"),
        (r"\not\vartriangleleft", "⋪"),
        (r"\not\vartriangleright", "⋫"),
    ] {
        assert_eq!(texts(&items(tex)), [sym], "{tex}");
    }
    assert_eq!(texts(&items(r"\not|")), ["|\u{338}"]);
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
    // \not keeps a letter italic through the combining overlay, while non-letters stay upright
    let v = items(r"\not x");
    assert!(matches!(v.as_slice(), [MItem::Text { f, .. }] if f.style & mddog::render::text::ITALIC != 0), "\\not x should be italic");
    let v = items(r"\not\models");
    assert!(matches!(v.as_slice(), [MItem::Text { f, .. }] if f.style & mddog::render::text::ITALIC == 0), "\\not\\models should be upright");
    // spacing classes and widths follow GitHub
    let width = |tex: &str, display: bool| mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), tex, 32.0, display).w;
    for (name, left, right) in [("liminf", r"\lim", r"\inf"), ("limsup", r"\lim", r"\sup"), ("injlim", r"\operatorname{inj}", r"\lim"), ("projlim", r"\operatorname{proj}", r"\lim")] {
        let cmd = format!(r"\{name}");
        let gap = width(&cmd, false) - width(left, false) - width(right, false);
        assert!((gap - 0.167 * 32.0).abs() < 0.01, "{name} thin space: {gap}");
    }
    assert_eq!(width(r"x\triangledown y", false), width(r"x\mathord{\triangledown}y", false));
    assert_ne!(width(r"x\triangledown y", false), width(r"x\bigtriangledown y", false));
    assert_eq!(width(r"x\bigtriangledown y", false), width(r"x\mathbin{\bigtriangledown}y", false));
    assert_eq!(width(r"x\therefore y", false), width(r"x\mathrel{\therefore}y", false));
    assert_eq!(width(r"x\triangle y", false), width(r"x\mathord{\triangle}y", false));
    assert_ne!(width(r"x\triangle y", false), width(r"x\bigtriangleup y", false));
    assert_eq!(width(r"x\mid y", false), width(r"x\mathrel{\mid}y", false));
    assert_eq!(width(r"x\perp y", false), width(r"x\mathrel{\perp}y", false));
    assert_eq!(width(r"x\bot y", false), width(r"x\mathord{\bot}y", false));
    assert_eq!(texts(&items(r"\left\lt x \right\gt")), ["⟨", "x", "⟩"]);
    assert_eq!(texts(&items(r"\left< x \right>")), ["⟨", "x", "⟩"]);
    assert_eq!(texts(&items(r"\left\lmoustache x \right\rmoustache")), ["⎰", "x", "⎱"]);
    assert_eq!(texts(&items(r"\left\lgroup x \right\rgroup")), ["⟮", "x", "⟯"]);
    assert_eq!(texts(&items(r"\left\lvert x \right\rvert")), ["|", "x", "|"]);
    assert_eq!(texts(&items(r"\left\lVert x \right\rVert")), ["‖", "x", "‖"]);
    assert_eq!(texts(&items(r"\dots, x")), ["…", ",", "x"]);
    assert_eq!(texts(&items(r"\dots + x")), ["⋯", "+", "x"]);
    assert_eq!(texts(&items(r"\dots x")), ["…", "x"]);
    assert_eq!(texts(&items(r"\dots \not=")), ["…", "≠"]);
    assert!((width(r"x^{\ldots\sin y}", false) - width(r"x^{\ldots{\sin y}}", false) - 0.167 * 0.7 * 32.0).abs() < 0.01);
    assert_eq!(width(r"x^{\sin y\ldots}", false), width(r"x^{\sin y{\ldots}}", false));
    // Inner–Inner thin space is suppressed in scripts, unlike Inner–Op.
    let inner_inner_script = width(r"x^{\ldots\ldots}", false) - 2.0 * width(r"x^{\ldots}", false) + width(r"x^{}", false);
    assert!(inner_inner_script.abs() < 0.01, "Inner-Inner script gap: {inner_inner_script}");
    let inner_inner_text = width(r"\ldots\ldots", false) - 2.0 * width(r"\ldots", false);
    assert!((inner_inner_text - 0.167 * 32.0).abs() < 0.01, "Inner-Inner text gap: {inner_inner_text}");
    assert!((width(r"a \implies b", false) - width(r"a \Longrightarrow b", false) - 2.0 * 0.278 * 32.0).abs() < 0.01);
    assert!((width(r"a \iff b", false) - width(r"a \Longleftrightarrow b", false) - 2.0 * 0.278 * 32.0).abs() < 0.01);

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
    // \bmod pads 5/18em on both sides and overrides class spacing entering the core; a bare \bmod also drops
    // class spacing leaving it, while wrappers keep their class for the next neighbour.
    let bmod_pad = |actual: &str, base: &str, em: f32| {
        let got = width(actual, false) - width(base, false);
        assert!((got - em * 32.0).abs() < 0.01, "{actual} vs {base}: got {got}, want {}", em * 32.0);
    };
    bmod_pad(r"a \bmod b", r"a\operatorname{mod}b", 2.0 * 0.278 - 2.0 * 0.167);
    bmod_pad(r"\bmod b", r"\operatorname{mod}b", 2.0 * 0.278 - 0.167);
    bmod_pad(r"(\bmod b)", r"(\operatorname{mod}b)", 2.0 * 0.278 - 0.167);
    bmod_pad(r"x^{a \bmod b}", r"x^{a\operatorname{mod}b}", (2.0 * 0.278 - 2.0 * 0.167) * 0.7);
    bmod_pad(r"a \bmod_i b", r"a\operatorname{mod}_i b", 2.0 * 0.278 - 0.167);
    // \bmod's right pad goes after its subscript, so the subscript sits as close to "mod" as \operatorname{mod}_i's
    let text_x = |tex: &str, glyph: &str| {
        mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), tex, 32.0, false)
            .items
            .iter()
            .find_map(|i| match i {
                mddog::render::math::MItem::Text { s, x, .. } if s == glyph => Some(*x),
                _ => None,
            })
            .unwrap()
    };
    let bmod_sub = text_x(r"\bmod_i", "i") - text_x(r"\bmod_i", "mod");
    let name_sub = text_x(r"\operatorname{mod}_i", "i") - text_x(r"\operatorname{mod}_i", "mod");
    assert!((bmod_sub - name_sub).abs() < 0.01, "\\bmod_i subscript offset: {bmod_sub} vs {name_sub}");
    for (wrapped, plain) in [(r"\mathbin{\bmod}_i", r"\mathbin{\operatorname{mod}}_i"), (r"{\bmod}_i", r"{\operatorname{mod}}_i")] {
        let wrapped_sub = text_x(wrapped, "i") - text_x(wrapped, "mod");
        let plain_sub = text_x(plain, "i") - text_x(plain, "mod");
        assert!((wrapped_sub - plain_sub).abs() < 0.01, "{wrapped} subscript offset: {wrapped_sub} vs {plain_sub}");
    }
    // subscript and overset wrappers carry Op (thin on the right); \mathbin carries Bin (medium on the right).
    bmod_pad(r"a \overset{!}{\bmod} b", r"a \overset{!}{\operatorname{mod}} b", 2.0 * 0.278 - 0.167);
    bmod_pad(r"a \mathbin{\bmod} b", r"a \mathbin{\operatorname{mod}} b", 2.0 * 0.278 - 0.222);
    // \pmod folds 6mu and the Op mod's thin space before its argument
    let pmod_inline = width(r"\pmod p", false) - width("(p)", false) - width(r"\operatorname{mod}", false);
    assert!((pmod_inline - (0.44 + 0.33 + 0.167) * 32.0).abs() < 0.01, "pmod inline: {pmod_inline}");
    let pmod_display = width(r"\pmod p", true) - width("(p)", true) - width(r"\operatorname{mod}", true);
    assert!((pmod_display - (1.0 + 0.33 + 0.167) * 32.0).abs() < 0.01, "pmod display: {pmod_display}");
    // \displaystyle inside a script keeps \pod's display-style 6mu
    let script_pod = width(r"x^{\displaystyle\pod{a}}", false) - width(r"x^{\pod{a}}", false);
    assert!((script_pod - (1.0 - 0.44) * 0.7 * 32.0).abs() < 0.01, "script pod: {script_pod}");
    // \pmod/\pod start with Open (no Op–Ord thin space) and end with Close.
    for (tex, op) in [(r"\sin\pmod p", r"\sin"), (r"\sum\pmod p", r"\sum")] {
        let gap = width(tex, false) - width(op, false) - width(r"\pmod p", false);
        assert!(gap.abs() < 0.01, "{tex} gap: {gap}");
    }
    let script_pmod_gap = width(r"x^{\sin\pmod p}", false) - width(r"x^{\sin}", false) - width(r"x^{\pmod p}", false) + width(r"x^{}", false);
    assert!(script_pmod_gap.abs() < 0.01, "script pmod gap: {script_pmod_gap}");
    let pod_right = width(r"\pod{p}+b", false) - width(r"\pod{p}", false);
    let paren_right = width("(p)+b", false) - width("(p)", false);
    assert!((pod_right - paren_right).abs() < 0.01, "pod right spacing: {pod_right} vs {paren_right}");
    // \mod has Op spacing on both sides in addition to its kern and trailing 6mu
    let mod_inline = width(r"x \mod b", false) - width("x", false) - width("b", false) - width(r"\operatorname{mod}", false);
    assert!((mod_inline - (0.67 + 0.33 + 2.0 * 0.167) * 32.0).abs() < 0.01, "mod inline: {mod_inline}");
    let mod_display = width(r"x \mod b", true) - width("x", true) - width("b", true) - width(r"\operatorname{mod}", true);
    assert!((mod_display - (1.0 + 0.33 + 2.0 * 0.167) * 32.0).abs() < 0.01, "mod display: {mod_display}");
    assert!((width(r"x \mod b", false) - width("x", false) - width(r"\mod b", false) - 0.167 * 32.0).abs() < 0.01);
    assert!((width(r"\mod b", false) - width(r"\mod", false) - width("b", false) - 0.167 * 32.0).abs() < 0.01);
    // Bare Padded drops its class for both neighbours, so a following unary Bin is demoted
    assert_eq!(width(r"(\bmod -b)", false), width(r"(\bmod {-b})", false));
    assert_eq!(width(r"\bmod -b", false), width(r"\bmod {-b}", false));
    assert_eq!(width(r"a \bmod -b", false), width(r"a \bmod {-b}", false));
    // \hat{\varkappa} and \hat{\digamma} sit low like \hat{\kappa}
    let hat_varkappa = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"\hat{\varkappa}", 32.0, false);
    let hat_kappa = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"\hat{\kappa}", 32.0, false);
    assert!((hat_varkappa.asc - hat_kappa.asc).abs() < 0.01);
    let hat_digamma = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"\hat{\digamma}", 32.0, false);
    assert!((hat_digamma.asc - hat_kappa.asc).abs() < 0.01);
    // \hat{\varphi} sits at x-height like \hat{\kappa}, while \hat{\phi} is tall
    let hat_varphi = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"\hat{\varphi}", 32.0, false);
    assert!((hat_varphi.asc - hat_kappa.asc).abs() < 0.01);
    let hat_phi = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"\hat{\phi}", 32.0, false);
    assert!(hat_phi.asc > hat_varphi.asc, "hat phi asc: {}, hat varphi asc: {}", hat_phi.asc, hat_varphi.asc);
    // \mod doesn't swallow the next token, and \bmod acts as a binary operator before unary signs
    assert_eq!(width(r"a \equiv b \mod (-1)", false), width(r"a \equiv b \mod ({-1})", false));
    assert!((width(r"a \equiv b \mod \sin x", false) - width(r"a \equiv b \mod \sin", false) - width("x", false) - 0.167 * 32.0).abs() < 0.01);
    let prod_mod = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"a \equiv b \mod \prod_{i=1}^n p_i", 32.0, true);
    let prod_plain = mddog::render::math::layout(&mut mddog::render::text::Fonts::new(), r"\prod_{i=1}^n p_i", 32.0, true);
    assert!((prod_mod.asc - prod_plain.asc).abs() < 0.01 && (prod_mod.desc - prod_plain.desc).abs() < 0.01, "display limits on \\prod after \\mod");
    // an escaped brace in a text argument is a character, and the argument ends at its own brace
    assert_eq!(texts(&items(r"\textbf{\{}+x")), ["{", "+", "x"]);
    // the column spec sets alignment and is not drawn
    assert_eq!(texts(&items(r"\begin{array}{rl} a & b \end{array}")), ["a", "b"]);
}
