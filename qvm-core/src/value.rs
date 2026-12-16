use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value { Int(i64), Bool(bool), String(String), Array(Vec<Value>), Map(BTreeMap<String, Value>), Null }

impl Value {
    pub fn kind(&self) -> &'static str {
        match self { Self::Int(_) => "integer", Self::Bool(_) => "boolean", Self::String(_) => "string", Self::Array(_) => "array", Self::Map(_) => "map", Self::Null => "null" }
    }
    pub fn as_int(&self) -> Option<i64> { if let Self::Int(v) = self { Some(*v) } else { None } }
    pub fn as_bool(&self) -> Option<bool> { if let Self::Bool(v) = self { Some(*v) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Self::String(v) = self { Some(v) } else { None } }
    pub fn estimated_size(&self) -> usize {
        match self { Self::Int(_) | Self::Bool(_) | Self::Null => 8,
            Self::String(v) => v.len(), Self::Array(v) => v.iter().map(Self::estimated_size).sum(),
            Self::Map(v) => v.iter().map(|(k, x)| k.len() + x.estimated_size()).sum() }
    }
}
