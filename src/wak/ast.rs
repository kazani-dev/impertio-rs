pub enum Ast {
    // Inline
    Bold(Vec<Ast>),

    Italic(Vec<Ast>),

    InlineCode(Vec<Ast>),

    Verbatim(Vec<Ast>),

    Strikethrough(Vec<Ast>),

    Underline(Vec<Ast>),

    // Block
    Paragraph(Vec<Ast>),

    Substitution(Box<Ast>),
}
