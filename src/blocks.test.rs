use super::*;

#[test]
fn blocks_and_what_enter_closes() {
    let src = "class A {\n    void f() {\n        string s = \"{\";\n    }\n}\nvoid g() {\n";
    let b = blocks(src);
    assert_eq!(b.iter().map(|b| (b.line, b.end)).collect::<Vec<_>>(), [(1, Some(5)), (2, Some(4)), (6, None)]);
    assert_eq!(close_after(&blocks(src), 6).and_then(|c| c.closer), Some("}"));
    assert_eq!(close_after(&blocks(src), 2), None);
}
