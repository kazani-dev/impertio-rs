// SPDX-FileCopyrightText: 2024 Ohin "Kazani" Taylor <kazani@kazani.dev>
// SPDX-License-Identifier: MIT

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};
use tera::{Context, Tera};

use crate::metadata::Metadata;

#[derive(Clone, Debug)]
pub struct Templates {
    dir: PathBuf,
}

impl Templates {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: data_dir.to_owned(),
        }
    }

    /// Creates a Tera instance with the files and dirs
    /// Also disables autoescape
    fn create_tera(dirs: Vec<&Path>) -> Result<Tera, tera::Error> {
        let mut tera: Tera = Tera::default();

        for dir in dirs {
            let mut pb = dir.to_owned();
            pb.push("**");
            pb.push("*");

            tera.extend(&Tera::parse(pb.to_str().unwrap())?)?;
        }

        tera.autoescape_on(vec![]); // I trust the page-writer not to XSS themself with a static site.

        Ok(tera)
    }

    /// Render a page.
    pub fn render(
        &self,
        template: &str,
        contents: &str,
        ctx: Option<HashMap<&str, String>>,
        metadata: Metadata,
    ) -> Result<String, tera::Error> {
        let mut context: Context = Context::new();
        context.insert("content", contents);

        match metadata {
            Metadata::Article {
                title,
                description,
                author,
                tags,
                modified,
                url,
                filename: _,
            } => {
                context.insert("title", &title);
                context.insert("modified", &modified);
                context.insert("path", &url);
                context.insert("tags", &tags);
                context.insert("author", &author);
                context.insert("description", &description);
            }
            _ => panic!("Unreachable code."),
        }

        if let Some(ctx) = ctx {
            for (key, value) in ctx.iter() {
                context.insert(*key, value);
            }
        }

        let mut templates_dir = self.dir.clone();
        templates_dir.push("templates");

        Self::create_tera(vec![&templates_dir])?.render(template, &context)
    }
}

#[cfg(test)]
mod test {
    use std::{collections::HashMap, path::Path};

    use crate::metadata::Metadata;
    use crate::template::Templates;

    #[test]
    fn test() {
        let templates = Templates::new(&Path::new("data"));

        assert_eq!(
            templates
                .render(
                    "default.html",
                    "<h1>This is a test!</h1>",
                    Some(HashMap::from_iter(vec![("title", "yes".into())])),
                    Metadata::Article { title: "".into(), description: None, author: None, tags: vec![], modified: Default::default(), url: "".into(), filename: "".into() }
                )
                .unwrap(),
            "<html>\n\n<head>\n  \n  <title>yes</title>\n  \n  \n\n  \n</head>\n\n<body>\n  \n  <h1>This is a test!</h1>\n  \n</body>\n\n</html>"
                .to_owned()
        )
    }
}
