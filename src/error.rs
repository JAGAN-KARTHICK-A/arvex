use std::fmt;

#[derive(Debug)]
enum EngineError{
    Io,
    DimensionMismatch(i32),
    InvalidId,
    CorruptWal
}

impl fmt::Display for EngineError{
    fn fmt(&self, F: &mut fmt::Formatter) -> fmt::Result{
        match self{
            Self::Io => write!(F, ""),
            Self::DimensionMismatch(dim) => write!(F, "{dim}"),
            Self::InvalidId => write!(F, ""),
            Self::CorruptWal => write!(F, "")
        }
    }
}
