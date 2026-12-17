//! Deterministic, bounded binary encoding for standalone QVM programs.
//!
//! This is a new experimental QVM-core container. It is intentionally distinct
//! from the repository's existing textual Bytecode v2 format.
use std::collections::BTreeMap;

use super::{verify, Instruction, Program, Value, VmError, VmResult};

const MAGIC: &[u8; 4] = b"QVM\0";
const VERSION: u16 = 1;
const MAX_ARTIFACT_BYTES: usize = 16 * 1024 * 1024;
const MAX_INSTRUCTIONS: usize = 1_000_000;
const MAX_STRING_BYTES: usize = 1024 * 1024;
const MAX_COLLECTION_ITEMS: usize = 1_000_000;
const MAX_VALUE_DEPTH: usize = 128;

fn invalid(message: impl Into<String>) -> VmError {
    VmError::InvalidProgram(format!("QVM artifact: {}", message.into()))
}

fn put_u32(out: &mut Vec<u8>, value: usize) -> VmResult<()> {
    let value = u32::try_from(value).map_err(|_| invalid("length exceeds u32"))?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> VmResult<()> {
    if bytes.len() > MAX_STRING_BYTES {
        return Err(invalid("string exceeds size limit"));
    }
    put_u32(out, bytes.len())?;
    if out.len().saturating_add(bytes.len()) > MAX_ARTIFACT_BYTES {
        return Err(invalid("artifact exceeds size limit"));
    }
    out.extend_from_slice(bytes);
    Ok(())
}

fn encode_value(out: &mut Vec<u8>, value: &Value, depth: usize) -> VmResult<()> {
    if depth > MAX_VALUE_DEPTH {
        return Err(invalid("value nesting exceeds limit"));
    }
    match value {
        Value::Int(n) => {
            out.push(0);
            out.extend_from_slice(&n.to_le_bytes());
        }
        Value::Bool(v) => {
            out.push(1);
            out.push(u8::from(*v));
        }
        Value::String(v) => {
            out.push(2);
            put_bytes(out, v.as_bytes())?;
        }
        Value::Array(items) => {
            if items.len() > MAX_COLLECTION_ITEMS {
                return Err(invalid("array item count exceeds limit"));
            }
            out.push(3);
            put_u32(out, items.len())?;
            for item in items {
                encode_value(out, item, depth + 1)?;
                if out.len() > MAX_ARTIFACT_BYTES {
                    return Err(invalid("artifact exceeds size limit"));
                }
            }
        }
        Value::Map(items) => {
            if items.len() > MAX_COLLECTION_ITEMS {
                return Err(invalid("map item count exceeds limit"));
            }
            out.push(4);
            put_u32(out, items.len())?;
            for (key, item) in items {
                put_bytes(out, key.as_bytes())?;
                encode_value(out, item, depth + 1)?;
                if out.len() > MAX_ARTIFACT_BYTES {
                    return Err(invalid("artifact exceeds size limit"));
                }
            }
        }
        Value::Null => out.push(5),
    }
    Ok(())
}

/// Encode a verified program as a deterministic QVM v1 artifact.
pub fn encode_program(program: &Program) -> VmResult<Vec<u8>> {
    verify(program.clone())?;
    if program.instructions.len() > MAX_INSTRUCTIONS {
        return Err(invalid("instruction count exceeds limit"));
    }
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    put_u32(&mut out, program.entry)?;
    put_u32(&mut out, program.instructions.len())?;
    for instruction in &program.instructions {
        match instruction {
            Instruction::Constant(v) => {
                out.push(0);
                encode_value(&mut out, v, 0)?;
            }
            Instruction::Load(s) => {
                out.push(1);
                put_bytes(&mut out, s.as_bytes())?;
            }
            Instruction::Declare(s) => {
                out.push(2);
                put_bytes(&mut out, s.as_bytes())?;
            }
            Instruction::Store(s) => {
                out.push(3);
                put_bytes(&mut out, s.as_bytes())?;
            }
            Instruction::Pop => out.push(4),
            Instruction::Duplicate => out.push(5),
            Instruction::Add => out.push(6),
            Instruction::Subtract => out.push(7),
            Instruction::Multiply => out.push(8),
            Instruction::Divide => out.push(9),
            Instruction::Remainder => out.push(10),
            Instruction::Negate => out.push(11),
            Instruction::Equal => out.push(12),
            Instruction::NotEqual => out.push(13),
            Instruction::Less => out.push(14),
            Instruction::LessEqual => out.push(15),
            Instruction::Greater => out.push(16),
            Instruction::GreaterEqual => out.push(17),
            Instruction::Not => out.push(18),
            Instruction::And => out.push(19),
            Instruction::Or => out.push(20),
            Instruction::MakeArray(n) => {
                out.push(21);
                put_u32(&mut out, *n)?;
            }
            Instruction::Index => out.push(22),
            Instruction::SetIndex => {
                return Err(invalid(
                    "SetIndex is not supported by standalone QVM runtime",
                ))
            }
            Instruction::Jump(n) => {
                out.push(24);
                put_u32(&mut out, *n)?;
            }
            Instruction::JumpIfFalse(n) => {
                out.push(25);
                put_u32(&mut out, *n)?;
            }
            Instruction::Print => out.push(26),
            Instruction::Halt => out.push(27),
            Instruction::JumpIfFalseKeep(n) => {
                out.push(28);
                put_u32(&mut out, *n)?;
            }
            Instruction::JumpIfTrueKeep(n) => {
                out.push(29);
                put_u32(&mut out, *n)?;
            }
            Instruction::Call {
                target,
                params,
                arg_count,
                returns_value,
            } => {
                out.push(30);
                put_u32(&mut out, *target)?;
                put_u32(&mut out, *arg_count)?;
                out.push(u8::from(*returns_value));
                put_u32(&mut out, params.len())?;
                for param in params {
                    put_bytes(&mut out, param.as_bytes())?;
                }
            }
            Instruction::Return => out.push(31),
            Instruction::ReturnValue => out.push(32),
        }
        if out.len() > MAX_ARTIFACT_BYTES {
            return Err(invalid("artifact exceeds size limit"));
        }
    }
    Ok(out)
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> VmResult<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| invalid("offset overflow"))?;
        if end > self.bytes.len() {
            return Err(invalid("truncated artifact"));
        }
        let part = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(part)
    }
    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }
    fn byte(&mut self) -> VmResult<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> VmResult<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> VmResult<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize)
    }
    fn i64(&mut self) -> VmResult<i64> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn string(&mut self) -> VmResult<String> {
        let n = self.u32()?;
        if n > MAX_STRING_BYTES {
            return Err(invalid("string exceeds size limit"));
        }
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| invalid("string is not UTF-8"))
    }
    fn value(&mut self, depth: usize) -> VmResult<Value> {
        if depth > MAX_VALUE_DEPTH {
            return Err(invalid("value nesting exceeds limit"));
        }
        match self.byte()? {
            0 => Ok(Value::Int(self.i64()?)),
            1 => match self.byte()? {
                0 => Ok(Value::Bool(false)),
                1 => Ok(Value::Bool(true)),
                _ => Err(invalid("invalid boolean")),
            },
            2 => Ok(Value::String(self.string()?)),
            3 => {
                let n = self.u32()?;
                if n > MAX_COLLECTION_ITEMS || n > self.remaining() {
                    return Err(invalid("array item count exceeds available artifact data"));
                }
                let mut items = Vec::with_capacity(n);
                for _ in 0..n {
                    items.push(self.value(depth + 1)?);
                }
                Ok(Value::Array(items))
            }
            4 => {
                let n = self.u32()?;
                if n > MAX_COLLECTION_ITEMS || n > self.remaining() / 5 {
                    return Err(invalid("map item count exceeds available artifact data"));
                }
                let mut items = BTreeMap::new();
                for _ in 0..n {
                    let key = self.string()?;
                    let value = self.value(depth + 1)?;
                    if items.insert(key, value).is_some() {
                        return Err(invalid("duplicate map key"));
                    }
                }
                Ok(Value::Map(items))
            }
            5 => Ok(Value::Null),
            tag => Err(invalid(format!("unknown value tag {tag}"))),
        }
    }
}

