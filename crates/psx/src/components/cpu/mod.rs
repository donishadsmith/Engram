/*
https://problemkaputt.de/psxspx-cpu-registers.htm

All registers are 32bit wide.
  Name       Alias    Common Usage
  (R0)       zero     Constant (always 0) (this one isn't a real register)
  R1         at       Assembler temporary (destroyed by some pseudo opcodes!)
  R2-R3      v0-v1    Subroutine return values, may be changed by subroutines
  R4-R7      a0-a3    Subroutine arguments, may be changed by subroutines
  R8-R15     t0-t7    Temporaries, may be changed by subroutines
  R16-R23    s0-s7    Static variables, must be saved by subs
  R24-R25    t8-t9    Temporaries, may be changed by subroutines
  R26-R27    k0-k1    Reserved for kernel (destroyed by some IRQ handlers!)
  R28        gp       Global pointer (rarely used)
  R29        sp       Stack pointer
  R30        fp(s8)   Frame Pointer, or 9th Static variable, must be saved
  R31        ra       return address (used so by JAL,BLTZAL,BGEZAL opcodes)
  -          pc       Program counter
  -          hi,lo    Multiply/divide results, may be changed by subroutines

*/

/*
https://psx-spx.consoledev.net/cpuspecifications/#cpu-alu-opcodes
 __multu_execution_time_____________________________________________________
  Fast  (6 cycles)   rs = 00000000h..000007FFh
  Med   (9 cycles)   rs = 00000800h..000FFFFFh
  Slow  (13 cycles)  rs = 00100000h..FFFFFFFFh
  __mult_execution_time_____________________________________________________
  Fast  (6 cycles)   rs = 00000000h..000007FFh, or rs = FFFFF800h..FFFFFFFFh
  Med   (9 cycles)   rs = 00000800h..000FFFFFh, or rs = FFF00000h..FFFFF801h
  Slow  (13 cycles)  rs = 00100000h..7FFFFFFFh, or rs = 80000000h..FFF00001h
  __divu/div_execution_time________________________________________________
  Fixed (36 cycles)  no matter of rs and rt values
*/

// https://github.com/pcsx-redux/nugget/blob/7210b4da5121e82feb2c3c3fee8ae190ff8cf8ee/openbios/kernel/flushcache.s

pub mod cop0;
pub mod dissasembler;
pub mod gte;

use std::mem::take;

use serde::{Deserialize, Serialize};
use shared::{script::MemoryAccessor, structs::BreakpointManager, traits::BitOps};

use crate::components::{
    bus::{Bus, BusAccess},
    cpu::{
        cop0::{
            Cop0, Cop0Registers,
            ExceptionCode::{self, CoprocessorUnusable, LoadAddressError, StoreAddressError},
        },
        dissasembler::Dissasembler,
        gte::gte::Gte,
    },
};

enum Multiple {
    Two = 2,
    Four = 4,
}

#[derive(Copy, Clone)]
enum AddressAction {
    Load,
    Store,
}

impl AddressAction {
    fn to_error(self) -> ExceptionCode {
        match self {
            AddressAction::Load => ExceptionCode::LoadAddressError,
            AddressAction::Store => ExceptionCode::StoreAddressError,
        }
    }
}

pub trait SignOps {
    fn sign_extend(self) -> u32;
}

impl SignOps for u32 {
    fn sign_extend(self) -> u32 {
        self as u16 as i16 as i32 as u32
    }
}

#[derive(Clone, Copy)]
pub struct MipsInstruction(pub u32);

impl MipsInstruction {
    pub fn primary_opcode(self) -> u32 {
        self.0.get_bit_range(26..32)
    }

    pub fn secondary_opcode(self) -> u32 {
        self.0.get_bit_range(16..21)
    }

    pub fn tertiary_opcode(self) -> u32 {
        self.0.get_bit_range(0..6)
    }

    pub fn is_special(self) -> bool {
        self.primary_opcode() == 0
    }

    pub fn rs(self) -> usize {
        self.0.get_bit_range(21..26) as usize
    }

    pub fn rt(self) -> usize {
        self.0.get_bit_range(16..21) as usize
    }

    pub fn rd(self) -> usize {
        self.0.get_bit_range(11..16) as usize
    }

    pub fn immediate_16(self) -> u32 {
        self.0.get_bit_range(0..16)
    }

    pub fn offset_16(self) -> u32 {
        self.immediate_16()
    }

    pub fn code(self) -> u32 {
        self.0.get_bit_range(6..26)
    }

    pub fn cofun(self) -> u32 {
        self.0.get_bit_range(0..25)
    }

    pub fn target(self) -> u32 {
        self.0.get_bit_range(0..26)
    }

