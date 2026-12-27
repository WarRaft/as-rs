use super::*;
use parser_rs::SemanticModifier as M;
use parser_rs::{Scope as S, SymbolKind as K};

const SRC: &str = include_str!("../tests/fixtures/sample.as");

/// `(type, modifiers)` of the `nth` whole-word occurrence of `word` on
/// `line` of `src`.
fn find(src: &str, line: usize, word: &str, nth: usize) -> (T, Modifiers) {
    let toks = semantic_tokens(src);
    let text = src.lines().nth(line - 1).unwrap();
    let word_char = |c: char| c.is_alphanumeric() || c == '_';
    let col = text
        .match_indices(word)
        .filter(|(i, _)| {
            !text[..*i].chars().last().is_some_and(word_char)
                && !text[i + word.len()..].chars().next().is_some_and(word_char)
        })
        .nth(nth)
        .map(|(i, _)| text[..i].chars().count() + 1)
        .unwrap_or_else(|| panic!("{word:?} not on line {line}: {text:?}"));
    let t = toks
        .iter()
        .find(|t| t.line == line && t.start_col == col)
        .unwrap_or_else(|| panic!("no token for {word:?} at {line}:{col}"));
    (t.ty, t.mods)
}

fn m(mods: &[M]) -> Modifiers {
    Modifiers::of(mods)
}

#[test]
fn classifies_declarations() {
    let s = SRC;
    assert_eq!(find(s, 6, "Game", 0), (T::Namespace, m(&[M::Declaration])));
    assert_eq!(find(s, 7, "Team", 0), (T::Enum, m(&[M::Declaration])));
    assert_eq!(find(s, 7, "Red", 0), (T::EnumMember, m(&[M::Declaration])));
    assert_eq!(find(s, 7, "Blue", 0), (T::EnumMember, m(&[M::Declaration])));
    assert_eq!(find(s, 9, "Callback", 0), (T::Type, m(&[M::Declaration])));
    assert_eq!(find(s, 9, "value", 0), (T::Parameter, m(&[M::Declaration])));
    assert_eq!(find(s, 11, "MAX_UNITS", 0), (T::Variable, m(&[M::Declaration, M::Readonly])));
    assert_eq!(find(s, 12, "created", 0), (T::Variable, m(&[M::Declaration])));
    assert_eq!(find(s, 14, "IDamageable", 0), (T::Interface, m(&[M::Declaration])));
    assert_eq!(find(s, 15, "takeDamage", 0), (T::Method, m(&[M::Declaration])));
    assert_eq!(find(s, 15, "amount", 0), (T::Parameter, m(&[M::Declaration])));
    assert_eq!(find(s, 18, "shared", 0), (T::Keyword, m(&[])));
    assert_eq!(find(s, 18, "Unit", 0), (T::Class, m(&[M::Declaration])));
    assert_eq!(find(s, 18, "IDamageable", 0), (T::Interface, m(&[])));
    assert_eq!(find(s, 19, "hp", 0), (T::Property, m(&[M::Declaration])));
    assert_eq!(find(s, 20, "Team", 0), (T::Enum, m(&[])));
    assert_eq!(find(s, 20, "team", 0), (T::Property, m(&[M::Declaration])));
    assert_eq!(find(s, 22, "Unit", 0), (T::Method, m(&[M::Declaration]))); // constructor
    assert_eq!(find(s, 22, "startHp", 0), (T::Parameter, m(&[M::Declaration])));
    assert_eq!(find(s, 22, "Red", 0), (T::EnumMember, m(&[])));
    assert_eq!(find(s, 30, "health", 0), (T::Property, m(&[M::Declaration])));
    assert_eq!(find(s, 31, "get", 0), (T::Keyword, m(&[])));
    assert_eq!(find(s, 32, "set", 0), (T::Keyword, m(&[])));
    assert_eq!(find(s, 32, "value", 0), (T::Parameter, m(&[])));
    assert_eq!(find(s, 35, "override", 0), (T::Keyword, m(&[])));
    assert_eq!(find(s, 39, "opEquals", 0), (T::Method, m(&[M::Declaration])));
    assert_eq!(find(s, 45, "units", 0), (T::Variable, m(&[M::Declaration])));
    assert_eq!(find(s, 45, "array", 0), (T::Type, m(&[])));
    assert_eq!(find(s, 45, "Game", 0), (T::Namespace, m(&[])));
    assert_eq!(find(s, 47, "countAlive", 0), (T::Function, m(&[M::Declaration])));
    assert_eq!(find(s, 47, "list", 0), (T::Parameter, m(&[M::Declaration])));
    assert_eq!(find(s, 48, "alive", 0), (T::Variable, m(&[M::Declaration])));
}

