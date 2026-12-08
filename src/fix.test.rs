use super::*;

fn fixed(src: &str, line: usize) -> Vec<(&'static str, String)> {
    actions(src, line, line).into_iter().map(|a| (a.name, parser_rs::apply_edits(src, &a.edits))).collect()
}

#[test]
fn an_empty_else_goes() {
    let src = "void f() {\n  if (true) { f(); } else {}\n  if (true) f(); else { }\n}\n";
    assert_eq!(fixed(src, 2), vec![("empty-else", src.replace(" else {}", ""))]);
    assert_eq!(fixed(src, 3), vec![("empty-else", src.replace(" else { }", ""))]);
    // `else if` isn't one.
    assert!(fixed("void f() {\n  if (true) {} else if (false) {}\n}\n", 2).iter().all(|(n, _)| *n != "empty-else"));
}

#[test]
fn an_unused_local_of_a_value_type_goes_with_its_line() {
    let src = "class Obj {}\nvoid f() {\n  int a = 1;\n  Obj o;\n  float b;\n  const string s = \"x\";\n  int c = g();\n}\n";
    assert_eq!(fixed(src, 3), vec![("unused-local", src.replace("  int a = 1;\n", ""))]);
    // Its constructor runs.
    assert!(fixed(src, 4).is_empty());
    assert_eq!(fixed(src, 5), vec![("unused-local", src.replace("  float b;\n", ""))]);
    assert_eq!(fixed(src, 6), vec![("unused-local", src.replace("  const string s = \"x\";\n", ""))]);
    assert!(fixed(src, 7).is_empty());
}
