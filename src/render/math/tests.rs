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
        ("coloneqq", "∶="),
        ("coloneq", "∶="),
        ("eqqcolon", "=∶"),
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
        ("triangle", "△"),
        ("ulcorner", "⌜"),
        ("urcorner", "⌝"),
        ("llcorner", "⌞"),
        ("lrcorner", "⌟"),
        ("vert", "|"),
        ("Vert", "‖"),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Ord), "{name}");
    }
    for (name, glyph) in [("lbrack", "["), ("lparen", "("), ("lvert", "|"), ("lVert", "‖")] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Open), "{name}");
    }
    for (name, glyph) in [("rbrack", "]"), ("rparen", ")"), ("rvert", "|"), ("rVert", "‖")] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Close), "{name}");
    }
    assert_eq!(parsed(r"\colon"), (":".to_string(), AtomClass::Punct));
    assert_eq!(parsed(r"\mid"), ("∣".to_string(), AtomClass::Rel));
    assert_eq!(parsed(r"\perp"), ("⟂".to_string(), AtomClass::Rel));
    assert_eq!(parsed(r"\bot"), ("⊥".to_string(), AtomClass::Ord));
}

#[test]
fn complete_base_ams_gensymb_and_mathtools_symbols_match_github() {
    for (name, glyph) in [
        ("AA", "Å"),
        ("S", "§"),
        ("And", "&"),
        ("bot", "⊥"),
        ("surd", "√"),
        ("Arrowvert", "‖"),
        ("arrowvert", "⏐"),
        ("bracevert", "⎪"),
        ("ohm", "Ω"),
        ("celsius", "℃"),
        ("perthousand", "‰"),
        ("micro", "µ"),
        ("backprime", "‵"),
        ("blacktriangle", "▴"),
        ("blacktriangledown", "▾"),
        ("circledS", "Ⓢ"),
        ("bigstar", "★"),
        ("nexists", "∄"),
        ("diagup", "╱"),
        ("diagdown", "╲"),
        ("yen", "¥"),
        ("circledR", "®"),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Ord), "{name}");
    }
    for (name, glyph) in [
        ("bigcirc", "◯"),
        ("blacktriangleleft", "◂"),
        ("blacktriangleright", "▸"),
        ("centerdot", "⋅"),
        ("curlyvee", "⋎"),
        ("curlywedge", "⋏"),
        ("diamond", "⋄"),
        ("divideontimes", "⋇"),
        ("doublebarwedge", "⩞"),
        ("doublecap", "⋒"),
        ("doublecup", "⋓"),
        ("intercal", "⊺"),
        ("notChar", "⧸"),
        ("oslash", "⊘"),
        ("smallsetminus", "∖"),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Bin), "{name}");
    }
    for (name, glyph) in [
        ("owns", "∋"),
        ("lt", "<"),
        ("gt", ">"),
        ("smile", "⌣"),
        ("frown", "⌢"),
        ("Longleftarrow", "⟸"),
        ("eqslantless", "⪕"),
        ("eqslantgtr", "⪖"),
        ("lessapprox", "⪅"),
        ("gtrapprox", "⪆"),
        ("approxeq", "≊"),
        ("lessdot", "⋖"),
        ("gtrdot", "⋗"),
        ("llless", "⋘"),
        ("gggtr", "⋙"),
        ("lesseqqgtr", "⪋"),
        ("gtreqqless", "⪌"),
        ("Doteq", "≑"),
        ("eqcirc", "≖"),
        ("risingdotseq", "≓"),
        ("circeq", "≗"),
        ("fallingdotseq", "≒"),
        ("backsim", "∽"),
        ("thicksim", "∼"),
        ("backsimeq", "⋍"),
        ("thickapprox", "≈"),
        ("subseteqq", "⫅"),
        ("supseteqq", "⫆"),
        ("Subset", "⋐"),
        ("Supset", "⋑"),
        ("preccurlyeq", "≼"),
        ("succcurlyeq", "≽"),
        ("curlyeqprec", "⋞"),
        ("curlyeqsucc", "⋟"),
        ("precsim", "≾"),
        ("succsim", "≿"),
        ("precapprox", "⪷"),
        ("succapprox", "⪸"),
        ("vartriangleleft", "⊲"),
        ("lhd", "⊲"),
        ("vartriangleright", "⊳"),
        ("rhd", "⊳"),
        ("unlhd", "⊴"),
        ("unrhd", "⊵"),
        ("smallsmile", "⌣"),
        ("shortmid", "∣"),
        ("smallfrown", "⌢"),
        ("shortparallel", "∥"),
        ("bumpeq", "≏"),
        ("between", "≬"),
        ("Bumpeq", "≎"),
        ("pitchfork", "⋔"),
        ("varpropto", "∝"),
        ("backepsilon", "∍"),
        ("eqsim", "≂"),
        ("nless", "≮"),
        ("ngtr", "≯"),
        ("nleqslant", "⪇"),
        ("ngeqslant", "⪈"),
        ("nleqq", "≰"),
        ("ngeqq", "≱"),
        ("lneqq", "≨"),
        ("gneqq", "≩"),
        ("lvertneqq", "≨"),
        ("gvertneqq", "≩"),
        ("lnsim", "⋦"),
        ("gnsim", "⋧"),
        ("lnapprox", "⪉"),
        ("gnapprox", "⪊"),
        ("npreceq", "⋠"),
        ("nsucceq", "⋡"),
        ("precneqq", "⪵"),
        ("succneqq", "⪶"),
        ("precnsim", "⋨"),
        ("succnsim", "⋩"),
        ("precnapprox", "⪹"),
        ("succnapprox", "⪺"),
        ("nsim", "≁"),
        ("ncong", "≇"),
        ("nshortmid", "∤"),
        ("nshortparallel", "∦"),
        ("nvdash", "⊬"),
        ("nvDash", "⊭"),
        ("nVdash", "⊮"),
        ("nVDash", "⊯"),
        ("ntriangleleft", "⋪"),
        ("ntriangleright", "⋫"),
        ("ntrianglelefteq", "⋬"),
        ("ntrianglerighteq", "⋭"),
        ("nsubseteqq", "⊈"),
        ("nsupseteqq", "⊉"),
        ("varsubsetneq", "⊊"),
        ("varsupsetneq", "⊋"),
        ("subsetneqq", "⫋"),
        ("supsetneqq", "⫌"),
        ("varsubsetneqq", "⫋"),
        ("varsupsetneqq", "⫌"),
        ("leftrightarrows", "⇆"),
        ("rightleftarrows", "⇄"),
        ("Lleftarrow", "⇚"),
        ("Rrightarrow", "⇛"),
        ("leftarrowtail", "↢"),
        ("rightarrowtail", "↣"),
        ("looparrowleft", "↫"),
        ("looparrowright", "↬"),
        ("curvearrowleft", "↶"),
        ("curvearrowright", "↷"),
        ("circlearrowleft", "↺"),
        ("circlearrowright", "↻"),
        ("Lsh", "↰"),
        ("Rsh", "↱"),
        ("upuparrows", "⇈"),
        ("downdownarrows", "⇊"),
        ("upharpoonleft", "↿"),
        ("upharpoonright", "↾"),
        ("downharpoonleft", "⇃"),
        ("restriction", "↾"),
        ("multimap", "⊸"),
        ("downharpoonright", "⇂"),
        ("leftrightsquigarrow", "↭"),
        ("rightsquigarrow", "⇝"),
        ("leadsto", "⇝"),
        ("nleftarrow", "↚"),
        ("nrightarrow", "↛"),
        ("nLeftarrow", "⇍"),
        ("nRightarrow", "⇏"),
        ("nleftrightarrow", "↮"),
        ("nLeftrightarrow", "⇎"),
        ("Coloneqq", "∷="),
        ("Coloneq", "∷="),
        ("Eqqcolon", "=∷"),
        ("Eqcolon", "=∷"),
        ("eqcolon", "=∶"),
        ("colonapprox", "∶≈"),
        ("Colonapprox", "∷≈"),
        ("colonsim", "∶∼"),
        ("Colonsim", "∷∼"),
        ("dblcolon", "∷"),
        ("approxcolon", "≈∶"),
        ("Approxcolon", "≈∷"),
        ("simcolon", "∼∶"),
        ("Simcolon", "∼∷"),
        ("colondash", "∶−"),
        ("Colondash", "∷−"),
        ("dashcolon", "−∶"),
        ("Dashcolon", "−∷"),
        ("nuparrow", "↑\u{338}"),
        ("ndownarrow", "↓\u{338}"),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Rel), "{name}");
    }
    // MathJax's operator dictionary classifies U+22F0 (\iddots) as INNER.
    assert_eq!(parsed(r"\iddots"), ("⋰".to_string(), AtomClass::Inner));
    for (name, glyph) in [("lmoustache", "⎰"), ("lgroup", "⟮")] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Open), "{name}");
    }
    for (name, glyph) in [("rmoustache", "⎱"), ("rgroup", "⟯")] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Close), "{name}");
    }
    for (name, glyph) in [("ldotp", "."), ("cdotp", "⋅")] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), AtomClass::Punct), "{name}");
    }
}

