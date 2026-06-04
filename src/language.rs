use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum SyntaxKind {
    // Trivia
    Whitespace = 0,
    LineBreak,
    Comment,

    // Literals
    Ident,
    IntLit,
    FloatLit,
    StringLit,

    // Type keywords
    TypeString,
    TypeInt,
    TypeFloat,
    TypeBool,
    TypeVoid,

    // Keywords
    Let,
    Func,
    Import,
    Enum,
    Struct,
    Union,
    If,
    Else,
    Switch,
    Case,
    Default,
    For,
    In,
    Loop,
    While,
    Match,
    Continue,
    Break,
    Return,
    Pub,
    Type,
    Use,
    Nil,

    // Operators
    Assign,
    Plus,
    Minus,
    Mul,
    Div,
    Mod,
    Equal,
    NotEqual,
    LessThan,
    LessOrEqual,
    GreaterThan,
    GreaterOrEqual,
    And,
    Or,
    BitwiseOr,
    BitwiseXOr,
    BitwiseAnd,
    BitwiseNot,
    ShiftLeft,
    ShiftRight,
    Increment,
    Decrement,
    OptionalChain,
    FatArrow,

    // Delimiters
    At,
    Period,
    Bang,
    Tick,
    Backtick,
    Comma,
    Colon,
    SemiColon,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,

    // Element tokens
    ElementOpen,
    ElementClose,
    ElementOpenEnd,
    ElementVoidEnd,
    ElementAttr,
    ElementText,

    // Special
    Error,
    Eof,

    // Composite nodes (used by parser stage)
    Root,
}

impl SyntaxKind {
    pub fn is_trivia(self) -> bool {
        matches!(self, Self::Whitespace | Self::LineBreak | Self::Comment)
    }
}

impl fmt::Display for SyntaxKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Whitespace => "<whitespace>",
            Self::LineBreak => "<linebreak>",
            Self::Comment => "<comment>",
            Self::Ident => "<identifier>",
            Self::IntLit => "<integer>",
            Self::FloatLit => "<float>",
            Self::StringLit => "<string>",
            Self::TypeString => "string",
            Self::TypeInt => "int",
            Self::TypeFloat => "float",
            Self::TypeBool => "bool",
            Self::TypeVoid => "void",
            Self::Let => "let",
            Self::Func => "func",
            Self::Import => "import",
            Self::Enum => "enum",
            Self::Struct => "struct",
            Self::Union => "union",
            Self::If => "if",
            Self::Else => "else",
            Self::Switch => "switch",
            Self::Case => "case",
            Self::Default => "default",
            Self::For => "for",
            Self::In => "in",
            Self::Loop => "loop",
            Self::While => "while",
            Self::Match => "match",
            Self::Continue => "continue",
            Self::Break => "break",
            Self::Return => "return",
            Self::Pub => "pub",
            Self::Type => "type",
            Self::Use => "use",
            Self::Nil => "nil",
            Self::Assign => "=",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Mod => "%",
            Self::Equal => "==",
            Self::NotEqual => "!=",
            Self::LessThan => "<",
            Self::LessOrEqual => "<=",
            Self::GreaterThan => ">",
            Self::GreaterOrEqual => ">=",
            Self::And => "&&",
            Self::Or => "||",
            Self::BitwiseOr => "|",
            Self::BitwiseXOr => "^",
            Self::BitwiseAnd => "&",
            Self::BitwiseNot => "~",
            Self::ShiftLeft => "<<",
            Self::ShiftRight => ">>",
            Self::Increment => "++",
            Self::Decrement => "--",
            Self::OptionalChain => "?.",
            Self::FatArrow => "=>",
            Self::At => "@",
            Self::Period => ".",
            Self::Bang => "!",
            Self::Tick => "'",
            Self::Backtick => "`",
            Self::Comma => ",",
            Self::Colon => ":",
            Self::SemiColon => ";",
            Self::LParen => "(",
            Self::RParen => ")",
            Self::LBracket => "[",
            Self::RBracket => "]",
            Self::LBrace => "{",
            Self::RBrace => "}",
            Self::ElementOpen => "<tag",
            Self::ElementClose => "</tag>",
            Self::ElementOpenEnd => ">",
            Self::ElementVoidEnd => "/>",
            Self::ElementAttr => "<attr>",
            Self::ElementText => "<text>",
            Self::Error => "<error>",
            Self::Eof => "<EOF>",
            Self::Root => "<root>",
        };
        write!(f, "{s}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GlossLanguage {}

impl rowan::Language for GlossLanguage {
    type Kind = SyntaxKind;

    fn kind_from_raw(raw: rowan::SyntaxKind) -> SyntaxKind {
        assert!(
            raw.0 <= SyntaxKind::Root as u16,
            "unknown SyntaxKind: {}",
            raw.0
        );
        unsafe { std::mem::transmute::<u16, SyntaxKind>(raw.0) }
    }

    fn kind_to_raw(kind: SyntaxKind) -> rowan::SyntaxKind {
        rowan::SyntaxKind(kind as u16)
    }
}

pub type SyntaxNode = rowan::SyntaxNode<GlossLanguage>;
pub type SyntaxToken = rowan::SyntaxToken<GlossLanguage>;
pub type SyntaxElement = rowan::SyntaxElement<GlossLanguage>;
