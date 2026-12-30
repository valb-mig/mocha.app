pub mod blend;
pub mod board;
pub mod idea;
pub mod motion;

use serde_json::{Map, Value};

pub fn put(map: &mut Value, key: &str, value: Option<impl Into<Value>>) {
    if let Some(value) = value {
        map[key] = value.into();
    }
}

pub fn list(values: impl Iterator<Item = Value>) -> Value {
    Value::Array(values.collect())
}

pub fn merge(into: &mut Value, from: Value) {
    if let (Value::Object(into), Value::Object(from)) = (into, from) {
        into.extend::<Map<String, Value>>(from);
    }
}