#[test]
fn added_greek_bigops_and_functions_parse() {
    for (name, glyph) in [("varkappa", "ϰ"), ("digamma", "ϝ"), ("imath", "ı"), ("jmath", "ȷ"), ("omicron", "ο")] {
        assert!(matches!(parse_all(&format!("\\{name}")).as_slice(), [Node::Sym(s, AtomClass::Ord, true)] if s.as_str() == glyph), "{name}");
    }
    for (name, glyph) in [
        ("varGamma", "Γ"),
        ("varDelta", "Δ"),
        ("varTheta", "Θ"),
        ("varLambda", "Λ"),
        ("varXi", "Ξ"),
        ("varPi", "Π"),
        ("varSigma", "Σ"),
        ("varUpsilon", "Υ"),
        ("varPhi", "Φ"),
        ("varPsi", "Ψ"),
        ("varOmega", "Ω"),
    ] {
        assert!(matches!(parse_all(&format!("\\{name}")).as_slice(), [Node::Sym(s, AtomClass::Ord, true)] if s.as_str() == glyph), "{name}");
    }
    for (name, glyph) in [("Gamma", "Γ"), ("Delta", "Δ"), ("Theta", "Θ"), ("Lambda", "Λ"), ("Xi", "Ξ"), ("Pi", "Π"), ("Sigma", "Σ"), ("Upsilon", "Υ"), ("Phi", "Φ"), ("Psi", "Ψ"), ("Omega", "Ω")]
    {
        assert!(matches!(parse_all(&format!("\\{name}")).as_slice(), [Node::Sym(s, AtomClass::Ord, false)] if s.as_str() == glyph), "{name}");
    }
    assert_eq!(short(&parse_all(r"\varkappa")[0]), Some(true));
    assert_eq!(short(&parse_all(r"\digamma")[0]), Some(true));
    assert_eq!(short(&parse_all(r"\varphi")[0]), Some(true));
    assert_eq!(short(&parse_all(r"\phi")[0]), Some(false));
    for (name, glyph) in [("bigodot", "⨀"), ("bigsqcup", "⨆"), ("biguplus", "⨄"), ("bigvee", "⋁"), ("bigwedge", "⋀"), ("intop", "∫"), ("ointop", "∮")] {
        assert!(matches!(parse_all(&format!("\\{name}")).as_slice(), [Node::BigOp(s, Limits::Display)] if s.as_str() == glyph), "{name}");
    }
    for (name, glyph) in [("iint", "∬"), ("iiint", "∭"), ("iiiint", "⨌"), ("oint", "∮"), ("oiint", "∯"), ("oiiint", "∰")] {
        assert!(matches!(parse_all(&format!("\\{name}")).as_slice(), [Node::BigOp(s, Limits::Side)] if s.as_str() == glyph), "{name}");
    }
    assert!(matches!(parse_all(r"\smallint").as_slice(), [Node::Sym(s, AtomClass::Op, false)] if s == "∫"));
    assert!(matches!(parse_all(r"\coth").as_slice(), [Node::Name(s, Limits::Side)] if s == "coth"));
    assert!(matches!(parse_all(r"\liminf").as_slice(), [Node::Name(s, Limits::Display)] if s == "lim\u{2009}inf"));
    assert!(matches!(parse_all(r"\limsup").as_slice(), [Node::Name(s, Limits::Display)] if s == "lim\u{2009}sup"));
    assert!(matches!(parse_all(r"\injlim").as_slice(), [Node::Name(s, Limits::Display)] if s == "inj\u{2009}lim"));
    assert!(matches!(parse_all(r"\projlim").as_slice(), [Node::Name(s, Limits::Display)] if s == "proj\u{2009}lim"));
}

