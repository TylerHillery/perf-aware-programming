use std::{fmt, io};

use crate::{
    error::{DecodeError, DecodeResult},
    instruction::{EffectiveAddress, Instruction, Operand, Operation, Width},
    mnemonic::Mnemonic,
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

// 000 Add
// 001 Or
// 010 Adc
// 011 Sbb
// 100 And // 101 Sub
// 110 Xor
// 111 Cmp
const MNEMONIC_TABLE: [Option<Mnemonic>; 8] = [
    Some(Mnemonic::Add),
    None, // TODO: OR:
    None, // TODO: ADC: add with carry
    None, // TODO: SBB: subtract with borrow
    None, // TODO: And: Multiply
    Some(Mnemonic::Sub),
    None, // TODO: XOR
    Some(Mnemonic::Cmp),
];

const CONDITIONAL_JUMP_TABLE: [Mnemonic; 16] = [
    Mnemonic::Jo,  // 0x70
    Mnemonic::Jno, // 0x71
    Mnemonic::Jb,  // 0x72
    Mnemonic::Jnb, // 0x73
    Mnemonic::Je,  // 0x74
    Mnemonic::Jne, // 0x75
    Mnemonic::Jbe, // 0x76
    Mnemonic::Ja,  // 0x77
    Mnemonic::Js,  // 0x78
    Mnemonic::Jns, // 0x79
    Mnemonic::Jp,  // 0x7A
    Mnemonic::Jnp, // 0x7B
    Mnemonic::Jl,  // 0x7C
    Mnemonic::Jnl, // 0x7D
    Mnemonic::Jle, // 0x7E
    Mnemonic::Jg,  // 0x7F
];

const LOOP_JUMP_TABLE: [Mnemonic; 4] = [
    Mnemonic::Loopnz, // 0xE0
    Mnemonic::Loopz,  // 0xE1
    Mnemonic::Loop,   // 0xE2
    Mnemonic::Jcxz,   // 0xE3
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpCodeByte {
    MovImmToRegMem {
        width: Width,
    },
    MovImmToReg {
        width: Width,
        reg: u8,
    },
    MovMemToFromAcc {
        mem_is_dest: bool,
        width: Width,
    },
    RegMemWithReg {
        mnemonic: Mnemonic,
        reg_is_dest: bool,
        width: Width,
    },
    ImmToRegMem {
        sign_extend: bool,
        width: Width,
    },
    ImmToAcc {
        mnemonic: Mnemonic,
        width: Width,
    },
    ConditionalJump {
        mnemonic: Mnemonic,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AddressingMode {
    MemZeroDis,
    Mem8BitDis,
    Mem16bitDis,
    Register,
}

impl AddressingMode {
    fn from_modrm_byte(byte: u8) -> Self {
        match byte >> 6 {
            0b00 => Self::MemZeroDis,
            0b01 => Self::Mem8BitDis,
            0b10 => Self::Mem16bitDis,
            0b11 => Self::Register,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ModRm {
    addressing_mode: AddressingMode,
    // TODO: coudl be reg or mnemnoic
    reg: u8,
    rm: u8,
}

impl ModRm {
    fn decode(byte: u8) -> Self {
        Self {
            addressing_mode: AddressingMode::from_modrm_byte(byte),
            reg: (byte >> 3) & 0b111,
            rm: byte & 0b111,
        }
    }
}

pub struct Decoder<'a> {
    bytes: &'a [u8],
    offset: usize,
    // TODO: the bitmode really shouldn't be on the decoder, it's more of a output thing
    bitmode: u8,
    instructions: Vec<Instruction>,
}

// Public API
impl<'a> Decoder<'a> {
    pub fn new(bytes: &'a [u8], bitmode: u8) -> Self {
        Self {
            bytes,
            offset: 0,
            bitmode,
            instructions: Vec::new(),
        }
    }

    pub fn decode(&mut self) -> DecodeResult<()> {
        while let Some(instruction) = self.decode_next()? {
            self.instructions.push(instruction);
        }

        Ok(())
    }

    pub fn decode_next(&mut self) -> DecodeResult<Option<Instruction>> {
        let offset = self.offset();

        let Some(opcode) = self.decode_opcode_byte()? else {
            return Ok(None);
        };

        let operation = self.dispatch_opcode_byte(opcode)?;
        let length = self.offset() - offset;

        Ok(Some(Instruction {
            offset,
            length,
            operation,
        }))
    }

    pub(crate) fn decode_at(bytes: &'a [u8], offset: usize) -> DecodeResult<Option<Instruction>> {
        let mut decoder = Self::new(bytes, 16);

        decoder.offset = offset;

        decoder.decode_next()
    }

    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    pub fn last_instruction(&self) -> Option<&Instruction> {
        self.instructions.last()
    }

    pub fn offset(&self) -> usize {
        self.offset
    }
}

// reading byte helpers
impl<'a> Decoder<'a> {
    fn read_byte(&mut self) -> Option<u8> {
        let byte = self.bytes.get(self.offset).copied()?;

        self.offset += 1;

        Some(byte)
    }

    fn read_required_byte(&mut self) -> DecodeResult<u8> {
        self.read_byte().ok_or(DecodeError::UnexpectedEof {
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

    fn read_modrm(&mut self) -> DecodeResult<ModRm> {
        Ok(ModRm::decode(self.read_required_byte()?))
    }
}

// decoding
impl<'a> Decoder<'a> {
    // TODO: dont lvoe how some decode functiosn dont move iteartos and others do
    // for stuff that doesn consume any of the iterator we should ahve a different naem
    // maybe from?
    // move to register.rs
    fn decode_register_operand(width: Width, reg: u8) -> Operand {
        Operand::Register(REGISTER_TABLE[width.table_index()][reg as usize])
    }

    // SAME THINGS AS REGISER OPERAND
    fn decode_mnemonic_byte(&self, byte: u8) -> DecodeResult<Mnemonic> {
        MNEMONIC_TABLE[byte as usize].ok_or(DecodeError::UnsupportedMnemonic {
            byte,
            offset: self.offset(),
        })
    }

    fn decode_opcode_byte(&mut self) -> DecodeResult<Option<OpCodeByte>> {
        let offset = self.offset();

        let Some(byte) = self.read_byte() else {
            // end of byte stream
            return Ok(None);
        };

        // TODO: for each arm add ascii art showing the format
        match byte {
            byte if byte >> 2 == 0b100010 => Ok(Some(OpCodeByte::RegMemWithReg {
                mnemonic: Mnemonic::Mov,
                reg_is_dest: (byte & 0b10) != 0,
                width: Width::from_w_bit((byte & 1) != 0),
            })),
            byte if byte >> 4 == 0b1011 => Ok(Some(OpCodeByte::MovImmToReg {
                width: Width::from_w_bit((byte & 0b1000) != 0),
                reg: byte & 0b111,
            })),
            byte if byte >> 1 == 0b1100011 => Ok(Some(OpCodeByte::MovImmToRegMem {
                width: Width::from_w_bit((byte & 1) != 0),
            })),
            byte if byte >> 2 == 0b101000 => Ok(Some(OpCodeByte::MovMemToFromAcc {
                mem_is_dest: (byte & 0b10) != 0,
                width: Width::from_w_bit((byte & 1) != 0),
            })),
            byte if byte >> 6 == 0b00 && (byte >> 2 & 1) == 0 => {
                Ok(Some(OpCodeByte::RegMemWithReg {
                    mnemonic: self.decode_mnemonic_byte((byte >> 3) & 0b111)?,
                    reg_is_dest: (byte & 0b10) != 0,
                    width: Width::from_w_bit((byte & 1) != 0),
                }))
            }
            byte if byte >> 2 == 0b100000 => Ok(Some(OpCodeByte::ImmToRegMem {
                sign_extend: (byte & 0b10) != 0,
                width: Width::from_w_bit(byte & 1 != 0),
            })),
            byte if byte >> 6 == 0b00 && (byte >> 1 & 0b11) == 0b10 => {
                Ok(Some(OpCodeByte::ImmToAcc {
                    mnemonic: self.decode_mnemonic_byte((byte >> 3) & 0b111)?,
                    width: Width::from_w_bit((byte & 1) != 0),
                }))
            }
            // TODO: Refactor same as the register table lookup
            byte if byte >> 4 == 0b0111 => Ok(Some(OpCodeByte::ConditionalJump {
                mnemonic: CONDITIONAL_JUMP_TABLE[(byte & 0b1111) as usize],
            })),

            // TODO: Refactor same as the register table lookup
            byte if byte >> 2 == 0b111000 => Ok(Some(OpCodeByte::ConditionalJump {
                mnemonic: LOOP_JUMP_TABLE[(byte & 0b11) as usize],
            })),
            _ => Err(DecodeError::UnsupportedOpcode { byte, offset }),
        }
    }

    fn dispatch_opcode_byte(&mut self, opcode_byte: OpCodeByte) -> DecodeResult<Operation> {
        match opcode_byte {
            OpCodeByte::RegMemWithReg {
                mnemonic,
                reg_is_dest,
                width,
            } => self.decode_reg_mem_with_reg(mnemonic, reg_is_dest, width),
            OpCodeByte::MovImmToRegMem { width } => {
                self.decode_imm_to_reg_mem(false, width, Some(Mnemonic::Mov))
            }
            OpCodeByte::MovImmToReg { width, reg } => self.decode_mov_imm_to_reg(width, reg),
            OpCodeByte::MovMemToFromAcc { mem_is_dest, width } => {
                self.decode_mov_mem_to_from_acc(mem_is_dest, width)
            }
            OpCodeByte::ImmToRegMem { sign_extend, width } => {
                self.decode_imm_to_reg_mem(sign_extend, width, None)
            }
            OpCodeByte::ImmToAcc { mnemonic, width } => self.decode_imm_to_acc(mnemonic, width),
            OpCodeByte::ConditionalJump { mnemonic } => self.decode_conditional_jump(mnemonic),
        }
    }

    fn decode_imm_operand(&mut self, width: Width, sign_extend: bool) -> DecodeResult<Operand> {
        let value = if sign_extend && width == Width::Word {
            self.read_required_byte()? as i8 as i16 as u16
        } else {
            self.read_immediate(width)?
        };

        Ok(Operand::Immediate { value, width })
    }
    fn decode_rm_operand(
        &mut self,
        addressing_mode: AddressingMode,
        rm: u8,
        width: Width,
    ) -> DecodeResult<Operand> {
        let displacement = match addressing_mode {
            AddressingMode::Register => {
                return Ok(Self::decode_register_operand(width, rm));
            }

            AddressingMode::MemZeroDis if rm == 0b110 => {
                return Ok(Operand::Memory {
                    address: EffectiveAddress::Direct(self.read_required_u16()?),
                    width,
                });
            }

            AddressingMode::MemZeroDis => None,

            AddressingMode::Mem8BitDis => Some(self.read_required_byte()? as i8 as i16),

            AddressingMode::Mem16bitDis => Some(self.read_required_u16()? as i16),
        };

        let (base, index) = EFFECTIVE_ADDRESS_FORM_TABLE[rm as usize];

        Ok(Operand::Memory {
            address: EffectiveAddress::Registers {
                base,
                index,
                displacement,
            },
            width,
        })
    }

    fn decode_mov_mem_to_from_acc(
        &mut self,
        mem_is_dest: bool,
        width: Width,
    ) -> DecodeResult<Operation> {
        let acc = Self::decode_register_operand(width, 0);
        let mem = Operand::Memory {
            address: EffectiveAddress::Direct(self.read_required_u16()?),
            width,
        };

        let (dest, src) = if mem_is_dest { (mem, acc) } else { (acc, mem) };

        Ok(Operation::Binary {
            mnemonic: Mnemonic::Mov,
            dest,
            src,
        })
    }

    fn decode_mov_imm_to_reg(&mut self, width: Width, reg: u8) -> DecodeResult<Operation> {
        let dest = Self::decode_register_operand(width, reg);
        let src = self.decode_imm_operand(width, false)?;

        Ok(Operation::Binary {
            mnemonic: Mnemonic::Mov,
            dest,
            src,
        })
    }

    fn decode_reg_mem_with_reg(
        &mut self,
        mnemonic: Mnemonic,
        reg_is_dest: bool,
        width: Width,
    ) -> DecodeResult<Operation> {
        let modrm = self.read_modrm()?;
        let reg = Self::decode_register_operand(width, modrm.reg);
        let rm = self.decode_rm_operand(modrm.addressing_mode, modrm.rm, width)?;

        let (dest, src) = if reg_is_dest { (reg, rm) } else { (rm, reg) };

        Ok(Operation::Binary {
            mnemonic,
            dest,
            src,
        })
    }

    fn decode_imm_to_reg_mem(
        &mut self,
        sign_extend: bool,
        width: Width,
        mnemonic: Option<Mnemonic>,
    ) -> DecodeResult<Operation> {
        let modrm = self.read_modrm()?;
        let mnemonic = match mnemonic {
            Some(mnemonic) => mnemonic,
            None => self.decode_mnemonic_byte(modrm.reg)?,
        };
        let rm_op = self.decode_rm_operand(modrm.addressing_mode, modrm.rm, width)?;
        let imm = self.decode_imm_operand(width, sign_extend)?;
        Ok(Operation::Binary {
            mnemonic,
            dest: rm_op,
            src: imm,
        })
    }

    fn decode_imm_to_acc(&mut self, mnemonic: Mnemonic, width: Width) -> DecodeResult<Operation> {
        let acc = Self::decode_register_operand(width, 0);
        let imm = self.decode_imm_operand(width, false)?;
        Ok(Operation::Binary {
            mnemonic,
            dest: acc,
            src: imm,
        })
    }

    fn decode_conditional_jump(&mut self, mnemonic: Mnemonic) -> DecodeResult<Operation> {
        let displacement = self.read_required_byte()? as i8;

        Ok(Operation::Jump {
            mnemonic,
            displacement,
        })
    }
}

// formatting
impl<'a> Decoder<'a> {
    pub fn write_listing(&self, out: &mut impl io::Write) -> io::Result<()> {
        for instruction in &self.instructions {
            let start = instruction.offset;
            let end = start + instruction.length;

            let bytes = &self.bytes[start..end];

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

impl fmt::Display for Decoder<'_> {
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
        let mut decoder = Decoder::new(&[0x89, 0xD9], 16);

        decoder.decode().unwrap();

        assert_eq!(
            decoder.instructions,
            vec![Instruction {
                offset: 0,
                length: 2,
                operation: Operation::Binary {
                    mnemonic: Mnemonic::Mov,
                    dest: Operand::Register(Register::Cx),
                    src: Operand::Register(Register::Bx),
                },
            }]
        );
    }

    #[test]
    fn test_unexpected_eof() {
        let mut decoder = Decoder::new(&[0x89], 16);

        assert!(matches!(
            decoder.decode(),
            Err(DecodeError::UnexpectedEof { offset: 1 })
        ));
    }

    #[test]
    fn test_unsupported_opcode() {
        let mut decoder = Decoder::new(&[0x90], 16);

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
        let mut decoder = Decoder::new(&[], 16);

        assert!(decoder.decode().is_ok());
        assert!(decoder.instructions.is_empty());
    }

    #[test]
    fn test_decode_next() {
        let mut decoder = Decoder::new(&[0xb8, 0x01, 0x00, 0x89, 0xc3], 16);

        let first = decoder.decode_next().unwrap().unwrap();

        assert_eq!(first.offset, 0);
        assert_eq!(first.length, 3);

        let second = decoder.decode_next().unwrap().unwrap();

        assert_eq!(second.offset, 3);
        assert_eq!(second.length, 2);

        assert!(decoder.decode_next().unwrap().is_none());
    }
}
