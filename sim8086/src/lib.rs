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
use std::io::Result;

const W_BIT_SET_REGISTERS: [&str; 8] = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"];
const W_BIT_NOTSET_REGISTERS: [&str; 8] = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"];
const REGISTER_TABLE: [[&str; 8]; 2] = [W_BIT_NOTSET_REGISTERS, W_BIT_SET_REGISTERS];

enum OpCodeByte {
    MovRegMemToFromReg { d_bit: u8, w_bit: u8 },
}

pub struct Decoder<I: Iterator<Item = Result<u8>>> {
    bytes: I,
    bitmode: u8,
    instructions: Vec<String>,
}

impl<I: Iterator<Item = Result<u8>>> Decoder<I> {
    pub fn new(bytes: I, bitmode: u8) -> Self {
        Self {
            bytes,
            bitmode,
            instructions: Vec::new(),
        }
    }

    pub fn decode(&mut self) {
        while let Some(opcode_byte) = self.decode_opcode_byte() {
            // TODO: remove unwrap with better err handeling
            let instruction = self.dispatch_opcode_byte(opcode_byte).unwrap();
            self.instructions.push(instruction);
        }
    }

    fn decode_opcode_byte(&mut self) -> Option<OpCodeByte> {
        // TODO: remove unwrap with better err handeling
        let instr = self.bytes.next()?.unwrap();
        match instr {
            byte if instr >> 2 == 0b100010 => Some(OpCodeByte::MovRegMemToFromReg {
                d_bit: (byte >> 1) & 1,
                w_bit: byte & 1,
            }),
            _ => todo!("not yet implemetned"),
        }
    }

    fn dispatch_opcode_byte(&mut self, opcode_byte: OpCodeByte) -> Option<String> {
        match opcode_byte {
            OpCodeByte::MovRegMemToFromReg { d_bit, w_bit } => {
                let (dest, src) = self.decode_mov_reg_mem_to_from_reg(d_bit)?;
                Some(format!(
                    "mov {}, {}",
                    REGISTER_TABLE[w_bit as usize][dest], REGISTER_TABLE[w_bit as usize][src]
                ))
            }
        }
    }

    fn decode_mov_reg_mem_to_from_reg(&mut self, d_bit: u8) -> Option<(usize, usize)> {
        // TODO: remove unwrap with better err handeling
        let byte = self.bytes.next()?.unwrap();

        let _mod_value = byte >> 6;
        let mut dest: usize = ((byte >> 3) & 0b111) as usize;
        let mut src: usize = (byte & 0b111) as usize;

        if d_bit == 0 {
            (dest, src) = (src, dest);
        }

        Some((dest, src))
    }

    pub fn output_instructions(&self) -> String {
        format!("bits {}\n\n{}", self.bitmode, self.instructions.join("\n"))
    }
}

impl<I: Iterator<Item = Result<u8>>> std::fmt::Display for Decoder<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.output_instructions())
    }
}

#[test]
fn test_decode() {
    let mut decoder = Decoder::new(vec![Ok(0x89), Ok(0xD9)].into_iter(), 16);
    decoder.decode();
    assert_eq!(decoder.instructions, vec!["mov cx, bx"]);
}
