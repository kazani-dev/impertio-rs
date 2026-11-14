// SPDX-FileCopyrightText: 2024 Ohin "Kazani" Taylor <kazani@kazani.dev>
// SPDX-License-Identifier: MIT

use crate::org::{Document, Node};
use build_html::{Container, ContainerType, Html, HtmlContainer, HtmlElement, HtmlTag, Table};

pub struct HtmlBuilder {
    builder: Container,
}

impl HtmlBuilder {
    fn new() -> Self {
        Self {
            builder: Container::new(ContainerType::Div).with_attributes(vec![("class", "article")]),
        }
    }

    pub fn from_document(doc: &Document) -> String {
        let mut this = Self::new();

        for section in &doc.sections {
            if section.commented {
                continue;
            }

            for node in &section.nodes {
                match node {
                    Node::Heading { level, title, .. } => {
                        this.builder.add_header(*level, title);
                    }

                    Node::Paragraph(content) => {
                        this.builder.add_paragraph(content.replace("\n", "<br />"));
                    }

                    Node::LesserBlock {
                        type_,
                        args,
                        contents,
                    } => match type_.as_str() {
                        "src" => {
                            if !args.is_empty() {
                                this.builder.add_preformatted(format!(
                                    "<code class=\"language-{}\">{}</code>",
                                    args[0], contents
                                ));
                            } else {
                                this.builder
                                    .add_preformatted(format!("<code>{}</code>", contents));
                            }
                        }

                        "export" => {
                            if args.last() == Some(&"html".to_owned()) {
                                this.builder.add_raw(contents);
                            }
                        }

                        _ => {
                            todo!("Unsupported lesser block {type_:?}");
                        }
                    },

                    Node::GreaterBlock {
                        type_,
                        contents,
                        args: _args,
                        html_attributes,
                    } => match type_.as_str() {
                        "quote" => {
                            let mut quote = HtmlElement::new(HtmlTag::Blockquote);

                            for (key, value) in html_attributes {
                                quote = quote.with_attribute(key, value);
                            }

                            quote.add_raw(contents.to_html_string());

                            this.builder.add_raw(quote.to_html_string());
                        }

                        _ => {
                            todo!("Unsupported greater block {type_:?}");
                        }
                    },

                    Node::Table { rows } => {
                        this.builder.add_table(Table::from(rows));
                    }
                }
            }
        }

        this.builder.to_html_string()
    }
}

#[cfg(test)]
mod test {
    use crate::org::{Document, html::HtmlBuilder};

    #[test]
    fn headings() {
        assert_eq!(
            HtmlBuilder::from_document(
                &Document::parse("* Hello, World!", "heading.org", "", Default::default()).unwrap()
            ),
            "<div class=\"article\"><h1>Hello, World!</h1></div>"
        )
    }

    #[test]
    fn paragraphs() {
        assert_eq!(
            HtmlBuilder::from_document(
                &Document::parse(
                    r#"Hello,
  world!
Hewwo!

Hai!"#,
                    "paragraphs.org",
                    "",
                    Default::default()
                )
                .unwrap()
            ),
            "<div class=\"article\"><p>Hello, world!<br />Hewwo!</p><p>Hai!</p></div>"
        )
    }

    #[test]
    fn py_src() {
        assert_eq!(
            HtmlBuilder::from_document(
                &Document::parse(
                    r#"#+BEGIN_SRC python
print('Hello, world!')
#+END_SRC"#,
                    "py_src.org",
                    "",
                    Default::default()
                )
                .unwrap()
            ),
            "<div class=\"article\"><pre><code class=\"language-python\">print('Hello, world!')</code></pre></div>"
        )
    }

    #[test]
    fn table() {
        assert_eq!(
            HtmlBuilder::from_document(
                &Document::parse(
                    r#"
| a | b | c |
| 1 | 2 | 3 |
"#,
                    "table.org",
                    "",
                    Default::default()
                )
                .unwrap()
            ),
            "<div class=\"article\"><table><thead/><tbody><tr><td></td><td>a</td><td>b</td><td>c</td><td></td></tr><tr><td></td><td>1</td><td>2</td><td>3</td><td></td></tr></tbody></table></div>"
        )
    }

    #[test]
    fn quote() {
        assert_eq!(
            HtmlBuilder::from_document(
                &Document::parse(
                    r#"
#+ATTR_HTML: :cite "https://google.com"
#+BEGIN_QUOTE
A quote that is most definitely not from the Google homepage.
#+END_QUOTE
"#,
                    "table.org",
                    "",
                    Default::default()
                )
                .unwrap()
            ),
            r#"<div class="article"><blockquote cite="https://google.com">A quote that is most definitely not from the Google homepage.</blockquote></div>"#
        )
    }
}
