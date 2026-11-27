pub mod enum_map {
    use std::collections::HashMap;
    use std::fmt::Debug;
    use std::hash::Hash;
    use enum_map::{Enum, EnumMap};
    use serde::{Deserialize, Serialize};
    use serde::de::Error;
    use strum::IntoEnumIterator;
    
    pub fn serialize<K, V, S>(map: &EnumMap<K, V>, serializer: S) -> Result<S::Ok, S::Error>
    where
        K: Enum + IntoEnumIterator + Copy + Eq + Hash + Serialize,
        V: Serialize,
        S: serde::Serializer,
    {
        let as_hash_map: HashMap<K, &V> = K::iter()
            .map(|key| (key, &map[key]))
            .collect();
        
        as_hash_map.serialize(serializer)
    }
    
    pub fn deserialize<'de, K, V, D>(deserializer: D) -> Result<EnumMap<K, V>, D::Error>
    where
        K: Enum + IntoEnumIterator + Copy + Eq + Hash + Debug + Deserialize<'de>,
        V: Deserialize<'de>,
        D: serde::Deserializer<'de>,
    {
        let mut as_hash_map = HashMap::<K, V>::deserialize(deserializer)?;
        
        for key in K::iter() {
            if !as_hash_map.contains_key(&key) {
                return Err(D::Error::custom(format!(
                    "Missing enum map entry for `{:?}`",
                    key
                )));
            }
        }
        
        let map = EnumMap::from_fn(|key| {
            as_hash_map
                .remove(&key)
                .expect("All enum map entries were validated before constructing EnumMap")
        });
        
        Ok(map)
    }
}
