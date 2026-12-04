// https://www.advanscene.com/html/dbstart.php#

mod eeprom;
mod flash;
mod gpio;
mod rtc;
pub mod solar;
mod sram;

use std::{
    fs::{read, write},
    io::Error,
    path::PathBuf,
};

use eeprom::{EEPROM_4KBIT, Eeprom};
use flash::Flash;
use serde::{Deserialize, Serialize};
use shared::{
    config::system_dir,
    traits::BitOps,
    utils::{error_message, kilobytes},
};
use sram::Sram;

use crate::components::gamepak::{flash::FlashSize, gpio::Gpio, rtc::Rtc, solar::SolarSensor};

// https://github.com/visualboyadvance-m/visualboyadvance-m/issues/1187; magic string = SIIRTC_V001; confirmed in rom dump of emerical and megaman 4.5;
const SEIKO_RTC: &'static [u8; 11] = b"SIIRTC_V001";
// https://problemkaputt.de/gbatek-gba-cart-backup-ids.htm
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupType {
    Eeprom,
    Sram,
    SramF, // Apparently, there is an SRAM_F_V variant (e.g. Hamtaro Ham Ham Heartbreak)
    Flash,
    Flash512,
    Flash1M,
    None,
}

impl BackupType {
    fn to_enum(self) -> BackupChip {
        match self {
            BackupType::Sram | BackupType::SramF => BackupChip::Sram(Sram::new(vec![0; kilobytes(32)])),
            BackupType::Flash | BackupType::Flash512 => {
                BackupChip::Flash(Flash::new(vec![0xFF; kilobytes(64)], FlashSize::Flash64k))
            }
            BackupType::Flash1M => BackupChip::Flash(Flash::new(vec![0xFF; kilobytes(128)], FlashSize::Flash128k)),
            BackupType::Eeprom => BackupChip::Eeprom(Eeprom::new(vec![0xFF; EEPROM_4KBIT], false)), /* default to the small version */
            BackupType::None => BackupChip::None,
        }
    }
}

fn detect_save_type(rom: &[u8]) -> BackupType {
    for (needle, kind) in [
        (b"FLASH1M_V".as_slice(), BackupType::Flash1M),
        (b"FLASH512_V".as_slice(), BackupType::Flash512),
        (b"FLASH_V".as_slice(), BackupType::Flash),
        (b"SRAM_F_V".as_slice(), BackupType::SramF),
        (b"SRAM_V".as_slice(), BackupType::Sram),
        (b"EEPROM_V".as_slice(), BackupType::Eeprom),
    ] {
        if rom.windows(needle.len()).any(|x| x == needle) {
            return kind;
        }
    }

    BackupType::None
}

fn has_rtc(rom: &[u8]) -> bool {
    if rom.windows(SEIKO_RTC.len()).any(|x| x == SEIKO_RTC) {
        return true;
    } else {
        return false;
    }
}

#[derive(PartialEq, Eq, Deserialize, Serialize)]
pub enum BackupChip {
    None,
    Eeprom(Eeprom),
    Sram(Sram),
    Flash(Flash),
}

// Shamelessly use mgba's override idea for boktai for the solar
// https://github.com/mgba-emu/mgba/blob/master/src/gba/overrides.c#L26
fn has_solar(rom: &[u8]) -> bool {
    matches!(
        rom.get(0xAC..0xB0),
        Some(b"U3IJ" | b"U3IE" | b"U3IP" | b"U32J" | b"U32E" | b"U32P" | b"U33J")
    )
}

#[derive(Deserialize, Serialize)]
pub struct GamePak {
    #[serde(skip)]
    pub rom: Vec<u8>,
    #[serde(skip)]
    pub sav_path: PathBuf,
    pub header: [u8; 32],
    pub gpio: Gpio,
    pub backup_chip: BackupChip,
}

