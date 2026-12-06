use crate::components::cpu::{MipsInstruction, Registers, SignOps};
use shared::traits::BitOps;

pub struct Dissasembler(pub MipsInstruction);

// fix later also add back pc and deal with it later, just a rough version now
impl Dissasembler {
    pub fn translate(&self) -> String {
        let rs = self.0.rs();
        let rd = self.0.rd();
        let rt = self.0.rt();
        let sa = self.0.sa();
        let immediate = self.0.immediate_16();
        let sign_extended_immediate = immediate.sign_extend();
        let offset = sign_extended_immediate;
        let branch_offset = sign_extended_immediate << 2;
        let coprocessor = self.0.coprocessor();
        let cofun = self.0.cofun();
        let target = self.0.target();
        let base = self.0.base();

        match self.0.primary_opcode() {
            0b0 => match self.0.tertiary_opcode() {
                0b100000 => format!("ADD r{rd}, r{rs}, r{rt}"),
                0b100001 => format!("ADDU r{rd}, r{rs}, r{rt}"),
                0b100100 => format!("AND r{rd}, r{rs}, r{rt}"),
                0b001101 => "BREAK".to_string(),
                0b011010 => format!("DIV r{rs}, r{rt}"),
                0b011011 => format!("DIVU r{rs}, r{rt}"),
                0b001001 => format!("JALR r{rd}, r{rs}"),
                0b001000 => format!("JR r{rs}"),
                0b010000 => format!("MFHI r{rd}, hi"),
                0b010010 => format!("MFLO r{rd}, lo"),
                0b010001 => format!("MTHI hi, r{rs}"),
                0b010011 => format!("MTLO lo, r{rs}"),
                0b011000 => format!("MULT r{rs}, r{rt}"),
                0b011001 => format!("MULTU r{rs}, r{rt}"),
                0b100111 => format!("NOR r{rd}, r{rs}, r{rt}"),
                0b100101 => format!("OR r{rd}, r{rs}, r{rt}"),
                0b0 => format!("SLL r{rd}, r{rt}, {sa}"),
                0b000100 => format!("SLLV r{rd}, r{rt}, r{rs}"),
                0b101010 => format!("SLT r{rd}, r{rs}, r{rt}"),
                0b101011 => format!("SLTU r{rd}, r{rs}, r{rt}"),
                0b000011 => format!("SRA r{rd}, r{rt}, {sa}"),
                0b000111 => format!("SRAV r{rd}, r{rt}, r{rs}"),
                0b000010 => format!("SRL r{rd}, r{rt}, {sa}"),
                0b000110 => format!("SRLV r{rd}, r{rt}, r{rs}"),
                0b100010 => format!("SUB r{rd}, r{rs}, r{rt}"),
                0b100011 => format!("SUBU r{rd}, r{rs}, r{rt}"),
                0b001100 => "SYSCALL".to_string(),
                0b100110 => format!("XOR r{rd}, r{rs}, r{rt}"),
                _ => "RESERVED".to_string(),
            },
            0b001000 => format!("ADDI r{rt}, r{rs}, #{sign_extended_immediate:08X}"),
            0b001001 => format!("ADDIU r{rt}, r{rs}, #{sign_extended_immediate:08X}"),
            0b001100 => format!("ANDI r{rt}, r{rs}, #{immediate:08X}"),
            0b000100 => format!(
                "BEQ r{rs}, r{rt}, #{branch_offset:08X} ({})",
                branch_offset as i32
            ),
            0b000001 => match self.0.secondary_opcode() {
                0b00001 => format!("BGEZ r{rs}, #{branch_offset:08X} ({})", branch_offset as i32),
                0b10001 => format!(
                    "BGEZAL r{rs}, #{branch_offset:08X} ({})",
                    branch_offset as i32
                ),
                0b0 => format!("BLTZ r{rs}, #{branch_offset:08X} ({})", branch_offset as i32),
                0b10000 => format!(
                    "BLTZAL r{rs}, #{branch_offset:08X} ({})",
                    branch_offset as i32
                ),
                _ => "RESERVED".to_string(),
            },
            0b000111 => format!("BGTZ r{rs}, #{branch_offset:08X} ({})", branch_offset as i32),
            0b000110 => format!("BLEZ r{rs}, #{branch_offset:08X} ({})", branch_offset as i32),
            0b000101 => format!(
                "BNE r{rs}, r{rt}, #{branch_offset:08X} ({})",
                branch_offset as i32
            ),
            0b010000..=0b010011 => match rs {
                0 => format!("MFC{coprocessor} r{rt}, r{rd}"),
                0b00010 => format!("CFC{coprocessor} r{rt}, r{rd}"),
                0b00100 => format!("MTC{coprocessor} r{rt}, r{rd}"),
                0b00110 => format!("CTC{coprocessor} r{rt}, r{rd}"),
                rs if (rs as u8).is_set(4) => format!("COP{coprocessor} #{cofun:08X}"),
                _ => "RESERVED".to_string(), /* https://github.com/stenzek/duckstation/commit/6e0561bf3b6c9f2fba896a47343cf31d0edf9897 look up bcNt and bcNf branchings */
            },
            0b000010 => format!("J #{:08X}", target << 2),
            0b000011 => format!("JAL #{:08X}", target << 2),
            0b100000 => format!("LB r{rt}, #{offset:08X} r{base}"),
            0b100100 => format!("LBU r{rt}, #{offset:08X} r{base}"),
            0b100001 => format!("LH r{rt}, #{offset:08X} r{base}"),
            0b100101 => format!("LHU r{rt}, #{offset:08X} r{base}"),
            0b001111 => format!("LUI r{rt}, #{:08X}", immediate << 16),
            0b100011 => format!("LW r{rt}, #{offset:08X} r{base}"),
            0b110000..=0b110011 => format!("LWC{coprocessor} r{rt}, #{offset:08X} r{base}"),
            0b100010 => format!("LWL r{rt}, #{offset:08X} r{base}"),
            0b100110 => format!("LWR r{rt}, #{offset:08X} r{base}"),
            0b001101 => format!("ORI r{rt}, r{rs}, #{immediate:08X}"),
            0b101000 => format!("SB r{rt}, #{offset:08X} r{base}"),
            0b101001 => format!("SH r{rt}, #{offset:08X} r{base}"),
            0b001010 => format!("SLTI r{rt}, r{rs}, #{sign_extended_immediate:08X}"),
            0b001011 => format!("SLTIU r{rt}, r{rs}, #{sign_extended_immediate:08X}"),
            0b101011 => format!("SW r{rt}, #{offset:08X} r{base}"),
            0b111000..=0b111011 => format!("SWC{coprocessor} r{rt}, #{offset:08X} r{base}"),
            0b101010 => format!("SWL r{rt}, #{offset:08X} r{base}"),
            0b101110 => format!("SWR r{rt}, #{offset:08X} r{base}"),
            0b001110 => format!("XORI r{rt}, r{rs}, #{immediate:08X}"),
            _ => "RESERVED".to_string(),
        }
    }
}

impl Default for Dissasembler {
    fn default() -> Self {
        Self(MipsInstruction(0))
    }
}