#[test]
fn added_spacing_and_modular_commands_match_github() {
    for (tex, em) in [(r"\space", 0.24), (r"\ ", 0.24), ("~", 0.24), (r"\enspace", 0.5), (r"\thinspace", 0.17), (r"\negthinspace", -0.17), (r"\negmedspace", -0.22), (r"\negthickspace", -0.28)] {
        assert!(matches!(parse_all(tex).as_slice(), [Node::Space(e)] if *e == em), "{tex}");
    }
    let pod = |tex: &str| match parse_all(tex).into_iter().next() {
        Some(Node::Pod(v)) => v,
        other => panic!("{tex} parsed as {other:?}"),
    };
    let g = pod(r"\pmod p");
    assert_eq!(g.len(), 6);
    assert!(matches!(g[0], Node::ChoiceSpace(d, o) if d == 1.0 && o == 0.44));
    assert!(matches!(&g[1], Node::Sym(s, AtomClass::Open, _) if s == "("));
    assert!(matches!(&g[2], Node::Name(s, Limits::Side) if s == "mod"));
    assert!(matches!(g[3], Node::Space(e) if e == 0.33));
    assert!(matches!(&g[4], Node::Sym(s, AtomClass::Ord, _) if s == "p"));
    assert!(matches!(&g[5], Node::Sym(s, AtomClass::Close, _) if s == ")"));

    let g = pod(r"\pod{pq}");
    assert_eq!(g.len(), 4);
    assert!(matches!(g[0], Node::ChoiceSpace(d, o) if d == 1.0 && o == 0.44));
    assert!(matches!(&g[1], Node::Sym(s, AtomClass::Open, _) if s == "("));
    assert!(matches!(&g[2], Node::Group(v) if v.len() == 2));
    assert!(matches!(&g[3], Node::Sym(s, AtomClass::Close, _) if s == ")"));

    let bmod = parse_all(r"\bmod");
    assert_eq!(bmod.len(), 1);
    assert!(matches!(&bmod[0], Node::Padded(AtomClass::Op, pad, inner) if *pad == 0.278 && matches!(&**inner, Node::Name(s, Limits::Side) if s == "mod")));

    let v = parse_all(r"\mod b");
    assert_eq!(v.len(), 2);
    let Node::Class(AtomClass::Op, inner) = &v[0] else {
        panic!("\\mod parsed as {v:?}");
    };
    let Node::Group(g) = &**inner else {
        panic!("\\mod inner parsed as {inner:?}");
    };
    assert_eq!(g.len(), 3);
    assert!(matches!(g[0], Node::ChoiceSpace(d, o) if d == 1.0 && o == 0.67));
    assert!(matches!(&g[1], Node::Name(s, Limits::Side) if s == "mod"));
    assert!(matches!(g[2], Node::Space(e) if e == 0.33));
    assert!(matches!(&v[1], Node::Sym(s, AtomClass::Ord, _) if s == "b"));
}

