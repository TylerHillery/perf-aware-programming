use crate::{mnemonic::Mnemonic, register::Register};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    Byte,
    Word,
}

impl Width {
    pub(crate) fn from_w_bit(w_bit: bool) -> Self {
        if w_bit { Self::Word } else { Self::Byte }
    }

    pub(crate) fn table_index(self) -> usize {
        match self {
            Self::Byte => 0,
            Self::Word => 1,
        }
    }
}

impl fmt::Display for Width {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Width::Byte => write!(f, "byte"),
            Width::Word => write!(f, "word"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveAddress {
    Direct(u16),
    Registers {
        base: Register,
        index: Option<Register>,
        displacement: Option<i16>,
    },
}

impl fmt::Display for EffectiveAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Direct(address) => {
                write!(f, "[{address}]")
            }

            Self::Registers {
                base,
                index,
                displacement,
            } => {
                write!(f, "[{base}")?;

                if let Some(index) = index {
                    write!(f, " + {index}")?;
                }

                match displacement {
                    Some(n) if *n < 0 => write!(f, " - {}", n.unsigned_abs())?,
                    Some(n) => write!(f, " + {n}")?,
                    None => {}
                }

                write!(f, "]")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Register(Register),
    Immediate {
        value: u16,
        width: Width,
    },
    Memory {
        address: EffectiveAddress,
        width: Width,
    },
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Register(reg) => write!(f, "{reg}"),
            Self::Immediate { value, .. } => write!(f, "{value}"),
            Self::Memory { address, .. } => write!(f, "{address}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Binary {
        mnemonic: Mnemonic,
        dest: Operand,
        src: Operand,
    },
    Jump {
        mnemonic: Mnemonic,
        displacement: i8,
    },
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary {
                mnemonic,
                dest,
                src,
            } => {
                if let (Operand::Memory { width, .. }, Operand::Immediate { .. }) = (dest, src) {
                    return write!(f, "{mnemonic} {width} {dest}, {src}");
                }
                write!(f, "{mnemonic} {dest}, {src}")
            }
            Self::Jump {
                mnemonic,
                displacement,
            } => {
                let relative_target = i16::from(*displacement) + 2;

                write!(f, "{mnemonic} ${relative_target:+}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub offset: usize,
    pub length: usize,
    pub operation: Operation,
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.operation)
    }
}
