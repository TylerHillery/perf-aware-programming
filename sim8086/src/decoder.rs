use std::{fmt, io};

use crate::{
    error::{DecodeError, DecodeResult},
    instruction::{EffectiveAddress, Instruction, Operand, Operation, Width},
    register::Register,
};

const REGISTER_TABLE: [[Register; 8]; 2] = [
    // W bit not set
    [
        Register::Al,
        Register::Cl,
        Register::Dl,
        Register::Bl,
        Register::Ah,
        Register::Ch,
        Register::Dh,
        Register::Bh,
    ],
    // W bit set
    [
        Register::Ax,
        Register::Cx,
        Register::Dx,
        Register::Bx,
        Register::Sp,
        Register::Bp,
        Register::Si,
        Register::Di,
    ],
];

const EFFECTIVE_ADDRESS_FORM_TABLE: [(Register, Option<Register>); 8] = [
    (Register::Bx, Some(Register::Si)),
    (Register::Bx, Some(Register::Di)),
    (Register::Bp, Some(Register::Si)),
    (Register::Bp, Some(Register::Di)),
    (Register::Si, None),
    (Register::Di, None),
    (Register::Bp, None),
    (Register::Bx, None),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpCodeByte {
    MovRegMemToFromReg { reg_is_dest: bool, width: Width},
    MovImmToReg { width: Width, reg: u8 },
}

pub struct Decoder<I: Iterator<Item = io::Result<u8>>> {
    bytes: I,
    bitmode: u8,
    raw_bytes: Vec<u8>,
    instructions: Vec<Instruction>,
}

// Public API
impl<I: Iterator<Item = io::Result<u8>>> Decoder<I> {
    pub fn new(bytes: I, bitmode: u8) -> Self {
        Self {
            bytes,
            bitmode,
            raw_bytes: Vec::new(),
            instructions: Vec::new(),
        }
    }

    pub fn decode(&mut self) -> DecodeResult<()> {
        loop {
            let offset = self.offset();
            let Some(opcode) = self.decode_opcode_byte()? else {
                break;
            };
            let operation = self.dispatch_opcode_byte(opcode)?;
            let length = self.offset() - offset;
            self.instructions.push(Instruction {
                offset,
                length,
                operation,
            })
        }
        Ok(())
    }

    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    pub fn last_instruction(&self) -> Option<&Instruction> {
        self.instructions.last()
    }

    pub fn offset(&self) -> usize {
        self.raw_bytes.len()
    }
}

impl<I: Iterator<Item = io::Result<u8>>> Decoder<I> {
    fn read_byte(&mut self) -> DecodeResult<Option<u8>> {
        let byte = self.bytes.next().transpose()?;

        if let Some(byte) = byte {
            self.raw_bytes.push(byte);
        }

        Ok(byte)
    }

    fn read_required_byte(&mut self) -> DecodeResult<u8> {
        self.read_byte()?.ok_or(DecodeError::UnexpectedEof {
            offset: self.offset(),
        })
    }

    fn read_required_u16(&mut self) -> DecodeResult<u16> {
        let low = self.read_required_byte()?;
        let high = self.read_required_byte()?;
        Ok(u16::from_le_bytes([low, high]))
    }

    fn read_immediate(&mut self, width: Width) -> DecodeResult<u16> {
        match width {
            Width::Byte => Ok(self.read_required_byte()? as u16),
            Width::Word => self.read_required_u16(),
        }
    }
}

impl<I: Iterator<Item = io::Result<u8>>> Decoder<I> {
    fn decode_register_operand(width: Width, reg: u8) -> Operand {
        Operand::Register(REGISTER_TABLE[width.table_index()][reg as usize])
    } 

    fn decode_opcode_byte(&mut self) -> DecodeResult<Option<OpCodeByte>> {
        let offset = self.offset();

        let Some(byte) = self.read_byte()? else {
            // end of byte stream
            return Ok(None);
        };

        match byte {
            byte if byte >> 2 == 0b100010 => Ok(Some(OpCodeByte::MovRegMemToFromReg {
                reg_is_dest: (byte & 0b10) != 0,
                width: Width::from_w_bit((byte & 1) != 0),
            })),
            byte if byte >> 4 == 0b1011 => Ok(Some(OpCodeByte::MovImmToReg {
                width: Width::from_w_bit((byte & 0b1000) != 0),
                reg: byte & 0b111,
            })),
            _ => Err(DecodeError::UnsupportedOpcode { byte, offset }),
        }
    }

    fn dispatch_opcode_byte(&mut self, opcode_byte: OpCodeByte) -> DecodeResult<Operation> {
        match opcode_byte {
            OpCodeByte::MovRegMemToFromReg { reg_is_dest, width} => {
                self.decode_mov_reg_mem_to_from_reg(reg_is_dest, width)
            }
            OpCodeByte::MovImmToReg { width, reg } => self.decode_mov_imm_to_reg(width, reg),
        }
    }

    fn decode_imm_operand(&mut self, width: Width) -> DecodeResult<Operand> {
        Ok(Operand::Immediate(self.read_immediate(width)?)) 
    }

    fn decode_rm_operand(&mut self, mod_value: u8, rm: u8, width: Width) -> DecodeResult<Operand> {
        if mod_value == 0b11 {
            return Ok(Self::decode_register_operand(width, rm)); 
        }

        if mod_value == 0b00 && rm == 0b110 {
            return Ok(Operand::Memory {
                address: EffectiveAddress::Direct(self.read_required_u16()?),
                width,
            });
        }

        let (base, index) = EFFECTIVE_ADDRESS_FORM_TABLE[rm as usize];

        let displacement = match mod_value {
            0b00 => 0,
            0b01 => self.read_required_byte()? as i8 as i16,
            0b10 => self.read_required_u16()? as i16,
            _ => unreachable!(),
        };

        Ok(Operand::Memory {
            address: EffectiveAddress::Registers {
                base,
                index,
                displacement,
            },
            width,
        })
    }

    fn decode_mov_reg_mem_to_from_reg(&mut self, reg_is_dest: bool, width: Width) -> DecodeResult<Operation> {
        let byte = self.read_required_byte()?;

        let mod_value = byte >> 6;
        let reg = (byte >> 3) & 0b111;
        let rm = byte & 0b111;

        let reg_op = Self::decode_register_operand(width, reg);
        let rm_op = self.decode_rm_operand(mod_value, rm, width)?;

        let (dest, src) = if reg_is_dest {
            (reg_op, rm_op)
        } else {
            (rm_op, reg_op)
        };

        Ok(Operation::Mov { dest, src })
    }

    fn decode_mov_imm_to_reg(&mut self, width: Width, reg: u8) -> DecodeResult<Operation> {
        let dest = Self::decode_register_operand(width, reg);
        let src = self.decode_imm_operand(width)?;

        Ok(Operation::Mov { dest, src })
    }
}

impl<I: Iterator<Item = io::Result<u8>>> Decoder<I> {
    pub fn write_listing(&self, out: &mut impl io::Write) -> io::Result<()> {
        for instruction in &self.instructions {
            let start = instruction.offset;
            let end = start + instruction.length;

            let bytes = &self.raw_bytes[start..end];

            write!(out, "{start:04x}  ")?;

            for byte in bytes {
                write!(out, "{byte:02x} ")?;
            }

            for _ in bytes.len()..6 {
                write!(out, "   ")?;
            }

            writeln!(out, "{instruction}")?;
        }

        Ok(())
    }
}

impl<I: Iterator<Item = io::Result<u8>>> fmt::Display for Decoder<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "bits {}", self.bitmode)?;
        writeln!(f)?;

        for instruction in &self.instructions {
            writeln!(f, "{instruction}")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode() {
        let mut decoder = Decoder::new(vec![Ok(0x89), Ok(0xD9)].into_iter(), 16);

        decoder.decode().unwrap();

        assert_eq!(
            decoder.instructions,
            vec![Instruction {
                offset: 0,
                length: 2,
                operation: Operation::Mov {
                    dest: Operand::Register(Register::Cx),
                    src: Operand::Register(Register::Bx),
                },
            }]
        );
    }

    #[test]
    fn test_unexpected_eof() {
        let mut decoder = Decoder::new(vec![Ok(0x89)].into_iter(), 16);

        assert!(matches!(
            decoder.decode(),
            Err(DecodeError::UnexpectedEof { offset: 1 })
        ));
    }

    #[test]
    fn test_unsupported_opcode() {
        let mut decoder = Decoder::new(vec![Ok(0x90)].into_iter(), 16);

        assert!(matches!(
            decoder.decode(),
            Err(DecodeError::UnsupportedOpcode {
                byte: 0x90,
                offset: 0,
            })
        ));
    }

    #[test]
    fn test_empty_input() {
        let mut decoder = Decoder::new(std::iter::empty(), 16);

        assert!(decoder.decode().is_ok());
        assert!(decoder.instructions.is_empty());
    }
}
