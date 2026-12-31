#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Flags {
    pub zero: bool,
    pub sign: bool,
}

impl Flags {
    pub(crate) fn update_from_result(&mut self, result: u16) {
        self.zero = result == 0;
        self.sign = (result & 0x8000) != 0;
    }
}

impl std::fmt::Display for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>)
        -> std::fmt::Result
    {
        if self.zero {
            f.write_str("Z")?;
        }

        if self.sign {
            f.write_str("S")?;
        }

        Ok(())
    }
}