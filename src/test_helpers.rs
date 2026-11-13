use std::path::PathBuf;

use crate::config::Config;
use crate::counter::FileStats;

#[allow(dead_code)]
pub fn make_file(path: &str, lang: &str, code: u64, comments: u64, blanks: u64) -> FileStats {
    FileStats {
        path: PathBuf::from(path),
        language: lang.to_owned(),
        total: code + comments + blanks,
        code,
        comments,
        blanks,
        bytes: 0,
    }
}

pub fn config(yaml: &str) -> Config {
    let config: Config = serde_yml::from_str(yaml).expect("parse config");
    crate::config::validate(&config).expect("valid config");
    config
}
