use super::{
    error::{VmError, VmResult},
    limits::Limits,
    value::Value,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Environment {
    values: BTreeMap<String, Value>,
}
impl Environment {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.values.get(name)
    }
    pub fn declare(&mut self, name: String, value: Value, limits: &Limits) -> VmResult<()> {
        if self.values.contains_key(&name) {
            return Err(VmError::DuplicateVariable(name));
        }
        if self.values.len() >= limits.max_variables {
            return Err(VmError::ResourceLimit {
                resource: "variable",
                limit: limits.max_variables,
            });
        }
        self.values.insert(name, value);
        Ok(())
    }
    pub fn store(&mut self, name: &str, value: Value) -> VmResult<()> {
        let slot = self
            .values
            .get_mut(name)
            .ok_or_else(|| VmError::UnknownVariable(name.to_owned()))?;
        *slot = value;
        Ok(())
    }
    pub fn snapshot(&self) -> BTreeMap<String, Value> {
        self.values.clone()
    }
}