impl GamePak {
    pub fn load(rom_path: PathBuf, validation: bool) -> Result<Self, Error> {
        let rom = read(&rom_path)?;

        // custom test roms are small and dont have valid checksums
        if validation {
            if rom.len() < 0xBD {
                return Err(error_message("Rom is too small to be a valid ROM".to_string()));
            }

            let mut checksum: i64 = 0;
            for byte in rom[0xA0..0xBD].iter() {
                checksum -= *byte as i64;
            }

            if ((checksum - 0x19) & 0xFF) as u8 != rom[0xBD] {
                return Err(error_message("Checksum does not match".to_string()));
            }
        }

        let sav_path = system_dir("gba", "saves")?.join(rom_path.with_extension("sav").file_name().unwrap());
        let mut backup_chip = detect_save_type(&rom).to_enum();
        Self::read_sav(&sav_path, &mut backup_chip)?;
        let header = rom
            .get(0xA0..0xC0)
            .and_then(|bytes| bytes.try_into().ok())
            .unwrap_or([0; 32]);

        let mut gpio = Gpio::new();
        gpio.rtc = if has_rtc(&rom) { Some(Rtc::new()) } else { None };

        gpio.solar_sensor = if has_solar(&rom) {
            Some(SolarSensor::new())
        } else {
            None
        };

        Ok(Self {
            rom,
            sav_path,
            header,
            gpio,
            backup_chip,
        })
    }

    pub fn read_sav(sav_path: &PathBuf, backup_chip: &mut BackupChip) -> Result<(), Error> {
        if !sav_path.exists() {
            return Ok(());
        }

        let buffer = read(sav_path)?;

        match backup_chip {
            BackupChip::Eeprom(eeprom) => {
                if buffer.len() > eeprom.memory.len() {
                    eeprom.increase_capacity();
                }

                eeprom.size_known = true;
                copy_sav_data(buffer, &mut eeprom.memory)
            }
            BackupChip::Flash(flash) => {
                copy_sav_data(buffer, &mut flash.memory);
            }
            BackupChip::Sram(sram) => {
                copy_sav_data(buffer, &mut sram.memory);
            }
            BackupChip::None => {}
        }

        Ok(())
    }

    pub fn backup_updated(&mut self) -> bool {
        let updated = match &mut self.backup_chip {
            BackupChip::Eeprom(eeprom) => &mut eeprom.updated,
            BackupChip::Sram(sram) => &mut sram.updated,
            BackupChip::Flash(flash) => &mut flash.updated,
            BackupChip::None => &mut false,
        };

        let was_updated = *updated;
        *updated = false;

        was_updated
    }

    pub fn write_sav(&mut self) -> Result<(), Error> {
        if !self.backup_updated() {
            return Ok(());
        }

        match &self.backup_chip {
            BackupChip::Eeprom(eeprom) => write(&self.sav_path, &eeprom.memory)?,
            BackupChip::Sram(sram) => write(&self.sav_path, &sram.memory)?,
            BackupChip::Flash(flash) => write(&self.sav_path, &flash.memory)?,
            BackupChip::None => {}
        }

        Ok(())
    }

    #[inline]
    pub fn read_rom_region(&mut self, address: u32) -> u8 {
        if self.gpio.read_device(address) {
            (self.gpio.read_u16(address) >> (address.get_bit(0) * 8)) as u8
        } else {
            let index = (address.get_bit_range(0..25)) as usize;
            self.rom.get(index).copied().unwrap_or(0)
        }
    }

    pub fn mock(backup_type: BackupType) -> Self {
        Self {
            rom: vec![8u8; kilobytes(32000)],
            sav_path: PathBuf::from("mock.sav"),
            gpio: Gpio::new(),
            header: [0; 32],
            backup_chip: BackupType::to_enum(backup_type),
        }
    }
}

pub fn copy_sav_data(save_buffer: Vec<u8>, memory: &mut Vec<u8>) {
    let n = save_buffer.len().min(memory.len());

    memory[..n].copy_from_slice(&save_buffer[..n]);
}
