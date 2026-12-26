use crate::register::Register;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    Byte,
    Word,
}

impl Width {
    pub(crate) fn from_w_bit(w_bit: bool) -> Self {
        if w_bit {
            Self::Word
        } else {
            Self::Byte
        }
    }

    pub(crate) fn table_index(self) -> usize {
        match self {
            Self::Byte => 0,
            Self::Word => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveAddress {
    Direct(u16),
    Registers {
        base: Register,
        index: Option<Register>,
        displacement: i16,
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

                if *displacement > 0 {
                    write!(f, " + {displacement}")?;
                } else if *displacement < 0 {
                    write!(f, " - {}", displacement.unsigned_abs())?;
                }

                write!(f, "]")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Register(Register),
    Immediate(u16),
    Memory {
        address: EffectiveAddress,
        width: Width,
    },
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Register(reg) => write!(f, "{reg}"),
            Self::Immediate(imm) => write!(f, "{imm}"),
            Self::Memory { address, .. } => write!(f, "{address}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Mov { dest: Operand, src: Operand },
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mov { dest, src } => {
                write!(f, "mov {dest}, {src}")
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
