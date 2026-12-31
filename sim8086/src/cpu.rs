use crate::{
    error::{ExecutionError, ExecutionResult},
    flags::Flags,
    instruction::{Instruction, Operand, Operation, Width},
    mnemonic::Mnemonic,
    register::Register,
};

#[derive(Debug, Default)]
pub struct Cpu {
    registers: [u16; 8],
    flags: Flags,
}

impl Cpu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read_register(&self, reg: Register) -> ExecutionResult<u16> {
        let index = reg
            .word_index()
            .ok_or(ExecutionError::UnsupportedRegister(reg))?;

        Ok(self.registers[index])
    }

    pub fn flags(&self) -> Flags {
        self.flags
    }

    fn write_register(&mut self, reg: Register, value: u16) -> ExecutionResult<()> {
        let index = reg
            .word_index()
            .ok_or(ExecutionError::UnsupportedRegister(reg))?;

        self.registers[index] = value;

        Ok(())
    }
}

impl Cpu {
    fn read_operand(&self, operand: &Operand) -> ExecutionResult<u16> {
        match operand {
            Operand::Register(reg) => self.read_register(*reg),

            Operand::Immediate {
                value,
                width: Width::Word,
            } => Ok(*value),

            _ => Err(ExecutionError::UnsupportedOperand),
        }
    }

    fn write_operand(&mut self, operand: &Operand, value: u16) -> ExecutionResult<()> {
        match operand {
            Operand::Register(reg) => self.write_register(*reg, value),

            _ => Err(ExecutionError::UnsupportedOperand),
        }
    }
}

impl Cpu {
    pub fn execute(&mut self, instruction: &Instruction) -> ExecutionResult<()> {
        match &instruction.operation {
            Operation::Binary {
                mnemonic,
                dest,
                src,
            } => match mnemonic {
                Mnemonic::Mov => {
                    let value = self.read_operand(src)?;
                    self.write_operand(dest, value)
                }

                Mnemonic::Add | Mnemonic::Sub | Mnemonic::Cmp => {
                    self.execute_arithmetic(*mnemonic, dest, src)
                }

                _ => Err(ExecutionError::UnsupportedOperation),
            },

            _ => Err(ExecutionError::UnsupportedOperation),
        }
    }

    fn execute_arithmetic(
        &mut self,
        mnemonic: Mnemonic,
        dest: &Operand,
        src: &Operand,
    ) -> ExecutionResult<()> {
        let lhs = self.read_operand(dest)?;
        let rhs = self.read_operand(src)?;

        let result = match mnemonic {
            Mnemonic::Add => lhs.wrapping_add(rhs),
            Mnemonic::Sub | Mnemonic::Cmp => lhs.wrapping_sub(rhs),
            _ => return Err(ExecutionError::UnsupportedOperation),
        };

        if mnemonic != Mnemonic::Cmp {
            self.write_operand(dest, result)?;
        }

        self.flags.update_from_result(result);

        Ok(())
    }
}

impl std::fmt::Display for Cpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Final registers:")?;

        for reg in [
            Register::Ax,
            Register::Bx,
            Register::Cx,
            Register::Dx,
            Register::Sp,
            Register::Bp,
            Register::Si,
            Register::Di,
        ] {
            let value = self.registers[reg.word_index().unwrap()];

            writeln!(f, "    {reg}: {value:#06x} ({value})")?;
        }

        writeln!(f, "   flags: {}", self.flags)?;
        Ok(())
    }
}
