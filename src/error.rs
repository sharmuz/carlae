use std::error::Error;

#[derive(Debug)]
pub enum CarlaeError {
    Compile(String),
    Evaluation(String),
    General(String),
    Io(std::io::Error),
    Parsing(String),
    Runtime(String),
    Scanning(String),
}

impl std::fmt::Display for CarlaeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Compile(s) => write!(f, "{s}"),
            Self::Evaluation(s) => write!(f, "{s}"),
            Self::General(s) => write!(f, "{s}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::Parsing(s) => write!(f, "{s}"),
            Self::Runtime(s) => write!(f, "{s}"),
            Self::Scanning(s) => write!(f, "{s}"),
        }
    }
}

impl Error for CarlaeError {}

impl From<std::io::Error> for CarlaeError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
