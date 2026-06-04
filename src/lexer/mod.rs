use rowan::{GreenNodeBuilder, Language};

use crate::diagnostic::Diagnostic;
use crate::language::{GlossLanguage, SyntaxKind, SyntaxNode};
use crate::location::Location;

#[derive(Clone, Copy)]
enum Mode {
    Default,
    Attribute,
    Element,
    Expr(usize),
}

struct Lexer<'src> {
    input: &'src str,
    pos: usize,
    mode: Vec<Mode>,
    line: usize,
    col: usize,
    diagnostics: Vec<Diagnostic>,
}

impl<'src> Lexer<'src> {
    fn new(input: &'src str) -> Self {
        Self {
            input,
            pos: 0,
            mode: vec![Mode::Default],
            line: 1,
            col: 1,
            diagnostics: Vec::new(),
        }
    }

    fn location(&self) -> Location {
        Location {
            line: self.line,
            col: self.col,
            offset: self.pos,
        }
    }

    fn peek(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    // nth char ahead from current position (0 = same as peek)
    fn peek_at(&self, n: usize) -> Option<char> {
        self.input[self.pos..].chars().nth(n)
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.input[self.pos..].chars().next()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn advance_while(&mut self, mut pred: impl FnMut(char) -> bool) {
        while let Some(c) = self.peek() {
            if pred(c) {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn next_token(&mut self) -> Option<(SyntaxKind, &'src str)> {
        // Emit inline whitespace as Whitespace trivia, except inside element content.
        if !matches!(self.mode.last(), Some(Mode::Element)) {
            let ws_start = self.pos;
            while let Some(c) = self.peek() {
                if c == ' ' || c == '\t' || c == '\r' {
                    self.advance();
                } else {
                    break;
                }
            }
            if self.pos > ws_start {
                return Some((SyntaxKind::Whitespace, &self.input[ws_start..self.pos]));
            }
        }

        let start = self.pos;
        let loc = self.location();

        let ch = match self.advance() {
            Some(ch) => ch,
            None => {
                match self.mode.last() {
                    Some(Mode::Element) | Some(Mode::Attribute) => {
                        self.diagnostics.push(Diagnostic {
                            message: "unclosed element".into(),
                            start: loc,
                            end: self.location(),
                        });
                    }
                    _ => {}
                }
                return None;
            }
        };

        // Element content mode: only text, nested tags, and expression interpolations.
        if let Some(Mode::Element) = self.mode.last() {
            return Some(match ch {
                '{' => {
                    self.mode.push(Mode::Expr(1));
                    (SyntaxKind::LBrace, &self.input[start..self.pos])
                }
                '<' => match self.peek() {
                    Some('/') => {
                        self.advance(); // '/'
                        loop {
                            match self.peek() {
                                Some(c) if c.is_ascii_alphabetic() => {
                                    self.advance();
                                }
                                Some('>') => {
                                    self.advance();
                                    break;
                                }
                                Some(c) => {
                                    let err_loc = self.location();
                                    self.diagnostics.push(Diagnostic {
                                        message: format!(
                                            "unexpected character '{c}' in tag name"
                                        ),
                                        start: loc,
                                        end: err_loc,
                                    });
                                    return Some((
                                        SyntaxKind::Error,
                                        &self.input[start..self.pos],
                                    ));
                                }
                                None => break,
                            }
                        }
                        self.mode.pop();
                        (SyntaxKind::ElementClose, &self.input[start..self.pos])
                    }
                    Some(c) if c.is_ascii_alphabetic() => {
                        self.advance(); // first letter
                        self.advance_while(|c| c.is_ascii_alphabetic());
                        self.mode.push(Mode::Attribute);
                        (SyntaxKind::ElementOpen, &self.input[start..self.pos])
                    }
                    _ => {
                        let err_loc = self.location();
                        self.diagnostics.push(Diagnostic {
                            message: "expected tag name or '/' after '<'".into(),
                            start: loc,
                            end: err_loc,
                        });
                        (SyntaxKind::Error, &self.input[start..self.pos])
                    }
                },
                _ => {
                    self.advance_while(|c| c != '{' && c != '<');
                    let text = &self.input[start..self.pos];
                    // Whitespace-only content between tags becomes Whitespace trivia.
                    let kind = if text.trim().is_empty() {
                        SyntaxKind::Whitespace
                    } else {
                        SyntaxKind::ElementText
                    };
                    (kind, text)
                }
            });
        }

        // Attribute mode: handle attribute-specific chars; others fall through to the main match.
        if let Some(Mode::Attribute) = self.mode.last() {
            match ch {
                '>' => {
                    self.mode.pop();
                    self.mode.push(Mode::Element);
                    return Some((SyntaxKind::ElementOpenEnd, &self.input[start..self.pos]));
                }
                '/' => match self.peek() {
                    Some('>') => {
                        self.advance();
                        self.mode.pop();
                        return Some((SyntaxKind::ElementVoidEnd, &self.input[start..self.pos]));
                    }
                    _ => {
                        let err_loc = self.location();
                        self.diagnostics.push(Diagnostic {
                            message: "expected '>' after '/'".into(),
                            start: loc,
                            end: err_loc,
                        });
                        return Some((SyntaxKind::Error, &self.input[start..self.pos]));
                    }
                },
                c if c.is_ascii_alphabetic() => {
                    self.advance_while(|c| c.is_ascii_alphabetic() || c == '-');
                    return Some((SyntaxKind::ElementAttr, &self.input[start..self.pos]));
                }
                '=' => return Some((SyntaxKind::Assign, &self.input[start..self.pos])),
                '{' => {
                    self.mode.push(Mode::Expr(1));
                    return Some((SyntaxKind::LBrace, &self.input[start..self.pos]));
                }
                _ => {} // fall through to main match (handles '"', '\n', etc.)
            }
        }

        // Default / Expr / Attribute fallthrough matching.
        let kind = match ch {
            '\n' => SyntaxKind::LineBreak,

            '(' => SyntaxKind::LParen,
            ')' => SyntaxKind::RParen,
            '[' => SyntaxKind::LBracket,
            ']' => SyntaxKind::RBracket,
            '{' => {
                if let Some(Mode::Expr(d)) = self.mode.last_mut() {
                    *d += 1;
                }
                SyntaxKind::LBrace
            }
            '}' => {
                match self.mode.last_mut() {
                    Some(Mode::Expr(d)) if *d > 1 => {
                        *d -= 1;
                    }
                    Some(Mode::Expr(_)) => {
                        self.mode.pop();
                    }
                    _ => {}
                }
                SyntaxKind::RBrace
            }
            ',' => SyntaxKind::Comma,
            ':' => SyntaxKind::Colon,
            ';' => SyntaxKind::SemiColon,
            '@' => SyntaxKind::At,
            '.' => SyntaxKind::Period,
            '\'' => SyntaxKind::Tick,
            '`' => SyntaxKind::Backtick,
            '~' => SyntaxKind::BitwiseNot,
            '%' => SyntaxKind::Mod,
            '*' => SyntaxKind::Mul,
            '^' => SyntaxKind::BitwiseXOr,

            '=' => match self.peek() {
                Some('=') => {
                    self.advance();
                    SyntaxKind::Equal
                }
                Some('>') => {
                    self.advance();
                    SyntaxKind::FatArrow
                }
                _ => SyntaxKind::Assign,
            },
            '+' => match self.peek() {
                Some('+') => {
                    self.advance();
                    SyntaxKind::Increment
                }
                _ => SyntaxKind::Plus,
            },
            '-' => match self.peek() {
                Some('-') => {
                    self.advance();
                    SyntaxKind::Decrement
                }
                _ => SyntaxKind::Minus,
            },
            '!' => match self.peek() {
                Some('=') => {
                    self.advance();
                    SyntaxKind::NotEqual
                }
                _ => SyntaxKind::Bang,
            },
            '<' => match self.peek() {
                Some('<') => {
                    self.advance();
                    SyntaxKind::ShiftLeft
                }
                Some('=') => {
                    self.advance();
                    SyntaxKind::LessOrEqual
                }
                Some('/') => {
                    self.advance(); // '/'
                    let tag_start = self.pos;
                    loop {
                        match self.peek() {
                            Some(c) if c.is_ascii_alphabetic() => {
                                self.advance();
                            }
                            Some('>') => {
                                self.advance();
                                break;
                            }
                            Some(c) => {
                                let err_loc = self.location();
                                self.diagnostics.push(Diagnostic {
                                    message: format!(
                                        "unexpected character '{c}' in tag name"
                                    ),
                                    start: loc,
                                    end: err_loc,
                                });
                                return Some((SyntaxKind::Error, &self.input[start..self.pos]));
                            }
                            None => break,
                        }
                    }
                    if self.pos == tag_start + 0 && self.input[tag_start..self.pos].is_empty() {
                        let err_loc = self.location();
                        self.diagnostics.push(Diagnostic {
                            message: "expected tag name after '</'".into(),
                            start: loc,
                            end: err_loc,
                        });
                        return Some((SyntaxKind::Error, &self.input[start..self.pos]));
                    }
                    SyntaxKind::ElementClose
                }
                Some(c) if c.is_ascii_alphabetic() => {
                    self.advance(); // first letter
                    self.advance_while(|c| c.is_ascii_alphabetic());
                    self.mode.push(Mode::Attribute);
                    SyntaxKind::ElementOpen
                }
                _ => SyntaxKind::LessThan,
            },
            '>' => match self.peek() {
                Some('>') => {
                    self.advance();
                    SyntaxKind::ShiftRight
                }
                Some('=') => {
                    self.advance();
                    SyntaxKind::GreaterOrEqual
                }
                _ => SyntaxKind::GreaterThan,
            },
            '&' => match self.peek() {
                Some('&') => {
                    self.advance();
                    SyntaxKind::And
                }
                _ => SyntaxKind::BitwiseAnd,
            },
            '|' => match self.peek() {
                Some('|') => {
                    self.advance();
                    SyntaxKind::Or
                }
                _ => SyntaxKind::BitwiseOr,
            },
            '?' => match self.peek() {
                Some('.') => {
                    self.advance();
                    SyntaxKind::OptionalChain
                }
                _ => {
                    let err_loc = self.location();
                    self.diagnostics.push(Diagnostic {
                        message: "'?' must be followed by '.'".into(),
                        start: loc,
                        end: err_loc,
                    });
                    SyntaxKind::Error
                }
            },
            '/' => match self.peek() {
                Some('/') => {
                    self.advance_while(|c| c != '\n');
                    SyntaxKind::Comment
                }
                _ => SyntaxKind::Div,
            },
            'a'..='z' | 'A'..='Z' | '_' => {
                self.advance_while(|c| c.is_alphanumeric() || c == '_');
                match &self.input[start..self.pos] {
                    "string" => SyntaxKind::TypeString,
                    "int" => SyntaxKind::TypeInt,
                    "float" => SyntaxKind::TypeFloat,
                    "bool" => SyntaxKind::TypeBool,
                    "void" => SyntaxKind::TypeVoid,
                    "let" => SyntaxKind::Let,
                    "func" => SyntaxKind::Func,
                    "import" => SyntaxKind::Import,
                    "enum" => SyntaxKind::Enum,
                    "struct" => SyntaxKind::Struct,
                    "union" => SyntaxKind::Union,
                    "if" => SyntaxKind::If,
                    "else" => SyntaxKind::Else,
                    "switch" => SyntaxKind::Switch,
                    "case" => SyntaxKind::Case,
                    "default" => SyntaxKind::Default,
                    "for" => SyntaxKind::For,
                    "in" => SyntaxKind::In,
                    "loop" => SyntaxKind::Loop,
                    "while" => SyntaxKind::While,
                    "match" => SyntaxKind::Match,
                    "continue" => SyntaxKind::Continue,
                    "break" => SyntaxKind::Break,
                    "return" => SyntaxKind::Return,
                    "pub" => SyntaxKind::Pub,
                    "type" => SyntaxKind::Type,
                    "use" => SyntaxKind::Use,
                    "nil" => SyntaxKind::Nil,
                    _ => SyntaxKind::Ident,
                }
            }
            '0'..='9' => self.lex_number(start),
            '"' => self.lex_string(start, loc),
            _ => {
                let err_loc = self.location();
                self.diagnostics.push(Diagnostic {
                    message: format!("unexpected character '{ch}'"),
                    start: loc,
                    end: err_loc,
                });
                SyntaxKind::Error
            }
        };

        Some((kind, &self.input[start..self.pos]))
    }

    fn lex_number(&mut self, start: usize) -> SyntaxKind {
        let first = self.input[start..].chars().next().unwrap();

        if first == '0' {
            match self.peek() {
                Some('x') | Some('X') => {
                    self.advance();
                    self.advance_while(|c| c.is_ascii_hexdigit() || c == '_');
                    return SyntaxKind::IntLit;
                }
                Some('o') | Some('O') => {
                    self.advance();
                    self.advance_while(|c| ('0'..='7').contains(&c) || c == '_');
                    return SyntaxKind::IntLit;
                }
                Some('b') | Some('B') => {
                    self.advance();
                    self.advance_while(|c| c == '0' || c == '1' || c == '_');
                    return SyntaxKind::IntLit;
                }
                _ => {}
            }
        }

        self.advance_while(|c| c.is_ascii_digit() || c == '_');

        if self.peek() == Some('.') {
            match self.peek_at(1) {
                Some(c) if c.is_ascii_digit() => {
                    self.advance(); // '.'
                    self.advance_while(|c| c.is_ascii_digit() || c == '_');
                    self.advance_exponent();
                    return SyntaxKind::FloatLit;
                }
                Some('e') | Some('E') => {
                    self.advance(); // '.'
                    self.advance_exponent();
                    return SyntaxKind::FloatLit;
                }
                _ => return SyntaxKind::IntLit,
            }
        }

        if matches!(self.peek(), Some('e') | Some('E')) {
            self.advance_exponent();
            return SyntaxKind::FloatLit;
        }

        SyntaxKind::IntLit
    }

    fn advance_exponent(&mut self) {
        if !matches!(self.peek(), Some('e') | Some('E')) {
            return;
        }
        self.advance();
        if matches!(self.peek(), Some('+') | Some('-')) {
            self.advance();
        }
        self.advance_while(|c: char| c.is_ascii_digit());
    }

    fn lex_string(&mut self, _start: usize, loc: Location) -> SyntaxKind {
        loop {
            match self.advance() {
                Some('"') => break,
                None => {
                    self.diagnostics.push(Diagnostic {
                        message: "unclosed string literal".into(),
                        start: loc,
                        end: self.location(),
                    });
                    break;
                }
                Some('\\') => {
                    if self.advance().is_none() {
                        self.diagnostics.push(Diagnostic {
                            message: "unclosed string literal".into(),
                            start: loc,
                            end: self.location(),
                        });
                        break;
                    }
                }
                Some(_) => {}
            }
        }
        SyntaxKind::StringLit
    }

    fn run(mut self) -> (Vec<(SyntaxKind, &'src str)>, Vec<Diagnostic>) {
        let mut tokens = Vec::new();
        while let Some(tok) = self.next_token() {
            tokens.push(tok);
        }
        (tokens, self.diagnostics)
    }
}

/// Tokenize `input` into a flat list of `(SyntaxKind, text_slice)` pairs.
///
/// All characters are represented — whitespace is emitted as [`SyntaxKind::Whitespace`]
/// trivia so the token stream is lossless. Diagnostics are collected alongside.
pub fn tokenize(input: &str) -> (Vec<(SyntaxKind, &str)>, Vec<Diagnostic>) {
    Lexer::new(input).run()
}

/// Build a lossless rowan CST from `input`.
///
/// The returned [`SyntaxNode`] has kind [`SyntaxKind::Root`] and contains all
/// tokens as direct children. A structured tree is produced by the parse stage.
pub fn build_syntax_tree(input: &str) -> (SyntaxNode, Vec<Diagnostic>) {
    let (tokens, diagnostics) = tokenize(input);
    let mut builder = GreenNodeBuilder::new();
    builder.start_node(GlossLanguage::kind_to_raw(SyntaxKind::Root));
    for (kind, text) in &tokens {
        builder.token(GlossLanguage::kind_to_raw(*kind), text);
    }
    builder.finish_node();
    let green = builder.finish();
    (SyntaxNode::new_root(green), diagnostics)
}

#[cfg(test)]
mod tests;
