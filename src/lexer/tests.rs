use super::*;
use crate::language::SyntaxKind;

// Returns all non-Whitespace tokens as (kind, text) pairs.
fn lex<'a>(input: &'a str) -> Vec<(SyntaxKind, &'a str)> {
    tokenize(input)
        .0
        .into_iter()
        .filter(|(k, _)| *k != SyntaxKind::Whitespace)
        .collect()
}

fn lex_diagnostics(input: &str) -> Vec<String> {
    tokenize(input).1.into_iter().map(|d| d.message).collect()
}

#[test]
fn keywords() {
    assert_eq!(
        lex("let func import enum struct union if else switch case default for in loop while match continue break return pub type use nil")
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>(),
        vec![
            SyntaxKind::Let,
            SyntaxKind::Func,
            SyntaxKind::Import,
            SyntaxKind::Enum,
            SyntaxKind::Struct,
            SyntaxKind::Union,
            SyntaxKind::If,
            SyntaxKind::Else,
            SyntaxKind::Switch,
            SyntaxKind::Case,
            SyntaxKind::Default,
            SyntaxKind::For,
            SyntaxKind::In,
            SyntaxKind::Loop,
            SyntaxKind::While,
            SyntaxKind::Match,
            SyntaxKind::Continue,
            SyntaxKind::Break,
            SyntaxKind::Return,
            SyntaxKind::Pub,
            SyntaxKind::Type,
            SyntaxKind::Use,
            SyntaxKind::Nil,
        ]
    );
}

#[test]
fn type_keywords() {
    assert_eq!(
        lex("string int float bool void")
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>(),
        vec![
            SyntaxKind::TypeString,
            SyntaxKind::TypeInt,
            SyntaxKind::TypeFloat,
            SyntaxKind::TypeBool,
            SyntaxKind::TypeVoid,
        ]
    );
}

#[test]
fn identifier_not_keyword() {
    assert_eq!(
        lex("fooBar _x hello"),
        vec![
            (SyntaxKind::Ident, "fooBar"),
            (SyntaxKind::Ident, "_x"),
            (SyntaxKind::Ident, "hello"),
        ]
    );
}

#[test]
fn decimal_integer() {
    assert_eq!(lex("0"), vec![(SyntaxKind::IntLit, "0")]);
    assert_eq!(lex("42"), vec![(SyntaxKind::IntLit, "42")]);
    assert_eq!(lex("1_000_000"), vec![(SyntaxKind::IntLit, "1_000_000")]);
}

#[test]
fn hex_integer() {
    assert_eq!(lex("0xFF"), vec![(SyntaxKind::IntLit, "0xFF")]);
    // Raw text is preserved; no case normalisation.
    assert_eq!(lex("0XDead_Beef"), vec![(SyntaxKind::IntLit, "0XDead_Beef")]);
}

#[test]
fn octal_integer() {
    assert_eq!(lex("0o777"), vec![(SyntaxKind::IntLit, "0o777")]);
    assert_eq!(lex("0O010"), vec![(SyntaxKind::IntLit, "0O010")]);
}

#[test]
fn binary_integer() {
    assert_eq!(lex("0b1010"), vec![(SyntaxKind::IntLit, "0b1010")]);
    assert_eq!(lex("0B1111_0000"), vec![(SyntaxKind::IntLit, "0B1111_0000")]);
}

#[test]
fn float_with_fraction() {
    assert_eq!(lex("3.14"), vec![(SyntaxKind::FloatLit, "3.14")]);
    assert_eq!(lex("0.5"), vec![(SyntaxKind::FloatLit, "0.5")]);
}

#[test]
fn float_with_exponent() {
    assert_eq!(lex("1e10"), vec![(SyntaxKind::FloatLit, "1e10")]);
    assert_eq!(lex("2.5e+3"), vec![(SyntaxKind::FloatLit, "2.5e+3")]);
    assert_eq!(lex("9.0e-4"), vec![(SyntaxKind::FloatLit, "9.0e-4")]);
}

#[test]
fn integer_dot_method_does_not_consume_period() {
    assert_eq!(
        lex("42.foo"),
        vec![
            (SyntaxKind::IntLit, "42"),
            (SyntaxKind::Period, "."),
            (SyntaxKind::Ident, "foo"),
        ]
    );
}