#[test]
fn classifies_references() {
    let s = SRC;
    assert_eq!(find(s, 23, "hp", 0), (T::Variable, m(&[M::Modification])));
    assert_eq!(find(s, 23, "startHp", 0), (T::Parameter, m(&[])));
    assert_eq!(find(s, 40, "other", 0), (T::Parameter, m(&[])));
    assert_eq!(find(s, 40, "team", 0), (T::Property, m(&[]))); // other.team
    assert_eq!(find(s, 40, "team", 1), (T::Variable, m(&[]))); // implicit this.team
    assert_eq!(find(s, 49, "i", 1), (T::Variable, m(&[])));
    assert_eq!(find(s, 49, "length", 0), (T::Method, m(&[])));
    assert_eq!(find(s, 54, "alive", 0), (T::Variable, m(&[M::Modification])));
    assert_eq!(find(s, 61, "MAX_UNITS", 0), (T::Variable, m(&[M::Readonly])));
    assert_eq!(find(s, 62, "cb", 0), (T::Parameter, m(&[])));
    assert_eq!(find(s, 68, "Team", 0), (T::Enum, m(&[])));
    assert_eq!(find(s, 68, "Red", 0), (T::EnumMember, m(&[])));
    assert_eq!(find(s, 78, "Unit", 1), (T::Class, m(&[]))); // constructor call
    assert_eq!(find(s, 79, "insertLast", 0), (T::Method, m(&[])));
    assert_eq!(find(s, 82, "function", 0), (T::Keyword, m(&[])));
    assert_eq!(find(s, 82, "v", 0), (T::Parameter, m(&[M::Declaration])));
    assert_eq!(find(s, 90, "print", 0), (T::Function, m(&[])));
}

#[test]
fn includes_lexical_tokens() {
    assert!(semantic_tokens(SRC).iter().any(|t| t.line == 2 && t.ty == T::Comment));
    assert_eq!(find(SRC, 7, "enum", 0).0, T::Keyword);
    assert_eq!(find(SRC, 7, "2", 0).0, T::Number);
    assert_eq!(find(SRC, 69, "\"red\"", 0).0, T::String);
}

#[test]
fn still_highlights_unparsable_code() {
    let src = "class A {\n  void f(int x {\n    x++;\n";
    assert!(crate::parse(src).is_err());
    let toks = semantic_tokens(src);
    let at = |l, c| toks.iter().find(|t| t.line == l && t.start_col == c).map(|t| t.ty);
    assert_eq!(at(1, 7), Some(T::Class));
    assert_eq!(at(2, 8), Some(T::Method));
}

/// Every occurrence of `name` in `src` as (line, kind, declaration, scope).
fn occ(src: &str, name: &str) -> Vec<(usize, K, bool, S)> {
    symbols(src)
        .into_iter()
        .filter(|o| o.name == name)
        .map(|o| (o.line, o.kind, o.declaration, o.scope))
        .collect()
}

const CLASSES: &str = "\
namespace Game {
    enum Color { Red, Green }
    class Unit {
        int hp;
        Unit(int start) { hp = start; }
        void damage(int amount) {
            hp -= amount;
            heal(1);
            this.hp = hp;
        }
        void heal(int amount) { }
        int armor { get { return 0; } set { hp = value; } }
    }
}
void Spawn() {
    Game::Unit@ u = Game::Unit(10);
    u.damage(3);
    Game::Color c = Game::Red;
}
";

#[test]
fn types_and_namespaces_are_project_wide() {
    let p = S::Project;
    assert_eq!(occ(CLASSES, "Game")[0], (1, K::Namespace, true, p));
    assert!(occ(CLASSES, "Game").iter().skip(1).all(|o| *o == (o.0, K::Namespace, false, p)));
    assert_eq!(occ(CLASSES, "Color"), vec![(2, K::Enum, true, p), (18, K::Enum, false, p)]);
    assert_eq!(occ(CLASSES, "Red"), vec![(2, K::EnumMember, true, p), (18, K::EnumMember, false, p)]);
    assert_eq!(occ(CLASSES, "Spawn"), vec![(15, K::Function, true, p)]);
    let unit = occ(CLASSES, "Unit");
    assert_eq!(unit[0], (3, K::Class, true, p));
    // The constructor is a member named like the class.
    assert_eq!(unit[1], (5, K::Method, true, S::Member));
    assert!(unit.iter().skip(2).all(|o| o.1 == K::Class && !o.2 && o.3 == p));
}

