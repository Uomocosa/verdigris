use crate::terms;
use derive_more::From;

/// A quantity that is either fixed or read from an event argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, From)]
pub enum Amount {
    Fixed(u32),
    FromArg(terms::ArgId),
}
