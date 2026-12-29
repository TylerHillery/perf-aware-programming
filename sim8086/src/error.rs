use std::{error::Error, fmt, io};

#[derive(Debug)]
pub enum DecodeError {
    Io(io::Error),
    UnexpectedEof { offset: usize },
    UnsupportedOpcode { byte: u8, offset: usize },
    UnsupportedMnemonic { byte: u8, offset: usize},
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
            },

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
