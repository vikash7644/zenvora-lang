use super::{
    call_stack::{CallFrame, CallStack},
    environment::Environment,
    error::{VmError, VmResult},
    gas::GasMeter,
    instruction::Instruction,
    limits::Limits,
    stack::ValueStack,
    value::Value,
    verifier::VerifiedProgram,
};

#[derive(Debug, Clone)]
pub struct Execution {
    pub output: Vec<String>,
    pub variables: std::collections::BTreeMap<String, Value>,
    pub steps: u64,
    pub gas_used: u64,
}

pub struct Vm {
    limits: Limits,
}
impl Default for Vm {
    fn default() -> Self {
        Self::new(Limits::default())
    }
}
impl Vm {
    pub fn new(limits: Limits) -> Self {
        Self { limits }
    }
    pub fn limits(&self) -> &Limits {
        &self.limits
    }
    pub fn execute(&self, program: &VerifiedProgram) -> VmResult<Execution> {
        let code = &program.program().instructions;
        if code.len() > self.limits.max_instructions {
            return Err(VmError::ResourceLimit {
                resource: "program instructions",
                limit: self.limits.max_instructions,
            });
        }
        let mut stack = ValueStack::new();
        let mut env = Environment::new();
        let mut calls = CallStack::new(&self.limits);
        let mut call_arguments: Vec<Vec<Value>> = Vec::new();
        let mut output = Vec::new();
        let mut gas = GasMeter::new(self.limits.max_gas);
        let mut ip = program.program().entry;
        let mut steps = 0u64;
        while ip < code.len() {
            steps = steps.checked_add(1).ok_or(VmError::StepLimit {
                limit: self.limits.max_steps,
            })?;
            if steps > self.limits.max_steps {
                return Err(VmError::StepLimit {
                    limit: self.limits.max_steps,
                });
            }
            gas.charge(1)?;
            let current = ip;
            ip += 1;
            match &code[current] {
                Instruction::Constant(value) => stack.push(value.clone(), &self.limits, current)?,
                Instruction::Load(name) => stack.push(
                    env.get(name)
                        .cloned()
                        .ok_or_else(|| VmError::UnknownVariable(name.clone()))?,
                    &self.limits,
                    current,
                )?,
                Instruction::Argument(index) => {
                    let value = call_arguments
                        .last()
                        .and_then(|args| args.get(*index))
                        .cloned()
                        .ok_or_else(|| {
                            VmError::InvalidProgram(format!(
                                "argument index {index} is unavailable"
                            ))
                        })?;
                    stack.push(value, &self.limits, current)?;
                }
                Instruction::Call {
                    target,
                    argument_count,
                }
                | Instruction::CallVoid {
                    target,
                    argument_count,
                } => {
                    let returns_value = matches!(&code[current], Instruction::Call { .. });
                    let mut args = Vec::with_capacity(*argument_count);
                    for _ in 0..*argument_count {
                        args.push(stack.pop(current)?);
                    }
                    args.reverse();
                    let stack_base = stack.len();
                    calls.push(CallFrame {
                        return_ip: ip,
                        stack_base,
                        local_base: env.len(),
                        argument_count: *argument_count,
                        returns_value,
                    })?;
                    call_arguments.push(args);
                    env.enter_scope();
                    ip = *target;
                }
                Instruction::Return => {
                    let frame = calls.current().ok_or_else(|| {
                        VmError::InvalidProgram(
                            "return executed without an active call frame".into(),
                        )
                    })?;
                    if !frame.returns_value {
                        return Err(VmError::InvalidProgram(
                            "value return used by a call that expects no value".into(),
                        ));
                    }
                    let result = stack.pop(current)?;
                    let frame = calls.pop()?;
                    env.leave_scope()?;
                    call_arguments.pop().ok_or_else(|| {
                        VmError::InvalidProgram("call arguments missing during return".into())
                    })?;
                    stack.truncate(frame.stack_base);
                    stack.push(result, &self.limits, current)?;
                    ip = frame.return_ip;
                }
                Instruction::ReturnVoid => {
                    let frame = calls.current().ok_or_else(|| {
                        VmError::InvalidProgram(
                            "return executed without an active call frame".into(),
                        )
                    })?;
                    if frame.returns_value {
                        return Err(VmError::InvalidProgram(
                            "void return used by a call that expects a value".into(),
                        ));
                    }
                    let frame = calls.pop()?;
                    env.leave_scope()?;
                    call_arguments.pop().ok_or_else(|| {
                        VmError::InvalidProgram("call arguments missing during return".into())
                    })?;
                    stack.truncate(frame.stack_base);
                    ip = frame.return_ip;
                }
                Instruction::Declare(name) => {
                    let value = stack.pop(current)?;
                    env.declare(name.clone(), value, &self.limits)?;
                }
                Instruction::Store(name) => {
                    let value = stack.pop(current)?;
                    env.store(name, value)?;
                }
                Instruction::Pop => {
                    stack.pop(current)?;
                }
                Instruction::Duplicate => {
                    let value = stack.peek(current)?.clone();
                    stack.push(value, &self.limits, current)?;
                }
                Instruction::Add
                | Instruction::Subtract
                | Instruction::Multiply
                | Instruction::Divide
                | Instruction::Remainder => {
                    let right = stack.pop(current)?;
                    let left = stack.pop(current)?;
                    if matches!(&code[current], Instruction::Add) {
                        if let (Some(a), Some(b)) = (left.as_str(), right.as_str()) {
                            let size = a
                                .len()
                                .checked_add(b.len())
                                .ok_or(VmError::ArithmeticOverflow("string concatenation"))?;
                            if size > self.limits.max_string_bytes {
                                return Err(VmError::ResourceLimit {
                                    resource: "string bytes",
                                    limit: self.limits.max_string_bytes,
                                });
                            }
                            stack.push(Value::String(format!("{a}{b}")), &self.limits, current)?;
                            continue;
                        }
                    }
                    let (Some(a), Some(b)) = (left.as_int(), right.as_int()) else {
                        return Err(VmError::TypeError {
                            expected: if matches!(&code[current], Instruction::Add) {
                                "integers or strings"
                            } else {
                                "integers"
                            },
                            found: if left.as_int().is_none() && left.as_str().is_none() {
                                left.kind()
                            } else {
                                right.kind()
                            },
                            ip: current,
                        });
                    };
                    let value = match &code[current] {
                        Instruction::Add => a
                            .checked_add(b)
                            .ok_or(VmError::ArithmeticOverflow("addition"))?,
                        Instruction::Subtract => a
                            .checked_sub(b)
                            .ok_or(VmError::ArithmeticOverflow("subtraction"))?,
                        Instruction::Multiply => a
                            .checked_mul(b)
                            .ok_or(VmError::ArithmeticOverflow("multiplication"))?,
                        Instruction::Divide => {
                            if b == 0 {
                                return Err(VmError::DivisionByZero);
                            } else {
                                a.checked_div(b)
                                    .ok_or(VmError::ArithmeticOverflow("division"))?
                            }
                        }
                        Instruction::Remainder => {
                            if b == 0 {
                                return Err(VmError::DivisionByZero);
                            } else {
                                a.checked_rem(b)
                                    .ok_or(VmError::ArithmeticOverflow("remainder"))?
                            }
                        }
                        _ => unreachable!(),
                    };
                    stack.push(Value::Int(value), &self.limits, current)?;
                }
                Instruction::Negate => {
                    let v = stack.pop(current)?;
                    let Some(n) = v.as_int() else {
                        return Err(VmError::TypeError {
                            expected: "integer",
                            found: v.kind(),
                            ip: current,
                        });
                    };
                    stack.push(
                        Value::Int(
                            n.checked_neg()
                                .ok_or(VmError::ArithmeticOverflow("negation"))?,
                        ),
                        &self.limits,
                        current,
                    )?;
                }
                Instruction::Equal | Instruction::NotEqual => {
                    let b = stack.pop(current)?;
                    let a = stack.pop(current)?;
                    let equal = a == b;
                    stack.push(
                        Value::Bool(if matches!(&code[current], Instruction::Equal) {
                            equal
                        } else {
                            !equal
                        }),
                        &self.limits,
                        current,
                    )?;
                }
                Instruction::Less
                | Instruction::LessEqual
                | Instruction::Greater
                | Instruction::GreaterEqual => {
                    let b = stack.pop(current)?;
                    let a = stack.pop(current)?;
                    let (Some(x), Some(y)) = (a.as_int(), b.as_int()) else {
                        return Err(VmError::TypeError {
                            expected: "integers",
                            found: "non-integer",
                            ip: current,
                        });
                    };
                    let result = match &code[current] {
                        Instruction::Less => x < y,
                        Instruction::LessEqual => x <= y,
                        Instruction::Greater => x > y,
                        _ => x >= y,
                    };
                    stack.push(Value::Bool(result), &self.limits, current)?;
                }
                Instruction::Not => {
                    let v = stack.pop(current)?;
                    let Some(b) = v.as_bool() else {
                        return Err(VmError::TypeError {
                            expected: "boolean",
                            found: v.kind(),
                            ip: current,
                        });
                    };
                    stack.push(Value::Bool(!b), &self.limits, current)?;
                }
                Instruction::And | Instruction::Or => {
                    let b = stack.pop(current)?;
                    let a = stack.pop(current)?;
                    let (Some(x), Some(y)) = (a.as_bool(), b.as_bool()) else {
                        return Err(VmError::TypeError {
                            expected: "booleans",
                            found: "non-boolean",
                            ip: current,
                        });
                    };
                    stack.push(
                        Value::Bool(if matches!(&code[current], Instruction::And) {
                            x && y
                        } else {
                            x || y
                        }),
                        &self.limits,
                        current,
                    )?;
                }
                Instruction::MakeArray(count) => {
                    let mut values = Vec::with_capacity(*count);
                    for _ in 0..*count {
                        values.push(stack.pop(current)?);
                    }
                    values.reverse();
                    if values.len() > self.limits.max_array_items {
                        return Err(VmError::ResourceLimit {
                            resource: "array items",
                            limit: self.limits.max_array_items,
                        });
                    }
                    stack.push(Value::Array(values), &self.limits, current)?;
                }
                Instruction::MakeMap(count) => {
                    if count % 2 != 0 {
                        return Err(VmError::InvalidProgram("map expects alternating key/value pairs".into()));
                    }
                    let mut values = Vec::with_capacity(*count);
                    for _ in 0..*count {
                        values.push(stack.pop(current)?);
                    }
                    values.reverse();
                    let mut map = std::collections::BTreeMap::new();
                    let mut iter = values.into_iter();
                    while let Some(key) = iter.next() {
                        let Value::String(key) = key else {
                            return Err(VmError::TypeError {
                                expected: "string map key",
                                found: key.kind(),
                                ip: current,
                            });
                        };
                        let value = iter.next().ok_or_else(|| VmError::InvalidProgram("missing map value".into()))?;
                        map.insert(key, value);
                    }
                    if map.len() > self.limits.max_array_items {
                        return Err(VmError::ResourceLimit { resource: "map entries", limit: self.limits.max_array_items });
                    }
                    stack.push(Value::Map(map), &self.limits, current)?;
                }
                Instruction::Index => {
                    let index = stack.pop(current)?;
                    let collection = stack.pop(current)?;
                    let Value::Array(values) = collection else {
                        return Err(VmError::TypeError {
                            expected: "array",
                            found: collection.kind(),
                            ip: current,
                        });
                    };
                    let Some(i) = index.as_int() else {
                        return Err(VmError::TypeError {
                            expected: "integer index",
                            found: index.kind(),
                            ip: current,
                        });
                    };
                    if i < 0 {
                        return Err(VmError::InvalidProgram("negative array index".into()));
                    }
                    let value = values.get(i as usize).cloned().ok_or_else(|| {
                        VmError::InvalidProgram("array index out of bounds".into())
                    })?;
                    stack.push(value, &self.limits, current)?;
                }
                Instruction::Get => {
                    let key = stack.pop(current)?;
                    let collection = stack.pop(current)?;
                    let value = match (collection, key) {
                        (Value::Array(items), Value::Int(index)) if index >= 0 => items.get(index as usize).cloned().ok_or_else(|| VmError::InvalidProgram("array index out of bounds".into()))?,
                        (Value::Array(_), Value::Int(_)) => return Err(VmError::InvalidProgram("negative array index".into())),
                        (Value::Array(_), other) => return Err(VmError::TypeError { expected: "integer array index", found: other.kind(), ip: current }),
                        (Value::Map(items), Value::String(key)) => items.get(&key).cloned().ok_or_else(|| VmError::InvalidProgram("map key not found".into()))?,
                        (Value::Map(_), other) => return Err(VmError::TypeError { expected: "string map key", found: other.kind(), ip: current }),
                        (other, _) => return Err(VmError::TypeError { expected: "array or map", found: other.kind(), ip: current }),
                    };
                    stack.push(value, &self.limits, current)?;
                }
                Instruction::Contains => {
                    let needle = stack.pop(current)?;
                    let collection = stack.pop(current)?;
                    let found = match (collection, needle) {
                        (Value::Array(items), needle) => items.contains(&needle),
                        (Value::Map(items), Value::String(key)) => items.contains_key(&key),
                        (Value::Map(_), other) => return Err(VmError::TypeError { expected: "string map key", found: other.kind(), ip: current }),
                        (other, _) => return Err(VmError::TypeError { expected: "array or map", found: other.kind(), ip: current }),
                    };
                    stack.push(Value::Bool(found), &self.limits, current)?;
                }
                Instruction::Length => {
                    let value = stack.pop(current)?;
                    let length = match &value {
                        Value::String(text) => text.chars().count(),
                        Value::Array(items) => items.len(),
                        Value::Map(items) => items.len(),
                        _ => return Err(VmError::TypeError {
                            expected: "string, array, or map",
                            found: value.kind(),
                            ip: current,
                        }),
                    };
                    let length = i64::try_from(length)
                        .map_err(|_| VmError::ArithmeticOverflow("collection length"))?;
                    stack.push(Value::Int(length), &self.limits, current)?;
                }
                Instruction::SetIndex(name) => {
                    let value = stack.pop(current)?;
                    let index = stack.pop(current)?;
                    env.set_index(name, index, value, &self.limits, current)?;
                }
                Instruction::Jump(target) => {
                    ip = *target;
                }
                Instruction::JumpIfFalse(target) => {
                    let condition = stack.pop(current)?;
                    let Some(value) = condition.as_bool() else {
                        return Err(VmError::TypeError {
                            expected: "boolean",
                            found: condition.kind(),
                            ip: current,
                        });
                    };
                    if !value {
                        ip = *target;
                    }
                }
                Instruction::JumpIfFalseKeep(target) | Instruction::JumpIfTrueKeep(target) => {
                    let condition = stack.peek(current)?;
                    let Some(value) = condition.as_bool() else {
                        return Err(VmError::TypeError {
                            expected: "boolean",
                            found: condition.kind(),
                            ip: current,
                        });
                    };
                    let should_jump = match &code[current] {
                        Instruction::JumpIfFalseKeep(_) => !value,
                        Instruction::JumpIfTrueKeep(_) => value,
                        _ => unreachable!(),
                    };
                    if should_jump {
                        ip = *target;
                    }
                }
                Instruction::Print => {
                    let value = stack.pop(current)?;
                    output.push(value.to_string());
                }
                Instruction::Halt => break,
            }
        }
        Ok(Execution {
            output,
            variables: env.snapshot(),
            steps,
            gas_used: gas.consumed(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{verify, Program};
    use super::*;

    #[test]
    fn rejects_programs_over_configured_instruction_limit_before_execution() {
        let program = verify(Program::new(vec![Instruction::Halt, Instruction::Halt]))
            .expect("program should be structurally valid");
        let mut limits = Limits::default();
        limits.max_instructions = 1;

        let error = Vm::new(limits)
            .execute(&program)
            .expect_err("oversized program must be rejected");

        assert_eq!(
            error,
            VmError::ResourceLimit {
                resource: "program instructions",
                limit: 1,
            }
        );
    }

    #[test]
    fn accepts_program_at_configured_instruction_limit() {
        let program = verify(Program::new(vec![Instruction::Halt]))
            .expect("program should be structurally valid");
        let mut limits = Limits::default();
        limits.max_instructions = 1;

        let execution = Vm::new(limits)
            .execute(&program)
            .expect("program at limit should execute");

        assert_eq!(execution.steps, 1);
        assert_eq!(execution.gas_used, 1);
    }
}
