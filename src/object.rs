use std::rc::Rc;

use crate::builtins::BuiltinFunction;
use crate::callable::CarlaeFunction;
use crate::error::CarlaeError;
use crate::expr::LiteralValue;

#[derive(Clone, Debug)]
pub enum CarlaeObject {
    Number(f64),
    Boolean(bool),
    String(String),
    Function(Rc<CarlaeFunction>),
    Builtin(BuiltinFunction),
    None,
}

impl CarlaeObject {
    pub fn as_number(&self) -> Result<f64, CarlaeError> {
        match self {
            Self::Number(n) => Ok(*n),
            Self::Boolean(b) => Ok((*b as i32) as f64),
            Self::String(s) => Err(CarlaeError::Evaluation(format!(
                "Cannot convert String to f64: {s}"
            ))),
            Self::Function(f) => Err(CarlaeError::Evaluation(format!(
                "Cannot convert function to f64: {}",
                f.name()
            ))),
            Self::Builtin(b) => Err(CarlaeError::Evaluation(format!(
                "Cannot convert built-in function to f64: {b}"
            ))),
            Self::None => Err(CarlaeError::Evaluation("Cannot convert None to f64".into())),
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Self::Boolean(b) => *b,
            Self::Number(n) => *n != 0.0,
            Self::String(s) => !s.is_empty(),
            Self::Function(_) => true,
            Self::Builtin(_) => true,
            Self::None => false,
        }
    }
}

impl std::fmt::Display for CarlaeObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{n}"),
            Self::Boolean(true) => write!(f, "True"),
            Self::Boolean(false) => write!(f, "False"),
            Self::String(s) => write!(f, "{s}"),
            Self::Function(g) => write!(f, "{}", g.name()),
            Self::Builtin(b) => write!(f, "{b}"),
            Self::None => write!(f, "None"),
        }
    }
}

impl PartialEq for CarlaeObject {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Number(x), Self::Number(y)) => x == y,
            (Self::Boolean(p), Self::Boolean(q)) => p == q,
            (Self::String(s), Self::String(t)) => s == t,
            (Self::Function(f), Self::Function(g)) => Rc::ptr_eq(f, g),
            (Self::Builtin(b), Self::Builtin(c)) => b == c,
            (Self::None, Self::None) => true,
            (_, _) => false,
        }
    }
}

impl From<&LiteralValue> for CarlaeObject {
    fn from(value: &LiteralValue) -> Self {
        match value {
            LiteralValue::Number(n) => Self::Number(*n),
            LiteralValue::Boolean(b) => Self::Boolean(*b),
            LiteralValue::String(s) => Self::String(s.clone()),
            LiteralValue::None => Self::None,
        }
    }
}

impl From<usize> for CarlaeObject {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

impl From<f64> for CarlaeObject {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for CarlaeObject {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
