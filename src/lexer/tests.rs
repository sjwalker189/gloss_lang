use super::*;
use crate::token::Token;

fn lex(input: &str) -> Vec<Token> {
    Lexer::new(input).map(|lt| lt.token).collect()
}

fn lex_diagnostics(input: &str) -> Vec<String> {
    let mut lexer = Lexer::new(input);
    let _: Vec<_> = lexer.by_ref().collect();
    lexer
        .diagnostics()
        .iter()
        .map(|d| d.message.clone())
        .collect()
}

#[test]
fn keywords() {
    assert_eq!(
        lex(
            "let func import enum struct union if else switch case default for in loop while match continue break return pub type use nil"
        ),
        vec![
            Token::Let,
            Token::Func,
            Token::Import,
            Token::Enum,
            Token::Struct,
            Token::Union,
            Token::If,
            Token::Else,
            Token::Switch,
            Token::Case,
            Token::Default,
            Token::For,
            Token::In,
            Token::Loop,
            Token::While,
            Token::Match,
            Token::Continue,
            Token::Break,
            Token::Return,
            Token::Pub,
            Token::Type,
            Token::Use,
            Token::Nil,
        ]
    );
}

#[test]
fn type_keywords() {
    assert_eq!(
        lex("string int float bool void"),
        vec![
            Token::TypeString,
            Token::TypeInt,
            Token::TypeFloat,
            Token::TypeBool,
            Token::TypeVoid
        ]
    );
}

#[test]
fn identifier_not_keyword() {
    assert_eq!(
        lex("fooBar _x hello"),
        vec![
            Token::Ident("fooBar".into()),
            Token::Ident("_x".into()),
            Token::Ident("hello".into()),
        ]
    );
}

#[test]
fn decimal_integer() {
    assert_eq!(lex("0"), vec![Token::IntLit("0".into())]);
    assert_eq!(lex("42"), vec![Token::IntLit("42".into())]);
    assert_eq!(lex("1_000_000"), vec![Token::IntLit("1_000_000".into())]);
}

#[test]
fn hex_integer() {
    assert_eq!(lex("0xFF"), vec![Token::IntLit("0xFF".into())]);
    assert_eq!(
        lex("0XDead_Beef"),
        vec![Token::IntLit("0xDead_Beef".into())]
    );
}

#[test]
fn octal_integer() {
    assert_eq!(lex("0o777"), vec![Token::IntLit("0o777".into())]);
    assert_eq!(lex("0O010"), vec![Token::IntLit("0o010".into())]);
}

#[test]
fn binary_integer() {
    assert_eq!(lex("0b1010"), vec![Token::IntLit("0b1010".into())]);
    assert_eq!(
        lex("0B1111_0000"),
        vec![Token::IntLit("0b1111_0000".into())]
    );
}

#[test]
fn float_with_fraction() {
    assert_eq!(lex("3.14"), vec![Token::FloatLit("3.14".into())]);
    assert_eq!(lex("0.5"), vec![Token::FloatLit("0.5".into())]);
}

#[test]
fn float_with_exponent() {
    assert_eq!(lex("1e10"), vec![Token::FloatLit("1e10".into())]);
    assert_eq!(lex("2.5e+3"), vec![Token::FloatLit("2.5e+3".into())]);
    assert_eq!(lex("9.0e-4"), vec![Token::FloatLit("9.0e-4".into())]);
}

#[test]
fn integer_dot_method_does_not_consume_period() {
    assert_eq!(
        lex("42.foo"),
        vec![
            Token::IntLit("42".into()),
            Token::Period,
            Token::Ident("foo".into()),
        ]
    );
}

#[test]
fn single_char_operators() {
    assert_eq!(
        lex("+ - * / % ~ ^"),
        vec![
            Token::Plus,
            Token::Minus,
            Token::Mul,
            Token::Div,
            Token::Mod,
            Token::BitwiseNot,
            Token::BitwiseXOr,
        ]
    );
}

#[test]
fn multi_char_operators() {
    assert_eq!(
        lex("== != <= >= << >> && || ++ -- => ?."),
        vec![
            Token::Equal,
            Token::NotEqual,
            Token::LessOrEqual,
            Token::GreaterOrEqual,
            Token::ShiftLeft,
            Token::ShiftRight,
            Token::And,
            Token::Or,
            Token::Increment,
            Token::Decrement,
            Token::FatArrow,
            Token::OptionalChain,
        ]
    );
}

#[test]
fn single_char_fallback_operators() {
    assert_eq!(
        lex("= < > & |"),
        vec![
            Token::Assign,
            Token::LessThan,
            Token::GreaterThan,
            Token::BitwiseAnd,
            Token::BitwiseOr,
        ]
    );
}

#[test]
fn delimiters() {
    assert_eq!(
        lex("( ) [ ] { } , : ; @ ."),
        vec![
            Token::LParen,
            Token::RParen,
            Token::LBracket,
            Token::RBracket,
            Token::LBrace,
            Token::RBrace,
            Token::Comma,
            Token::Colon,
            Token::SemiColon,
            Token::At,
            Token::Period,
        ]
    );
}