#[test]
fn dots_and_implications_match_mathjax() {
    for (name, glyph, class) in [
        ("ldots", "…", AtomClass::Inner),
        ("cdots", "⋯", AtomClass::Inner),
        ("vdots", "⋮", AtomClass::Ord),
        ("ddots", "⋱", AtomClass::Inner),
        ("iddots", "⋰", AtomClass::Inner),
        ("dotsc", "…", AtomClass::Inner),
        ("dotsb", "⋯", AtomClass::Inner),
        ("dotsm", "⋯", AtomClass::Inner),
        ("dotsi", "⋯", AtomClass::Inner),
        ("dotso", "…", AtomClass::Inner),
    ] {
        assert_eq!(parsed(&format!("\\{name}")), (glyph.to_string(), class), "{name}");
    }
    let first = |tex: &str| match parse_all(tex).into_iter().next() {
        Some(Node::Sym(s, c, _)) => (s, c),
        other => panic!("{tex} parsed as {other:?}"),
    };
    assert_eq!(first(r"\dots"), ("…".into(), AtomClass::Inner));
    assert_eq!(first(r"\dots,"), ("…".into(), AtomClass::Inner));
    assert_eq!(first(r"\dots b"), ("…".into(), AtomClass::Inner));
    assert_eq!(first(r"\dots +"), ("⋯".into(), AtomClass::Inner));
    assert_eq!(first(r"\dots ="), ("⋯".into(), AtomClass::Inner));
    assert_eq!(first(r"\dots \not="), ("…".into(), AtomClass::Inner));
    assert_eq!(first(r"\dots \cdot"), ("⋯".into(), AtomClass::Inner));
    for (tex, glyph) in [(r"\implies", "⟹"), (r"\impliedby", "⟸"), (r"\iff", "⟺")] {
        let v = parse_all(tex);
        assert_eq!(v.len(), 1, "{tex}");
        let Node::Class(AtomClass::Rel, inner) = &v[0] else {
            panic!("{tex} parsed as {v:?}");
        };
        let Node::Group(g) = &**inner else {
            panic!("{tex} inner parsed as {inner:?}");
        };
        assert_eq!(g.len(), 3, "{tex}");
        assert!(matches!(g[0], Node::Space(e) if e == 0.278), "{tex}");
        assert!(matches!(&g[1], Node::Sym(s, AtomClass::Rel, false) if s == glyph), "{tex}");
        assert!(matches!(g[2], Node::Space(e) if e == 0.278), "{tex}");
    }
}

