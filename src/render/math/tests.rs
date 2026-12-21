use super::*;

fn parsed(tex: &str) -> (String, AtomClass) {
    let mut v = parse_all(tex);
    assert_eq!(v.len(), 1, "{tex}");
    match v.remove(0) {
        Node::Sym(s, c, _) => (s, c),
        other => panic!("{tex} parsed as {other:?}"),
    }
}

#[test]
fn added_symbols_match_github() {
    for (name, glyph) in [
        ("nmid", "∤"),
        ("cong", "≅"),
        ("nleq", "≰"),
        ("ngeq", "≱"),
        ("lneq", "⪇"),
        ("gneq", "⪈"),
        ("leqq", "≦"),
        ("geqq", "≧"),
        ("leqslant", "⩽"),
        ("geqslant", "⩾"),
        ("prec", "≺"),
        ("succ", "≻"),
        ("preceq", "⪯"),
        ("succeq", "⪰"),
        ("nprec", "⊀"),
        ("nsucc", "⊁"),
        ("subsetneq", "⊊"),
        ("supsetneq", "⊋"),
        ("nsubseteq", "⊈"),
        ("nsupseteq", "⊉"),
        ("sqsubset", "⊏"),
        ("sqsupset", "⊐"),
        ("sqsubseteq", "⊑"),
        ("sqsupseteq", "⊒"),
        ("parallel", "∥"),
        ("nparallel", "∦"),
        ("vdash", "⊢"),
        ("dashv", "⊣"),
        ("models", "⊧"),
        ("vDash", "⊨"),
        ("Vdash", "⊩"),
        ("Vvdash", "⊪"),
        ("asymp", "≍"),
        ("doteq", "≐"),
        ("doteqdot", "≑"),
        ("bowtie", "⋈"),
        ("Join", "⋈"),
        ("coloneqq", "≔"),
        ("coloneq", ":−"),
        ("eqqcolon", "≕"),
        ("trianglelefteq", "⊴"),
        ("trianglerighteq", "⊵"),
        ("lll", "⋘"),
        ("ggg", "⋙"),
        ("lessgtr", "≶"),
        ("gtrless", "≷"),
        ("lesseqgtr", "⋚"),
        ("gtreqless", "⋛"),
        ("uparrow", "↑"),
        ("downarrow", "↓"),
        ("updownarrow", "↕"),
        ("Uparrow", "⇑"),
        ("Downarrow", "⇓"),
        ("Updownarrow", "⇕"),
        ("longleftrightarrow", "⟷"),
        ("Longleftrightarrow", "⟺"),
        ("longmapsto", "⟼"),
        ("hookrightarrow", "↪"),
        ("hookleftarrow", "↩"),
        ("nearrow", "↗"),
        ("searrow", "↘"),
        ("swarrow", "↙"),
        ("nwarrow", "↖"),
        ("rightharpoonup", "⇀"),
        ("rightharpoondown", "⇁"),
        ("leftharpoonup", "↼"),
        ("leftharpoondown", "↽"),
        ("rightleftharpoons", "⇌"),
        ("leftrightharpoons", "⇋"),
        ("twoheadrightarrow", "↠"),
        ("twoheadleftarrow", "↞"),
        ("rightrightarrows", "⇉"),
        ("leftleftarrows", "⇇"),
        ("dashrightarrow", "⇢"),
        ("dashleftarrow", "⇠"),
        ("therefore", "∴"),
        ("because", "∵"),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Rel), "{name}");
    }
    for (name, glyph) in [
        ("bullet", "∙"),
        ("ominus", "⊖"),
        ("uplus", "⊎"),
        ("sqcap", "⊓"),
        ("amalg", "⨿"),
        ("wr", "≀"),
        ("dotplus", "∔"),
        ("ltimes", "⋉"),
        ("rtimes", "⋊"),
        ("leftthreetimes", "⋋"),
        ("rightthreetimes", "⋌"),
        ("boxplus", "⊞"),
        ("boxminus", "⊟"),
        ("boxtimes", "⊠"),
        ("boxdot", "⊡"),
        ("circledast", "⊛"),
        ("circledcirc", "⊚"),
        ("circleddash", "⊝"),
        ("bigtriangleup", "△"),
        ("vartriangle", "△"),
        ("bigtriangledown", "▽"),
        ("triangleleft", "◃"),
        ("triangleright", "▹"),
        ("Cap", "⋒"),
        ("Cup", "⋓"),
        ("barwedge", "⊼"),
        ("veebar", "⊻"),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Bin), "{name}");
    }
    for (name, glyph) in [
        ("triangledown", "▽"),
        ("wp", "℘"),
        ("beth", "ℶ"),
        ("gimel", "ℷ"),
        ("daleth", "ℸ"),
        ("complement", "∁"),
        ("eth", "ð"),
        ("mho", "℧"),
        ("Finv", "Ⅎ"),
        ("Game", "⅁"),
        ("Bbbk", "𝕜"),
        ("hslash", "ℏ"),
        ("checkmark", "✓"),
        ("maltese", "✠"),
        ("square", "◻"),
        ("Box", "◻"),
        ("blacksquare", "◼"),
        ("lozenge", "◊"),
        ("blacklozenge", "⧫"),
        ("Diamond", "◊"),
        ("clubsuit", "♣"),
        ("diamondsuit", "♢"),
        ("heartsuit", "♡"),
        ("spadesuit", "♠"),
        ("flat", "♭"),
        ("natural", "♮"),
        ("sharp", "♯"),
        ("measuredangle", "∡"),
        ("sphericalangle", "∢"),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Ord), "{name}");
    }
    assert_eq!(parsed(r"\triangle"), ("△".to_string(), AtomClass::Op));
    for (name, glyph) in [("lbrack", "["), ("lparen", "("), ("ulcorner", "⌜"), ("llcorner", "⌞")] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Open), "{name}");
    }
    for (name, glyph) in [("rbrack", "]"), ("rparen", ")"), ("urcorner", "⌝"), ("lrcorner", "⌟")] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Close), "{name}");
    }
    assert_eq!(parsed(r"\colon"), (":".to_string(), AtomClass::Punct));
}

