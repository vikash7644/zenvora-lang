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
    /// Build a map from alternating string keys and values.
    MakeMap(usize),
    Index,
    /// Read an array element or map value without mutating the collection.
    Get,
    /// Test whether an array contains a value or a map contains a string key.
    Contains,
    /// Push the length of a string, array, or map.
    Length,
    /// Assign an indexed array element or map entry on a named variable.
    SetIndex(String),
    Jump(usize),
    JumpIfFalse(usize),
    /// Branch on false while retaining the boolean on the operand stack.
    JumpIfFalseKeep(usize),
    /// Branch on true while retaining the boolean on the operand stack.
    JumpIfTrueKeep(usize),
    /// Call a function entry with the given number of arguments.
    Call {
        target: usize,
        argument_count: usize,
    },
    /// Call a function that does not produce an operand-stack result.
    CallVoid {
        target: usize,
        argument_count: usize,
    },
    /// Push an argument from the active call frame.
    Argument(usize),
    /// Return the top operand-stack value to the caller.
    Return,
    /// Return from a function without producing a value.
    ReturnVoid,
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
