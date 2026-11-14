use crate::{
    handlers::{context::FileContext, handler::FileHandler},
    metadata::Metadata,
};

#[derive(Clone)]
pub struct WakHandler {}

impl FileHandler for WakHandler {
    fn new() -> Self {
        Self {}
    }

    fn handle_file(
        &mut self,
        ctx: FileContext,
        file_metadata: Option<Metadata>,
    ) -> anyhow::Result<()> {
        todo!()
    }

    fn extract_metadata(&mut self, ctx: FileContext) -> anyhow::Result<Metadata> {
        todo!()
    }
}
