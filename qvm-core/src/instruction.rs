use super::value::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Constant(Value),
    Load(String),
    Declare(String),
    Store(String),
    Pop,
    Duplicate,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Negate,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Not,
    And,
    Or,
    MakeArray(usize),
    Index,
    SetIndex,
    Jump(usize),
    JumpIfFalse(usize),
    /// Branch when the top value is false, retaining it on either path.
    JumpIfFalseKeep(usize),
    /// Branch when the top value is true, retaining it on either path.
    JumpIfTrueKeep(usize),
    Call {
        target: usize,
        params: Vec<String>,
        arg_count: usize,
        returns_value: bool,
    },
    Return,
    ReturnValue,
    Print,
    Halt,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Program {
    pub instructions: Vec<Instruction>,
    pub entry: usize,
}

impl Program {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Self {
            instructions,
            entry: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.instructions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instructions.is_empty()
    }
}