/// Decode and structurally verify a QVM v1 artifact before returning its program.
pub fn decode_program(bytes: &[u8]) -> VmResult<Program> {
    if bytes.len() > MAX_ARTIFACT_BYTES {
        return Err(invalid("artifact exceeds size limit"));
    }
    let mut r = Reader { bytes, pos: 0 };
    if r.take(4)? != MAGIC {
        return Err(invalid("bad magic"));
    }
    let version = r.u16()?;
    if version != VERSION {
        return Err(invalid(format!("unsupported version {version}")));
    }
    let entry = r.u32()?;
    let count = r.u32()?;
    if count == 0 || count > MAX_INSTRUCTIONS || count > r.remaining() {
        return Err(invalid(
            "invalid instruction count for available artifact data",
        ));
    }
    let mut instructions = Vec::with_capacity(count);
    for _ in 0..count {
        let instruction = match r.byte()? {
            0 => Instruction::Constant(r.value(0)?),
            1 => Instruction::Load(r.string()?),
            2 => Instruction::Declare(r.string()?),
            3 => Instruction::Store(r.string()?),
            4 => Instruction::Pop,
            5 => Instruction::Duplicate,
            6 => Instruction::Add,
            7 => Instruction::Subtract,
            8 => Instruction::Multiply,
            9 => Instruction::Divide,
            10 => Instruction::Remainder,
            11 => Instruction::Negate,
            12 => Instruction::Equal,
            13 => Instruction::NotEqual,
            14 => Instruction::Less,
            15 => Instruction::LessEqual,
            16 => Instruction::Greater,
            17 => Instruction::GreaterEqual,
            18 => Instruction::Not,
            19 => Instruction::And,
            20 => Instruction::Or,
            21 => {
                let n = r.u32()?;
                if n > MAX_COLLECTION_ITEMS {
                    return Err(invalid("array item count exceeds limit"));
                }
                Instruction::MakeArray(n)
            }
            22 => Instruction::Index,
            23 => {
                return Err(invalid(
                    "SetIndex is not supported by standalone QVM runtime",
                ))
            }
            24 => Instruction::Jump(r.u32()?),
            25 => Instruction::JumpIfFalse(r.u32()?),
            26 => Instruction::Print,
            27 => Instruction::Halt,
            28 => Instruction::JumpIfFalseKeep(r.u32()?),
            29 => Instruction::JumpIfTrueKeep(r.u32()?),
            30 => {
                let target = r.u32()?;
                let arg_count = r.u32()?;
                let returns_value = match r.byte()? {
                    0 => false,
                    1 => true,
                    _ => return Err(invalid("invalid function return flag")),
                };
                let count = r.u32()?;
                if count > MAX_COLLECTION_ITEMS || count != arg_count {
                    return Err(invalid("invalid function parameter count"));
                }
                let mut params = Vec::with_capacity(count);
                for _ in 0..count {
                    params.push(r.string()?);
                }
                Instruction::Call {
                    target,
                    params,
                    arg_count,
                    returns_value,
                }
            }
            31 => Instruction::Return,
            32 => Instruction::ReturnValue,
            tag => return Err(invalid(format!("unknown opcode {tag}"))),
        };
        instructions.push(instruction);
    }
    if r.pos != bytes.len() {
        return Err(invalid("trailing bytes"));
    }
    let program = Program {
        instructions,
        entry,
    };
    verify(program.clone())?;
    Ok(program)
}
