use derive_more::From;

use crate::terms::ArgId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, From)]
pub enum Amount {
    Fixed(u32),
    FromArg(ArgId),
}
