use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum VerdigrisConfigError {
    #[error("could not read `{path}`")]
    LeleUnreadable {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("could not parse `[verdigris.lint]` in `{path}`")]
    BadTable {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("`{path}` has no `[verdigris.lint] {key}` key")]
    MissingKey { path: PathBuf, key: &'static str },
    #[error(
        "`{path}` `[verdigris.lint] {key}` is `{dir}`; expected a relative path like `crates/rule-engine/__comprehensive_rules__`"
    )]
    InvalidDir {
        path: PathBuf,
        key: &'static str,
        dir: String,
    },
    #[error(
        "`{path}` `[verdigris.lint] {key}` is `{dir}`; expected a non-empty list of relative paths like `[\"crates/rule-engine/__comprehensive_rules__\"]`"
    )]
    InvalidDirs {
        path: PathBuf,
        key: &'static str,
        dir: String,
    },
    #[error("`{path}` `[verdigris.lint] {key}` lists `{dir}`, which does not exist")]
    MissingDir {
        path: PathBuf,
        key: &'static str,
        dir: String,
    },
}
