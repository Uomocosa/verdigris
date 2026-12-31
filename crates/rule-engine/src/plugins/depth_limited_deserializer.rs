use crate::plugins;
use serde::de::{self, DeserializeSeed, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use std::cell::Cell;
use std::rc::Rc;

pub const MAX_DEPTH: usize = 256;

pub struct DepthLimitedDeserializer<D> {
    inner: D,
    remaining: Rc<Cell<usize>>,
    elements: Rc<Cell<usize>>,
    max_hint: usize,
}

impl<D> DepthLimitedDeserializer<D> {
    pub fn new(inner: D) -> Self {
        Self::from_limits(inner, MAX_DEPTH, usize::MAX, usize::MAX)
    }

    pub fn from_limits(inner: D, max_depth: usize, max_elements: usize, max_hint: usize) -> Self {
        Self {
            inner,
            remaining: Rc::new(Cell::new(max_depth)),
            elements: Rc::new(Cell::new(max_elements)),
            max_hint,
        }
    }
}

struct DepthSeed<S> {
    seed: S,
    remaining: Rc<Cell<usize>>,
    elements: Rc<Cell<usize>>,
    max_hint: usize,
}

impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for DepthSeed<S> {
    type Value = S::Value;
    fn deserialize<D>(self, deserializer: D) -> Result<S::Value, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        self.seed.deserialize(DepthLimitedDeserializer {
            inner: deserializer,
            remaining: self.remaining,
            elements: self.elements,
            max_hint: self.max_hint,
        })
    }
}

struct DepthVisitor<V> {
    visitor: V,
    remaining: Rc<Cell<usize>>,
    elements: Rc<Cell<usize>>,
    max_hint: usize,
}

impl<'de, V: Visitor<'de>> Visitor<'de> for DepthVisitor<V> {
    type Value = V::Value;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.visitor.expecting(formatter)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
        self.visitor.visit_seq(DepthSeqAccess {
            inner: seq,
            remaining: self.remaining,
            elements: self.elements,
            max_hint: self.max_hint,
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        self.visitor.visit_map(DepthMapAccess {
            inner: map,
            remaining: self.remaining,
            elements: self.elements,
            max_hint: self.max_hint,
        })
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<Self::Value, A::Error> {
        self.visitor.visit_enum(DepthEnumAccess {
            inner: data,
            remaining: self.remaining,
            elements: self.elements,
            max_hint: self.max_hint,
        })
    }

    fn visit_some<D: de::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<Self::Value, D::Error> {
        self.visitor.visit_some(DepthLimitedDeserializer {
            inner: deserializer,
            remaining: self.remaining,
            elements: self.elements,
            max_hint: self.max_hint,
        })
    }

    fn visit_newtype_struct<D: de::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<Self::Value, D::Error> {
        self.visitor.visit_newtype_struct(DepthLimitedDeserializer {
            inner: deserializer,
            remaining: self.remaining,
            elements: self.elements,
            max_hint: self.max_hint,
        })
    }
}

struct DepthSeqAccess<A> {
    inner: A,
    remaining: Rc<Cell<usize>>,
    elements: Rc<Cell<usize>>,
    max_hint: usize,
}

impl<'de, A: SeqAccess<'de>> SeqAccess<'de> for DepthSeqAccess<A> {
    type Error = A::Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, A::Error> {
        let left = self.elements.get();
        if left == 0 {
            return Err(de::Error::custom("the bytes name too many items"));
        }
        self.elements.set(left.saturating_sub(1));
        self.inner.next_element_seed(DepthSeed {
            seed,
            remaining: Rc::clone(&self.remaining),
            elements: Rc::clone(&self.elements),
            max_hint: self.max_hint,
        })
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint().map(|hint| hint.min(self.max_hint).min(self.elements.get()))
    }
}

struct DepthMapAccess<A> {
    inner: A,
    remaining: Rc<Cell<usize>>,
    elements: Rc<Cell<usize>>,
    max_hint: usize,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for DepthMapAccess<A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        let left = self.elements.get();
        if left == 0 {
            return Err(de::Error::custom("the bytes name too many items"));
        }
        self.elements.set(left.saturating_sub(1));
        self.inner.next_key_seed(DepthSeed {
            seed,
            remaining: Rc::clone(&self.remaining),
            elements: Rc::clone(&self.elements),
            max_hint: self.max_hint,
        })
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        self.inner.next_value_seed(DepthSeed {
            seed,
            remaining: Rc::clone(&self.remaining),
            elements: Rc::clone(&self.elements),
            max_hint: self.max_hint,
        })
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint().map(|hint| hint.min(self.max_hint).min(self.elements.get()))
    }
}

struct DepthEnumAccess<E> {
    inner: E,
    remaining: Rc<Cell<usize>>,
    elements: Rc<Cell<usize>>,
    max_hint: usize,
}

impl<'de, E: EnumAccess<'de>> EnumAccess<'de> for DepthEnumAccess<E> {
    type Error = E::Error;
    type Variant = DepthVariantAccess<E::Variant>;

    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self::Variant), E::Error> {
        let (value, variant) = self.inner.variant_seed(DepthSeed {
            seed,
            remaining: Rc::clone(&self.remaining),
            elements: Rc::clone(&self.elements),
            max_hint: self.max_hint,
        })?;
        Ok((
            value,
            DepthVariantAccess {
                inner: variant,
                remaining: self.remaining,
                elements: self.elements,
                max_hint: self.max_hint,
            },
        ))
    }
}