#[test]
fn long_dots_run_does_not_recurse() {
    let nodes = parse_all(&r"\dots ".repeat(10_000));
    assert_eq!(nodes.len(), 10_000);
    for n in &nodes {
        assert!(matches!(n, Node::Sym(s, AtomClass::Inner, false) if s == "…"), "{n:?}");
    }
}

#[test]
fn delimiters_match_mathjax() {
    let delims = |tex: &str| match parse_all(tex).into_iter().next() {
        Some(Node::Delim(l, r, _)) => (l, r),
        other => panic!("{tex} parsed as {other:?}"),
    };
    assert_eq!(delims(r"\left\lt x \right\gt"), ("⟨".into(), "⟩".into()));
    assert_eq!(delims(r"\left< x \right>"), ("⟨".into(), "⟩".into()));
    assert_eq!(delims(r"\left\lmoustache x \right\rmoustache"), ("⎰".into(), "⎱".into()));
    assert_eq!(delims(r"\left\lgroup x \right\rgroup"), ("⟮".into(), "⟯".into()));
    assert_eq!(delims(r"\left\arrowvert x \right\Arrowvert"), ("⏐".into(), "‖".into()));
    assert_eq!(delims(r"\left\bracevert x \right\bracevert"), ("⎪".into(), "⎪".into()));
    assert_eq!(delims(r"\left\lvert x \right\rvert"), ("|".into(), "|".into()));
    assert_eq!(delims(r"\left\lVert x \right\rVert"), ("‖".into(), "‖".into()));
    assert_eq!(delims(r"\left\vert x \right\Vert"), ("|".into(), "‖".into()));
}