#[test]
fn single_char_operators() {
    assert_eq!(
        lex("+ - * / % ~ ^")
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>(),
        vec![
            SyntaxKind::Plus,
            SyntaxKind::Minus,
            SyntaxKind::Mul,
            SyntaxKind::Div,
            SyntaxKind::Mod,
            SyntaxKind::BitwiseNot,
            SyntaxKind::BitwiseXOr,
        ]
    );
}

#[test]
fn multi_char_operators() {
    assert_eq!(
        lex("== != <= >= << >> && || ++ -- => ?.")
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>(),
        vec![
            SyntaxKind::Equal,
            SyntaxKind::NotEqual,
            SyntaxKind::LessOrEqual,
            SyntaxKind::GreaterOrEqual,
            SyntaxKind::ShiftLeft,
            SyntaxKind::ShiftRight,
            SyntaxKind::And,
            SyntaxKind::Or,
            SyntaxKind::Increment,
            SyntaxKind::Decrement,
            SyntaxKind::FatArrow,
            SyntaxKind::OptionalChain,
        ]
    );
}

#[test]
fn single_char_fallback_operators() {
    assert_eq!(
        lex("= < > & |")
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>(),
        vec![
            SyntaxKind::Assign,
            SyntaxKind::LessThan,
            SyntaxKind::GreaterThan,
            SyntaxKind::BitwiseAnd,
            SyntaxKind::BitwiseOr,
        ]
    );
}

#[test]
fn delimiters() {
    assert_eq!(
        lex("( ) [ ] { } , : ; @ .")
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>(),
        vec![
            SyntaxKind::LParen,
            SyntaxKind::RParen,
            SyntaxKind::LBracket,
            SyntaxKind::RBracket,
            SyntaxKind::LBrace,
            SyntaxKind::RBrace,
            SyntaxKind::Comma,
            SyntaxKind::Colon,
            SyntaxKind::SemiColon,
            SyntaxKind::At,
            SyntaxKind::Period,
        ]
    );
}

#[test]
fn line_comment() {
    assert_eq!(
        lex("// hello world"),
        vec![(SyntaxKind::Comment, "// hello world")]
    );
}

#[test]
fn comment_does_not_consume_next_line() {
    assert_eq!(
        lex("// comment\nlet"),
        vec![
            (SyntaxKind::Comment, "// comment"),
            (SyntaxKind::LineBreak, "\n"),
            (SyntaxKind::Let, "let"),
        ]
    );
}

#[test]
fn string_literal() {
    assert_eq!(
        lex("\"Hello World\""),
        vec![(SyntaxKind::StringLit, "\"Hello World\"")]
    );
}

#[test]
fn unclosed_element_emits_diagnostic() {
    assert_eq!(lex_diagnostics("<div"), vec!["unclosed element"]);
    assert_eq!(lex_diagnostics("<div id=\"x\""), vec!["unclosed element"]);
}

#[test]
fn illegal_character_emits_diagnostic() {
    assert_eq!(lex_diagnostics("£"), vec!["unexpected character '£'"]);
}

#[test]
fn question_mark_alone_emits_diagnostic() {
    assert_eq!(lex_diagnostics("?"), vec!["'?' must be followed by '.'"]);
}

#[test]
fn unclosed_string_emits_diagnostic() {
    // Token is still produced with whatever text was consumed.
    assert_eq!(lex("\"hello"), vec![(SyntaxKind::StringLit, "\"hello")]);
    assert_eq!(lex_diagnostics("\"hello"), vec!["unclosed string literal"]);
}

#[test]
fn string_escape_sequences() {
    // The CST stores raw source text; escape interpretation is a later concern.
    assert_eq!(
        lex("\"Hello \\\"World\\\"\""),
        vec![(SyntaxKind::StringLit, "\"Hello \\\"World\\\"\"")]
    );
    assert_eq!(
        lex("\"line1\\nline2\""),
        vec![(SyntaxKind::StringLit, "\"line1\\nline2\"")]
    );
    assert_eq!(
        lex("\"tab\\there\""),
        vec![(SyntaxKind::StringLit, "\"tab\\there\"")]
    );
    assert_eq!(
        lex("\"back\\\\slash\""),
        vec![(SyntaxKind::StringLit, "\"back\\\\slash\"")]
    );
}

#[test]
fn illegal_character() {
    assert_eq!(lex("£"), vec![(SyntaxKind::Error, "£")]);
}

