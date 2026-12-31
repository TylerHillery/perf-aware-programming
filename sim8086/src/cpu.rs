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
    // TODO: really should be another register
    flags: Flags,
    ip: u16,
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

    pub fn ip(&self) -> u16 {
        self.ip
    }

    pub fn step<'a>(
        &mut self,
        instructions: &'a [Instruction],
    ) -> ExecutionResult<Option<&'a Instruction>> {
        let program_end = instructions
            .last()
            .map_or(0, |inst| inst.offset + inst.length);

        let offset = self.ip as usize;

        if offset >= program_end {
            return Ok(None);
        }

        let index = instructions
            .binary_search_by_key(&offset, |inst| inst.offset)
            .map_err(|_| ExecutionError::InvalidInstructionPointer(self.ip))?;

        let instruction = &instructions[index];

        self.execute(instruction)?;

        Ok(Some(instruction))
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
        self.ip = self.ip.wrapping_add(instruction.length as u16);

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

            Operation::Jump {
                mnemonic,
                displacement,
            } => self.execute_jump(*mnemonic, *displacement),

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

    fn execute_jump(&mut self, mnemonic: Mnemonic, displacement: i8) -> ExecutionResult<()> {
        let should_jump = match mnemonic {
            Mnemonic::Je => self.flags.zero,
            Mnemonic::Jne => !self.flags.zero,

            _ => return Err(ExecutionError::UnsupportedOperation),
        };

        if should_jump {
            self.ip = self.ip.wrapping_add_signed(displacement as i16);
        }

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

        writeln!(f, "    ip: {:#06x} ({})", self.ip, self.ip)?;
        writeln!(f, "   flags: {}", self.flags)?;

        Ok(())
    }
}
