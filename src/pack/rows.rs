//! The number of serialized rows determines capacity, so unused
//! slots cannot hold hidden items and the equipped bag cannot get out of sync.
use super::Row;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, SeqAccess, Visitor},
    ser::SerializeTuple,
};
use std::ops::{Deref, DerefMut};

pub(super) const MAX_ROWS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows<const BASE: usize> {
    rows: [Row; MAX_ROWS],
    len: usize,
}

impl<const BASE: usize> Default for Rows<BASE> {
    fn default() -> Self {
        Self {
            rows: Default::default(),
            len: BASE,
        }
    }
}

impl<const BASE: usize> Rows<BASE> {
    fn allowed(n: usize) -> bool {
        n == BASE || n == MAX_ROWS || (BASE == 4 && n == 5)
    }
    pub(super) fn resize(&mut self, n: usize) {
        assert!(Self::allowed(n));
        self.rows[n..].fill(Row::default());
        self.len = n;
    }
}

impl<const BASE: usize> Deref for Rows<BASE> {
    type Target = [Row];
    fn deref(&self) -> &[Row] {
        &self.rows[..self.len]
    }
}
impl<const BASE: usize> DerefMut for Rows<BASE> {
    fn deref_mut(&mut self) -> &mut [Row] {
        &mut self.rows[..self.len]
    }
}

impl<const BASE: usize> Serialize for Rows<BASE> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut tuple = serializer.serialize_tuple(self.len)?;
        for row in self.iter() {
            tuple.serialize_element(row)?;
        }
        tuple.end()
    }
}
impl<'de, const BASE: usize> Deserialize<'de> for Rows<BASE> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ReadRows<const BASE: usize>;
        impl<'de, const N: usize> Visitor<'de> for ReadRows<N> {
            type Value = Rows<N>;
            fn expecting(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
                out.write_str(if N == 4 {
                    "4 to 6 inventory rows"
                } else {
                    "3 or 6 chest rows"
                })
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut data = Rows::default();
                let mut n = 0;
                while let Some(row) = seq.next_element()? {
                    if n == MAX_ROWS {
                        return Err(Error::invalid_length(n + 1, &self));
                    }
                    data.rows[n] = row;
                    n += 1;
                }
                if !Rows::<N>::allowed(n) {
                    return Err(Error::invalid_length(n, &self));
                }
                data.len = n;
                Ok(data)
            }
        }
        deserializer.deserialize_tuple(MAX_ROWS, ReadRows::<BASE>)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        pack::{Chest, Pack, Row},
        world::Block::*,
    };
    use serde::Serialize;

    #[test]
    fn row_tuples_roundtrip_and_bad_capacities_are_rejected() {
        #[derive(Serialize)]
        struct RowTuple<const N: usize>(
            #[serde(bound(serialize = "[Row; N]: Serialize"))] [Row; N],
        );
        fn encoded<const N: usize>() -> String
        where
            [Row; N]: Serialize,
        {
            ron::to_string(&RowTuple([Row::default(); N])).unwrap()
        }
        let inventory = encoded::<4>();
        let chest = encoded::<3>();
        assert_eq!(ron::from_str::<Pack>(&inventory).unwrap(), Pack::default());
        assert_eq!(ron::from_str::<Chest>(&chest).unwrap(), Chest::default());
        assert_eq!(ron::to_string(&Pack::default()).unwrap(), inventory);
        assert_eq!(ron::to_string(&Chest::default()).unwrap(), chest);
        assert!(ron::from_str::<Pack>(&chest).is_err());
        assert!(ron::from_str::<Chest>(&inventory).is_err());
        assert!(ron::from_str::<Chest>(&encoded::<5>()).is_err());
        assert!(ron::from_str::<Pack>(&encoded::<7>()).is_err());
        let five = ron::from_str::<Pack>(&encoded::<5>()).unwrap();
        assert_eq!(five.backpack(), Some(SmallBackpack));
        let six = ron::from_str::<Pack>(&encoded::<6>()).unwrap();
        assert_eq!(six.backpack(), Some(LargeBackpack));
    }
}