fn class_pairs_of(tex: &str) -> Vec<(AtomClass, AtomClass)> {
    let v = parse_all(tex);
    let st = MathStyle { size: 16.0, display: false, script: false, font: 255 };
    let mut flat = vec![];
    flatten(&v, st, &mut flat);
    classes(&flat).into_iter().map(|c| (c.left, c.right)).collect()
}

fn classes_of(tex: &str) -> Vec<AtomClass> {
    class_pairs_of(tex).into_iter().map(|(left, _)| left).collect()
}

#[test]
fn style_switches_keep_the_atom_classes_around_them() {
    let mut fonts = Fonts::new();
    let w = |fonts: &mut Fonts, tex: &str| layout(fonts, tex, 16.0, false).w;
    assert!((w(&mut fonts, "a\\textstyle+b") - w(&mut fonts, "a+b")).abs() < 1e-3);
    assert!((w(&mut fonts, "a\\textstyle=b") - w(&mut fonts, "a=b")).abs() < 1e-3);
    assert!((w(&mut fonts, "a\\textstyle\\displaystyle+b") - w(&mut fonts, "a+b")).abs() < 1e-3);
    // `\rm` changes the glyph widths, so compare only the space the `+` adds.
    let with = w(&mut fonts, "a\\rm+b") - w(&mut fonts, "a\\rm b");
    let plain = w(&mut fonts, "a+b") - w(&mut fonts, "a b");
    assert!((with - plain).abs() < 1e-3);
    // A style switch before `\bmod` keeps its atom class and still suppresses padding on both sides.
    assert_eq!(classes_of(r"a\textstyle\bmod -b"), [AtomClass::Ord, AtomClass::Op, AtomClass::Ord, AtomClass::Ord]);
    assert!((w(&mut fonts, "a\\textstyle\\bmod b") - w(&mut fonts, "a\\bmod b")).abs() < 1e-3);
}

#[test]
fn bmod_wrappers_keep_classes_and_demote_following_bin() {
    assert_eq!(class_pairs_of(r"\sum\pmod p"), [(AtomClass::Op, AtomClass::Op), (AtomClass::Open, AtomClass::Close)]);
    assert_eq!(class_pairs_of(r"\pmod p + b"), [(AtomClass::Open, AtomClass::Close), (AtomClass::Bin, AtomClass::Bin), (AtomClass::Ord, AtomClass::Ord)]);
    assert_eq!(classes_of(r"\bmod -b"), [AtomClass::Op, AtomClass::Ord, AtomClass::Ord]);
    assert_eq!(classes_of(r"a \bmod -b"), [AtomClass::Ord, AtomClass::Op, AtomClass::Ord, AtomClass::Ord]);
    assert_eq!(classes_of(r"(\bmod -b)"), [AtomClass::Open, AtomClass::Op, AtomClass::Ord, AtomClass::Ord, AtomClass::Close]);
    assert_eq!(classes_of(r"a \bmod_i -b"), [AtomClass::Ord, AtomClass::Op, AtomClass::Ord, AtomClass::Ord]);
    assert_eq!(classes_of(r"a \bmod_i b"), [AtomClass::Ord, AtomClass::Op, AtomClass::Ord]);
    assert_eq!(classes_of(r"a \overset{!}{\bmod} b"), [AtomClass::Ord, AtomClass::Op, AtomClass::Ord]);
    assert_eq!(classes_of(r"a \mathbin{\bmod} b"), [AtomClass::Ord, AtomClass::Bin, AtomClass::Ord]);
    assert!(bare_padded(&parse_all(r"\bmod")[0]));
    for tex in [r"a \bmod_i b", r"a \overset{!}{\bmod} b", r"a \mathbin{\bmod} b"] {
        let v = parse_all(tex);
        assert!(padded(&v[1]), "{tex} wrapper should still count as padded");
        assert!(!bare_padded(&v[1]), "{tex} wrapper is not bare padding");
    }
}

