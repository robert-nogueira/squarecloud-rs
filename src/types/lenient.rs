//! Deserializers for fields the API types more loosely than this crate's
//! public structs. Each one keeps the public type and maps what the API may
//! send onto it.

use serde::{Deserialize, Deserializer};

/// A latency in whole milliseconds. The API sends a float, or `null` when
/// the window had no requests; floats are rounded and `null` becomes 0.
pub(crate) fn millis<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<u32, D::Error> {
    let value = Option::<f64>::deserialize(d)?.unwrap_or(0.0);
    Ok(value.round().clamp(0.0, f64::from(u32::MAX)) as u32)
}

/// A string the API may send as `null`, which becomes an empty string.
pub(crate) fn string_or_empty<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

/// A `[received, sent]` pair from a list of any length: missing entries are
/// 0 and extra ones are ignored.
pub(crate) fn pair<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<[u64; 2], D::Error> {
    let values = Option::<Vec<u64>>::deserialize(d)?.unwrap_or_default();
    Ok([
        values.first().copied().unwrap_or(0),
        values.get(1).copied().unwrap_or(0),
    ])
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    #[derive(Deserialize)]
    struct Millis(#[serde(deserialize_with = "super::millis")] u32);

    #[derive(Deserialize)]
    struct Text(#[serde(deserialize_with = "super::string_or_empty")] String);

    #[derive(Deserialize)]
    struct Pair(#[serde(deserialize_with = "super::pair")] [u64; 2]);

    fn millis(v: serde_json::Value) -> u32 {
        serde_json::from_value::<Millis>(v).unwrap().0
    }

    fn pair(v: serde_json::Value) -> [u64; 2] {
        serde_json::from_value::<Pair>(v).unwrap().0
    }

    #[test]
    fn millis_rounds_floats_and_maps_null_to_zero() {
        assert_eq!(millis(json!(12)), 12);
        assert_eq!(millis(json!(12.4)), 12);
        assert_eq!(millis(json!(12.5)), 13);
        assert_eq!(millis(json!(null)), 0);
        assert_eq!(millis(json!(-3.0)), 0);
        assert_eq!(millis(json!(1e12)), u32::MAX);
    }

    #[test]
    fn millis_rejects_a_string() {
        assert!(serde_json::from_value::<Millis>(json!("12")).is_err());
    }

    #[test]
    fn string_or_empty_maps_null_to_empty() {
        let text = |v| serde_json::from_value::<Text>(v).unwrap().0;
        assert_eq!(text(json!("GET")), "GET");
        assert_eq!(text(json!(null)), "");
    }

    #[test]
    fn pair_pads_and_truncates() {
        assert_eq!(pair(json!([1, 2])), [1, 2]);
        assert_eq!(pair(json!([1])), [1, 0]);
        assert_eq!(pair(json!([])), [0, 0]);
        assert_eq!(pair(json!([1, 2, 3])), [1, 2]);
        assert_eq!(pair(json!(null)), [0, 0]);
    }
}