#[test]
fn members_with_and_without_this_are_members() {
    let m = S::Member;
    assert_eq!(
        occ(CLASSES, "hp"),
        vec![
            (4, K::Field, true, m),
            (5, K::Field, false, m),  // implicit this, in the constructor
            (7, K::Field, false, m),  // ... and in a method
            (9, K::Field, false, m),  // this.hp
            (9, K::Field, false, m),  // = hp
            (12, K::Field, false, m), // in a property setter
        ]
    );
    assert_eq!(occ(CLASSES, "heal"), vec![(8, K::Method, false, m), (11, K::Method, true, m)]);
    assert_eq!(occ(CLASSES, "damage"), vec![(6, K::Method, true, m), (17, K::Method, false, m)]);
    assert_eq!(occ(CLASSES, "armor"), vec![(12, K::Field, true, m)]);
}

#[test]
fn parameters_and_locals_belong_to_their_function() {
    // damage's `amount` and heal's `amount` are different symbols.
    let amount = occ(CLASSES, "amount");
    assert_eq!(amount.len(), 3);
    assert_eq!((amount[0].2, amount[1].2), (true, false));
    assert_eq!(amount[0].3, amount[1].3);
    assert_ne!(amount[0].3, amount[2].3);
    // The setter's implicit `value`: a parameter with no declaration.
    let value = occ(CLASSES, "value");
    assert_eq!(value.len(), 1);
    assert!(matches!(value[0], (12, K::Parameter, false, S::Local(_))));
    // A local in a free function.
    let u = occ(CLASSES, "u");
    assert!(matches!(u[0], (16, K::Local, true, S::Local(_))));
    assert_eq!(u[0].3, u[1].3);
}

#[test]
fn a_name_that_isnt_a_member_stays_global() {
    let src = "int count;\nclass C { void f() { count++; g(); } }\nvoid g() { }";
    assert_eq!(occ(src, "count"), vec![(1, K::Global, true, S::Project), (2, K::Global, false, S::Project)]);
    assert_eq!(occ(src, "g"), vec![(2, K::Function, false, S::Project), (3, K::Function, true, S::Project)]);
}

#[test]
fn lambdas_funcdefs_and_constants() {
    let src = "funcdef void Cb(int);\nconst int LIMIT = 5;\nvoid f() { Cb@ cb = function(n) { print(n + LIMIT); }; }";
    assert_eq!(occ(src, "Cb"), vec![(1, K::Type, true, S::Project), (3, K::Type, false, S::Project)]);
    assert_eq!(occ(src, "LIMIT"), vec![(2, K::Constant, true, S::Project), (3, K::Constant, false, S::Project)]);
    let n = occ(src, "n");
    assert!(matches!(n[0], (3, K::Parameter, true, S::Local(_))));
    assert_eq!(n[0].3, n[1].3);
}

/// (namespace, qualifier, declaration) of every occurrence of `name`.
fn places(src: &str, name: &str) -> Vec<(String, Option<String>, bool)> {
    symbols(src)
        .into_iter()
        .filter(|o| o.name == name)
        .map(|o| (o.namespace, o.qualifier, o.declaration))
        .collect()
}

fn place(ns: &str, qualifier: Option<&str>, decl: bool) -> (String, Option<String>, bool) {
    (ns.into(), qualifier.map(String::from), decl)
}

#[test]
fn records_namespaces_and_qualifiers() {
    let src = "\
namespace A {
    namespace B { class C { } }
    void f() { B::C@ c; A::B::C@ d; ::A::B::C@ e; ::g(); }
}
void g() { A::B::C@ x; }
";
    assert_eq!(
        places(src, "C"),
        vec![
            place("A::B", None, true),
            place("A", Some("B"), false),
            place("A", Some("A::B"), false),
            place("A", Some("::A::B"), false),
            place("", Some("A::B"), false),
        ]
    );
    // Namespaces are names in their parent namespace.
    assert_eq!(places(src, "B")[0], place("A", None, true));
    assert_eq!(places(src, "g"), vec![place("A", Some("::"), false), place("", None, true)]);
}

#[test]
fn enum_names_in_qualifiers_arent_namespaces() {
    let src = "namespace N { enum Color { Red } }\nvoid f() { N::Color c = N::Color::Red; int r = N::Red; }";
    assert_eq!(
        places(src, "Red"),
        vec![place("N", None, true), place("", Some("N"), false), place("", Some("N"), false)]
    );
}

#[test]
fn members_and_locals_have_no_namespace() {
    let src = "namespace N { class K { int hp; void f(int a) { hp = a; } } }";
    for o in symbols(src).into_iter().filter(|o| o.scope != S::Project) {
        assert_eq!((o.namespace.as_str(), o.qualifier), ("", None), "{}", o.name);
    }
}

#[test]
fn a_namespace_written_with_scopes_is_nested() {
    let src = "namespace A::B { class C { } }\nnamespace A { void f() { B::C@ c; } }\nclass D : A::B::C { }";
    assert_eq!(
        places(src, "C"),
        vec![place("A::B", None, true), place("A", Some("B"), false), place("", Some("A::B"), false)]
    );
    assert_eq!(places(src, "B")[0].2, true);
    assert_eq!(places(src, "A")[0].2, true);
}