#[test]
fn elements() {
    assert_eq!(
        lex("<div id=\"test\">Hello World</div><hr/>"),
        vec![
            (SyntaxKind::ElementOpen, "<div"),
            (SyntaxKind::ElementAttr, "id"),
            (SyntaxKind::Assign, "="),
            (SyntaxKind::StringLit, "\"test\""),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::ElementText, "Hello World"),
            (SyntaxKind::ElementClose, "</div>"),
            (SyntaxKind::ElementOpen, "<hr"),
            (SyntaxKind::ElementVoidEnd, "/>"),
        ]
    );
}

#[test]
fn element_content_interpolation() {
    assert_eq!(
        lex("<div>{name}</div>"),
        vec![
            (SyntaxKind::ElementOpen, "<div"),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::LBrace, "{"),
            (SyntaxKind::Ident, "name"),
            (SyntaxKind::RBrace, "}"),
            (SyntaxKind::ElementClose, "</div>"),
        ]
    );
}

#[test]
fn element_attr_expression() {
    assert_eq!(
        lex("<div id={name}></div>"),
        vec![
            (SyntaxKind::ElementOpen, "<div"),
            (SyntaxKind::ElementAttr, "id"),
            (SyntaxKind::Assign, "="),
            (SyntaxKind::LBrace, "{"),
            (SyntaxKind::Ident, "name"),
            (SyntaxKind::RBrace, "}"),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::ElementClose, "</div>"),
        ]
    );
}

#[test]
fn element_mixed_content() {
    assert_eq!(
        lex("<div>Hello {world}</div>"),
        vec![
            (SyntaxKind::ElementOpen, "<div"),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::ElementText, "Hello "),
            (SyntaxKind::LBrace, "{"),
            (SyntaxKind::Ident, "world"),
            (SyntaxKind::RBrace, "}"),
            (SyntaxKind::ElementClose, "</div>"),
        ]
    );
}

#[test]
fn element_nested() {
    assert_eq!(
        lex("<div><span>hi</span></div>"),
        vec![
            (SyntaxKind::ElementOpen, "<div"),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::ElementOpen, "<span"),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::ElementText, "hi"),
            (SyntaxKind::ElementClose, "</span>"),
            (SyntaxKind::ElementClose, "</div>"),
        ]
    );
}

#[test]
fn element_nested_braces_in_expr() {
    assert_eq!(
        lex("<div>{foo(bar)}</div>"),
        vec![
            (SyntaxKind::ElementOpen, "<div"),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::LBrace, "{"),
            (SyntaxKind::Ident, "foo"),
            (SyntaxKind::LParen, "("),
            (SyntaxKind::Ident, "bar"),
            (SyntaxKind::RParen, ")"),
            (SyntaxKind::RBrace, "}"),
            (SyntaxKind::ElementClose, "</div>"),
        ]
    );
}

#[test]
fn element_attr_hyphenated() {
    assert_eq!(
        lex("<div data-id=\"x\"></div>"),
        vec![
            (SyntaxKind::ElementOpen, "<div"),
            (SyntaxKind::ElementAttr, "data-id"),
            (SyntaxKind::Assign, "="),
            (SyntaxKind::StringLit, "\"x\""),
            (SyntaxKind::ElementOpenEnd, ">"),
            (SyntaxKind::ElementClose, "</div>"),
        ]
    );
}

#[test]
fn element_attr_boolean() {
    assert_eq!(
        lex("<input disabled>"),
        vec![
            (SyntaxKind::ElementOpen, "<input"),
            (SyntaxKind::ElementAttr, "disabled"),
            (SyntaxKind::ElementOpenEnd, ">"),
        ]
    );
}

#[test]
fn repeted_tag_closers() {
    assert_eq!(
        lex("</div></div></div>"),
        vec![
            (SyntaxKind::ElementClose, "</div>"),
            (SyntaxKind::ElementClose, "</div>"),
            (SyntaxKind::ElementClose, "</div>"),
        ]
    );
}

#[test]
fn build_cst_is_lossless() {
    let input = "let x = 42";
    let (node, diags) = build_syntax_tree(input);
    assert!(diags.is_empty());
    assert_eq!(node.kind(), SyntaxKind::Root);
    assert_eq!(node.text().to_string(), input);
}
