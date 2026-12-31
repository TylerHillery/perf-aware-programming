use crate::register::Register;
use std::{error::Error, fmt, io};

#[derive(Debug)]
pub enum DecodeError {
    Io(io::Error),
    UnexpectedEof { offset: usize },
    UnsupportedOpcode { byte: u8, offset: usize },
    UnsupportedMnemonic { byte: u8, offset: usize },
}

pub type DecodeResult<T> = Result<T, DecodeError>;

impl From<io::Error> for DecodeError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),

            Self::UnexpectedEof { offset } => {
                write!(f, "Unexpected EOF at offset {offset:#06x}")
            }

            Self::UnsupportedOpcode { byte, offset } => {
                write!(
                    f,
                    "Unsupported opcode: {byte:#04x} ({byte:08b})) \
                    at offset {offset:#06x} ({offset})"
                )
            }

            Self::UnsupportedMnemonic { byte, offset } => {
                write!(
                    f,
                    "Unsupported mnemonic: {byte:#04x} ({byte:08b})) \
                    at offset {offset:#06x} ({offset})"
                )
            }
        }
    }
}

impl Error for DecodeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

#[derive(Debug)]
#[allow(clippy::enum_variant_names)]
pub enum ExecutionError {
    UnsupportedRegister(Register),
    UnsupportedOperand,
    UnsupportedOperation,
    InvalidInstructionPointer(u16),
    Decode(DecodeError),
}

impl From<DecodeError> for ExecutionError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

pub type ExecutionResult<T> = Result<T, ExecutionError>;

impl std::fmt::Display for ExecutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedRegister(reg) => {
                write!(f, "Unsupported register: {reg}")
            }
            Self::UnsupportedOperand => {
                write!(f, "Unsupported operand")
            }
            Self::UnsupportedOperation => {
                write!(f, "Unsupported operation")
            }
            Self::InvalidInstructionPointer(ip) => {
                write!(f, "Invalid instruction pointer: {ip:#06x}")
            }
            Self::Decode(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ExecutionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}