#[test]
fn directives_are_macros_and_their_files_strings() {
    let src = "#include \"acf.as\"\n\t#include \"..\\\\API\\\\General.as\" // why\n#if DEBUG\n#endif\n// #include \"no.as\"\nvoid main() { }\n";
    let got: Vec<(usize, usize, usize, T)> = semantic_tokens(src).iter().filter(|t| t.line < 6).map(|t| (t.line, t.start_col, t.end_col, t.ty)).collect();
    assert_eq!(got[..], [(5, 1, 20, T::Comment), (1, 1, 9, T::Macro), (1, 10, 18, T::String), (2, 2, 10, T::Macro), (2, 11, 32, T::String), (3, 1, 4, T::Macro), (4, 1, 7, T::Macro)]);
    let files: Vec<(String, usize, usize, usize)> = includes(src).into_iter().map(|(n, s)| (n, s.start_line, s.start_col, s.end_col)).collect();
    assert_eq!(files, [("acf.as".to_string(), 1, 11, 17), ("..\\\\API\\\\General.as".to_string(), 2, 12, 31)]);
}

#[test]
fn bases_of_another_file_are_types() {
    let src = "class A : Base, ns::Other {\n  int hp;\n}\ninterface I : IBase { }\nclass Half : Bas";
    assert_eq!(find(src, 1, "Base", 0), (T::Type, m(&[])));
    assert_eq!(find(src, 1, "ns", 0), (T::Namespace, m(&[])));
    assert_eq!(find(src, 1, "Other", 0), (T::Type, m(&[])));
    assert_eq!(find(src, 2, "hp", 0), (T::Property, m(&[M::Declaration])));
    assert_eq!(find(src, 4, "IBase", 0), (T::Type, m(&[])));
    assert_eq!(find(src, 5, "Bas", 0), (T::Type, m(&[])));
    assert_eq!(occ(src, "Base"), vec![(1, K::Type, false, S::Project)]);
}

#[test]
fn types_of_other_files_known() {
    let types = ["Item", "Color"].map(String::from).into();
    let src = "void f() {\n  Item@ a = Item();\n  int c = Color::Red;\n  int Item = 1;\n  g(Item);\n}";
    let (tokens, known) = semantic_tokens_and_symbols_with(src, Some(&types));
    let at = |line, col| tokens.iter().find(|t| (t.line, t.start_col) == (line, col)).unwrap().ty;
    assert_eq!((at(2, 13), at(3, 11), at(5, 5)), (T::Type, T::Type, T::Variable));
    assert_eq!(known, symbols(src));
}

#[test]
fn using_namespace_shows_another() {
    let src = "using namespace N;\nnamespace P::Q {\n  using namespace A::B;\n}\nvoid f() {\n  using namespace N;\n  h();\n}\n";
    let using = |namespace: &str, target: &str, within| Using { namespace: namespace.into(), target: target.into(), within };
    assert_eq!(usings(src), [using("", "N", None), using("P::Q", "A::B", None), using("", "N", Some((6, 8)))]);
    assert_eq!(find(src, 1, "using", 0), (T::Keyword, m(&[])));
    assert_eq!(find(src, 1, "N", 0), (T::Namespace, m(&[])));
    // Names a namespace, declares none.
    assert_eq!(places(src, "N"), vec![place("", Some("::"), false), place("", Some("::"), false)]);
    assert_eq!(places(src, "B"), vec![place("P::Q", Some("::A"), false)]);
    assert_eq!(places(src, "h"), vec![place("", None, false)]);
}

#[test]
fn includes_as_the_builder_takes_them() {
    let src = "#include 'a.as'\n#if X\n#include \"no.as\"\n#endif\nnamespace N {\n  #include \"b.as\"\n}\nclass C {\n  #include \"c.as\"\n}\nvoid f() {\n  #include \"d.as\"\n}\n#include \"e.as\"\n";
    assert_eq!(includes(src).iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["a.as", "b.as", "c.as", "d.as", "e.as"]);
    let said: Vec<_> = include_places(src).iter().map(|d| (d.line, d.level)).collect();
    use parser_rs::Level::{Error, Info};
    assert_eq!(said, [(6, Info), (9, Info), (12, Error)]);
}

#[test]
fn a_namespace_paths_parts_are_nested() {
    let src = "namespace X {\nnamespace A::B { void f() { } }\n}\nvoid g() { X::A::B::f(); }\n";
    assert_eq!(places(src, "A"), vec![place("X", None, true), place("", Some("X"), false)]);
    assert_eq!(places(src, "B"), vec![place("X::A", None, true), place("", Some("X::A"), false)]);
}
