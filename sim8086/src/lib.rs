// 8086 encoding reference: opcode / D / W + ModR/M form
// (Not every 8086 instruction uses this layout.)
//
//                 BYTE 1                               BYTE 2
//   Bit:  7   6   5   4   3   2   1   0     Bit:  7   6   5   4   3   2   1   0
//       +-----------------------+---+---+        +-------+-----------+-----------+
//       |        OPCODE         | D | W |        |  MOD  |    REG    |    R/M    |
//       +-----------------------+---+---+        +-------+-----------+-----------+
//                 6 bits          1   1           2 bits   3 bits      3 bits
//
//   Optional trailing bytes shown in the manual's schematic:
//
//           BYTE 3              BYTE 4              BYTE 5           BYTE 6
//       +-----------------+------------------+-----------------+-----------------+
//       |  LOW DISP/DATA  |  HIGH DISP/DATA  |    LOW DATA     |    HIGH DATA    |
//       +-----------------+------------------+-----------------+-----------------+
//
//   OPCODE : Operation (instruction) code.
//   D      : Direction relative to REG: 1 = destination, 0 = source.
//   W      : Operand width: 0 = byte (8 bits), 1 = word (16 bits).
//   MOD    : Register/memory mode; also determines displacement length.
//   REG    : Register operand, or an opcode extension for some instructions.
//   R/M    : Register operand, or effective-address (EA) calculation selection.
//   DISP   : Displacement used in a memory address.
//   DATA   : Immediate operand data encoded in the instruction.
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

impl std::fmt::Display for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Register(Register),
}

impl std::fmt::Display for Operand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Register(reg) => write!(f, "{reg}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Mov { dest: Operand, src: Operand },
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mov { dest, src } => {
                write!(f, "mov {dest}, {src}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpCodeByte {
    MovRegMemToFromReg { d_bit: u8, w_bit: u8 },
}

#[derive(Debug)]
pub enum DecodeError {
    Io(std::io::Error),
    UnexpectedEof,
    UnsupportedOpcode(u8),
}

impl From<std::io::Error> for DecodeError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>)
        -> std::fmt::Result
    {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),

            Self::UnexpectedEof => {
                write!(f, "Unexpected end of instruction stream")
            }

            Self::UnsupportedOpcode(byte) => {
                write!(f, "Unsupported opcode: {byte:#04x}")
            }
        }
    }
}

impl std::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

type DecodeResult<T> = Result<T, DecodeError>;

pub struct Decoder<I: Iterator<Item = std::io::Result<u8>>> {
    bytes: I,
    bitmode: u8,
    instructions: Vec<Instruction>,
}

impl<I: Iterator<Item = std::io::Result<u8>>> Decoder<I> {
    pub fn new(bytes: I, bitmode: u8) -> Self {
        Self {
            bytes,
            bitmode,
            instructions: Vec::new(),
        }
    }

    fn read_byte(&mut self) -> DecodeResult<Option<u8>> {
        Ok(self.bytes.next().transpose()?)
    }

    fn read_required_byte(&mut self) -> DecodeResult<u8> {
        self.read_byte()?.ok_or(DecodeError::UnexpectedEof)
    }

    pub fn decode(&mut self) -> DecodeResult<()> {
        while let Some(opcode_byte) = self.decode_opcode_byte()? {
            let instruction = self.dispatch_opcode_byte(opcode_byte)?;
            self.instructions.push(instruction);
        }
        Ok(())
    }

    fn decode_opcode_byte(&mut self) -> DecodeResult<Option<OpCodeByte>> {
        let Some(byte) = self.read_byte()? else {
            return Ok(None);
        };

        match byte {
            byte if byte >> 2 == 0b100010 => Ok(Some(OpCodeByte::MovRegMemToFromReg {
                d_bit: (byte >> 1) & 1,
                w_bit: byte & 1,
            })),
            _ => Err(DecodeError::UnsupportedOpcode(byte)) 
        }
    }

    fn dispatch_opcode_byte(&mut self, opcode_byte: OpCodeByte) -> DecodeResult<Instruction> {
        match opcode_byte {
            OpCodeByte::MovRegMemToFromReg { d_bit, w_bit } => {
                let (dest, src) = self.decode_mov_reg_mem_to_from_reg(d_bit)?;
                Ok(Instruction::Mov {
                    dest: Operand::Register(REGISTER_TABLE[w_bit as usize][dest]),
                    src: Operand::Register(REGISTER_TABLE[w_bit as usize][src]),
                })
            }
        }
    }

    fn decode_mov_reg_mem_to_from_reg(&mut self, d_bit: u8) -> DecodeResult<(usize, usize)> {
        let byte = self.read_required_byte()?;

        // TODO: mod value isn't used yet so ignoring for now
        let _mod_value = byte >> 6;

        let reg: usize = ((byte >> 3) & 0b111) as usize;
        let rm: usize = (byte & 0b111) as usize;

        if d_bit == 1 {
            Ok((reg, rm))
        } else {
            Ok((rm, reg))
        }
    }
}

impl<I: Iterator<Item = std::io::Result<u8>>> std::fmt::Display for Decoder<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "bits {}", self.bitmode)?;
        writeln!(f)?;

        for instruction in &self.instructions {
            writeln!(f, "{instruction}")?;
        }

        Ok(())
    }
}

#[test]
fn test_decode() {
    let mut decoder = Decoder::new(
        vec![Ok(0x89), Ok(0xD9)].into_iter(),
        16,
    );

    decoder.decode().unwrap();

    assert_eq!(
        decoder.instructions,
        vec![Instruction::Mov {
            dest: Operand::Register(Register::Cx),
            src: Operand::Register(Register::Bx),
        }]
    );
}

#[test]
fn test_unexpected_eof() {
    let mut decoder = Decoder::new(
        vec![Ok(0x89)].into_iter(),
        16,
    );

    assert!(matches!(
        decoder.decode(),
        Err(DecodeError::UnexpectedEof)
    ));
}

#[test]
fn test_unsupported_opcode() {
    let mut decoder = Decoder::new(
        vec![Ok(0x90)].into_iter(),
        16,
    );

    assert!(matches!(
        decoder.decode(),
        Err(DecodeError::UnsupportedOpcode(0x90))
    ));
}

#[test]
fn test_empty_input() {
    let mut decoder = Decoder::new(
        std::iter::empty(),
        16,
    );

    assert!(decoder.decode().is_ok());
    assert!(decoder.instructions.is_empty());
}