use crate::span::Span;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Identifier,
    Raw,

    Hashtag,
    OpenParenthesis,
    CloseParenthesis,
    Colon,
    Equals,

    // Whitespace,
    ParagraphBreak,
}

pub struct Token {
    pub span: Span,
    pub leading_whitespace: Span,
    pub kind: TokenKind,
}
