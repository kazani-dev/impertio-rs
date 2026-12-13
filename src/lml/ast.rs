use crate::span::Span;

pub enum Ast {
    Raw(Span),
    Code(),
}
