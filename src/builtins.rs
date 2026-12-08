use std::fmt::Debug;
use std::io;
use std::time::{Duration, SystemTime, SystemTimeError};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BuiltinFunction {
    Clock,
    NthPolygonal,
}

impl std::fmt::Display for BuiltinFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Clock => write!(f, "clock"),
            Self::NthPolygonal => write!(f, "nth_polygonal"),
        }
    }
}

impl BuiltinFunction {
    pub fn arity(&self) -> usize {
        match self {
            Self::Clock => 0,
            Self::NthPolygonal => 2,
        }
    }

    pub fn clock() -> Result<f64, SystemTimeError> {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|t| Duration::as_secs_f64(&t))
    }

    pub fn nth_polygonal(n: usize, square: bool) -> Result<usize, io::Error> {
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Indicies start at 1",
            ));
        }
        if square {
            Ok(n.pow(2))
        } else {
            Ok(n * (n + 1) / 2)
        }
    }
}