#[test]
fn negation_matches_github() {
    for (from, to) in [
        ("←", "↚"),
        ("→", "↛"),
        ("↔", "↮"),
        ("⇐", "⇍"),
        ("⇒", "⇏"),
        ("⇔", "⇎"),
        ("∈", "∉"),
        ("∋", "∌"),
        ("∣", "∤"),
        ("∥", "∦"),
        ("∼", "≁"),
        ("≃", "≄"),
        ("≅", "≇"),
        ("≈", "≉"),
        ("≍", "≭"),
        ("=", "≠"),
        ("≡", "≢"),
        ("<", "≮"),
        (">", "≯"),
        ("≤", "≰"),
        ("≥", "≱"),
        ("≲", "≴"),
        ("≳", "≵"),
        ("≶", "≸"),
        ("≷", "≹"),
        ("≺", "⊀"),
        ("≻", "⊁"),
        ("⊂", "⊄"),
        ("⊃", "⊅"),
        ("⊆", "⊈"),
        ("⊇", "⊉"),
        ("⊢", "⊬"),
        ("⊨", "⊭"),
        ("⊩", "⊮"),
        ("⊫", "⊯"),
        ("≼", "⋠"),
        ("≽", "⋡"),
        ("⊑", "⋢"),
        ("⊒", "⋣"),
        ("⊲", "⋪"),
        ("⊳", "⋫"),
        ("⊴", "⋬"),
        ("⊵", "⋭"),
        ("∃", "∄"),
    ] {
        assert_eq!(negate(from), Some(to), "{from}");
    }
    for s in ["⊧", "⪯", "⪰", "|", "⟂"] {
        assert_eq!(negate(s), None, "{s}");
    }
}

#[test]
fn class_space_matches_mathjax_texspace() {
    let (thin, med) = (0.167, 0.222);
    assert_eq!(class_space(AtomClass::Ord, AtomClass::Bin, false), med);
    assert_eq!(class_space(AtomClass::Close, AtomClass::Bin, false), med);
    assert_eq!(class_space(AtomClass::Inner, AtomClass::Bin, false), med);
    assert_eq!(class_space(AtomClass::Op, AtomClass::Bin, false), 0.0);
    assert_eq!(class_space(AtomClass::Op, AtomClass::Inner, false), thin);
    assert_eq!(class_space(AtomClass::Op, AtomClass::Inner, true), 0.0);
    assert_eq!(class_space(AtomClass::Inner, AtomClass::Op, false), thin);
    assert_eq!(class_space(AtomClass::Inner, AtomClass::Op, true), thin);
    // Inner–Inner is a thin space in text style but is suppressed in scripts.
    assert_eq!(class_space(AtomClass::Inner, AtomClass::Inner, false), thin);
    assert_eq!(class_space(AtomClass::Inner, AtomClass::Inner, true), 0.0);
    // The Op row and column keep their thin space in scripts.
    assert_eq!(class_space(AtomClass::Ord, AtomClass::Op, true), thin);
    assert_eq!(class_space(AtomClass::Close, AtomClass::Op, true), thin);
    assert_eq!(class_space(AtomClass::Op, AtomClass::Op, true), thin);
    assert_eq!(class_space(AtomClass::Op, AtomClass::Ord, true), thin);
    // The Punct row is suppressed in scripts.
    assert_eq!(class_space(AtomClass::Punct, AtomClass::Ord, false), thin);
    assert_eq!(class_space(AtomClass::Punct, AtomClass::Ord, true), 0.0);
    // Pairs with no TeX spacing.
    assert_eq!(class_space(AtomClass::Bin, AtomClass::Close, false), 0.0);
    assert_eq!(class_space(AtomClass::Rel, AtomClass::Bin, false), 0.0);
    assert_eq!(class_space(AtomClass::Open, AtomClass::Ord, false), 0.0);
}
