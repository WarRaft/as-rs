//! A parser, linter and semantic highlighter for AngelScript. Structured
//! like the other language crates; everything not AngelScript-specific
//! comes from `parser-rs` (see its README for the shared design).

pub mod blocks;
pub mod ast;
pub mod fix;
pub mod format;
pub mod html;
pub mod lexer;
pub mod lint;
pub mod parser;
pub mod printer;
pub mod query;
pub mod semantic;
pub mod token;

pub use ast::{ColumnEncoding, Script, Span};
pub use html::render_html;
pub use lint::{lint, Diagnostic, Level};
pub use parser::{ParseError, Parser};
pub use printer::{render_dot, render_tree};
pub use query::{find_node_at, find_node_in, AstRef};
pub use semantic::{encoded_semantic_tokens, include_places, includes, semantic_tokens, semantic_tokens_and_symbols, semantic_tokens_and_symbols_with, symbols, usings, Using};

/// Parses AngelScript source into an AST.
pub fn parse(src: &str) -> Result<Script, ParseError> {
    Parser::parse_str(src)
}

/// [`parse`] knowing the types beyond the script (the host's, the
/// module's other files'), as AngelScript's parser does: in a function's
/// body `T x` is a declaration only when `T` is a type.
pub fn parse_with_types(src: &str, types: &std::collections::HashSet<String>) -> Result<Script, ParseError> {
    Parser::parse_with_types(src, types)
}

/// The types `src` declares (classes, mixins, interfaces, enums,
/// funcdefs, typedefs: their names, namespaces aside), for the other
/// files of its module.
pub fn declared_types(src: &str) -> Vec<String> {
    parser::declared_types(&parser_rs::tokenize_lossy(src, &lexer::SPEC).tokens)
}
