use derive_more::Deref;
use derive_more::DerefMut;

/// A hasher that can be borrowed through a shared type.
#[derive(Deref, DerefMut)]
pub struct HasherProxy<'a>(pub(crate) &'a mut dyn std::hash::Hasher);

#[rustfmt::skip]
impl std::hash::Hasher for HasherProxy<'_> {
    fn finish(&self) -> u64 { (**self).finish() }
    fn write(&mut self, bytes: &[u8]) { (**self).write(bytes); }
}
