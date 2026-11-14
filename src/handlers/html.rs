use std::io::Write as _;

use html_minifier::HTMLMinifier;

use crate::{
    handlers::{context::FileContext, handler::FileHandler, open_as_writable},
    metadata::Metadata,
};

#[derive(Clone)]
pub struct HTMLHandler {}

impl FileHandler for HTMLHandler {
    fn new() -> Self {
        Self {}
    }

    fn handle_file(
        &mut self,
        ctx: FileContext,
        _file_metadata: Option<Metadata>,
    ) -> anyhow::Result<()> {
        // TODO: Tera templating.

        log::info!("Minifying `{}`", &ctx.relative_path.to_str().unwrap());

        let mut html_minifier = HTMLMinifier::new();
        html_minifier.set_minify_code(false);

        html_minifier.digest(std::fs::read(ctx.source_path)?)?;

        open_as_writable(&ctx.output_path)?.write_all(html_minifier.get_html())?;

        Ok(())
    }

    fn extract_metadata(&mut self, _ctx: FileContext) -> anyhow::Result<Metadata> {
        Err(anyhow::anyhow!(
            "Cannot extract metadata from arbitrary HTML."
        ))
    }
}
