// https://psx-spx.consoledev.net/ps1/system/iomap/
// https://nsec.sjtu.edu.cn/data/MK.Computer.Organization.and.Design.4th.Edition.Oct.2011.pdf

use std::{env::var, fmt::Arguments, fs::File, io::BufWriter};

use serde::{Deserialize, Serialize};
use shared::{
    debug::Trace,
    enums::Width,
    scheduler::EventScheduler,
    script::{MemoryAccessor, WatchpointArgs, WatchpointRange},
    structs::WatchpointManager,
    traits::BitOps,
    utils::{kilobytes, zero_arr},
};

use crate::{
    components::{gpu::Gpu, psx::Event, spu::Spu, timer::Timers},
    openbios::openbios::OPEN_BIOS,
};

// gonna experiment with generic this time - https://github.com/simias/rustation-ng/blob/main/src/psx.rs
// https://github.com/kaezrr/starpsx/blob/main/core/src/mem.rs
/*
pub enum FetchType {
    Instruction,
    Data,
}
*/

/*
https://psx-spx.consoledev.net/unpredictablethings/#io-write-datasize

Unpredictable Things
Normally, I/O ports should be accessed only at their corresponding size (ie. 16bit read/write for 16bit ports), and of course, only existing memory and I/O addresses should be used. When not respecting these rules, some more or less (un-)predictable things may happen...

I/O Write Datasize
  Address               Content         W.8bit  W.16bit W.32bit
  00000000h-00xFFFFFh   Main RAM        OK      OK      OK
  1F800000h-1F8003FFh   Scratchpad      OK      OK      OK
  1F801000h-1F801023h   MEMCTRL         (w32)   (w32)   OK
  1F80104xh             SIO0_xxx        (w16)   OK      CROP
  1F80105xh             SIO1_xxx        (w16)   OK      CROP
  1F801060h-1F801063h   RAM_SIZE        (w32)   (w32)   OK        (with crash)
  1F801070h-1F801077h   IRQCTRL         (w32)   (w32)   OK
  1F8010x0h-1F8010x3h   DMAx.ADDR       (w32)   (w32)   OK
  1F8010x4h-1F8010x7h   DMAx.LEN        OK      OK      OK
  1F8010x8h-1F8010xFh   DMAx.CTRL/MIRR  (w32)   (w32)   OK
  1F8010F0h-1F8010F7h   DMA.DPCR/DICR   (w32)   (w32)   OK
  1F8010F8h-1F8010FFh   DMA.unknown     IGNORE  IGNORE  IGNORE
  1F801100h-1F80110Bh   Timer 0         (w32)   (w32)   OK
  1F801110h-1F80111Bh   Timer 1         (w32)   (w32)   OK
  1F801120h-1F80112Bh   Timer 2         (w32)   (w32)   OK
  1F801800h-1F801803h   CDROM           OK      ?       ?
  1F801810h-1F801813h   GPU.GP0         ?       ?       OK
  1F801814h-1F801817h   GPU.GP1         ?       ?       OK
  1F801820h-1F801823h   MDEC.CMD/DTA    ?       ?       OK
  1F801824h-1F801827h   MDEC.CTRL       ?       ?       OK
  1F801C00h-1F801E7Fh   SPU             (i16)   OK      OK
  1F801E80h-1F801FFFh   SPU.UNUSED      IGNORE  IGNORE  IGNORE
  1F802020h-1F80202Fh   DUART           OK      ?       ?
  1F802041h             POST            OK      ?       ?
  FFFE0130h-FFFE0133h   CACHE.CTRL      (i32)   (i32)   OK
Whereas,
  OK    works
  (w32) write full 32bits (left-shifted if address isn't word-aligned)
  (w16) write full 16bits (left-shifted if address isn't halfword-aligned)
  (i32) write full 32bits (ignored if address isn't word-aligned)
  (i16) write full 16bits (ignored if address isn't halfword-aligned)
  CROP  write only lower 16bit (and leave upper 16bit unchanged)
*/
pub trait BusAccess: BitOps {
    const ACCESS_WIDTH: Width;

    fn to_u32(self) -> u32;

