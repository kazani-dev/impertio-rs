use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use crate::{config::Config, metadata::Metadata, template::Templates};

#[derive(Clone, Debug)]
pub struct FileContext {
    pub relative_path: PathBuf,
    pub source_path: PathBuf,
    pub output_path: PathBuf,
    pub root: PathBuf,
    pub site_url: String,
    pub ext: String,

    pub templates: Templates,
    pub metadata: Arc<Mutex<Vec<Metadata>>>,
}

impl FileContext {
    pub fn new(
        config: &Config,
        relative: &Path,
        source: &Path,
        output: &Path,
        root: &Path,
        templates: &Templates,
        metadata: Arc<Mutex<Vec<Metadata>>>,
    ) -> Self {
        Self {
            relative_path: relative.to_owned(),
            source_path: source.to_owned(),
            output_path: output.to_owned(),
            root: root.to_owned(),
            ext: source
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .split(".")
                .skip(1)
                .collect::<Vec<_>>()
                .join("."),
            site_url: config.site_url.clone(),
            templates: templates.clone(),
            metadata,
        }
    }
}

impl Default for FileContext {
    fn default() -> Self {
        Self {
            source_path: Default::default(),
            output_path: Default::default(),
            root: Default::default(),
            site_url: "".into(),
            relative_path: Default::default(),
            ext: "org".into(),
            templates: Templates::new(&PathBuf::new()),
            metadata: Arc::new(Mutex::new(vec![])),
        }
    }
}
