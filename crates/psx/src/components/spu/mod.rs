pub mod interpolate;

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use shared::{
    structs::GroupedRegisters,
    traits::BitOps,
    utils::{kilobytes, zero_arr},
};

/*
  https://psx-spx.consoledev.net/soundprocessingunitspu/#spu-overview
  SPU I/O Port Summary
  1F801C00h..1F801D7Fh - Voice 0..23 Registers (eight 16bit regs per voice) <- 16 bytes per voice
  1F801D80h..1F801D87h - SPU Control (volume)
  1F801D88h..1F801D9Fh - Voice 0..23 Flags (six 1bit flags per voice)
  1F801DA2h..1F801DBFh - SPU Control (memory, control, etc.)
  1F801DC0h..1F801DFFh - Reverb configuration area
  1F801E00h..1F801E5Fh - Voice 0..23 Internal Registers <- 4 bytes per voice
  1F801E60h..1F801E7Fh - Unknown?
  1F801E80h..1F801FFFh - Unused?

  SPU Memory layout (512Kbyte RAM)
  00000h-003FFh  CD Audio left  (1Kbyte) ;\CD Audio before Volume processing
  00400h-007FFh  CD Audio right (1Kbyte) ;/signed 16bit samples at 44.1kHz
  00800h-00BFFh  Voice 1 mono   (1Kbyte) ;\Voice 1 and 3 after ADSR processing
  00C00h-00FFFh  Voice 3 mono   (1Kbyte) ;/signed 16bit samples at 44.1kHz
  01000h-xxxxxh  ADPCM Samples  (first 16bytes usually contain a Sine wave)
  xxxxxh-7FFFFh  Reverb work area

*/

fn initialize_voice_registers(step: usize, address_range: RangeInclusive<u32>) -> [GroupedRegisters<u16>; 24] {
    let mut registers: Vec<GroupedRegisters<u16>> = Vec::with_capacity(24);
    for base_address in address_range.into_iter().step_by(step) {
        registers.push(GroupedRegisters::new(8, base_address));
    }

    let array: [GroupedRegisters<u16>; 24] = registers.try_into().unwrap();

    array
}

#[derive(Serialize, Deserialize)]
pub struct Voice {
    registers: [GroupedRegisters<u16>; 24],
    flags: [u8; 24],
    internal_registers: [GroupedRegisters<u16>; 24],
}

impl Voice {
    fn new() -> Self {
        Self {
            registers: initialize_voice_registers(16, (0x1F801C00..=0x1F801D7F)),
            flags: [0; 24],
            internal_registers: initialize_voice_registers(4, (0x1F801E00..=0x1F801E5F)),
        }
    }
}

#[derive(Serialize, Deserialize)]
enum TransferMode {
    Stop,
    ManualWrite,
    DmaWrite,
    DmaRead,
}

impl TransferMode {
    fn to_mode(bits: u16) -> TransferMode {
        match bits {
            0 => TransferMode::Stop,
            1 => TransferMode::ManualWrite,
            2 => TransferMode::DmaWrite,
            3 => TransferMode::DmaRead,
            _ => unreachable!(),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Spu {
    pub sound_ram: Box<[u8]>,
    pub voice: Voice,
    pub attr: u16,
    pub statx: u16,
    transfer_mode: TransferMode,
}

impl Spu {
    pub fn new() -> Self {
        Self {
            sound_ram: zero_arr(kilobytes(512)),
            voice: Voice::new(),
            statx: 0,
            attr: 0,
            transfer_mode: TransferMode::Stop,
        }
    }

    pub fn reflect_to_statx(&mut self) {
        let lsb = self.attr.get_bit_range(0..6);
        self.statx = (self.statx & !0x3F) | lsb;
    }
}