#[test]
fn line_comment() {
    assert_eq!(
        lex("// hello world"),
        vec![Token::Comment("// hello world".into())]
    );
}

#[test]
fn comment_does_not_consume_next_line() {
    assert_eq!(
        lex("// comment\nlet"),
        vec![
            Token::Comment("// comment".into()),
            Token::LineBreak,
            Token::Let,
        ]
    );
}

#[test]
fn string_literal() {
    assert_eq!(
        lex("\"Hello World\""),
        vec![Token::StringLit("Hello World".into())]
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
    assert_eq!(lex("\"hello"), vec![Token::StringLit("hello".into())]);
    assert_eq!(lex_diagnostics("\"hello"), vec!["unclosed string literal"]);
}

#[test]
fn string_escape_sequences() {
    assert_eq!(
        lex("\"Hello \\\"World\\\"\""),
        vec![Token::StringLit("Hello \"World\"".into())]
    );
    assert_eq!(
        lex("\"line1\\nline2\""),
        vec![Token::StringLit("line1\nline2".into())]
    );
    assert_eq!(
        lex("\"tab\\there\""),
        vec![Token::StringLit("tab\there".into())]
    );
    assert_eq!(
        lex("\"back\\\\slash\""),
        vec![Token::StringLit("back\\slash".into())]
    );
}

#[test]
fn illegal_character() {
    assert_eq!(lex("£"), vec![Token::Illegal("£".into())]);
}

#[test]
fn elements() {
    assert_eq!(
        lex("<div id=\"test\">Hello World</div><hr/>"),
        vec![
            Token::ElementOpen(String::from("div")),
            Token::ElementAttr(String::from("id")),
            Token::Assign,
            Token::StringLit(String::from("test")),
            Token::ElementOpenEnd,
            Token::ElementText(String::from("Hello World")),
            Token::ElementClose(String::from("div")),
            Token::ElementOpen(String::from("hr")),
            Token::ElementVoidEnd,
        ]
    );
}

#[test]
fn element_content_interpolation() {
    assert_eq!(
        lex("<div>{name}</div>"),
        vec![
            Token::ElementOpen("div".into()),
            Token::ElementOpenEnd,
            Token::LBrace,
            Token::Ident("name".into()),
            Token::RBrace,
            Token::ElementClose("div".into()),
        ]
    );
}

#[test]
fn element_attr_expression() {
    assert_eq!(
        lex("<div id={name}></div>"),
        vec![
            Token::ElementOpen("div".into()),
            Token::ElementAttr("id".into()),
            Token::Assign,
            Token::LBrace,
            Token::Ident("name".into()),
            Token::RBrace,
            Token::ElementOpenEnd,
            Token::ElementClose("div".into()),
        ]
    );
}

#[test]
fn element_mixed_content() {
    assert_eq!(
        lex("<div>Hello {world}</div>"),
        vec![
            Token::ElementOpen("div".into()),
            Token::ElementOpenEnd,
            Token::ElementText("Hello ".into()),
            Token::LBrace,
            Token::Ident("world".into()),
            Token::RBrace,
            Token::ElementClose("div".into()),
        ]
    );
}

#[test]
fn element_nested() {
    assert_eq!(
        lex("<div><span>hi</span></div>"),
        vec![
            Token::ElementOpen("div".into()),
            Token::ElementOpenEnd,
            Token::ElementOpen("span".into()),
            Token::ElementOpenEnd,
            Token::ElementText("hi".into()),
            Token::ElementClose("span".into()),
            Token::ElementClose("div".into()),
        ]
    );
}

#[test]
fn element_nested_braces_in_expr() {
    assert_eq!(
        lex("<div>{foo(bar)}</div>"),
        vec![
            Token::ElementOpen("div".into()),
            Token::ElementOpenEnd,
            Token::LBrace,
            Token::Ident("foo".into()),
            Token::LParen,
            Token::Ident("bar".into()),
            Token::RParen,
            Token::RBrace,
            Token::ElementClose("div".into()),
        ]
    );
}

#[test]
fn element_attr_hyphenated() {
    assert_eq!(
        lex("<div data-id=\"x\"></div>"),
        vec![
            Token::ElementOpen("div".into()),
            Token::ElementAttr("data-id".into()),
            Token::Assign,
            Token::StringLit("x".into()),
            Token::ElementOpenEnd,
            Token::ElementClose("div".into()),
        ]
    );
}

#[test]
fn element_attr_boolean() {
    assert_eq!(
        lex("<input disabled>"),
        vec![
            Token::ElementOpen("input".into()),
            Token::ElementAttr("disabled".into()),
            Token::ElementOpenEnd,
        ]
    );
}

#[test]
fn repeted_tag_closers() {
    assert_eq!(
        lex("</div></div></div>"),
        vec![
            Token::ElementClose("div".into()),
            Token::ElementClose("div".into()),
            Token::ElementClose("div".into()),
        ]
    );
}
