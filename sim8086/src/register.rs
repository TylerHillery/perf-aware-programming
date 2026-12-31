use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Register {
    Al,
    Cl,
    Dl,
    Bl,
    Ah,
    Ch,
    Dh,
    Bh,
    Ax,
    Cx,
    Dx,
    Bx,
    Sp,
    Bp,
    Si,
    Di,
}

impl fmt::Display for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Ax => "ax",
            Self::Cx => "cx",
            Self::Dx => "dx",
            Self::Bx => "bx",
            Self::Sp => "sp",
            Self::Bp => "bp",
            Self::Si => "si",
            Self::Di => "di",
            Self::Al => "al",
            Self::Cl => "cl",
            Self::Dl => "dl",
            Self::Bl => "bl",
            Self::Ah => "ah",
            Self::Ch => "ch",
            Self::Dh => "dh",
            Self::Bh => "bh",
        };
        f.write_str(name)
    }
}

impl Register {
    pub(crate) fn word_index(self) -> Option<usize> {
        match self {
            Self::Ax => Some(0),
            Self::Cx => Some(1),
            Self::Dx => Some(2),
            Self::Bx => Some(3),
            Self::Sp => Some(4),
            Self::Bp => Some(5),
            Self::Si => Some(6),
            Self::Di => Some(7),
            _ => None,
        }
    }
}