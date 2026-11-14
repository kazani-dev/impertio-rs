use std::{
    error::Error,
    fs::{File, create_dir_all},
    path::Path,
};

pub(super) fn open_as_writable(path: &Path) -> std::io::Result<File> {
    create_dir_all(path.parent().unwrap())?;

    File::create(path)
}

pub(super) fn needs_updated(source: &Path, output: &Path) -> std::io::Result<bool> {
    let needs_created = !output.exists();

    let Ok(new_last_modified_at) = output.metadata().and_then(|metadata| metadata.modified())
    else {
        return Ok(true);
    };
    let old_last_modified_at = source.metadata()?.modified()?;

    let is_older = new_last_modified_at < old_last_modified_at;

    Ok(needs_created || is_older)
}

#[derive(Clone, Debug)]
pub enum HandlerError {
    ParseError(String),
}

impl Error for HandlerError {}

impl std::fmt::Display for HandlerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub mod context;
pub mod copy;
pub mod css;
pub mod handler;
pub mod html;
pub mod org;
pub mod wak;
