use std::fmt::Debug;
use std::time::{Duration, SystemTime, SystemTimeError};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BuiltinFunction {
    Clock,
}

impl std::fmt::Display for BuiltinFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Clock => write!(f, "clock"),
        }
    }
}

impl BuiltinFunction {
    pub fn arity(&self) -> usize {
        match self {
            Self::Clock => 0,
        }
    }

    pub fn clock() -> Result<f64, SystemTimeError> {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|t| Duration::as_secs_f64(&t))
    }
}
