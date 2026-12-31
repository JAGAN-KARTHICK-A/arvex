use std::fmt;

#[derive(Debug)]
pub enum EngineError{
    Io,
    DimensionMismatch(usize, usize),
    InvalidId,
    CorruptWal,
    ZeroMagnitude,
    Overflow
}

impl fmt::Display for EngineError{
    fn fmt(&self, F: &mut fmt::Formatter) -> fmt::Result{
        match self{
            Self::Io => write!(F, ""),
            Self::DimensionMismatch(dim1, dim2) => write!(F, "Dimensionality mismatch: {dim1} and {dim2} does not match"),
            Self::InvalidId => write!(F, ""),
            Self::CorruptWal => write!(F, ""),
            Self::ZeroMagnitude => write!(F, "Cannot divide by zero!"),
            Self::Overflow => write!(F, "Calculation overflowed f64 bounds")
        }
    }
}

impl std::error::Error for EngineError {}
