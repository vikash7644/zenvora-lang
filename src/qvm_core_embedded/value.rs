use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    String(String),
    Array(Vec<Value>),
    Map(BTreeMap<String, Value>),
    Null,
}

impl Value {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Int(_) => "integer",
            Self::Bool(_) => "boolean",
            Self::String(_) => "string",
            Self::Array(_) => "array",
            Self::Map(_) => "map",
            Self::Null => "null",
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        if let Self::Int(v) = self {
            Some(*v)
        } else {
            None
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(v) = self {
            Some(*v)
        } else {
            None
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Computes a saturating byte estimate and maximum nesting depth without
    /// recursion. Values can be supplied by untrusted bytecode/program builders;
    /// recursive accounting could otherwise overflow the host call stack.
    pub fn estimated_size_and_depth(&self) -> (usize, usize) {
        let mut total = 0usize;
        let mut max_depth = 0usize;
        let mut pending = vec![(self, 1usize)];

        while let Some((value, depth)) = pending.pop() {
            max_depth = max_depth.max(depth);
            match value {
                Self::Int(_) | Self::Bool(_) | Self::Null => {
                    total = total.saturating_add(8);
                }
                Self::String(text) => {
                    total = total.saturating_add(text.len());
                }
                Self::Array(values) => {
                    pending.extend(values.iter().map(|item| (item, depth.saturating_add(1))));
                }
                Self::Map(values) => {
                    for (key, item) in values {
                        total = total.saturating_add(key.len());
                        pending.push((item, depth.saturating_add(1)));
                    }
                }
            }
        }

        (total, max_depth)
    }

    pub fn estimated_size(&self) -> usize {
        self.estimated_size_and_depth().0
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(v) => write!(f, "{v}"),
            Self::Bool(v) => write!(f, "{v}"),
            Self::String(v) => f.write_str(v),
            Self::Null => f.write_str("null"),
            Self::Array(items) => {
                f.write_str("[")?;
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{item}")?;
                }
                f.write_str("]")
            }
            Self::Map(items) => {
                f.write_str("{")?;
                for (index, (key, value)) in items.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{key}: {value}")?;
                }
                f.write_str("}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Value;

    #[test]
    fn size_and_depth_accounting_handles_deep_values_iteratively() {
        let mut value = Value::Null;
        for _ in 0..512 {
            value = Value::Array(vec![value]);
        }
        let (size, depth) = value.estimated_size_and_depth();
        assert_eq!(size, 8);
        assert_eq!(depth, 513);
    }
}
