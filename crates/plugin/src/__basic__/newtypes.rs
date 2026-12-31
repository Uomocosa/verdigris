use std::marker::PhantomData;

#[derive(Debug, derive_more::Deref)]
pub struct PerEvent<E>(pub PhantomData<E>);
