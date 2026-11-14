// SPDX-FileCopyrightText: 2024-2026 Ohin "Kazani" Taylor <kazani@kazani.dev>
// SPDX-License-Identifier: AGPL-3.0-or-later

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
        let mut tera = Tera::default();

        // Note to anyone who edits this: Tera must be configured *before* templates are loaded

        tera.autoescape_on(Vec::<&str>::new()); // I trust the page-writer not to XSS themself with a static site.

        tera.register_filter("date", tera_contrib::dates::date);
        tera.register_function("now", tera_contrib::dates::now);
        tera.register_test("before", tera_contrib::dates::is_before);
        tera.register_test("after", tera_contrib::dates::is_after);

        for dir in dirs {
            tera.load_from_glob(&format!("{}/**/*", dir.to_str().unwrap()))?;
        }

        if !tera.get_template_names().any(|name| name == "default.html") {
            tera.add_raw_template("default.html", include_str!("default.html"))
                .expect("Built-in fallback template must be valid");
        }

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
        let mut context = match ctx {
            Some(ctx) => Context::from_serialize(&ctx)?,
            None => Context::new(),
        };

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
        let templates = Templates::new(Path::new("data"));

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
