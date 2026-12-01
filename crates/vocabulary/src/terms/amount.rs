use crate::terms;
use derive_more::From;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, From)]
pub enum Amount {
    Fixed(u32),
    FromArg(terms::ArgId),
}
