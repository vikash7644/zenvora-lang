use super::{
    error::{VmError, VmResult},
    limits::{Limits, MAX_VALUE_DEPTH},
    value::Value,
};
use std::collections::BTreeMap;

/// Variable storage with lexical scopes for nested QVM activations.
///
/// The root map is the program scope. Each entered scope may shadow names in
/// its parent; stores always update the nearest declaration.
#[derive(Debug, Clone, Default)]
pub struct Environment {
    values: BTreeMap<String, Value>,
    scopes: Vec<BTreeMap<String, Value>>,
}

impl Environment {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.values.len() + self.scopes.iter().map(BTreeMap::len).sum::<usize>()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.scopes.iter().all(BTreeMap::is_empty)
    }

    pub fn scope_depth(&self) -> usize {
        self.scopes.len()
    }

    pub fn enter_scope(&mut self) {
        self.scopes.push(BTreeMap::new());
    }

    pub fn leave_scope(&mut self) -> VmResult<()> {
        self.scopes
            .pop()
            .map(|_| ())
            .ok_or_else(|| VmError::InvalidProgram("cannot leave the root variable scope".into()))
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .or_else(|| self.values.get(name))
    }

    pub fn declare(&mut self, name: String, value: Value, limits: &Limits) -> VmResult<()> {
        let current = self.scopes.last().unwrap_or(&self.values);
        if current.contains_key(&name) {
            return Err(VmError::DuplicateVariable(name));
        }
        if self.len() >= limits.max_variables {
            return Err(VmError::ResourceLimit {
                resource: "variable",
                limit: limits.max_variables,
            });
        }
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        } else {
            self.values.insert(name, value);
        }
        Ok(())
    }

    pub fn store(&mut self, name: &str, value: Value) -> VmResult<()> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                *slot = value;
                return Ok(());
            }
        }
        let slot = self
            .values
            .get_mut(name)
            .ok_or_else(|| VmError::UnknownVariable(name.to_owned()))?;
        *slot = value;
        Ok(())
    }

    /// Mutate an indexed array element or map entry in the nearest visible binding.
    pub fn set_index(
        &mut self,
        name: &str,
        index: Value,
        value: Value,
        limits: &Limits,
        ip: usize,
    ) -> VmResult<()> {
        let current = self
            .get(name)
            .cloned()
            .ok_or_else(|| VmError::UnknownVariable(name.to_owned()))?;
        let mut updated = current;
        match (&mut updated, index) {
            (Value::Array(items), Value::Int(index)) if index >= 0 => {
                if items.len() > limits.max_array_items {
                    return Err(VmError::ResourceLimit {
                        resource: "array items",
                        limit: limits.max_array_items,
                    });
                }
                let slot = items
                    .get_mut(usize::try_from(index).map_err(|_| {
                        VmError::InvalidProgram(format!("array index {index} out of bounds"))
                    })?)
                    .ok_or_else(|| {
                        VmError::InvalidProgram(format!("array index {index} out of bounds"))
                    })?;
                *slot = value;
            }
            (Value::Array(_), Value::Int(index)) => {
                return Err(VmError::InvalidProgram(format!(
                    "array index {index} out of bounds"
                )));
            }
            (Value::Array(_), other) => {
                return Err(VmError::TypeError {
                    expected: "integer array index",
                    found: other.kind(),
                    ip,
                });
            }
            (Value::Map(items), Value::String(key)) => {
                if key.len() > limits.max_string_bytes {
                    return Err(VmError::ResourceLimit {
                        resource: "map key bytes",
                        limit: limits.max_string_bytes,
                    });
                }
                if !items.contains_key(&key) && items.len() >= limits.max_array_items {
                    return Err(VmError::ResourceLimit {
                        resource: "map entries",
                        limit: limits.max_array_items,
                    });
                }
                items.insert(key, value);
            }
            (Value::Map(_), other) => {
                return Err(VmError::TypeError {
                    expected: "string map key",
                    found: other.kind(),
                    ip,
                });
            }
            (other, _) => {
                return Err(VmError::TypeError {
                    expected: "array or map",
                    found: other.kind(),
                    ip,
                });
            }
        }

        let (updated_size, nesting_depth) = updated.estimated_size_and_depth();
        if nesting_depth > MAX_VALUE_DEPTH {
            return Err(VmError::ResourceLimit {
                resource: "value nesting depth",
                limit: MAX_VALUE_DEPTH,
            });
        }
        if updated_size > limits.max_string_bytes {
            return Err(VmError::ResourceLimit {
                resource: "value bytes",
                limit: limits.max_string_bytes,
            });
        }
        self.store(name, updated)
    }

    /// Return the visible variable view, with inner declarations shadowing
    /// outer declarations of the same name.
    pub fn snapshot(&self) -> BTreeMap<String, Value> {
        let mut visible = self.values.clone();
        for scope in &self.scopes {
            visible.extend(
                scope
                    .iter()
                    .map(|(name, value)| (name.clone(), value.clone())),
            );
        }
        visible
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inner_scope_shadows_outer_value_and_restores_it_on_exit() {
        let mut env = Environment::new();
        let limits = Limits::default();
        env.declare("item".into(), Value::Int(1), &limits).unwrap();
        env.enter_scope();
        env.declare("item".into(), Value::Int(2), &limits).unwrap();
        assert_eq!(env.get("item"), Some(&Value::Int(2)));
        env.leave_scope().unwrap();
        assert_eq!(env.get("item"), Some(&Value::Int(1)));
    }

    #[test]
    fn store_updates_nearest_declaration_without_mutating_parent() {
        let mut env = Environment::new();
        let limits = Limits::default();
        env.declare("count".into(), Value::Int(1), &limits).unwrap();
        env.enter_scope();
        env.declare("count".into(), Value::Int(2), &limits).unwrap();
        env.store("count", Value::Int(3)).unwrap();
        assert_eq!(env.get("count"), Some(&Value::Int(3)));
        env.leave_scope().unwrap();
        assert_eq!(env.get("count"), Some(&Value::Int(1)));
    }

    #[test]
    fn variable_limit_counts_all_active_scopes() {
        let mut env = Environment::new();
        let mut limits = Limits::default();
        limits.max_variables = 1;
        env.declare("global".into(), Value::Int(1), &limits)
            .unwrap();
        env.enter_scope();
        assert_eq!(
            env.declare("local".into(), Value::Int(2), &limits),
            Err(VmError::ResourceLimit {
                resource: "variable",
                limit: 1,
            })
        );
    }

    #[test]
    fn indexed_map_key_limit_is_checked_before_mutation() {
        let mut env = Environment::new();
        let mut limits = Limits::default();
        limits.max_string_bytes = 7;
        env.declare("profile".into(), Value::Map(BTreeMap::new()), &limits)
            .unwrap();
        assert_eq!(
            env.set_index(
                "profile",
                Value::String("long-key".into()),
                Value::Int(1),
                &limits,
                12
            ),
            Err(VmError::ResourceLimit {
                resource: "map key bytes",
                limit: 7
            })
        );
        assert_eq!(env.get("profile"), Some(&Value::Map(BTreeMap::new())));
    }

    #[test]
    fn indexed_assignment_cannot_create_excessive_value_nesting() {
        let mut env = Environment::new();
        let limits = Limits::default();
        let mut nested = Value::Null;
        for _ in 0..MAX_VALUE_DEPTH {
            nested = Value::Array(vec![nested]);
        }
        env.declare("nested".into(), Value::Array(vec![Value::Null]), &limits)
            .unwrap();
        let error = env
            .set_index("nested", Value::Int(0), nested, &limits, 0)
            .unwrap_err();
        assert_eq!(
            error,
            VmError::ResourceLimit {
                resource: "value nesting depth",
                limit: MAX_VALUE_DEPTH,
            }
        );
        assert_eq!(env.get("nested"), Some(&Value::Array(vec![Value::Null])));
    }

    #[test]
    fn root_scope_cannot_be_popped() {
        let mut env = Environment::new();
        assert!(matches!(env.leave_scope(), Err(VmError::InvalidProgram(_))));
    }
}
