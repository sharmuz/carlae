use std::rc::Rc;

use crate::chunk::Chunk;
use crate::error::CarlaeError;
use crate::stmt::FuncDef;

#[derive(Clone, Debug)]
pub enum Value {
    Number(f64),
    Boolean(bool),
    String(Rc<String>),
    Function(Rc<CarlaeFunction>),
    None,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{n}"),
            Self::Boolean(true) => write!(f, "True"),
            Self::Boolean(false) => write!(f, "False"),
            Self::String(s) => write!(f, "\"{s}\""),
            Self::Function(g) => write!(f, "{}", g.name),
            Self::None => write!(f, "None"),
        }
    }
}

impl Value {
    pub fn as_number(&self) -> Result<f64, CarlaeError> {
        match self {
            Self::Number(n) => Ok(*n),
            Self::Boolean(b) => Ok((*b as i32) as f64),
            Self::String(_) => Err(CarlaeError::Runtime("Cannot convert str to float".into())),
            Self::Function(_) => Err(CarlaeError::Runtime(
                "Cannot convert function to float".into(),
            )),
            Self::None => Err(CarlaeError::Runtime("Cannot convert None to float".into())),
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Self::Boolean(b) => *b,
            Self::Number(n) => *n != 0.0,
            Self::String(s) => !s.is_empty(),
            Self::Function(_) => true,
            Self::None => false,
        }
    }

    pub fn is_falsey(&self) -> bool {
        !self.is_truthy()
    }
}

#[derive(Clone, Debug)]
pub struct CarlaeFunction {
    pub chunk: Chunk,
    pub name: String,
    pub arity: usize,
}

impl CarlaeFunction {
    pub fn new() -> Self {
        Self {
            chunk: Chunk::new(),
            name: String::new(),
            arity: 0,
        }
    }
}

pub enum FunctionKind {
    Function,
    Script,
}
