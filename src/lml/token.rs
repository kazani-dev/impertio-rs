use crate::span::Span;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Identifier,
    Raw,

    Hashtag,
    OpenParenthesis,
    CloseParenthesis,

    ParagraphBreak,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    pub span: Span,
    pub leading_whitespace: Option<Span>,
    pub kind: TokenKind,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "<{:?} {:?}>",
            self.kind,
            self.span.content().unwrap_or("")
        )
    }
}
