use std::io::Write as _;

use crate::{
    handlers::{context::FileContext, handler::FileHandler, needs_updated, open_as_writable},
    metadata::Metadata,
};

#[derive(Clone)]
pub struct CopyHandler {}

impl FileHandler for CopyHandler {
    fn new() -> Self {
        Self {}
    }

    fn handle_file(
        &mut self,
        ctx: FileContext,
        _file_metadata: Option<Metadata>,
    ) -> anyhow::Result<()> {
        if !needs_updated(&ctx.source_path, &ctx.output_path)? {
            return Ok(());
        }

        log::warn!(
            "File {} not recognized. Copying as-is...",
            &ctx.relative_path.to_str().unwrap()
        );

        open_as_writable(&ctx.output_path)?
            .write_all(std::fs::read(ctx.source_path)?.as_slice())?;

        Ok(())
    }

    fn extract_metadata(&mut self, ctx: FileContext) -> anyhow::Result<Metadata> {
        if let Some(ext) = ctx.source_path.extension() {
            match ext.to_str().unwrap() {
                "png" | "jpg" | "jpeg" | "webm" | "gif" => Ok(Metadata::Image {
                    url: format!("{}/{}", ctx.site_url, ctx.relative_path.display()),
                }),
                _ => Err(anyhow::anyhow!("File type not extractable to metadata.")),
            }
        } else {
            Err(anyhow::anyhow!("File has no extension. /shrug"))
        }
    }
}
