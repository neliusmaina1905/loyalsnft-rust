use core::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    InvalidUtf8,
    EmptyInput,
    MissingField(&'static str),
    InvalidField { field: &'static str, reason: &'static str },
    InvalidNumber(&'static str),
    InvalidAddress,
    InvalidChain,
    ParseLimitExceeded,
    DuplicateToken,
    LedgerInvariant(&'static str),
    QueryError(&'static str),
}

pub type CoreResult<T> = Result<T, CoreError>;

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::InvalidUtf8 => write!(f, "input is not valid UTF-8"),
            CoreError::EmptyInput => write!(f, "input is empty"),
            CoreError::MissingField(field) => write!(f, "missing field: {}", field),
            CoreError::InvalidField { field, reason } => write!(f, "invalid field {}: {}", field, reason),
            CoreError::InvalidNumber(field) => write!(f, "invalid number in field: {}", field),
            CoreError::InvalidAddress => write!(f, "invalid wallet or contract address"),
            CoreError::InvalidChain => write!(f, "invalid chain"),
            CoreError::ParseLimitExceeded => write!(f, "parse limit exceeded"),
            CoreError::DuplicateToken => write!(f, "duplicate token"),
            CoreError::LedgerInvariant(msg) => write!(f, "ledger invariant failed: {}", msg),
            CoreError::QueryError(msg) => write!(f, "query error: {}", msg),
        }
    }
}

impl std::error::Error for CoreError {}