struct DepthVariantAccess<A> {
    inner: A,
    remaining: Rc<Cell<usize>>,
    elements: Rc<Cell<usize>>,
    max_hint: usize,
}

impl<'de, A: VariantAccess<'de>> VariantAccess<'de> for DepthVariantAccess<A> {
    type Error = A::Error;

    fn unit_variant(self) -> Result<(), A::Error> {
        self.inner.unit_variant()
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, A::Error> {
        self.inner.newtype_variant_seed(DepthSeed {
            seed,
            remaining: self.remaining,
            elements: self.elements,
            max_hint: self.max_hint,
        })
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, A::Error> {
        self.inner.tuple_variant(
            len,
            DepthVisitor {
                visitor,
                remaining: self.remaining,
                elements: self.elements,
                max_hint: self.max_hint,
            },
        )
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, A::Error> {
        self.inner.struct_variant(
            fields,
            DepthVisitor {
                visitor,
                remaining: self.remaining,
                elements: self.elements,
                max_hint: self.max_hint,
            },
        )
    }
}

impl<'de, D: de::Deserializer<'de>> de::Deserializer<'de> for DepthLimitedDeserializer<D> {
    type Error = D::Error;

    #[rustfmt::skip]
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_any(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_bool(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_i8(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_i16(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_i32(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_i64(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_u8(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_u16(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_u32(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_u64(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_f32(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_f64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_f64(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_char(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_str(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_string(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_bytes(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_byte_buf(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_option(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_unit(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_unit_struct(name, visitor)
    }

    #[rustfmt::skip]
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_newtype_struct(name, visitor)
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        let _guard = self.enter_depth()?;
        self.inner.deserialize_seq(DepthVisitor {
            visitor,
            remaining: Rc::clone(&self.remaining),
            elements: Rc::clone(&self.elements),
            max_hint: self.max_hint,
        })
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        let _guard = self.enter_depth()?;
        self.inner.deserialize_tuple(
            len,
            DepthVisitor {
                visitor,
                remaining: Rc::clone(&self.remaining),
                elements: Rc::clone(&self.elements),
                max_hint: self.max_hint,
            },
        )
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        let _guard = self.enter_depth()?;
        self.inner.deserialize_tuple_struct(
            name,
            len,
            DepthVisitor {
                visitor,
                remaining: Rc::clone(&self.remaining),
                elements: Rc::clone(&self.elements),
                max_hint: self.max_hint,
            },
        )
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        let _guard = self.enter_depth()?;
        self.inner.deserialize_map(DepthVisitor {
            visitor,
            remaining: Rc::clone(&self.remaining),
            elements: Rc::clone(&self.elements),
            max_hint: self.max_hint,
        })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        let _guard = self.enter_depth()?;
        self.inner.deserialize_struct(
            name,
            fields,
            DepthVisitor {
                visitor,
                remaining: Rc::clone(&self.remaining),
                elements: Rc::clone(&self.elements),
                max_hint: self.max_hint,
            },
        )
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        let _guard = self.enter_depth()?;
        self.inner.deserialize_enum(
            name,
            variants,
            DepthVisitor {
                visitor,
                remaining: Rc::clone(&self.remaining),
                elements: Rc::clone(&self.elements),
                max_hint: self.max_hint,
            },
        )
    }

    #[rustfmt::skip]
    fn deserialize_identifier<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_identifier(visitor)
    }

    #[rustfmt::skip]
    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.inner.deserialize_ignored_any(visitor)
    }

    #[rustfmt::skip]
    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }
}

impl<D> DepthLimitedDeserializer<D> {
    pub(crate) fn enter_depth<E>(&self) -> Result<plugins::DepthGuard, E>
    where
        E: de::Error,
    {
        if self.remaining.get() == 0 {
            return Err(E::custom("the bytes nest containers too deeply"));
        }
        self.remaining.set(self.remaining.get().saturating_sub(1));
        Ok(plugins::DepthGuard::new(Rc::clone(&self.remaining)))
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::Condition;
    use serde::Deserialize;

    use super::{DepthLimitedDeserializer, MAX_DEPTH};

    #[test]
    fn test_usage() {
        let shallow = Condition::Not(Box::new(Condition::True));
        let bytes = postcard::to_allocvec(&shallow).unwrap();
        let mut deserializer = postcard::Deserializer::from_bytes(&bytes);
        let read: Condition =
            Condition::deserialize(DepthLimitedDeserializer::new(&mut deserializer)).unwrap();
        assert_eq!(read, shallow);

        let mut hostile = vec![bytes[0]; 4 * MAX_DEPTH];
        hostile.push(bytes[1]);
        let mut hostile_deserializer = postcard::Deserializer::from_bytes(&hostile);
        let refused =
            Condition::deserialize(DepthLimitedDeserializer::new(&mut hostile_deserializer));
        assert!(refused.is_err(), "nesting past the limit is refused");
    }
}
