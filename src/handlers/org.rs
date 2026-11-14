use std::{
    io::Write as _,
    path::{Path, PathBuf},
};

use html_minifier::HTMLMinifier;

use crate::{
    handlers::{context::FileContext, handler::FileHandler, open_as_writable},
    metadata::Metadata,
    org::Document,
};

#[derive(Clone)]
pub struct OrgHandler {}

impl OrgHandler {
    fn parse_file(ctx: &FileContext) -> anyhow::Result<Document> {
        Ok(crate::org::Document::parse_file(
            ctx.source_path.to_str().unwrap(),
            ctx.relative_path.to_str().unwrap(),
            ctx.clone(),
        )
        .unwrap())
    }
}

impl FileHandler for OrgHandler {
    fn new() -> Self {
        Self {}
    }

    fn handle_file(
        &mut self,
        ctx: FileContext,
        file_metadata: Option<Metadata>,
    ) -> anyhow::Result<()> {
        let file = ctx.source_path.clone();
        let html_file = ctx.output_path.with_extension("html");
        let source_file: PathBuf = ctx.output_path.with_extension("org");

        // if !file_changed(&file, &html_file)? && !file_changed(&file, &source_file)? {
        //     return Ok(());
        // }

        match file
            .file_stem()
            .unwrap_or(file.as_os_str())
            .to_str()
            .unwrap_or(file.to_str().unwrap())
        {
            "index" => log::info!(
                "Parsing index of `/{}`",
                ctx.relative_path
                    .parent()
                    .unwrap_or(&Path::new("<root>"))
                    .to_str()
                    .unwrap()
            ),
            _ => log::info!(
                "Parsing Org file `/{}`",
                ctx.relative_path.to_str().unwrap()
            ),
        }

        let parsed = Self::parse_file(&ctx)?;

        let out = ctx.templates.render(
            &parsed
                .metadata
                .get("template")
                .map(|name| name.to_owned() + ".html")
                .unwrap_or("default.html".to_owned()),
            &parsed.to_html(),
            Some(
                parsed
                    .metadata
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.to_owned()))
                    .collect(),
            ),
            file_metadata.unwrap(),
        )?;

        let mut html_minifier = HTMLMinifier::new();
        html_minifier.set_minify_code(false);

        html_minifier.digest(out)?;

        open_as_writable(&html_file)?.write_all(html_minifier.get_html())?;
        open_as_writable(&source_file)?.write_all(std::fs::read(file.clone())?.as_slice())?;

        Ok(())
    }

    fn extract_metadata(&mut self, ctx: FileContext) -> anyhow::Result<Metadata> {
        let parsed = Self::parse_file(&ctx)?;

        Ok(Metadata::Article {
            title: parsed
                .metadata
                .get("title")
                .unwrap_or(
                    &ctx.output_path
                        .file_stem()
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .to_owned(),
                )
                .to_string(),
            author: parsed.metadata.get("author").cloned(),
            description: parsed.metadata.get("desc").cloned(),
            modified: std::fs::metadata(ctx.source_path.clone())?
                .modified()?
                .into(),
            // created: std::fs::metadata(ctx.source_path.clone())?.created()?.into(),
            url: format!(
                "{}/{}",
                ctx.site_url,
                ctx.relative_path.clone().with_extension("html").display()
            ),
            tags: if let Some(tags) = parsed.metadata.get("tags") {
                tags.split(if tags.contains(",") {
                    |c: char| c == ','
                } else {
                    |c: char| c.is_whitespace()
                })
                .map(|tag| tag.trim().to_owned())
                .collect()
            } else {
                vec![]
            },
            filename: ctx.relative_path.to_str().unwrap().into(),
        })
    }
}
