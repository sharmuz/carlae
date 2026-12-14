use std::fmt::{self, write};

use crate::value::Value;

#[derive(Debug, Clone)]
pub struct Chunk {
    pub code: Vec<OpCode>,
    pub constants: Vec<Value>,
    pub lines: Vec<usize>,
}

impl Chunk {
    pub fn new() -> Self {
        Chunk {
            code: Vec::new(),
            constants: Vec::new(),
            lines: Vec::new(),
        }
    }

    pub fn add_op(&mut self, op: OpCode, line: usize) {
        self.code.push(op);
        self.lines.push(line)
    }

    pub fn add_constant(&mut self, constant: Value) -> usize {
        self.constants.push(constant);
        self.constants.len() - 1
    }

    pub fn final_line(&self) -> usize {
        *self.lines.last().unwrap_or(&0)
    }
}

impl fmt::Display for Chunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, op) in self.code.iter().enumerate() {
            write!(f, "{i:04}")?;
            if i == 0 || self.lines[i] != self.lines[i - 1] {
                write!(f, "  {:>4}  ", self.lines[i])?
            } else {
                write!(f, "  {:>4}  ", '|')?
            }

            match op {
                OpCode::Constant(i) => writeln!(f, "{op} {}", self.constants[*i])?,
                o => writeln!(f, "{o}")?,
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub enum OpCode {
    Constant(usize),
    True,
    False,
    None,
    Negate,
    Not,
    Equal,
    Greater,
    Less,
    Add,
    Subtract,
    Multiply,
    Divide,
    Return,
    Print(usize),
    Println(usize),
    Pop,
    SetGlobal(usize),
    GetGlobal(usize),
    SetLocal(usize),
    GetLocal(usize),
    Jump(usize),
    JumpIfFalse(usize),
    JumpIfTrue(usize),
}

impl fmt::Display for OpCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(i) => write!(f, "OP_CONSTANT    {i}"),
            Self::True => write!(f, "OP_TRUE"),
            Self::False => write!(f, "OP_FALSE"),
            Self::None => write!(f, "OP_NONE"),
            Self::Negate => write!(f, "OP_NEGATE"),
            Self::Not => write!(f, "OP_NOT"),
            Self::Equal => write!(f, "OP_EQUAL"),
            Self::Greater => write!(f, "OP_GREATER"),
            Self::Less => write!(f, "OP_LESS"),
            Self::Add => write!(f, "OP_ADD"),
            Self::Subtract => write!(f, "OP_SUBTRACT"),
            Self::Multiply => write!(f, "OP_MULTIPLY"),
            Self::Divide => write!(f, "OP_DIVIDE"),
            Self::Return => write!(f, "OP_RETURN"),
            Self::Print(i) => write!(f, "OP_PRINT    {i}"),
            Self::Println(i) => write!(f, "OP_PRINTLN    {i}"),
            Self::Pop => write!(f, "OP_POP"),
            Self::SetGlobal(i) => write!(f, "OP_SET_GLOBAL    {i}"),
            Self::GetGlobal(i) => write!(f, "OP_GET_GLOBAL    {i}"),
            Self::SetLocal(i) => write!(f, "OP_SET_LOCAL    {i}"),
            Self::GetLocal(i) => write!(f, "OP_GET_LOCAL    {i}"),
            Self::Jump(i) => write!(f, "OP_JUMP    {i}"),
            Self::JumpIfFalse(i) => write!(f, "OP_JUMP_IF_FALSE    {i}"),
            Self::JumpIfTrue(i) => write!(f, "OP_JUMP_IF_TRUE    {i}"),
        }
    }
}
