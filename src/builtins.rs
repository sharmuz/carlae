use std::fmt::Debug;
use std::time::{Duration, SystemTime, SystemTimeError};

use crate::error::CarlaeError;
use crate::interpreter::Interpreter;

#[derive(Clone, Debug, PartialEq)]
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

#[derive(Debug)]
pub struct Clock {
    pub name: String,
}

impl Clock {
    fn run(&self) -> Result<f64, SystemTimeError> {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|t| Duration::as_secs_f64(&t))
        // .map_err(|e| CarlaeError::General(format!("Unable to determine system time: {e}")))
    }

    fn arity(&self) -> usize {
        0
    }

    fn name(&self) -> &str {
        &self.name
    }
}
