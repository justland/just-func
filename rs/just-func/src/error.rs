//! Errors of a run. The `type` code is normative; the message is not.

use std::fmt;

/// The error codes of `just-func` 0.1 (spec/semantics.md §10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    SourceLimitExceeded,
    InvalidJson,
    InvalidForm,
    UnsupportedVersion,
    InvalidIdentifier,
    ReservedIdentifier,
    DuplicateDefinition,
    UnknownIdentifier,
    ModuleNotFound,
    ImportCycle,
    TypeMismatch,
    ArityMismatch,
    NotCallable,
    InvalidArgument,
    DivisionByZero,
    NumberOutOfRange,
    RecursionNotAllowed,
    HostFailure,
    InvalidResult,
    StepLimitExceeded,
    DepthLimitExceeded,
    MemoryLimitExceeded,
    OutputLimitExceeded,
}

impl ErrorKind {
    /// Every code, for tools that need the closed list.
    pub const ALL: [ErrorKind; 23] = [
        ErrorKind::SourceLimitExceeded,
        ErrorKind::InvalidJson,
        ErrorKind::InvalidForm,
        ErrorKind::UnsupportedVersion,
        ErrorKind::InvalidIdentifier,
        ErrorKind::ReservedIdentifier,
        ErrorKind::DuplicateDefinition,
        ErrorKind::UnknownIdentifier,
        ErrorKind::ModuleNotFound,
        ErrorKind::ImportCycle,
        ErrorKind::TypeMismatch,
        ErrorKind::ArityMismatch,
        ErrorKind::NotCallable,
        ErrorKind::InvalidArgument,
        ErrorKind::DivisionByZero,
        ErrorKind::NumberOutOfRange,
        ErrorKind::RecursionNotAllowed,
        ErrorKind::HostFailure,
        ErrorKind::InvalidResult,
        ErrorKind::StepLimitExceeded,
        ErrorKind::DepthLimitExceeded,
        ErrorKind::MemoryLimitExceeded,
        ErrorKind::OutputLimitExceeded,
    ];

    /// The `type` string of the error object.
    pub fn code(self) -> &'static str {
        match self {
            ErrorKind::SourceLimitExceeded => "source-limit-exceeded",
            ErrorKind::InvalidJson => "invalid-json",
            ErrorKind::InvalidForm => "invalid-form",
            ErrorKind::UnsupportedVersion => "unsupported-version",
            ErrorKind::InvalidIdentifier => "invalid-identifier",
            ErrorKind::ReservedIdentifier => "reserved-identifier",
            ErrorKind::DuplicateDefinition => "duplicate-definition",
            ErrorKind::UnknownIdentifier => "unknown-identifier",
            ErrorKind::ModuleNotFound => "module-not-found",
            ErrorKind::ImportCycle => "import-cycle",
            ErrorKind::TypeMismatch => "type-mismatch",
            ErrorKind::ArityMismatch => "arity-mismatch",
            ErrorKind::NotCallable => "not-callable",
            ErrorKind::InvalidArgument => "invalid-argument",
            ErrorKind::DivisionByZero => "division-by-zero",
            ErrorKind::NumberOutOfRange => "number-out-of-range",
            ErrorKind::RecursionNotAllowed => "recursion-not-allowed",
            ErrorKind::HostFailure => "host-failure",
            ErrorKind::InvalidResult => "invalid-result",
            ErrorKind::StepLimitExceeded => "step-limit-exceeded",
            ErrorKind::DepthLimitExceeded => "depth-limit-exceeded",
            ErrorKind::MemoryLimitExceeded => "memory-limit-exceeded",
            ErrorKind::OutputLimitExceeded => "output-limit-exceeded",
        }
    }
}

/// The single error a failed run reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    /// For people. Never holds host internals.
    pub message: String,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> Error {
        Error {
            kind,
            message: message.into(),
        }
    }

    /// The `type` string of the error object.
    pub fn code(&self) -> &'static str {
        self.kind.code()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.code(), self.message)
    }
}

impl std::error::Error for Error {}

pub(crate) type Res<T> = Result<T, Error>;

pub(crate) fn fail<T>(kind: ErrorKind, message: impl Into<String>) -> Res<T> {
    Err(Error::new(kind, message))
}
