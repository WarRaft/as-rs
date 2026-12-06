//! as-rs held against AngelScript's own compiler (as-cpp builds it): the
//! same scripts (tests/angelscript, and the folder in `AS_RS_CORPUS`),
//! and each with one of its tokens taken out or doubled, read by both.

use std::path::Path;

fn corpus() -> Vec<(String, String)> {
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/angelscript")];
    if let Ok(more) = std::env::var("AS_RS_CORPUS") {
        dirs.push(more.into());
    }
    let mut out = Vec::new();
    for d in dirs {
        let mut stack = vec![d];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "as") {
                    out.push((p.display().to_string(), String::from_utf8_lossy(&std::fs::read(&p).unwrap()).into_owned()));
                }
            }
        }
    }
    out.sort();
    out
}

/// The builder's directives (`#include` ...) as the builder leaves them for
/// the compiler: spaces.
fn without_directives(s: &str) -> String {
    s.lines()
        .map(|l| if l.trim_start().starts_with('#') { " ".repeat(l.len()) } else { l.to_string() })
        .collect::<Vec<_>>()
        .join("\n")
}

/// AngelScript's syntax errors' first line, as-rs's (none: it reads).
fn both(script: &str) -> (Option<u32>, Option<usize>, Vec<as_cpp::Message>) {
    let messages = as_cpp::syntax::check(&without_directives(script));
    let theirs = as_cpp::syntax::syntax_errors(&messages).first().map(|m| m.row);
    let ours = as_rs::parse(script).err().map(|e| e.line);
    (theirs, ours, messages)
}

