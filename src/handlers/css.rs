use lightningcss::{
    bundler::{BundleErrorKind, FileProvider},
    printer::PrinterOptions,
    stylesheet::{ParserFlags, StyleSheet},
};
use parcel_sourcemap::SourceMap;
use std::io::Write as _;

use crate::{
    handlers::{context::FileContext, handler::FileHandler, open_as_writable, HandlerError},
    metadata::Metadata,
};

#[derive(Clone)]
pub struct CSSBundler {}

impl CSSBundler {
    fn make_config<'provider, 'source, 'modules, 'warnings, 'context>(
        file_provider: &'provider FileProvider,
        source_map: &'source mut SourceMap,
        ctx: &'context FileContext,
    ) -> Result<
        StyleSheet<'provider, 'modules>,
        lightningcss::error::Error<BundleErrorKind<'provider, std::io::Error>>,
    > {
        let options = lightningcss::stylesheet::ParserOptions::<'modules, 'provider> {
            filename: ctx.relative_path.to_str().unwrap().to_owned(),
            css_modules: None as Option<lightningcss::css_modules::Config<'modules>>,
            source_index: 0,
            error_recovery: false,
            warnings: None,
            flags: ParserFlags::CUSTOM_MEDIA | ParserFlags::NESTING,
        };

        // TODO: fix by moving back into `handle_file` :|

        let mut bundler = lightningcss::bundler::Bundler::<'provider, 'modules, 'source>::new(
            file_provider,
            Some(source_map),
            options,
        );

        let stylesheet = bundler.bundle(&ctx.source_path)?;

        Ok(stylesheet)
    }

    fn minify_and_write_css(
        ctx: &FileContext,
        stylesheet: StyleSheet,
        source_map: &mut SourceMap,
    ) -> anyhow::Result<()> {
        let minified_style_sheet_path = ctx
            .output_path
            .with_extension("")
            .with_extension("")
            .with_extension("css");

        let minified_style_sheet = stylesheet
            .to_css(PrinterOptions {
                minify: true,
                source_map: None,
                project_root: None,
                targets: lightningcss::targets::Targets {
                    browsers: None,
                    include: lightningcss::targets::Features::empty(),
                    exclude: lightningcss::targets::Features::empty(),
                },
                analyze_dependencies: None,
                pseudo_classes: None,
            })?
            .code;

        open_as_writable(&minified_style_sheet_path)?.write_all(minified_style_sheet.as_bytes())?;

        let source_map_path = ctx
            .output_path
            .with_extension("")
            .with_extension("")
            .with_extension("css.map");

        let serialized_source_map = source_map.to_json(None)?;

        open_as_writable(&source_map_path)?.write_all(serialized_source_map.as_bytes())?;

        Ok(())
    }
}

impl FileHandler for CSSBundler {
    fn new() -> Self {
        Self {}
    }

    fn handle_file(
        &mut self,
        ctx: FileContext,
        _file_metadata: Option<Metadata>,
    ) -> anyhow::Result<()> {
        log::info!(
            "Bundling CSS file `{}`",
            &ctx.relative_path.to_str().unwrap()
        );

        let file_provider = FileProvider::new();
        let mut source_map = parcel_sourcemap::SourceMap::new(ctx.root.to_str().unwrap());
        let stylesheet = Self::make_config(&file_provider, &mut source_map, &ctx)
            .map_err(|e| HandlerError::ParseError(e.to_string()))?;
        Self::minify_and_write_css(&ctx, stylesheet, &mut source_map)?;

        Ok(())
    }

    fn extract_metadata(&mut self, _ctx: FileContext) -> anyhow::Result<Metadata> {
        Err(anyhow::anyhow!(
            "Cannot extract metadata from CSS :rolling_eyes:"
        ))
    }
}
