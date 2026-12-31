use crate::{
    register::Register,
    error::{ExecutionError, ExecutionResult},
    instruction::{Width, Operand, Operation, Instruction},
    mnemonic::Mnemonic
};

#[derive(Debug, Default)]
pub struct Cpu {
    registers: [u16; 8],
}


impl Cpu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read_register(&self, reg: Register) -> ExecutionResult<u16> {
        let index = reg.word_index()
            .ok_or(ExecutionError::UnsupportedRegister(reg))?;

        Ok(self.registers[index])
    }

    fn write_register(
        &mut self,
        reg: Register,
        value: u16,
    ) -> ExecutionResult<()> {
        let index = reg.word_index()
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

    fn write_operand(
        &mut self,
        operand: &Operand,
        value: u16,
    ) -> ExecutionResult<()> {
        match operand {
            Operand::Register(reg) => {
                self.write_register(*reg, value)
            }

            _ => Err(ExecutionError::UnsupportedOperand),
        }
    }
}

impl Cpu {
    pub fn execute(
        &mut self,
        instruction: &Instruction,
    ) -> ExecutionResult<()> {
        match &instruction.operation {
            Operation::Binary {
                mnemonic: Mnemonic::Mov,
                dest,
                src,
            } => {
                let value = self.read_operand(src)?;
                self.write_operand(dest, value)
            }

            _ => Err(ExecutionError::UnsupportedOperation),
        }
    }
}

impl std::fmt::Display for Cpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>)
        -> std::fmt::Result
    {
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
            let value = self.registers[
                reg.word_index().unwrap()
            ];

            writeln!(f, "    {reg}: {value:#06x} ({value})")?;
        }

        Ok(())
    }
}