#[test]
fn added_greek_bigops_and_functions_parse() {
    for (name, glyph) in [("varkappa", "ϰ"), ("digamma", "ϝ"), ("imath", "ı"), ("jmath", "ȷ")] {
        assert!(matches!(parse_all(&format!("\\{name}")).as_slice(), [Node::Sym(s, AtomClass::Ord, true)] if s.as_str() == glyph), "{name}");
    }
    for (name, glyph) in [("bigodot", "⨀"), ("bigsqcup", "⨆"), ("biguplus", "⨄")] {
        assert!(matches!(parse_all(&format!("\\{name}")).as_slice(), [Node::BigOp(s, Limits::Display)] if s.as_str() == glyph), "{name}");
    }
    assert!(matches!(parse_all(r"\coth").as_slice(), [Node::Name(s, Limits::Side)] if s == "coth"));
}

#[test]
fn added_spacing_and_modular_commands_match_github() {
    for (tex, em) in [(r"\space", 0.24), (r"\ ", 0.24), ("~", 0.24), (r"\enspace", 0.5), (r"\thinspace", 0.17), (r"\negthinspace", -0.17), (r"\negmedspace", -0.22), (r"\negthickspace", -0.28)] {
        assert!(matches!(parse_all(tex).as_slice(), [Node::Space(e)] if *e == em), "{tex}");
    }
    let group = |tex: &str| match parse_all(tex).into_iter().next() {
        Some(Node::Group(v)) => v,
        other => panic!("{tex} parsed as {other:?}"),
    };
    let g = group(r"\pmod p");
    assert_eq!(g.len(), 6);
    assert!(matches!(g[0], Node::ChoiceSpace(d, t, s) if d == 1.0 && t == 0.44 && s == 0.44));
    assert!(matches!(&g[1], Node::Sym(s, AtomClass::Open, _) if s == "("));
    assert!(matches!(&g[2], Node::Class(AtomClass::Ord, _)));
    assert!(matches!(g[3], Node::Space(e) if e == 0.33));
    assert!(matches!(&g[4], Node::Sym(s, AtomClass::Ord, _) if s == "p"));
    assert!(matches!(&g[5], Node::Sym(s, AtomClass::Close, _) if s == ")"));

    let g = group(r"\pod{pq}");
    assert_eq!(g.len(), 4);
    assert!(matches!(g[0], Node::ChoiceSpace(d, t, s) if d == 1.0 && t == 0.44 && s == 0.44));
    assert!(matches!(&g[1], Node::Sym(s, AtomClass::Open, _) if s == "("));
    assert!(matches!(&g[2], Node::Group(v) if v.len() == 2));
    assert!(matches!(&g[3], Node::Sym(s, AtomClass::Close, _) if s == ")"));

    let bmod = parse_all(r"\bmod");
    assert_eq!(bmod.len(), 1);
    let Node::Class(AtomClass::Bin, inner) = &bmod[0] else {
        panic!("\\bmod parsed as {bmod:?}");
    };
    let Node::Group(g) = &**inner else {
        panic!("\\bmod inner parsed as {inner:?}");
    };
    assert_eq!(g.len(), 3);
    assert!(matches!(g[0], Node::ChoiceSpace(d, t, s) if d == 0.056 && t == 0.056 && s == 0.278));
    assert!(matches!(&g[1], Node::Class(AtomClass::Ord, _)));
    assert!(matches!(g[2], Node::ChoiceSpace(d, t, s) if d == 0.056 && t == 0.056 && s == 0.278));

    let v = parse_all(r"\mod b");
    assert_eq!(v.len(), 2);
    let Node::Group(g) = &v[0] else {
        panic!("\\mod parsed as {v:?}");
    };
    assert_eq!(g.len(), 3);
    assert!(matches!(g[0], Node::ChoiceSpace(d, t, s) if d == 1.0 && t == 0.67 && s == 0.67));
    assert!(matches!(&g[1], Node::Class(AtomClass::Ord, _)));
    assert!(matches!(g[2], Node::Space(e) if e == 0.33));
    assert!(matches!(&v[1], Node::Sym(s, AtomClass::Ord, _) if s == "b"));
}

#[test]
fn negation_matches_github() {
    for (from, to) in [
        ("∈", "∉"),
        ("=", "≠"),
        ("⊂", "⊄"),
        ("⊃", "⊅"),
        ("⊆", "⊈"),
        ("⊇", "⊉"),
        ("≡", "≢"),
        ("∼", "≁"),
        ("≃", "≄"),
        ("≈", "≉"),
        ("<", "≮"),
        (">", "≯"),
        ("≤", "≰"),
        ("≥", "≱"),
        ("∋", "∌"),
        ("|", "∤"),
        ("∥", "∦"),
        ("⊢", "⊬"),
        ("⊨", "⊭"),
        ("≅", "≇"),
        ("≍", "≭"),
        ("≺", "⊀"),
        ("≻", "⊁"),
        ("⊑", "⋢"),
        ("⊒", "⋣"),
    ] {
        assert_eq!(negate(from), Some(to), "{from}");
    }
    for s in ["⊧", "⪯", "⪰"] {
        assert_eq!(negate(s), None, "{s}");
    }
}
