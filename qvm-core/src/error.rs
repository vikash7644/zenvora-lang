use std::fmt::{self, Display, Formatter};

pub type VmResult<T> = Result<T, VmError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    StackUnderflow {
        needed: usize,
        available: usize,
        ip: usize,
    },
    TypeError {
        expected: &'static str,
        found: &'static str,
        ip: usize,
    },
    UnknownVariable(String),
    DuplicateVariable(String),
    InvalidJump {
        target: usize,
        length: usize,
    },
    InvalidProgram(String),
    GasExhausted {
        limit: u64,
    },
    ResourceLimit {
        resource: &'static str,
        limit: usize,
    },
    ArithmeticOverflow(&'static str),
    DivisionByZero,
    StepLimit {
        limit: u64,
    },
    Halted,
}

impl Display for VmError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::StackUnderflow {
                needed,
                available,
                ip,
            } => write!(
                f,
                "instruction {ip}: stack underflow (need {needed}, have {available})"
            ),
            Self::TypeError {
                expected,
                found,
                ip,
            } => write!(f, "instruction {ip}: expected {expected}, found {found}"),
            Self::UnknownVariable(name) => write!(f, "unknown variable '{name}'"),
            Self::DuplicateVariable(name) => write!(f, "variable '{name}' is already declared"),
            Self::InvalidJump { target, length } => write!(
                f,
                "invalid jump target {target} for program length {length}"
            ),
            Self::InvalidProgram(message) => write!(f, "invalid program: {message}"),
            Self::GasExhausted { limit } => write!(f, "gas limit exhausted ({limit})"),
            Self::ResourceLimit { resource, limit } => {
                write!(f, "{resource} limit exceeded ({limit})")
            }
            Self::ArithmeticOverflow(operation) => write!(f, "integer overflow in {operation}"),
            Self::DivisionByZero => write!(f, "division by zero"),
            Self::StepLimit { limit } => write!(f, "instruction step limit exceeded ({limit})"),
            Self::Halted => write!(f, "virtual machine is halted"),
        }
    }
}
impl std::error::Error for VmError {}
