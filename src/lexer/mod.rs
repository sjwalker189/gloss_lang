use std::collections::VecDeque;
use std::iter::Peekable;
use std::str::Chars;

use crate::diagnostic::Diagnostic;
use crate::location::Location;
use crate::token::Token;

enum Mode {
    Default,
    Attribute,
    Element,
    Expr(usize),
}

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
    mode: Vec<Mode>,

    // Read position
    line: usize,
    col: usize,
    offset: usize,

    token_buffer: VecDeque<LocatedToken>,
    diagnostics: Vec<Diagnostic>,
}

#[derive(Clone)]
pub struct LocatedToken {
    pub token: Token,
    pub start: Location,
    pub end: Location,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().peekable(),
            mode: vec![Mode::Default],
            line: 1,
            col: 1,
            offset: 0,
            token_buffer: VecDeque::new(),
            diagnostics: Vec::new(),
        }
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    fn next_char(&mut self) -> Option<char> {
        let ch = self.input.next()?;

        self.offset += ch.len_utf8();

        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }

        Some(ch)
    }

    fn peek_char(&mut self) -> Option<&char> {
        self.input.peek()
    }

    fn skip_inline_whitespace(&mut self) {
        while let Some(&c) = self.peek_char() {
            if c == ' ' || c == '\t' || c == '\r' {
                self.next_char();
            } else {
                break;
            }
        }
    }

    fn read_while<Func>(&mut self, first_char: char, mut should_consume: Func) -> String
    where
        Func: FnMut(char) -> bool,
    {
        let mut text = first_char.to_string();

        while let Some(&c) = self.peek_char() {
            if should_consume(c) {
                text.push(self.next_char().unwrap());
            } else {
                break;
            }
        }

        text
    }

    fn read_comment(&mut self, first_char: char) -> Token {
        let text = self.read_while(first_char, |c| c != '\n');

        Token::Comment(text)
    }

    fn read_identifier(&mut self, first_char: char) -> Token {
        let text = self.read_while(first_char, |c| c.is_alphanumeric() || c == '_');

        match text.as_str() {
            // Types
            "string" => Token::TypeString,
            "int" => Token::TypeInt,
            "float" => Token::TypeFloat,
            "bool" => Token::TypeBool,
            "void" => Token::TypeVoid,
            // Keywords
            "let" => Token::Let,
            "func" => Token::Func,
            "import" => Token::Import,
            "enum" => Token::Enum,
            "struct" => Token::Struct,
            "union" => Token::Union,
            "if" => Token::If,
            "else" => Token::Else,
            "switch" => Token::Switch,
            "case" => Token::Case,
            "default" => Token::Default,
            "for" => Token::For,
            "in" => Token::In,
            "loop" => Token::Loop,
            "while" => Token::While,
            "match" => Token::Match,
            "continue" => Token::Continue,
            "break" => Token::Break,
            "return" => Token::Return,
            "pub" => Token::Pub,
            "type" => Token::Type,
            "use" => Token::Use,
            "nil" => Token::Nil,

            _ => Token::Ident(text),
        }
    }

    fn read_string(&mut self, start: Location) -> Token {
        let mut text = String::new();

        loop {
            match self.next_char() {
                Some('"') => break,
                None => {
                    self.diagnostics.push(Diagnostic {
                        message: "unclosed string literal".into(),
                        start,
                        end: self.location(),
                    });
                    break;
                }
                Some('\\') => match self.next_char() {
                    Some('"') => text.push('"'),
                    Some('\\') => text.push('\\'),
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some('r') => text.push('\r'),
                    Some(c) => {
                        text.push('\\');
                        text.push(c);
                    }
                    None => {
                        self.diagnostics.push(Diagnostic {
                            message: "unclosed string literal".into(),
                            start,
                            end: self.location(),
                        });
                        break;
                    }
                },
                Some(c) => text.push(c),
            }
        }

        Token::StringLit(text)
    }

    fn read_digits(&mut self, mut predicate: impl FnMut(char) -> bool) -> String {
        let mut digits = String::new();

        while let Some(&c) = self.peek_char() {
            if predicate(c) {
                digits.push(self.next_char().unwrap());
            } else {
                break;
            }
        }

        digits
    }

    fn read_exponent(&mut self, prefix: String) -> String {
        match self.peek_char() {
            Some('e') | Some('E') => {}
            _ => return prefix,
        }
        self.next_char();
        let sign = match self.peek_char() {
            Some('+') | Some('-') => self.next_char().unwrap().to_string(),
            _ => String::new(),
        };
        let exp = self.read_digits(|c| c.is_ascii_digit());
        format!("{prefix}e{sign}{exp}")
    }

    fn read_number(&mut self, first_char: char) -> Token {
        if first_char == '0' {
            match self.peek_char() {
                Some('x') | Some('X') => {
                    self.next_char();
                    let digits = self.read_digits(|c| c.is_ascii_hexdigit() || c == '_');
                    return Token::IntLit(format!("0x{digits}"));
                }
                Some('o') | Some('O') => {
                    self.next_char();
                    let digits = self.read_digits(|c| ('0'..='7').contains(&c) || c == '_');
                    return Token::IntLit(format!("0o{digits}"));
                }
                Some('b') | Some('B') => {
                    self.next_char();
                    let digits = self.read_digits(|c| c == '0' || c == '1' || c == '_');
                    return Token::IntLit(format!("0b{digits}"));
                }
                _ => {}
            }
        }

        let int_part = self.read_while(first_char, |c| c.is_ascii_digit() || c == '_');

        // Tentatively consume '.' to detect floats vs method calls (e.g. 42.method)
        if self.peek_char() == Some(&'.') {
            self.next_char();
            match self.peek_char() {
                Some(c) if c.is_ascii_digit() => {
                    let frac = self.read_digits(|c| c.is_ascii_digit() || c == '_');
                    return Token::FloatLit(self.read_exponent(format!("{int_part}.{frac}")));
                }
                Some('e') | Some('E') => {
                    return Token::FloatLit(self.read_exponent(format!("{int_part}.")));
                }
                _ => {
                    // Was not a float; buffer the period for the next call
                    let period_start = Location {
                        line: self.line,
                        col: self.col - 1,
                        offset: self.offset - 1,
                    };
                    self.token_buffer
                        .push_back(self.make_token(Token::Period, period_start));
                    return Token::IntLit(int_part);
                }
            }
        }

        match self.peek_char() {
            Some('e') | Some('E') => Token::FloatLit(self.read_exponent(int_part)),
            _ => Token::IntLit(int_part),
        }
    }

    pub fn location(&self) -> Location {
        Location {
            line: self.line,
            col: self.col,
            offset: self.offset,
        }
    }

    fn make_token(&self, token: Token, start: Location) -> LocatedToken {
        LocatedToken {
            token,
            start,
            end: self.location(),
        }
    }

    fn illegal(
        &mut self,
        raw: impl Into<String>,
        message: impl Into<String>,
        start: Location,
    ) -> LocatedToken {
        self.diagnostics.push(Diagnostic {
            message: message.into(),
            start: start.clone(),
            end: self.location(),
        });
        self.make_token(Token::Illegal(raw.into()), start)
    }

    pub fn next_token(&mut self) -> LocatedToken {
        if let Some(lt) = self.token_buffer.pop_front() {
            return lt;
        }

        match self.mode.last() {
            Some(Mode::Element) => {}
            _ => self.skip_inline_whitespace(),
        }

        let start = self.location();

        let ch = match self.next_char() {
            Some(ch) => ch,
            None => {
                match self.mode.last() {
                    Some(Mode::Element) | Some(Mode::Attribute) => {
                        self.diagnostics.push(Diagnostic {
                            message: "unclosed element".into(),
                            start: start.clone(),
                            end: self.location(),
                        });
                    }
                    _ => {}
                }
                return self.make_token(Token::Eof, start);
            }
        };

        match self.mode.last() {
            Some(Mode::Element) => {
                return match ch {
                    '{' => {
                        self.mode.push(Mode::Expr(1));
                        self.make_token(Token::LBrace, start)
                    }
                    '<' => match self.peek_char() {
                        Some('/') => {
                            self.next_char(); // consume '/'
                            let mut ident = String::new();
                            while let Some(&c) = self.peek_char() {
                                if c.is_ascii_alphabetic() {
                                    ident.push(self.next_char().unwrap());
                                } else if c == '>' {
                                    self.next_char();
                                    break;
                                } else {
                                    return self.illegal(
                                        c,
                                        format!("unexpected character '{c}' in tag name"),
                                        start,
                                    );
                                }
                            }
                            self.mode.pop();
                            self.make_token(Token::ElementClose(ident), start)
                        }
                        Some(c) if c.is_ascii_alphabetic() => {
                            let first = self.next_char().unwrap();
                            let ident = self.read_while(first, |c| c.is_ascii_alphabetic());
                            self.mode.push(Mode::Attribute);
                            self.make_token(Token::ElementOpen(ident), start)
                        }
                        _ => self.illegal(ch, "expected tag name or '/' after '<'", start),
                    },
                    _ => {
                        let mut text = ch.to_string();
                        while let Some(&c) = self.peek_char() {
                            if c == '{' || c == '<' {
                                break;
                            }
                            text.push(self.next_char().unwrap());
                        }
                        if text.trim().is_empty() {
                            return self.next_token();
                        }
                        self.make_token(Token::ElementText(text), start)
                    }
                };
            }
            Some(Mode::Attribute) => match ch {
                '>' => {
                    self.mode.pop();
                    self.mode.push(Mode::Element);
                    return self.make_token(Token::ElementOpenEnd, start);
                }
                '/' => match self.peek_char() {
                    Some(&'>') => {
                        self.next_char(); // consume '>'
                        self.mode.pop(); // pop Attribute; self-closing has no children
                        return self.make_token(Token::ElementVoidEnd, start);
                    }
                    _ => return self.illegal(ch, "expected '>' after '/'", start),
                },
                c if c.is_ascii_alphabetic() => {
                    let attr = self.read_while(ch, |c| c.is_ascii_alphabetic() || c == '-');
                    return self.make_token(Token::ElementAttr(attr), start);
                }
                '=' => return self.make_token(Token::Assign, start),
                '{' => {
                    self.mode.push(Mode::Expr(1));
                    return self.make_token(Token::LBrace, start);
                }
                _ => {} // fall through to default lexing
            },
            _ => {} // Default / Expr — fall through
        }

        let token = match ch {
            '\n' => Token::LineBreak,

            // Simple delimiters
            '(' => Token::LParen,
            ')' => Token::RParen,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            '{' => {
                if let Some(Mode::Expr(d)) = self.mode.last_mut() {
                    *d += 1;
                }
                Token::LBrace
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
                Token::RBrace
            }
            ',' => Token::Comma,
            ':' => Token::Colon,
            ';' => Token::SemiColon,
            '@' => Token::At,
            '.' => Token::Period,
            '\'' => Token::Tick,
            '`' => Token::Backtick,

            // Simple operators
            '~' => Token::BitwiseNot,
            '%' => Token::Mod,
            '*' => Token::Mul,
            '^' => Token::BitwiseXOr,

            // Multi-char operators
            '=' => match self.peek_char() {
                Some('=') => {
                    self.next_char();
                    Token::Equal
                }
                Some('>') => {
                    self.next_char();
                    Token::FatArrow
                }
                _ => Token::Assign,
            },
            '+' => match self.peek_char() {
                Some('+') => {
                    self.next_char();
                    Token::Increment
                }
                _ => Token::Plus,
            },
            '-' => match self.peek_char() {
                Some('-') => {
                    self.next_char();
                    Token::Decrement
                }
                _ => Token::Minus,
            },
            '!' => match self.peek_char() {
                Some('=') => {
                    self.next_char();
                    Token::NotEqual
                }
                _ => Token::Bang,
            },
            '<' => match self.peek_char() {
                Some('<') => {
                    self.next_char();
                    Token::ShiftLeft
                }
                Some('=') => {
                    self.next_char();
                    Token::LessOrEqual
                }

                // Element close tag (reached only from Default mode)
                Some('/') => {
                    self.next_char();
                    let mut ident = String::new();
                    while let Some(&ch) = self.peek_char() {
                        if ch.is_ascii_alphabetic() {
                            ident.push(self.next_char().unwrap());
                        } else if ch == '>' {
                            self.next_char();
                            break;
                        } else {
                            return self.illegal(
                                ch,
                                format!("unexpected character '{ch}' in tag name"),
                                start,
                            );
                        }
                    }
                    if ident.is_empty() {
                        return self.illegal("</", "expected tag name after '</>'", start);
                    }
                    Token::ElementClose(ident)
                }

                // Element open tag
                Some(c) if c.is_ascii_alphabetic() => {
                    let ch = self.next_char().unwrap();
                    let ident = self.read_while(ch, |c| c.is_ascii_alphabetic());
                    self.mode.push(Mode::Attribute);
                    return self.make_token(Token::ElementOpen(ident), start);
                }

                _ => Token::LessThan,
            },
            '>' => match self.peek_char() {
                Some('>') => {
                    self.next_char();
                    Token::ShiftRight
                }
                Some('=') => {
                    self.next_char();
                    Token::GreaterOrEqual
                }
                _ => Token::GreaterThan,
            },
            '&' => match self.peek_char() {
                Some('&') => {
                    self.next_char();
                    Token::And
                }
                _ => Token::BitwiseAnd,
            },
            '|' => match self.peek_char() {
                Some('|') => {
                    self.next_char();
                    Token::Or
                }
                _ => Token::BitwiseOr,
            },
            '?' => match self.peek_char() {
                Some('.') => {
                    self.next_char();
                    Token::OptionalChain
                }
                _ => return self.illegal(ch, "'?' must be followed by '.'", start),
            },

            '/' => match self.peek_char() {
                Some('/') => self.read_comment(ch),
                _ => Token::Div,
            },

            'a'..='z' | 'A'..='Z' | '_' => self.read_identifier(ch),

            '0'..='9' => self.read_number(ch),

            '"' => self.read_string(start.clone()),

            _ => return self.illegal(ch, format!("unexpected character '{ch}'"), start),
        };

        self.make_token(token, start)
    }
}

impl Iterator for Lexer<'_> {
    type Item = LocatedToken;

    fn next(&mut self) -> Option<Self::Item> {
        let lt = self.next_token();
        if lt.token == Token::Eof {
            None
        } else {
            Some(lt)
        }
    }
}

#[cfg(test)]
mod tests;
