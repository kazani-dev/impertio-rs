use std::{
    error::Error,
    fs::{create_dir_all, File},
    path::Path,
};

pub(super) fn open_as_writable(path: &Path) -> std::io::Result<File> {
    create_dir_all(path.parent().unwrap())?;

    File::create(path)
}

pub(super) fn needs_updated(old: &Path, new: &Path) -> std::io::Result<bool> {
    let needs_created = !new.exists();

    let new_last_modified_at = new.metadata()?.modified()?;
    let old_last_modified_at = old.metadata()?.modified()?;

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
