use dyn_clone::{DynClone, clone_trait_object};

use crate::{handlers::context::FileContext, metadata::Metadata};

pub trait FileHandler: DynClone {
    fn new() -> Self
    where
        Self: Sized;

    fn handle_file(
        &mut self,
        ctx: FileContext,
        file_metadata: Option<Metadata>,
    ) -> anyhow::Result<()>;

    fn extract_metadata(&mut self, ctx: FileContext) -> anyhow::Result<Metadata>;
}

clone_trait_object!(FileHandler);
