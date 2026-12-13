use std::sync::Arc;

use crate::{
    lml::token::{Token, TokenKind},
    span::{Source, Span},
};

enum LexerState {
    Normal,
    Lisp { depth: u16 },
}

pub struct Lexer {
    source: Arc<Source>,
    cursor: Span,
    state: LexerState,
}

impl Lexer {
    pub fn new(source: Arc<Source>) -> Self {
        Self {
            source: source.clone(),
            cursor: Span::new(source),
            state: LexerState::Normal,
        }
    }

    fn leading_whitespace(&mut self) -> Option<Span> {
        while let Some(character) = self.cursor.char() {
            if character.is_whitespace() {
                self.cursor.bump(character);
            } else if self.cursor.has("//") {
                self.cursor.bump('/');
                self.cursor.bump('/');

                while let Some(character) = self.cursor.char() {
                    self.cursor.bump(character);

                    if character == '\n' {
                        break;
                    }
                }
            } else {
                break;
            }
        }

        if self.cursor.length() >= 1 {
            Some(self.cursor.finalize())
        } else {
            None
        }
    }

    fn lisp_mode(&mut self, depth: u16) -> Option<Token> {
        let leading_whitespace = self.leading_whitespace();

        if self.cursor.accept("(") {
            self.state = LexerState::Lisp { depth: depth + 1 };

            return Some(Token {
                span: self.cursor.finalize(),
                leading_whitespace,
                kind: TokenKind::OpenParenthesis,
            });
        }

        if self.cursor.accept(")") {
            if depth <= 1 {
                self.state = LexerState::Normal;
            } else {
                self.state = LexerState::Lisp { depth: depth - 1 };
            }

            return Some(Token {
                span: self.cursor.finalize(),
                leading_whitespace,
                kind: TokenKind::CloseParenthesis,
            });
        }

        while let Some(character) = self.cursor.char()
            && !character.is_whitespace()
            && character != ')'
        {
            self.cursor.bump(character);
        }

        if !self.cursor.is_empty() {
            if depth == 0 {
                self.state = LexerState::Normal;
            }

            return Some(Token {
                span: self.cursor.finalize(),
                leading_whitespace,
                kind: TokenKind::Identifier,
            });
        }

        None
    }

    fn normal_mode(&mut self) -> Option<Token> {
        let leading_whitespace = self.leading_whitespace();

        while let Some(character) = self.cursor.char()
            && character != '\n'
        {
            if character == '#' {
                if !self.cursor.is_empty() {
                    break;
                }

                self.cursor.bump(character);
                self.state = LexerState::Lisp { depth: 0 };

                return Some(Token {
                    span: self.cursor.finalize(),
                    leading_whitespace,
                    kind: TokenKind::Hashtag,
                });
            }

            self.cursor.bump(character);
        }

        if !self.cursor.is_empty() {
            return Some(Token {
                span: self.cursor.finalize(),
                leading_whitespace,
                kind: TokenKind::Raw,
            });
        }

        None
    }

    pub fn next(&mut self) -> Option<Token> {
        match self.state {
            LexerState::Normal => self.normal_mode(),
            LexerState::Lisp { depth } => self.lisp_mode(depth),
        }
    }
}

impl Iterator for Lexer {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_lexer(body: impl ToString) -> Lexer {
        let source = Source::new("<test input>.lml".to_string(), body.to_string());

        Lexer::new(source)
    }

    #[test]
    fn test_lexer() {
        assert_eq!(
            make_lexer(
                r#"
did you know that 1 + 1 = #(+ 1 1)?
"#
            )
            .collect::<Vec<_>>(),
            vec![]
        )
    }
}
