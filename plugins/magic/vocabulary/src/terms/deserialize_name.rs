use crate::datalog;

pub fn deserialize_name<'de, D>(deserializer: D) -> Result<&'static str, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let name = <String as serde::Deserialize>::deserialize(deserializer)?;
    datalog::Symbols::deserialize_name(name).map_err(serde::de::Error::custom)
}