    fn from_u32(value: u32) -> Self;

    fn read_le_bytes(bytes: &[u8], index: usize) -> Self;

    fn write_le_bytes(bytes: &mut [u8], index: usize, value: Self);

    fn address_offset(address: u32) -> u32 {
        address - Self::ACCESS_WIDTH.align(address)
    }

    fn read(input: u32, address: u32) -> Self {
        Self::from_u32(input >> (8 * address.get_bit_range(0..2)))
    }

    fn write(input: &mut u32, address: u32, value: Self) {
        match Self::ACCESS_WIDTH {
            Width::Byte => {
                let shift = 8 * address.get_bit_range(0..2) as usize;
                input.clear_bit_range(shift..(shift + 8));
                *input |= Self::to_u32(value) << shift
            }
            Width::Halfword => {
                let shift = 8 * address.get_bit_range(0..2) as usize;
                input.clear_bit_range(shift..shift + 16);
                *input |= Self::to_u32(value) << shift
            }
            Width::Word => *input = Self::to_u32(value),
        };
    }
}

impl BusAccess for u8 {
    const ACCESS_WIDTH: Width = Width::Byte;

    fn from_u32(value: u32) -> Self {
        value as u8
    }

    fn to_u32(self) -> u32 {
        self as u32
    }

    fn read_le_bytes(bytes: &[u8], index: usize) -> Self {
        bytes[index]
    }

    fn write_le_bytes(bytes: &mut [u8], index: usize, value: Self) {
        bytes[index] = value;
    }
}

impl BusAccess for u16 {
    const ACCESS_WIDTH: Width = Width::Halfword;

    fn from_u32(value: u32) -> Self {
        value as u16
    }

    fn to_u32(self) -> u32 {
        self as u32
    }

    fn read_le_bytes(bytes: &[u8], index: usize) -> Self {
        u16::from_le_bytes(bytes[index..index + 2].try_into().unwrap())
    }

    fn write_le_bytes(bytes: &mut [u8], index: usize, value: Self) {
        bytes[index..index + 2].copy_from_slice(&value.to_le_bytes());
    }
}

impl BusAccess for u32 {
    const ACCESS_WIDTH: Width = Width::Word;

    fn from_u32(value: u32) -> Self {
        value
    }

    fn to_u32(self) -> u32 {
        self
    }

    fn read_le_bytes(bytes: &[u8], index: usize) -> Self {
        u32::from_le_bytes(bytes[index..index + 4].try_into().unwrap())
    }

    fn write_le_bytes(bytes: &mut [u8], index: usize, value: Self) {
        bytes[index..index + 4].copy_from_slice(&value.to_le_bytes());
    }
}

#[inline]
pub fn translate_address(address: u32) -> u32 {
    match address >> 29 {
        0b100 | 0b101 => address.get_bit_range(0..29), // kseg0 + kseg1
        _ => address,                                  // kseg2 + kuseg
    }
}

fn bios() -> Box<[u8]> {
    zero_arr(kilobytes(512))
}

// https://psx-spx.consoledev.net/memorymap/
// https://psx-spx.consoledev.net/iomap/
#[derive(Serialize, Deserialize)]
pub struct Bus {
    pub scheduler: EventScheduler<Event>,
    #[serde(skip, default = "bios")]
    pub bios: Box<[u8]>,
    pub dram: Box<[u8]>,
    pub scratchpad: Box<[u8]>,
    bcc: u32, //FFFE0130h BCC  BIU/Cache Control
    /*
        1F801070h  2  I_STAT / I_REG  Interrupt status register
        1F801074h  2  I_MASK          Interrupt mask register
    */
    pub istat: u32,
    pub imask: u32,
    #[serde(skip)]
    pub trace: Option<Trace>,
    #[serde(skip)]
    pub watchpoint_manager: WatchpointManager,
    #[serde(skip)]
    pub istat_copy: u32,
    #[serde(skip)]
    pub imask_copy: u32,
    // https://www.problemkaputt.de/psxspx-exp2-post-registers.htm
    pub post: u8,
    pub spu: Spu,
    pub gpu: Gpu,
    pub timers: Timers,
}