    pub fn base(self) -> usize {
        self.rs()
    }

    pub fn sa(self) -> u32 {
        self.0.get_bit_range(6..11)
    }

    pub fn coprocessor(self) -> usize {
        self.0.get_bit_range(26..28) as usize
    }
}

// mostly will be used for lua scripttarget to map registers properly
// for ``read_cpu_registers``
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum RegisterAlias {
    Zero = 0, // only lua can mess with this
    At = 1,
    V0 = 2,
    V1 = 3,
    A0 = 4,
    A1 = 5,
    A2 = 6,
    A3 = 7,
    T0 = 8,
    T1 = 9,
    T2 = 10,
    T3 = 11,
    T4 = 12,
    T5 = 13,
    T6 = 14,
    T7 = 15,
    S0 = 16,
    S1 = 17,
    S2 = 18,
    S3 = 19,
    S4 = 20,
    S5 = 21,
    S6 = 22,
    S7 = 23,
    T8 = 24,
    T9 = 25,
    K0 = 26,
    K1 = 27,
    Gp = 28,
    Sp = 29,
    Fp = 30,
    Ra = 31,
    Pc,
    Hi,
    Lo,
}

impl RegisterAlias {
    pub fn from_name(name: &str) -> Option<RegisterAlias> {
        match name {
            "zero" => Some(RegisterAlias::Zero),
            "at" => Some(RegisterAlias::At),
            "v0" => Some(RegisterAlias::V0),
            "v1" => Some(RegisterAlias::V1),
            "a0" => Some(RegisterAlias::A0),
            "a1" => Some(RegisterAlias::A1),
            "a2" => Some(RegisterAlias::A2),
            "a3" => Some(RegisterAlias::A3),
            "t0" => Some(RegisterAlias::T0),
            "t1" => Some(RegisterAlias::T1),
            "t2" => Some(RegisterAlias::T2),
            "t3" => Some(RegisterAlias::T3),
            "t4" => Some(RegisterAlias::T4),
            "t5" => Some(RegisterAlias::T5),
            "t6" => Some(RegisterAlias::T6),
            "t7" => Some(RegisterAlias::T7),
            "s0" => Some(RegisterAlias::S0),
            "s1" => Some(RegisterAlias::S1),
            "s2" => Some(RegisterAlias::S2),
            "s3" => Some(RegisterAlias::S3),
            "s4" => Some(RegisterAlias::S4),
            "s5" => Some(RegisterAlias::S5),
            "s6" => Some(RegisterAlias::S6),
            "s7" => Some(RegisterAlias::S7),
            "t8" => Some(RegisterAlias::T8),
            "t9" => Some(RegisterAlias::T9),
            "k0" => Some(RegisterAlias::K0),
            "k1" => Some(RegisterAlias::K1),
            "gp" => Some(RegisterAlias::Gp),
            "sp" => Some(RegisterAlias::Sp),
            "fp" => Some(RegisterAlias::Fp),
            "ra" => Some(RegisterAlias::Ra),
            "pc" => Some(RegisterAlias::Pc),
            "hi" => Some(RegisterAlias::Hi),
            "lo" => Some(RegisterAlias::Lo),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Registers {
    pub r: [u32; 32],
    pub executing_address: u32,
    pub pc: u32,
    pub next_pc: u32,
    pub hi: u32,
    pub lo: u32,
    pub pending_branch: bool,
    pub in_delay_slot: bool,
    pub load_delay_1: Option<(usize, u32)>, // expose to lua
    pub load_delay_2: Option<(usize, u32)>, // expose to lua
}

impl Registers {
    fn new() -> Self {
        Self {
            r: [0; 32],
            executing_address: 0xBFC00000,
            pc: 0xBFC00000,
            next_pc: 0xBFC00004,
            hi: 0,
            lo: 0,
            pending_branch: false,
            in_delay_slot: false,
            load_delay_1: None,
            load_delay_2: None,
        }
    }

    pub fn lua_read_cpu_register(&self, alias: RegisterAlias) -> u32 {
        match alias {
            RegisterAlias::Pc => self.pc,
            RegisterAlias::Hi => self.hi,
            RegisterAlias::Lo => self.lo,
            _ => self.r[alias as usize],
        }
    }

    pub fn lua_write_cpu_register(&mut self, alias: RegisterAlias, value: u32) {
        match alias {
            RegisterAlias::Pc => {
                self.pc = value;
                self.next_pc = self.pc.wrapping_add(4)
            }
            RegisterAlias::Hi => self.hi = value,
            RegisterAlias::Lo => self.lo = value,
            _ => {
                self.cancel_load(alias as usize);
                self.r[alias as usize] = value
            }
        }
    }

    pub fn write_cpu_register(&mut self, index: usize, value: u32) {
        self.cancel_load(index);

        if index != 0 {
            self.r[index] = value;
        }
    }

    pub fn branch(&mut self, target_address: u32) {
        self.next_pc = target_address;
        self.pending_branch = true;
    }

    pub fn link(&mut self, destination: usize) {
        self.write_cpu_register(destination, self.next_pc);
    }

    /*
    Forgot about the load delay thing

    https://problemkaputt.de/psxspx-cpu-load-store-opcodes.htm
    Caution - Load Delay
    The loaded data is NOT available to the next opcode, ie. the
    target register isn't updated until the next opcode has completed.
    So, if the next opcode tries to read from the load destination
    register, then it would (usually) receive the OLD value of that
    register (unless an IRQ occurs between the load and next opcode,
    in that case the load would complete during IRQ handling, and so,
    the next opcode would receive the NEW value).

    https://github.com/stenzek/duckstation/blob/master/src/core/cpu_core.cpp
     */
    pub fn take_pending_load(&mut self) {
        if let Some((register, value)) = self.load_delay_1.take() {
            self.write_cpu_register(register, value)
        }

        self.load_delay_1 = self.load_delay_2.take();
    }

    pub fn cancel_load(&mut self, register: usize) {
        if let Some((pending_register, _)) = &self.load_delay_1
            && *pending_register == register
        {
            self.load_delay_1 = None;
        }

        if let Some((pending_register, _)) = &self.load_delay_2
            && *pending_register == register
        {
            self.load_delay_2 = None;
        }
    }

    pub fn set_load(&mut self, register: usize, value: u32) {
        self.cancel_load(register);

        self.load_delay_2 = Some((register, value));
    }
}

#[derive(Serialize, Deserialize)]
pub struct R3000a {
    pub registers: Registers,
    pub cop0: Cop0,
    pub gte: Gte,
    #[serde(skip)]
    pub breakpoint_manager: BreakpointManager,
    #[serde(skip)]
    pub dissasembler: Dissasembler,
    #[serde(skip)]
    pub step: u64,
}

impl R3000a {
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
            cop0: Cop0::new(),
            gte: Gte::new(),
            breakpoint_manager: BreakpointManager::default(),
            dissasembler: Dissasembler::default(),
            step: 0,
        }
    }

    pub fn step(&mut self, bus: &mut Bus) {
        let executing_address = self.registers.pc;
        if self.breakpoint_manager.in_range(executing_address)
            && self.breakpoint_manager.queue.contains_key(&executing_address)
            && self.breakpoint_manager.resume_from != Some(executing_address)
        {
            self.breakpoint_manager.hit = Some(executing_address);

            return;
        }

        self.breakpoint_manager.resume_from = None;

        self.registers.in_delay_slot = take(&mut self.registers.pending_branch);
        self.registers.executing_address = executing_address;
        self.registers.pc = self.registers.next_pc;
        self.registers.next_pc = self.registers.next_pc.wrapping_add(4);

        // instruction fetch stuff with ``executing_address``, error stuff, blah
        // blah need instruction catching stuff, should use peek if in cache to
        // charge scheduler less, read stuff when cache miss occurs, can do
        // cache stuff later for accuracy cache probably should be [CacheLine;
        // 256]

        self.registers.take_pending_load();

        self.step += 1;

        if self.interrupt_pending(&bus) {
            self.exception(ExceptionCode::ExternalInterrupt);

            return;
        }

        if self.bus_address_error(executing_address, Multiple::Four, AddressAction::Load) {
            return;
        };

        let instruction = MipsInstruction(bus.read::<u32>(executing_address, MemoryAccessor::Cpu));
        self.dissasembler = Dissasembler(instruction);

        self.execute_instruction(instruction, bus);
    }

    fn bus_address_error(&mut self, address: u32, multiple: Multiple, action: AddressAction) -> bool {
        let multiple = multiple as u32;
        let failed_check = !address.is_multiple_of(multiple);
        if failed_check {
            self.cop0.set_bad_address(address);
            self.exception(action.to_error());
        }

        failed_check
    }

    fn coprocessor_not_enabled(&mut self, coprocessor: usize) -> bool {
        let is_set = self.cop0.coprocessor_enabled(coprocessor);
        if !is_set {
            self.exception(CoprocessorUnusable);
        }

        !is_set
    }

    // 3.3.2 in See mips run (TODO; make sure to cross reference the rustation
    // guide + ppsx-spx): cop0 appears to have exception restart address
    // register (epc), normally points to the exception "victim" instruction,
    // but when the instruction exception occurs on is delay slot before branch,
    // epc points to the branch and cause bit (31) should be set
    fn exception(&mut self, code: ExceptionCode) {
        let handler_address =
            self.cop0
                .process_exception(code, self.registers.executing_address, self.registers.in_delay_slot);

        self.registers.pc = handler_address;
        self.registers.next_pc = self.registers.pc.wrapping_add(4);
    }

    fn bus_write<T: BusAccess>(&self, bus: &mut Bus, address: u32, value: T) {
        if self.cop0.sr.is_set(16) {
            return;
        }

        bus.write::<T>(address, value, MemoryAccessor::Cpu);
    }

    pub fn execute_instruction(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        match instruction.primary_opcode() {
            0b0 => match instruction.tertiary_opcode() {
                0b100000 => self.add(instruction),
                0b100001 => self.addu(instruction),
                0b100100 => self.and(instruction),
                0b001101 => self.breakpoint(),
                0b011010 => self.div(instruction, bus),
                0b011011 => self.divu(instruction, bus),
                0b001001 => self.jalr(instruction),
                0b001000 => self.jr(instruction),
                0b010000 => self.mfhi(instruction),
                0b010010 => self.mflo(instruction),
                0b010001 => self.mthi(instruction),
                0b010011 => self.mtlo(instruction),
                0b011000 => self.mult(instruction, bus),
                0b011001 => self.multu(instruction, bus),
                0b100111 => self.nor(instruction),
                0b100101 => self.or(instruction),
                0b0 => self.sll(instruction),
                0b000100 => self.sllv(instruction),
                0b101010 => self.slt(instruction),
                0b101011 => self.sltu(instruction),
                0b000011 => self.sra(instruction),
                0b000111 => self.srav(instruction),
                0b000010 => self.srl(instruction),
                0b000110 => self.srlv(instruction),
                0b100010 => self.sub(instruction),
                0b100011 => self.subu(instruction),
                0b001100 => self.syscall(),
                0b100110 => self.xor(instruction),
                _ => self.exception(ExceptionCode::ReservedInstruction),
            },
            0b001000 => self.addi(instruction),
            0b001001 => self.addiu(instruction),
            0b001100 => self.andi(instruction),
            0b000100 => self.beq(instruction, bus),
            0b000001 => match instruction.secondary_opcode() {
                0b00001 => self.bgez(instruction, bus),
                0b10001 => self.bgezal(instruction, bus),
                0b0 => self.bltz(instruction, bus),
                0b10000 => self.bltzal(instruction, bus),
                _ => self.exception(ExceptionCode::ReservedInstruction),
            },
            0b000111 => self.bgtz(instruction, bus),
            0b000110 => self.blez(instruction, bus),
            0b000101 => self.bne(instruction, bus),
            0b010000..=0b010011 => match instruction.rs() {
                0 => self.mfcz(instruction),
                0b00010 => self.cfcz(instruction, bus),
                0b00100 => self.mtcz(instruction),
                0b00110 => self.ctcz(instruction, bus),
                rs if (rs as u8).is_set(4) => self.copz(instruction),
                _ => self.exception(ExceptionCode::ReservedInstruction), /* https://github.com/stenzek/duckstation/commit/6e0561bf3b6c9f2fba896a47343cf31d0edf9897 look up bcNt and bcNf branchings */
            },
            0b000010 => self.jump(instruction),
            0b000011 => self.jal(instruction),
            0b100000 => self.lb(instruction, bus),
            0b100100 => self.lbu(instruction, bus),
            0b100001 => self.lh(instruction, bus),
            0b100101 => self.lhu(instruction, bus),
            0b001111 => self.lui(instruction),
            0b100011 => self.lw(instruction, bus),
            0b110000..=0b110011 => self.lwcz(instruction, bus),
            0b100010 => self.lwl(instruction, bus),
            0b100110 => self.lwr(instruction, bus),
            0b001101 => self.ori(instruction),
            0b101000 => self.sb(instruction, bus),
            0b101001 => self.sh(instruction, bus),
            0b001010 => self.slti(instruction),
            0b001011 => self.sltiu(instruction),
            0b101011 => self.sw(instruction, bus),
            0b111000..=0b111011 => self.swcz(instruction, bus),
            0b101010 => self.swl(instruction, bus),
            0b101110 => self.swr(instruction, bus),
            0b001110 => self.xori(instruction),
            _ => self.exception(ExceptionCode::ReservedInstruction),
        }
    }

    // https://cgi.cse.unsw.edu.au/~cs3231/doc/R3000.pdf
    //  https://psx-spx.consoledev.net/cpuspecifications/
    fn add(&mut self, instruction: MipsInstruction) {
        let (value, overflow) =
            (self.registers.r[instruction.rs()] as i32).overflowing_add(self.registers.r[instruction.rt()] as i32);
        if !overflow {
            self.registers.write_cpu_register(instruction.rd(), value as u32);
        } else {
            self.exception(ExceptionCode::ArithmeticOverflow);
        }
    }

    fn addi(&mut self, instruction: MipsInstruction) {
        let (value, overflow) = (self.registers.r[instruction.rs()] as i32)
            .overflowing_add(instruction.immediate_16().sign_extend() as i32);
        if !overflow {
            self.registers.write_cpu_register(instruction.rt(), value as u32);
        } else {
            self.exception(ExceptionCode::ArithmeticOverflow);
        }
    }

    fn addiu(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rt(),
            self.registers.r[instruction.rs()].wrapping_add(instruction.immediate_16().sign_extend()),
        );
    }

