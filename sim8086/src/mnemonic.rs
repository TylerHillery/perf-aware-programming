use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mnemonic {
    Add,
    Sub,
    Cmp,
    Mov,
    Jo,
    Jno,
    Jb,
    Jnb,
    Je,
    Jne,
    Jbe,
    Ja,
    Js,
    Jns,
    Jp,
    Jnp,
    Jl,
    Jnl,
    Jle,
    Jg,
    Loopnz,
    Loopz,
    Loop,
    Jcxz,
}

impl fmt::Display for Mnemonic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let str = match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Cmp => "cmp",
            Self::Mov => "mov",
            Self::Jo => "jo",
            Self::Jno => "jno",
            Self::Jb => "jb",
            Self::Jnb => "jnb",
            Self::Je => "je",
            Self::Jne => "jne",
            Self::Jbe => "jbe",
            Self::Ja => "ja",
            Self::Js => "js",
            Self::Jns => "jns",
            Self::Jp => "jp",
            Self::Jnp => "jnp",
            Self::Jl => "jl",
            Self::Jnl => "jnl",
            Self::Jle => "jle",
            Self::Jg => "jg",
            Self::Loopnz => "loopnz",
            Self::Loopz => "loopz",
            Self::Loop => "loop",
            Self::Jcxz => "jcxz",
        };

        write!(f, "{str}")

    }
} 