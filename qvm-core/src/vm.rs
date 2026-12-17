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
                Instruction::SetIndex => {
                    return Err(VmError::InvalidProgram("SetIndex requires a compiler-owned variable reference and is not enabled in the standalone core".into()));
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
                Instruction::JumpIfFalseKeep(target) => {
                    let Some(value) = stack.peek(current)?.as_bool() else {
                        return Err(VmError::TypeError {
                            expected: "boolean",
                            found: stack.peek(current)?.kind(),
                            ip: current,
                        });
                    };
                    if !value {
                        ip = *target;
                    }
                }
                Instruction::JumpIfTrueKeep(target) => {
                    let Some(value) = stack.peek(current)?.as_bool() else {
                        return Err(VmError::TypeError {
                            expected: "boolean",
                            found: stack.peek(current)?.kind(),
                            ip: current,
                        });
                    };
                    if value {
                        ip = *target;
                    }
                }
                Instruction::Call {
                    target,
                    params,
                    arg_count,
                    ..
                } => {
                    if *arg_count != params.len() || *arg_count > self.limits.max_variables {
                        return Err(VmError::InvalidProgram(
                            "invalid function argument count".into(),
                        ));
                    }
                    let mut arguments = Vec::with_capacity(*arg_count);
                    for _ in 0..*arg_count {
                        arguments.push(stack.pop(current)?);
                    }
                    arguments.reverse();
                    let caller_environment = env.clone();
                    let stack_base = stack.len();
                    let frame = CallFrame {
                        return_ip: ip,
                        stack_base,
                        local_base: env.len(),
                        argument_count: *arg_count,
                        caller_environment,
                    };
                    calls.push(frame)?;
                    env = Environment::new();
                    for (name, value) in params.iter().zip(arguments) {
                        env.declare(name.clone(), value, &self.limits)?;
                    }
                    ip = *target;
                    continue;
                }
                Instruction::Return | Instruction::ReturnValue => {
                    let return_value = if matches!(&code[current], Instruction::ReturnValue) {
                        Some(stack.pop(current)?)
                    } else {
                        None
                    };
                    let frame = calls.pop()?;
                    stack.truncate(frame.stack_base);
                    env = frame.caller_environment;
                    ip = frame.return_ip;
                    if let Some(value) = return_value {
                        stack.push(value, &self.limits, current)?;
                    }
                    continue;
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
