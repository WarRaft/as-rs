//! Quick fixes (the editor's light bulb): `parser_rs::quickfix`'s, an
//! empty `else`, an unused local
//! removed, each proved by this crate's tree.

use parser_rs::quickfix::{self, Action, Found, Language};

/// The types a local may be of to go with its line: another's declaration
/// runs its constructor.
const VALUE_TYPES: &[&str] = &["bool", "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32", "uint64", "float", "double", "string"];

/// The fixes changing lines `from..=to` (from 1) of `src`; none when it
/// doesn't parse.
pub fn actions(src: &str, from: usize, to: usize) -> Vec<Action> {
    actions_with_types(src, None, from, to)
}

/// [`actions`], `src` read knowing `types` (its map's: `parse_with_types`).
pub fn actions_with_types(src: &str, types: Option<&std::collections::HashSet<String>>, from: usize, to: usize) -> Vec<Action> {
    let parse = |text: &str| match types {
        Some(t) => crate::parse_with_types(text, t),
        None => crate::parse(text),
    };
    let Ok(program) = parse(src) else { return Vec::new() };
    let mut found = Found::default();
    for d in crate::lint::lint(&program) {
        if d.rule == parser_rs::rule::UNUSED_LOCAL
            && let Some(name) = d.message.split('\'').nth(1)
        {
            found.unused.push((d.line, name.to_string()));
        }
    }
    let tree = |text: &str| parse(text).ok().map(|p| crate::printer::build_tree(&p));
    let lang = Language { spec: &crate::lexer::SPEC, tree: &tree, braces: true, value_types: Some(VALUE_TYPES) };
    quickfix::actions(src, &lang, &found, from, to)
}

#[cfg(test)]
#[path = "fix.test.rs"]
mod tests;
