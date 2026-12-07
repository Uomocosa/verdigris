#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not read the settings file")]
    Read(#[source] std::io::Error),
    #[error("could not parse the settings file")]
    Parse(#[source] toml::de::Error),
    #[error("could not write the settings file")]
    Write(#[source] std::io::Error),
    #[error("could not serialize the settings")]
    Encode(#[source] toml::ser::Error),
}