impl Bus {
    pub fn new(spu_sample_period: f64) -> Self {
        let trace = var("PSXTRACE")
            .ok()
            .and_then(|str| str.parse().ok())
            .map(|limit| Trace {
                file: BufWriter::with_capacity(1 << 20, File::create("psx_trace.txt").unwrap()),
                limit,
                count: 0,
            });

        let scheduler = EventScheduler::<Event>::new();

        Self {
            scheduler,
            bios: Box::from(&OPEN_BIOS[..]),
            dram: zero_arr(kilobytes(2048)),
            scratchpad: zero_arr(kilobytes(1)),
            bcc: 0,
            istat: 0,
            imask: 0,
            trace,
            watchpoint_manager: WatchpointManager::default(),
            imask_copy: 0,
            istat_copy: 0,
            post: 0,
            spu: Spu::new(),
            gpu: Gpu::new(),
            timers: Timers::new(),
        }
    }

    fn read_value<T: BusAccess>(&mut self, address: u32, accessor: MemoryAccessor) -> T {
        match address {
            0x00000000..=0x001FFFFF => T::read_le_bytes(&self.dram, address as usize),
            0x1F800000..=0x1F8003FF => T::read_le_bytes(&self.scratchpad, (address - 0x1F800000) as usize),
            0x1F801000..=0x1F801FFF => self.read_register::<T>(address, accessor),
            0x1FC00000..=0x1FC7FFFF => T::read_le_bytes(&self.bios, (address - 0x1FC00000) as usize),
            0xFFFE0130 => T::read(self.bcc, address),
            _ => T::read(0xFFFFFFFF, address),
        }
    }

    pub fn read<T: BusAccess>(&mut self, address: u32, accessor: MemoryAccessor) -> T {
        self.determine_cycle_cost(address, T::ACCESS_WIDTH, accessor);

        let address = translate_address(address);
        let value = self.read_value::<T>(address, accessor);

        if !self.watchpoint_manager.queue.is_empty() {
            self.watchpoint_manager.check_read(
                address,
                accessor,
                T::to_u32(value),
                self.scheduler.current,
                T::ACCESS_WIDTH,
            );
        }

        value
    }

    // think on this maybe i want the bus to be passed through the dissembler?
    pub fn peek<T: BusAccess>(&mut self, address: u32) -> T {
        let accessor = MemoryAccessor::Lua;
        let address = translate_address(address);

        self.read_value::<T>(address, accessor)
    }

    fn read_register<T: BusAccess>(&mut self, address: u32, accessor: MemoryAccessor) -> T {
        self.dump(format_args!("IO REGISTER READ: {address:0x}"));
        match address {
            0x1F801070..0x1F801074 => T::read(self.istat, address),
            0x1F801074..0x1F801078 => T::read(self.imask, address),
            0x1F801DAA => T::from_u32(self.spu.attr as u32),
            0x1F801DAE => T::from_u32(self.spu.statx as u32),
            0x1F801810 => T::read(self.gpu.gp0_read, address),
            0x1F801814 => T::read(self.gpu.stat, address),
            0x1F801100 => T::from_u32(self.timers.timers[0].count),
            0x1F801104 => T::from_u32(self.timers.timers[0].mode),
            0x1F801108 => T::from_u32(self.timers.timers[0].comp),
            0x1F801110 => T::from_u32(self.timers.timers[1].count),
            0x1F801114 => T::from_u32(self.timers.timers[1].mode),
            0x1F801118 => T::from_u32(self.timers.timers[1].comp),
            0x1F801120 => T::from_u32(self.timers.timers[2].count),
            0x1F801124 => T::from_u32(self.timers.timers[2].mode),
            0x1F801128 => T::from_u32(self.timers.timers[2].comp),
            _ => T::ZERO,
        }
    }

