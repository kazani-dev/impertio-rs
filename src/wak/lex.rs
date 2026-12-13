use std::sync::Arc;

use crate::{
    span::{Source, Span},
    wak::token::{Token, TokenKind},
};

pub struct Lexer {
    pub source: Arc<Source>,
    window: Span,
    leading_whitespace: Option<Span>,
}

impl Lexer {
    pub fn new(source: Arc<Source>) -> PeekableLexer {
        let window = Span::new(source.clone());
        let this = Self {
            source,
            window,
            leading_whitespace: None,
        };

        PeekableLexer::new(this)
    }

    pub fn take_while(&mut self, predicate: impl Fn(char) -> bool) -> Option<Span> {
        while let Some(char) = self.window.char()
            && predicate(char)
        {
            self.window.bump(char);
        }

        if self.window.begin == self.window.end {
            return None;
        }

        Some(self.window.clone())
    }

    pub fn make_token(&mut self, span: Span, kind: TokenKind) -> Option<Token> {
        self.window.begin = self.window.end;
        let old_span = span.clone();

        Some(Token {
            span,
            kind,
            leading_whitespace: std::mem::take(&mut self.leading_whitespace).unwrap_or_else(|| {
                Span {
                    source: old_span.source.clone(),
                    begin: old_span.begin,
                    end: old_span.begin,
                }
            }),
        })
    }

    pub fn next(&mut self) -> Option<Token> {
        if let Some(whitespace) = self.take_while(|c| c.is_whitespace()) {
            self.leading_whitespace = Some(whitespace);
        }

        if let Some(char) = self.window.char()
            && (char.is_alphabetic() || char == '_')
        {
            let _ = self.take_while(|c| c.is_alphanumeric() || c == '_');

            return self.make_token(self.window.clone(), TokenKind::Identifier);
        }

        if let Some(raw) =
            self.take_while(|c| !(['(', ')', '#', ':', '='].contains(&c) || c.is_whitespace()))
        {
            return self.make_token(raw, TokenKind::Raw);
        }

        if self.window.accept("(") {
            return self.make_token(self.window.clone(), TokenKind::OpenParenthesis);
        }

        if self.window.accept(")") {
            return self.make_token(self.window.clone(), TokenKind::CloseParenthesis);
        }

        if self.window.accept("#") {
            return self.make_token(self.window.clone(), TokenKind::Hashtag);
        }

        if self.window.accept(":") {
            return self.make_token(self.window.clone(), TokenKind::Colon);
        }

        if self.window.accept("=") {
            return self.make_token(self.window.clone(), TokenKind::Equals);
        }

        None
    }
}

pub struct PeekableLexer {
    lexer: Lexer,
    next_token: Option<Token>,
}

impl PeekableLexer {
    pub fn new(mut lexer: Lexer) -> Self {
        let next_token = lexer.next();

        Self { lexer, next_token }
    }

    pub fn next(&mut self) -> Option<Token> {
        let mut current = self.lexer.next();

        std::mem::swap(&mut self.next_token, &mut current);

        current
    }

    pub fn peek(&mut self) -> &Option<Token> {
        &self.next_token
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_nonsense() {
        let source = Source::new("gwah.wak", " awa() wawa");
        let mut lexer = Lexer::new(source);

        let next = lexer.next().unwrap();
        assert_eq!(next.kind, TokenKind::Identifier);
        assert_eq!(next.leading_whitespace.length(), 1);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::OpenParenthesis);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::CloseParenthesis);
        let next = lexer.next().unwrap();
        assert_eq!(next.kind, TokenKind::Identifier);
        assert_eq!(next.leading_whitespace.length(), 1);
    }
}
