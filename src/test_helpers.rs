use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::config::{Cap, Config, CountMode, Override, ScopeCaps};
use crate::counter::FileStats;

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

pub fn make_config(limits: &[(&str, u64)], overrides: Vec<Override>, mode: CountMode) -> Config {
    Config {
        root: None,
        count_mode: mode,
        limits: limits
            .iter()
            .map(|(kk, vv)| {
                (
                    (*kk).to_owned(),
                    ScopeCaps {
                        file: Some(Cap::lines(*vv)),
                        ..ScopeCaps::default()
                    },
                )
            })
            .collect::<BTreeMap<_, _>>(),
        scopes: BTreeMap::new(),
        overrides,
        exclude_dirs: vec!["target".to_owned()],
        include_hidden: false,
        default_limit: None,
        base_dir: None,
    }
}