    pub fn write<T: BusAccess>(&mut self, address: u32, value: T, accessor: MemoryAccessor) {
        self.determine_cycle_cost(address, T::ACCESS_WIDTH, accessor);

        let address = translate_address(address);

        self.write_value::<T>(address, value, accessor);

        if !self.watchpoint_manager.queue.is_empty() {
            self.watchpoint_manager.check_write(
                address,
                accessor,
                T::to_u32(value),
                self.scheduler.current,
                T::ACCESS_WIDTH,
            );
        }
    }

    fn write_value<T: BusAccess>(&mut self, address: u32, value: T, accessor: MemoryAccessor) {
        match address {
            0x00000000..=0x001FFFFF => T::write_le_bytes(&mut self.dram, address as usize, value),
            0x1F800000..=0x1F8003FF => T::write_le_bytes(&mut self.scratchpad, (address - 0x1F800000) as usize, value),
            0x1FC00000..=0x1FC7FFFF if accessor == MemoryAccessor::Lua => {
                T::write_le_bytes(&mut self.bios, (address - 0x1FC00000) as usize, value)
            }
            0x1F801000..=0x1F801FFF => self.write_register::<T>(address, value),
            0x1F802041 => self.post = (value.to_u32() as u8).get_bit_range(0..4),
            0xFFFE0130 => T::write(&mut self.bcc, address, value),
            _ => {}
        }
    }

    pub fn poke<T: BusAccess>(&mut self, address: u32, value: T) {
        let accessor = MemoryAccessor::Lua;
        let address = translate_address(address);

        self.write_value::<T>(address, value, accessor);
    }

    pub fn write_register<T: BusAccess>(&mut self, address: u32, value: T) {
        match address {
            0x1F801070..0x1F801074 => {
                let mut interrupt_mask = 0xFFFFFFFF;

                T::write(&mut interrupt_mask, address, value);

                self.istat &= interrupt_mask;
            }
            0x1F801074..0x1F801078 => T::write(&mut self.imask, address, value),
            0x1F801DAA => {
                self.spu.attr = value.to_u32() as u16; // unpredictable things, cant assume modify write to target bytes some just overwrite the full register
                self.spu.reflect_to_statx();
            }
            0x1F801810 => self.gpu.write_gp0(value.to_u32()),
            0x1F801814 => self.gpu.write_gp1(value.to_u32()),
            0x1F801100 => self.timers.timers[0].count = value.to_u32(),
            0x1F801104 => self.timers.timers[0].mode = value.to_u32(),
            0x1F801108 => self.timers.timers[0].comp = value.to_u32(),
            0x1F801110 => self.timers.timers[1].count = value.to_u32(),
            0x1F801114 => self.timers.timers[1].mode = value.to_u32(),
            0x1F801118 => self.timers.timers[1].comp = value.to_u32(),
            0x1F801120 => self.timers.timers[2].count = value.to_u32(),
            0x1F801124 => self.timers.timers[2].mode = value.to_u32(),
            0x1F801128 => self.timers.timers[2].comp = value.to_u32(),
            _ => {}
        }
    }

    pub fn dump(&mut self, arguments: Arguments) {
        if let Some(trace) = &mut self.trace {
            trace.dump(arguments);
        }
    }

    //pub fn notify_fetch(&mut self, address: u32, fetch_source: FetchSource)
    // {}

    pub fn determine_cycle_cost(&mut self, address: u32, width: Width, accessor: MemoryAccessor) {
        self.add_cycles(2); // add two for now
    }

    pub fn add_cycles(&mut self, cycles: u64) {
        self.scheduler.current += cycles;
    }

    pub fn set_watchpoint(&mut self, range: WatchpointRange, args: WatchpointArgs) -> bool {
        self.watchpoint_manager
            .queue
            .insert(translate_watchpoint(range), args)
            .is_some()
    }

    pub fn remove_watchpoint(&mut self, range: WatchpointRange) {
        self.watchpoint_manager.queue.remove(&translate_watchpoint(range));
    }

    pub fn copy_interrupt_info(&mut self) {
        self.istat_copy = self.istat;
        self.imask_copy = self.imask;
    }
}

fn translate_watchpoint(range: WatchpointRange) -> WatchpointRange {
    WatchpointRange {
        start_address: translate_address(range.start_address),
        end_address: range.end_address.map(translate_address),
    }
}