#[test]
fn the_corpus_reads_as_angelscript_reads_it() {
    let mut wrong = Vec::new();
    for (name, text) in corpus() {
        let (theirs, ours, messages) = both(&text);
        if theirs.is_some() != ours.is_some() {
            let said: Vec<String> = as_cpp::syntax::syntax_errors(&messages).iter().map(|m| format!("{}:{}: {}", m.row, m.col, m.text)).collect();
            wrong.push(format!("{name}: AngelScript {theirs:?} {said:?}, as-rs {:?}", as_rs::parse(&text).err()));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Each token taken out in turn (the corpus's own files): a script that
/// AngelScript's parser takes and as-rs doesn't, or the other way round.
#[test]
fn a_token_taken_out_reads_as_angelscript_reads_it() {
    mutants("taken out", |line, from, to| Some(line[..from].iter().chain(&line[to..]).collect()));
}

/// Each token doubled in turn (`a a`, `( (`). A name that's no type
/// doubled (`v v`) is left out: AngelScript's parser knows the types
/// (`T x` a declaration only when `T` is one, the host's too), as-rs
/// doesn't know the host's and reads any name as one.
#[test]
fn a_token_doubled_reads_as_angelscript_reads_it() {
    // (a space between: `int int`, not the name `intint`)
    mutants("doubled", |line, from, to| {
        let word: String = line[from..to].iter().collect();
        let name = as_rs::lexer::Lexer::tokenize(&word).is_ok_and(|t| matches!(t[0].kind, parser_rs::TokenKind::Ident(_)));
        if name && !TYPES.contains(&word.as_str()) {
            return None;
        }
        Some(line[..to].iter().chain(&[' ']).chain(&line[from..]).collect())
    });
}

/// The corpus's types, and AngelScript's add-ons' (as-cpp registers them).
const TYPES: [&str; 13] =
    ["string", "array", "dictionary", "Point", "Pred", "Unit", "Base", "Leaf", "Mix", "WithMix", "Ext", "Team", "Callback"];

/// The corpus's own files, each token changed by `change` (the line's
/// chars, the token's from..to; none: not tried) in turn: read by both.
fn mutants(what: &str, change: impl Fn(&[char], usize, usize) -> Option<String>) {
    let mut wrong = Vec::new();
    let mut tried = 0;
    for (name, text) in corpus().into_iter().filter(|(n, _)| n.contains("tests/angelscript")) {
        let Ok(tokens) = as_rs::lexer::Lexer::tokenize(&text) else { continue };
        let lines: Vec<&str> = text.split('\n').collect();
        for t in &tokens {
            if t.line == 0 || t.end_line != t.line || t.line > lines.len() || t.col == 0 || t.end_col <= t.col {
                continue;
            }
            // The token's text cut from its line (columns of chars).
            let mut cut: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
            let line: Vec<char> = cut[t.line - 1].chars().collect();
            if t.end_col - 1 > line.len() {
                continue;
            }
            let Some(changed) = change(&line, t.col - 1, t.end_col - 1) else { continue };
            cut[t.line - 1] = changed;
            let script = cut.join("\n");
            tried += 1;
            let (theirs, ours, messages) = both(&script);
            // AngelScript reads bodies only when the declarations compile:
            // nothing to hold against when they don't.
            let declarations_wrong = theirs.is_none() && !as_cpp::syntax::bodies_read(&messages);
            if theirs.is_some() != ours.is_some() && !(ours.is_some() && declarations_wrong) {
                wrong.push(format!(
                    "{name}:{}:{} '{}' {what}: AngelScript {:?}, as-rs {:?}",
                    t.line,
                    t.col,
                    line[t.col - 1..t.end_col - 1].iter().collect::<String>(),
                    as_cpp::syntax::syntax_errors(&messages).first().map(|m| format!("{}:{}: {}", m.row, m.col, m.text)),
                    as_rs::parse(&script).err().map(|e| format!("{}:{}: {}", e.line, e.col, e.message)),
                ));
            }
        }
    }
    assert!(tried > 100);
    assert!(wrong.is_empty(), "{} of {tried}:\n{}", wrong.len(), wrong.join("\n"));
}

/// What the linter says that the compiler says too: its rule and line,
/// each script on its own (the compiler reads bodies only when the
/// declarations compile). The rest is one's alone: as-rs's unused
/// locals, empty branches and endless loops; AngelScript's "Unreachable
/// code" (said in the README).
#[test]
fn the_linter_says_what_angelscript_says() {
    use parser_rs::rule;
    const SCRIPTS: [&str; 14] = [
        "int f(int a) {\n    if (a > 0)\n        return 1;\n}\n",
        "int f(int a) {\n    while (true) {}\n}\n",
        "void f() {\n    break;\n}\n",
        "void f() {\n    for (;;) { break; }\n    switch (1) { case 1: break; }\n    continue;\n}\n",
        "void f() {\n    int x = 1;\n    int x = 2;\n    x++;\n}\n",
        "void f(int p) {\n    int y = 1;\n    {\n        int y = 2;\n        y++;\n    }\n    int p = 3;\n    y++;\n}\n",
        "void dup() {}\nvoid dup() {}\n",
        "int g;\nfloat g;\n",
        "class C {\n    int m;\n    int m;\n}\n",
        "enum E { A, A }\n",
        "void f(int a) {}\nvoid f(int b) {}\nvoid g(int a, int b = 1) {}\nvoid g(int a) {}\nvoid h(const int &in a) {}\nvoid h(int a) {}\n",
        "class C {\n    void m() {}\n    void m() const {}\n    void n() {}\n    void n() {}\n}\n",
        "int f() {\n    do { return 1; } while (true);\n}\nint g(int a) {\n    switch (a) { case 1: return 1; default: return 2; }\n}\nint h(int a) {\n    if (a > 0) return 1; else return 2;\n}\n",
        "int f() {\n    try { return 1; } catch { return 2; }\n}\nint g() {\n    { return 1; }\n}\nint h() {\n    for (;;) return 1;\n}\n",
    ];
    // The compiler's message of each rule.
    let theirs_rule = |m: &as_cpp::Message| -> Option<&'static str> {
        let t = m.text.as_str();
        Some(if t.starts_with("Not all paths return a value") {
            rule::MISSING_RETURN
        } else if t.starts_with("Invalid 'break'") {
            rule::BREAK_OUTSIDE_LOOP
        } else if t.starts_with("Invalid 'continue'") {
            rule::CONTINUE_OUTSIDE_LOOP
        } else if t.ends_with("is already declared") || t.starts_with("A function with the same name") || t.starts_with("Name conflict.") {
            rule::DUPLICATE_DECLARATION
        } else if t.contains("hides another variable") {
            rule::SHADOWED_VARIABLE
        } else {
            return None;
        })
    };
    let ours_rules = [rule::MISSING_RETURN, rule::BREAK_OUTSIDE_LOOP, rule::CONTINUE_OUTSIDE_LOOP, rule::DUPLICATE_DECLARATION, rule::SHADOWED_VARIABLE];
    let mut wrong = Vec::new();
    for script in SCRIPTS {
        let mut theirs: Vec<(&str, usize)> =
            as_cpp::syntax::check(script).iter().filter(|m| m.kind != as_cpp::Kind::Information).filter_map(|m| Some((theirs_rule(m)?, m.row as usize))).collect();
        let mut ours: Vec<(&str, usize)> =
            as_rs::lint(&as_rs::parse(script).unwrap()).iter().filter(|d| ours_rules.contains(&d.rule)).map(|d| (d.rule, d.line)).collect();
        theirs.sort();
        theirs.dedup();
        ours.sort();
        ours.dedup();
        if theirs != ours {
            wrong.push(format!("{script}AngelScript {theirs:?}\nas-rs       {ours:?}\n{:?}", as_cpp::syntax::check(script).iter().map(|m| format!("{}:{} {}", m.row, m.col, m.text)).collect::<Vec<_>>()));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n\n"));
}