    fn addu(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            self.registers.r[instruction.rs()].wrapping_add(self.registers.r[instruction.rt()]),
        );
    }

    fn and(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            self.registers.r[instruction.rs()] & self.registers.r[instruction.rt()],
        );
    }

    fn andi(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rt(),
            self.registers.r[instruction.rs()] & instruction.immediate_16(),
        );
    }

    fn branch_if(&mut self, condition: bool, instruction: MipsInstruction) {
        self.registers.pending_branch = true;
        if condition {
            let offset = instruction.offset_16().sign_extend() << 2;
            self.registers.branch(self.registers.pc.wrapping_add(offset));
        }
    }

    fn beq(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        self.branch_if(
            self.registers.r[instruction.rs()] == self.registers.r[instruction.rt()],
            instruction,
        );
    }

    fn bgez(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        self.branch_if(self.registers.r[instruction.rs()].is_clear(31), instruction);
    }

    fn bgezal(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        let condition = self.registers.r[instruction.rs()].is_clear(31);
        self.registers.link(31);
        self.branch_if(condition, instruction);
    }

    fn bgtz(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        self.branch_if(
            self.registers.r[instruction.rs()].is_clear(31) && self.registers.r[instruction.rs()] != 0,
            instruction,
        );
    }

    fn blez(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        self.branch_if(
            self.registers.r[instruction.rs()].is_set(31) || self.registers.r[instruction.rs()] == 0,
            instruction,
        );
    }

    fn bltz(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        self.branch_if(self.registers.r[instruction.rs()].is_set(31), instruction);
    }

    fn bltzal(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        let condition = self.registers.r[instruction.rs()].is_set(31);
        self.registers.link(31);
        self.branch_if(condition, instruction);
    }

    fn bne(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        if bus.trace.is_some() {
            bus.dump(format_args!(
                "CURRENT PC {:08X}; PC {:08X}; NEXT PC {:08X}; INSTRUCTION: {} ({:032b}); STEP: {}",
                self.registers.executing_address,
                self.registers.pc,
                self.registers.next_pc,
                self.dissasembler.translate(),
                instruction.0,
                self.step
            ));
        }

        self.branch_if(
            self.registers.r[instruction.rs()] != self.registers.r[instruction.rt()],
            instruction,
        );
    }

    fn breakpoint(&mut self) {
        self.exception(ExceptionCode::Break);
    }

    fn cfcz(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        match instruction.coprocessor() {
            0 => bus.dump(format_args!(
                "cfcz using coprocessor 0; pc={:08X}",
                self.registers.executing_address
            )),
            2 => {
                if self.coprocessor_not_enabled(2) {
                    return;
                }

                self.registers
                    .set_load(instruction.rt(), self.gte.read_register(instruction.rd() + 32));
            }
            _ => self.exception(ExceptionCode::CoprocessorUnusable),
        }
    }

    // https://psx-spx.consoledev.net/cpuspecifications/
    // Coprocessor parameter
    fn copz(&mut self, instruction: MipsInstruction) {
        match instruction.coprocessor() {
            0 => match instruction.cofun().get_bit_range(0..6) {
                0x10 => self.cop0.return_from_exception(),
                _ => self.exception(ExceptionCode::ReservedInstruction),
            },
            2 => {
                if self.coprocessor_not_enabled(2) {
                    return;
                }

                // from coffeepsx, additional cycles should be added here based on the command
                // self.instruction_cycles += self.gte.execute_opcode(opcode);
                self.gte.command(instruction.cofun())
            }
            _ => self.exception(ExceptionCode::CoprocessorUnusable),
        }
    }

    fn ctcz(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        match instruction.coprocessor() {
            0 => bus.dump(format_args!(
                "ctcz using coprocessor 0; pc={:08X}",
                self.registers.executing_address
            )),
            2 => {
                if self.coprocessor_not_enabled(2) {
                    return;
                }

                self.gte
                    .write_register(instruction.rd() + 32, self.registers.r[instruction.rt()]);
            }
            _ => self.exception(ExceptionCode::CoprocessorUnusable),
        }
    }

    fn div(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let rs = self.registers.r[instruction.rs()] as i32;
        let divisor = self.registers.r[instruction.rt()] as i32;
        if divisor == 0 {
            self.registers.lo = if rs >= 0 { 0xFFFFFFFF } else { 1 };
            self.registers.hi = rs as u32;
        } else if rs == i32::MIN && divisor == -1 {
            self.registers.lo = 0x80000000;
            self.registers.hi = 0;
        } else {
            self.registers.lo = (rs / divisor) as u32;
            self.registers.hi = (rs % divisor) as u32;
        }

        bus.add_cycles(36);
    }

    fn divu(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        // manual says undefined here, rustation and psx-spx use these undefined
        // values https://psx-spx.consoledev.net/cpuspecifications/#cpu-alu-opcodes
        let divisor = self.registers.r[instruction.rt()];
        if divisor == 0 {
            self.registers.hi = self.registers.r[instruction.rs()];
            self.registers.lo = 0xFFFFFFFF;
        } else {
            // now div and mod based on manual
            self.registers.lo = self.registers.r[instruction.rs()] / divisor;
            self.registers.hi = self.registers.r[instruction.rs()] % divisor
        }

        bus.add_cycles(36);
    }

    fn jump(&mut self, instruction: MipsInstruction) {
        self.registers
            .branch((self.registers.pc & 0xF0000000) | (instruction.target() << 2));
    }

    fn jal(&mut self, instruction: MipsInstruction) {
        self.registers.link(31);
        self.jump(instruction);
    }

    fn jalr(&mut self, instruction: MipsInstruction) {
        let address = self.registers.r[instruction.rs()];
        self.registers.link(instruction.rd());
        self.registers.branch(address);
    }

    fn jr(&mut self, instruction: MipsInstruction) {
        self.registers.branch(self.registers.r[instruction.rs()]);
    }

    fn create_address(&mut self, instruction: MipsInstruction) -> u32 {
        self.registers.r[instruction.base()].wrapping_add(instruction.offset_16().sign_extend())
    }

    fn lb(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);

        self.registers.set_load(
            instruction.rt(),
            bus.read::<u8>(address, MemoryAccessor::Cpu) as i8 as i32 as u32,
        );
    }

    fn lbu(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);

        self.registers
            .set_load(instruction.rt(), bus.read::<u8>(address, MemoryAccessor::Cpu) as u32);
    }

    fn lh(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        if self.bus_address_error(address, Multiple::Two, AddressAction::Load) {
            return;
        }

        self.registers.set_load(
            instruction.rt(),
            bus.read::<u16>(address, MemoryAccessor::Cpu) as i16 as i32 as u32,
        );
    }

    fn lhu(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        if self.bus_address_error(address, Multiple::Two, AddressAction::Load) {
            return;
        }

        self.registers
            .set_load(instruction.rt(), bus.read::<u16>(address, MemoryAccessor::Cpu) as u32);
    }

    fn lui(&mut self, instruction: MipsInstruction) {
        self.registers
            .write_cpu_register(instruction.rt(), instruction.immediate_16() << 16);
    }

    fn lw(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        if self.bus_address_error(address, Multiple::Four, AddressAction::Load) {
            return;
        }

        self.registers
            .set_load(instruction.rt(), bus.read::<u32>(address, MemoryAccessor::Cpu));
    }

    // https://github.com/stenzek/duckstation/blob/bb34ef3dac7611c7ba206c0eba28e27086819af2/src/core/cpu_core.cpp#L2189
    fn lwcz(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let coprocessor = instruction.coprocessor();
        if self.coprocessor_not_enabled(coprocessor) {
            return;
        }

        let address = self.create_address(instruction);
        if self.bus_address_error(address, Multiple::Four, AddressAction::Load) {
            return;
        }

        let word = bus.read::<u32>(address, MemoryAccessor::Cpu);

        match coprocessor {
            2 => self.gte.write_register(instruction.rt(), word),
            _ => {
                self.exception(ExceptionCode::CoprocessorUnusable);

                return;
            }
        };
    }

    fn get_value(&self, instruction: MipsInstruction) -> u32 {
        match self.registers.load_delay_1 {
            Some((register, pending)) if register == instruction.rt() => pending,
            _ => self.registers.r[instruction.rt()],
        }
    }

    fn lwl(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        let word = bus.read::<u32>(address & !3, MemoryAccessor::Cpu);
        let offset = ((address & 3) * 8) as usize;
        let start_index = 24 - offset;
        let mut value = self.get_value(instruction);
        value.clear_bit_range(start_index..32);

        self.registers.set_load(instruction.rt(), value | (word << start_index));
    }

    fn lwr(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        let word = bus.read::<u32>(address & !3, MemoryAccessor::Cpu);
        let offset = ((address & 3) * 8) as usize;
        let end_index = 32 - offset;
        let mut value = self.get_value(instruction);
        value.clear_bit_range(0..end_index);

        self.registers.set_load(instruction.rt(), value | (word >> offset));
    }

    fn mfcz(&mut self, instruction: MipsInstruction) {
        match instruction.coprocessor() {
            0 => match Cop0Registers::to_register(instruction.rd()) {
                Ok(usable_register) => self
                    .registers
                    .set_load(instruction.rt(), self.cop0.move_from(usable_register)),
                Err(reserved) => self.exception(reserved),
            },
            2 => {
                if self.coprocessor_not_enabled(2) {
                    return;
                }

                self.registers
                    .set_load(instruction.rt(), self.gte.read_register(instruction.rd()));
            }
            _ => self.exception(ExceptionCode::CoprocessorUnusable),
        }
    }

    fn mfhi(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(instruction.rd(), self.registers.hi);
    }

    fn mflo(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(instruction.rd(), self.registers.lo);
    }

    fn mtcz(&mut self, instruction: MipsInstruction) {
        match instruction.coprocessor() {
            0 => match Cop0Registers::to_register(instruction.rd()) {
                Ok(usable_register) => self.cop0.move_to(usable_register, self.registers.r[instruction.rt()]),
                Err(reserved) => self.exception(reserved),
            },
            2 => {
                if self.coprocessor_not_enabled(2) {
                    return;
                }

                self.gte
                    .write_register(instruction.rd(), self.registers.r[instruction.rt()]);
            }
            _ => self.exception(ExceptionCode::CoprocessorUnusable),
        }
    }

    fn mthi(&mut self, instruction: MipsInstruction) {
        self.registers.hi = self.registers.r[instruction.rs()]
    }

    fn mtlo(&mut self, instruction: MipsInstruction) {
        self.registers.lo = self.registers.r[instruction.rs()]
    }

    fn mult(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let rs = self.registers.r[instruction.rs()];
        let result = (rs as i32 as i64) * (self.registers.r[instruction.rt()] as i32 as i64);
        self.registers.hi = (result as u64).get_bit_range(32..64) as u32;
        self.registers.lo = (result as u64).get_bit_range(0..32) as u32;

        bus.add_cycles(match rs {
            0..=0x000007FF | 0xFFFFF800..=0xFFFFFFFF => 6,
            0x00000800..=0x000FFFFF | 0xFFF00000..=0xFFFFF801 => 9,
            0x00100000..=0xFFF00001 => 13,
        });
    }

    fn multu(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let rs = self.registers.r[instruction.rs()];
        let result = (rs as u64) * (self.registers.r[instruction.rt()] as u64);
        self.registers.hi = result.get_bit_range(32..64) as u32;
        self.registers.lo = result.get_bit_range(0..32) as u32;

        bus.add_cycles(match rs {
            0..=0x000007FF => 6,
            0x00000800..=0x000FFFFF => 9,
            _ => 13,
        });
    }

    fn nor(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            !(self.registers.r[instruction.rs()] | self.registers.r[instruction.rt()]),
        );
    }

    fn or(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            self.registers.r[instruction.rs()] | self.registers.r[instruction.rt()],
        );
    }

    fn ori(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rt(),
            self.registers.r[instruction.rs()] | instruction.immediate_16(),
        );
    }

    fn sb(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        self.bus_write::<u8>(bus, address, self.registers.r[instruction.rt()] as u8);
    }

    fn sh(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        if self.bus_address_error(address, Multiple::Two, AddressAction::Store) {
            return;
        }

        self.bus_write::<u16>(bus, address, self.registers.r[instruction.rt()] as u16);
    }

    fn sll(&mut self, instruction: MipsInstruction) {
        self.registers
            .write_cpu_register(instruction.rd(), self.registers.r[instruction.rt()] << instruction.sa());
    }

    fn sllv(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            self.registers.r[instruction.rt()] << self.registers.r[instruction.rs()].get_bit_range(0..5),
        );
    }

    fn set_on(&mut self, condition: bool, destination: usize) {
        self.registers.write_cpu_register(destination, condition as u32)
    }

    fn slt(&mut self, instruction: MipsInstruction) {
        self.set_on(
            (self.registers.r[instruction.rs()] as i32) < (self.registers.r[instruction.rt()] as i32),
            instruction.rd(),
        );
    }

    fn slti(&mut self, instruction: MipsInstruction) {
        self.set_on(
            (self.registers.r[instruction.rs()] as i32) < (instruction.immediate_16().sign_extend() as i32),
            instruction.rt(),
        );
    }

    fn sltiu(&mut self, instruction: MipsInstruction) {
        self.set_on(
            self.registers.r[instruction.rs()] < instruction.immediate_16().sign_extend(),
            instruction.rt(),
        );
    }

    fn sltu(&mut self, instruction: MipsInstruction) {
        self.set_on(
            self.registers.r[instruction.rs()] < self.registers.r[instruction.rt()],
            instruction.rd(),
        );
    }

    fn sra(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            ((self.registers.r[instruction.rt()] as i32) >> instruction.sa()) as u32,
        );
    }

    fn srav(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            ((self.registers.r[instruction.rt()] as i32) >> self.registers.r[instruction.rs()].get_bit_range(0..5))
                as u32,
        );
    }

    fn srl(&mut self, instruction: MipsInstruction) {
        self.registers
            .write_cpu_register(instruction.rd(), self.registers.r[instruction.rt()] >> instruction.sa());
    }

    fn srlv(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            self.registers.r[instruction.rt()] >> self.registers.r[instruction.rs()].get_bit_range(0..5),
        );
    }

    fn sub(&mut self, instruction: MipsInstruction) {
        let (value, overflow) =
            (self.registers.r[instruction.rs()] as i32).overflowing_sub(self.registers.r[instruction.rt()] as i32);
        if !overflow {
            self.registers.write_cpu_register(instruction.rd(), value as u32);
        } else {
            self.exception(ExceptionCode::ArithmeticOverflow);
        }
    }

    fn subu(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            self.registers.r[instruction.rs()].wrapping_sub(self.registers.r[instruction.rt()]),
        );
    }

    fn sw(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        if self.bus_address_error(address, Multiple::Four, AddressAction::Store) {
            return;
        }

        self.bus_write::<u32>(bus, address, self.registers.r[instruction.rt()]);
    }

    fn swcz(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let coprocessor = instruction.coprocessor();
        if self.coprocessor_not_enabled(coprocessor) {
            return;
        }

        let address = self.create_address(instruction);
        if self.bus_address_error(address, Multiple::Four, AddressAction::Store) {
            return;
        }

        let word = match coprocessor {
            2 => self.gte.read_register(instruction.rt()),
            _ => {
                self.exception(ExceptionCode::CoprocessorUnusable);

                return;
            }
        };

        self.bus_write::<u32>(bus, address, word);
    }

    /*
    psx-spx

    The CPU has four separate byte-access signals, so, within a 32bit location,
    it can transfer all fragments of Rt at once (including for odd 24bit amounts).
    The transferred data is not zero- or sign-expanded, eg. when transferring 8bit
    data, the other 24bit of Rt and [mem] will remain intact.
     */

    fn swl(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        let mut word = bus.read::<u32>(address & !3, MemoryAccessor::CpuReadWriteModify);
        let offset = ((address & 3) * 8) as usize;
        let end_index = offset + 8;
        let value = self.registers.r[instruction.rt()];
        word.clear_bit_range(0..end_index);

        self.bus_write::<u32>(bus, address & !3, word | (value >> (32 - end_index)));
    }

    fn swr(&mut self, instruction: MipsInstruction, bus: &mut Bus) {
        let address = self.create_address(instruction);
        let mut word = bus.read::<u32>(address & !3, MemoryAccessor::CpuReadWriteModify);
        let offset = ((address & 3) * 8) as usize;
        let value = self.registers.r[instruction.rt()];
        word.clear_bit_range(offset..32);

        self.bus_write::<u32>(bus, address & !3, word | (value << offset));
    }

    fn syscall(&mut self) {
        self.exception(ExceptionCode::SysCall);
    }

    fn xor(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rd(),
            self.registers.r[instruction.rs()] ^ self.registers.r[instruction.rt()],
        );
    }

    fn xori(&mut self, instruction: MipsInstruction) {
        self.registers.write_cpu_register(
            instruction.rt(),
            self.registers.r[instruction.rs()] ^ instruction.immediate_16(),
        );
    }

    pub fn interrupt_pending(&mut self, bus: &Bus) -> bool {
        // https://problemkaputt.de/psxspx-interrupts.htm
        // https://problemkaputt.de/psxspx-cop0-exception-handling.htm
        self.cop0
            .cause
            .set_bit_range_value(10..11, ((bus.istat & bus.imask) != 0u32) as u32);

        self.cop0.sr.is_set(0) && (self.cop0.sr & self.cop0.cause & 0xFF00) != 0
    }
}
