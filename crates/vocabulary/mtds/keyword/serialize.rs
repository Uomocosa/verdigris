use crate::logic;
use serde::ser::SerializeStruct;

pub fn serialize<S>(keyword: &logic::Keyword, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let mut state = serializer.serialize_struct("Keyword", 3)?;
    state.serialize_field("id", &keyword.id)?;
    state.serialize_field("abilities", &keyword.abilities)?;
    state.serialize_field("redundant", &keyword.is_redundant())?;
    state.end()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use serde::ser::SerializeStruct;

    use crate::logic;
    use crate::terms;

    use super::serialize;

    #[test]
    fn test_usage() {
        struct Recorder {
            fields: Rc<RefCell<Vec<&'static str>>>,
        }

        struct FieldNames {
            fields: Rc<RefCell<Vec<&'static str>>>,
        }

        impl SerializeStruct for FieldNames {
            type Ok = Rc<RefCell<Vec<&'static str>>>;
            type Error = serde::de::value::Error;

            fn serialize_field<T: ?Sized + serde::Serialize>(
                &mut self,
                key: &'static str,
                _value: &T,
            ) -> Result<(), Self::Error> {
                self.fields.borrow_mut().push(key);
                Ok(())
            }

            fn end(self) -> Result<Self::Ok, Self::Error> {
                Ok(self.fields)
            }
        }

        #[rustfmt::skip]
        impl serde::Serializer for &Recorder {
            type Ok = Rc<RefCell<Vec<&'static str>>>;
            type Error = serde::de::value::Error;
            type SerializeSeq = serde::ser::Impossible<Self::Ok, Self::Error>;
            type SerializeTuple = serde::ser::Impossible<Self::Ok, Self::Error>;
            type SerializeTupleStruct = serde::ser::Impossible<Self::Ok, Self::Error>;
            type SerializeTupleVariant = serde::ser::Impossible<Self::Ok, Self::Error>;
            type SerializeMap = serde::ser::Impossible<Self::Ok, Self::Error>;
            type SerializeStruct = FieldNames;
            type SerializeStructVariant = serde::ser::Impossible<Self::Ok, Self::Error>;
            fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct, Self::Error> { Ok(FieldNames { fields: Rc::clone(&self.fields) }) }
            fn serialize_bool(self, _v: bool) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_i8(self, _v: i8) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_i16(self, _v: i16) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_i32(self, _v: i32) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_i64(self, _v: i64) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_u8(self, _v: u8) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_u16(self, _v: u16) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_u32(self, _v: u32) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_u64(self, _v: u64) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_f32(self, _v: f32) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_f64(self, _v: f64) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_char(self, _v: char) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_str(self, _v: &str) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_bytes(self, _v: &[u8]) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_none(self) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_unit(self) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_unit_struct(self, _n: &'static str) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_seq(self, _l: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_tuple(self, _l: usize) -> Result<Self::SerializeTuple, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_map(self, _l: Option<usize>) -> Result<Self::SerializeMap, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_some<T: ?Sized + serde::Serialize>(self, _v: &T) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_newtype_struct<T: ?Sized + serde::Serialize>(self, _n: &'static str, _v: &T) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_unit_variant(self, _n: &'static str, _i: u32, _v: &'static str) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_newtype_variant<T: ?Sized + serde::Serialize>(self, _n: &'static str, _i: u32, _v: &'static str, _value: &T) -> Result<Self::Ok, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_tuple_struct(self, _n: &'static str, _l: usize) -> Result<Self::SerializeTupleStruct, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_tuple_variant(self, _n: &'static str, _i: u32, _v: &'static str, _l: usize) -> Result<Self::SerializeTupleVariant, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
            fn serialize_struct_variant(self, _n: &'static str, _i: u32, _v: &'static str, _l: usize) -> Result<Self::SerializeStructVariant, Self::Error> { Err(serde::de::Error::custom("unused in this test")) }
        }

        let keyword =
            logic::Keyword::from_plain(terms::KeywordId("test/serialize"), vec![]).redundant();
        let recorder = Recorder {
            fields: Rc::new(RefCell::new(Vec::new())),
        };
        let fields = serialize(&keyword, &recorder).unwrap();
        assert_eq!(*fields.borrow(), ["id", "abilities", "redundant"]);
    }
}
