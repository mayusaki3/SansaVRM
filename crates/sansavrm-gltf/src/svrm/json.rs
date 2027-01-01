//! JSON構文、重複キー、非有限値、深さ・要素数を検査するVisitor。
use super::{SvrmReadLimits, container::Failure, report::*};
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use std::fmt;

struct Budget<'a> {
    limits: &'a SvrmReadLimits,
    entries: usize,
    failure: Option<Failure>,
}
struct Seed<'a, 'b> {
    budget: &'a mut Budget<'b>,
    depth: usize,
    path: String,
}

/// JSON Pointer のトークンをエスケープして結合する。
pub(super) fn pointer(base: &str, key: &str) -> String {
    format!("{base}/{}", key.replace('~', "~0").replace('/', "~1"))
}
impl Budget<'_> {
    fn check<E: de::Error>(
        &mut self,
        name: &'static str,
        ceiling: usize,
        measured: usize,
    ) -> Result<(), E> {
        if measured > ceiling {
            self.failure = Some((
                StageOutcome::LimitExceeded,
                SvrmReadDiagnostic::limited(Stage::Json, name, ceiling, measured),
            ));
            return Err(E::custom("JSON budget exceeded"));
        }
        Ok(())
    }
    fn entry<E: de::Error>(&mut self) -> Result<(), E> {
        self.entries = self.entries.saturating_add(1);
        self.check(
            "max_json_entries",
            self.limits.max_json_entries,
            self.entries,
        )
    }
}
impl<'de> DeserializeSeed<'de> for Seed<'_, '_> {
    type Value = Value;
    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        self.budget.check(
            "max_json_depth",
            self.budget.limits.max_json_depth,
            self.depth,
        )?;
        deserializer.deserialize_any(self)
    }
}
impl<'de> Visitor<'de> for Seed<'_, '_> {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JSON value")
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Value, E> {
        Ok(Value::from(v))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Value, E> {
        Ok(Value::from(v))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Value, E> {
        serde_json::Number::from_f64(v)
            .map(Value::Number)
            .ok_or_else(|| E::custom("number out of range"))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.into()))
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }
    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_none<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut output = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            let path = pointer(&self.path, &key);
            if output.contains_key(&key) {
                self.budget.failure = Some((
                    StageOutcome::Fail,
                    SvrmReadDiagnostic::new(
                        Stage::Json,
                        "READ_JSON_DUPLICATE_KEY",
                        Location::json(path),
                        "duplicate object key",
                    ),
                ));
                return Err(de::Error::custom("duplicate object key"));
            }
            self.budget.entry()?;
            let value = map.next_value_seed(Seed {
                budget: self.budget,
                depth: self.depth + 1,
                path,
            })?;
            output.insert(key, value);
        }
        Ok(Value::Object(output))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut output = Vec::new();
        while let Some(value) = seq.next_element_seed(ArrayEntry {
            seed: Seed {
                budget: self.budget,
                depth: self.depth + 1,
                path: pointer(&self.path, &output.len().to_string()),
            },
        })? {
            output.push(value);
        }
        Ok(Value::Array(output))
    }
}
struct ArrayEntry<'a, 'b> {
    seed: Seed<'a, 'b>,
}
impl<'de> DeserializeSeed<'de> for ArrayEntry<'_, '_> {
    type Value = Value;
    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        self.seed.budget.entry()?;
        self.seed.deserialize(d)
    }
}
/// UTF-8の単一JSON objectを読み取る。元データの補完を行わない。
pub(super) fn parse(bytes: &[u8], limits: &SvrmReadLimits) -> Result<Value, Failure> {
    let text = std::str::from_utf8(bytes).map_err(|err| {
        (
            StageOutcome::Fail,
            SvrmReadDiagnostic::new(
                Stage::Json,
                "READ_JSON_ENCODING",
                Location::default(),
                err.to_string(),
            ),
        )
    })?;
    let mut budget = Budget {
        limits,
        entries: 0,
        failure: None,
    };
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let value = Seed {
        budget: &mut budget,
        depth: 1,
        path: String::new(),
    }
    .deserialize(&mut deserializer)
    .and_then(|value| {
        deserializer.end()?;
        Ok(value)
    });
    let value = value.map_err(|error| {
        budget.failure.unwrap_or_else(|| {
            let code = if error.to_string().starts_with("number out of range") {
                "READ_JSON_NUMBER"
            } else {
                "READ_JSON_SYNTAX"
            };
            (
                StageOutcome::Fail,
                SvrmReadDiagnostic::new(Stage::Json, code, Location::default(), error.to_string()),
            )
        })
    })?;
    if !value.is_object() {
        return Err((
            StageOutcome::Fail,
            SvrmReadDiagnostic::new(
                Stage::Json,
                "READ_JSON_ROOT",
                Location::json(""),
                "GLB JSON root must be an object",
            ),
        ));
    }
    Ok(value)
}
