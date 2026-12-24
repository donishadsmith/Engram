// https://archive.org/details/NintendoGbaManualV1.1/page/n59/mode/1up
use std::{
    io::Error,
    mem::{swap, take},
};

use serde::{Deserialize, Serialize};
use shared::{
    Breakpoint, Cycles, Emulator, Rewind, ScriptTarget, ScriptedInput, State, Watchpoint,
    render::{Frame, to_rbg_single},
    script::{CpuError, DomainError},
    structs::{BreakpointManager, CycleManager, RewindManager, WatchpointManager},
    traits::BitOps,
    utils::error_message,
};

use crate::{
    GBA_CLOCK_SPEED,
    components::{
        bus::{AccessType, Bus},
        cpu::{Arm7tdmi, HaltState},
        dma::Trigger,
        gamepak::GamePak,
    },
};

pub const STATE_MAGIC_NAME: &[u8] = b"ENGRAMGBA5";
pub const HBLANK_OFFSET: u64 = 1006;
pub const CYCLES_PER_SCANLINE: u64 = 1232;
pub const APU_SEQUENCER: u64 = 32768;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Debug, Deserialize, Serialize)]
pub enum Event {
    Hblank,
    HblankEnd,
    TimerOverflow(u8),
    ApuSample,
    ApuSequencer,
}

#[derive(Deserialize, Serialize)]
pub struct GBA {
    pub bus: Bus,
    pub cpu: Arm7tdmi,
    #[serde(skip)]
    pub scripted_keypad: Option<Vec<bool>>,
    #[serde(skip)]
    pub keypad: [bool; 10],
    #[serde(skip)]
    pub apu_sample_period: f64,
    #[serde(skip)]
    pub apu_sample_remainder: f64,
    #[serde(skip)]
    cycle_manager: CycleManager,
    #[serde(skip)]
    pub force_buffer_change: bool, // for debugger
    #[serde(skip)]
    pub force_screen_update: bool,
    #[serde(skip)]
    pub rewind_manager: RewindManager,
}

impl GBA {
    pub fn boot(gamepak: GamePak, apu_sample_period: f64) -> Self {
        let mut bus = Bus::new(gamepak, apu_sample_period);
        bus.skip_boot();

        let mut cpu = Arm7tdmi::new();
        cpu.skip_boot();

        Self {
            bus,
            cpu,
            scripted_keypad: None,
            keypad: [false; 10],
            apu_sample_period,
            apu_sample_remainder: 0.0,
            cycle_manager: CycleManager::default(),
            force_buffer_change: false,
            force_screen_update: false,
            rewind_manager: RewindManager::new(),
        }
    }

    pub fn run(&mut self) {
        let pc = self.cpu.next_executing_address();
        let hits_before = self.bus.watchpoint_manager.hits.len();

        if self.cpu.is_halted() {
            self.bus.scheduler.skip_to_next_event();
        } else {
            self.cpu.step(&mut self.bus);

            if self.cpu.breakpoint_manager.hit.is_some() {
                return;
            }
        }

        if let Some(_) = self.bus.take_halt_request() {
            self.cpu.halt_state = HaltState::Halted;
        }

        self.handle_events();

        let (ie, iflag, dispstat, ime) = (
            self.bus.interrupt_enable,
            self.bus.interrupt_flag,
            self.bus.ppu.dispstat,
            self.bus.ime_enabled(),
        );

        self.bus.dump(format_args!(
            "interrupt_enable={:016b} interrupt_flag={:016b} dispstat={:016b} interrupt_master_enable={}",
            ie, iflag, dispstat, ime
        ));

        // technically serviced by the time it shows on ui + plus will just be a
        // flash on ui when enabled but looks cool
        self.bus.copy_interrupt_info();
        self.check_interrupts();

        for hit in &mut self.bus.watchpoint_manager.hits[hits_before..] {
            hit.pc = pc;
        }
    }

    pub fn debugging_active(&self) -> bool {
        !self.cpu.breakpoint_manager.queue.is_empty()
            || !self.bus.watchpoint_manager.queue.is_empty()
            || self.bus.trace.is_some()
            || self.cycle_manager.pause_at_cycle.is_some()
            || self.cycle_manager.elapsed_cycles_pause.is_some()
    }

    pub fn run_until_event(&mut self) {
        if self.cpu.is_halted() {
            self.bus.scheduler.skip_to_next_event();
        } else {
            loop {
                self.cpu.step(&mut self.bus);

                if self.bus.take_halt_request().is_some() {
                    self.cpu.halt_state = HaltState::Halted;
                    break;
                }

                if self.cpu.is_halted() || self.bus.scheduler.current >= self.bus.scheduler.next() {
                    break;
                }

                if let Some(cycles_per_iteration) = self.cpu.idle_loop_cycles {
                    self.skip_idle_iterations(cycles_per_iteration);
                }

                self.check_interrupts();
            }
        }

        self.handle_events();
        self.bus.copy_interrupt_info();
        self.check_interrupts();
    }

    fn skip_idle_iterations(&mut self, cycles_per_iteration: u64) {
        let current = self.bus.scheduler.current;
        let next = self.bus.scheduler.next();

        if next != u64::MAX && next > current {
            let iterations = (next - current - 1) / cycles_per_iteration;
            self.bus.scheduler.current += iterations * cycles_per_iteration;
        }
    }

    fn handle_events(&mut self) {
        while let Some((deadline, event)) = self.bus.scheduler.pop() {
            self.bus.activity += 1;

            match event {
                Event::Hblank | Event::HblankEnd | Event::ApuSample | Event::ApuSequencer => {
                    match event {
                        Event::Hblank => {
                            let trigger = self.bus.ppu.handle_hblank(&mut self.bus.interrupt_flag);
                            self.trigger_dma(trigger);
                        }
                        Event::HblankEnd => {
                            let scanline_event = self.bus.ppu.handle_hblank_end(&mut self.bus.interrupt_flag);

                            if scanline_event.vblank {
                                self.bus.keypad.poll(
                                    self.scripted_keypad
                                        .as_deref()
                                        .and_then(|keys| keys.try_into().ok())
                                        .unwrap_or(self.keypad),
                                    &mut self.bus.interrupt_flag,
                                );
                            }

                            if scanline_event.vblank {
                                self.trigger_dma(Some(Trigger::Vblank));
                            }

                            if (2..162).contains(&self.bus.ppu.vcount) {
                                self.trigger_dma(Some(Trigger::Vcount));
                            }
                        }
                        Event::ApuSample => {
                            self.bus.apu.advance_psg(deadline);
                            self.bus.apu.produce_sample()
                        }
                        Event::ApuSequencer => {
                            self.bus.apu.advance_psg(deadline);
                            self.bus.apu.psg.sequencer();
                        }
                        _ => unreachable!(),
                    }

                    match event {
                        Event::Hblank | Event::HblankEnd => {
                            self.bus.scheduler.push(event, deadline + CYCLES_PER_SCANLINE)
                        }
                        Event::ApuSample => {
                            self.apu_sample_remainder += self.apu_sample_period;
                            let cycles = self.apu_sample_remainder as u64;
                            self.apu_sample_remainder -= cycles as f64;
                            self.bus.scheduler.push(event, deadline + cycles);
                        }
                        Event::ApuSequencer => self.bus.scheduler.push(event, deadline + APU_SEQUENCER),
                        _ => unreachable!(),
                    }
                }
                Event::TimerOverflow(timer_id) => {
                    let overflow_mask = self.bus.timers.handle_overflow(
                        timer_id,
                        deadline,
                        &mut self.bus.scheduler,
                        &mut self.bus.interrupt_flag,
                    );

                    for timer_id in 0..2 {
                        if overflow_mask.is_set(timer_id) {
                            self.bus.pop_fifo(timer_id as u8)
                        }
                    }
                }
            }
        }
    }

    fn check_interrupts(&mut self) {
        if self.bus.pending_interrupt() != 0 {
            self.cpu.awake();
            if self.bus.ime_enabled() && self.cpu.registers.irq_enabled() {
                self.cpu.raise_irq(&mut self.bus)
            }
        }
    }

    pub fn take_frame(&mut self) -> bool {
        take(&mut self.bus.ppu.frame_ready)
    }

    pub fn trigger_dma(&mut self, trigger: Option<Trigger>) {
        if let Some(trigger) = trigger {
            for channel in 0..4 {
                self.bus.run_dma(channel, Some(trigger));
            }
        }
    }
}

impl Emulator for GBA {
    fn save(&mut self) -> Result<(), Error> {
        self.bus.gamepak.write_sav()?;

        Ok(())
    }

    fn frontend_mut(&mut self) -> &mut Frame {
        &mut self.bus.ppu.frontend
    }
}

impl Breakpoint for GBA {
    fn breakpoint_manager_ref(&self) -> &BreakpointManager {
        &self.cpu.breakpoint_manager
    }

    fn breakpoint_manager_mut(&mut self) -> &mut BreakpointManager {
        &mut self.cpu.breakpoint_manager
    }
}

impl Watchpoint for GBA {
    fn watchpoint_manager_ref(&self) -> &WatchpointManager {
        &self.bus.watchpoint_manager
    }

    fn watchpoint_manager_mut(&mut self) -> &mut WatchpointManager {
        &mut self.bus.watchpoint_manager
    }
}

impl Cycles for GBA {
    fn cycle_manager_ref(&self) -> &CycleManager {
        &self.cycle_manager
    }

    fn cycle_manager_mut(&mut self) -> &mut CycleManager {
        &mut self.cycle_manager
    }

    fn clock_rate(&self) -> f64 {
        GBA_CLOCK_SPEED as f64
    }

    fn elapsed_cycles(&self) -> u64 {
        self.bus.scheduler.current
    }
}

impl State for GBA {
    fn state_magic_name(&self) -> &[u8] {
        STATE_MAGIC_NAME
    }

    fn load_state(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let magic_len = STATE_MAGIC_NAME.len();
        if bytes.len() < magic_len || &bytes[..magic_len] != STATE_MAGIC_NAME {
            return Err(error_message("Not a Game Boy Advance save state".to_string()));
        }

        let decompressed_data = lz4_flex::decompress_size_prepended(&bytes[magic_len..])
            .map_err(|err| error_message(format!("Invalid save state: {err}")))?;
        let mut data: GBA = postcard::from_bytes(&decompressed_data)
            .map_err(|err| error_message(format!("Invalid save state: {err}")))?;

        if self.bus.gamepak.header != data.bus.gamepak.header {
            return Err(error_message("Save state is for a different game".to_string()));
        }

        self.save()?;

        // note to self: since rtc is based on sysytem clock be aware that the
        // time will automatically be updated to current time
        swap(&mut data.bus.watchpoint_manager, &mut self.bus.watchpoint_manager);

        swap(&mut data.cpu.breakpoint_manager, &mut self.cpu.breakpoint_manager);

        swap(&mut data.bus.gamepak.rom, &mut self.bus.gamepak.rom);
        swap(&mut data.bus.gamepak.sav_path, &mut self.bus.gamepak.sav_path);
        swap(&mut data.scripted_keypad, &mut self.scripted_keypad);

        data.bus.interrupt_enable_copy = self.bus.interrupt_enable_copy;
        data.bus.interrupt_master_enable_copy = self.bus.interrupt_master_enable_copy;
        data.bus.interrupt_flag_copy = self.bus.interrupt_flag_copy;

        data.apu_sample_period = self.apu_sample_period;
        swap(&mut data.bus.trace, &mut self.bus.trace);
        data.apu_sample_remainder = self.apu_sample_remainder;

        // unfortunate edge case when the emu is paused and then a state is
        // reloaded, since debugger backgrounds are filled during hblank, of
        // course debugger backgrounds will remain black until hblank end when
        // swapped with the frontend version when not paused :(; revisit this
        // when less tired
        data.bus.ppu.transparant_background = self.bus.ppu.transparant_background;
        data.bus.ppu.transparant_sprite_background = self.bus.ppu.transparant_sprite_background;
        data.bus.ppu.debugger_active = self.bus.ppu.debugger_active;
        data.force_buffer_change = true;

        data.force_screen_update = true;
        data.frontend_mut().buffer_changed = true;

        data.bus.ppu.debugger_snapshot();

        data.bus.ppu.skip_render = self.bus.ppu.skip_render;

        data.bus.apu.psg_mute = self.bus.apu.psg_mute;
        data.bus.apu.fifo_a.mute = self.bus.apu.fifo_a.mute;
        data.bus.apu.fifo_b.mute = self.bus.apu.fifo_b.mute;
        swap(&mut data.bus.apu.psg_output, &mut self.bus.apu.psg_output);
        data.bus.apu.psg_mixer.changed = true;

        swap(&mut data.cycle_manager, &mut self.cycle_manager);

        swap(&mut data.rewind_manager, &mut self.rewind_manager);

        *self = data;

        Ok(())
    }
}

impl Rewind for GBA {
    fn rewind_manager_ref(&self) -> &RewindManager {
        &self.rewind_manager
    }

    fn rewind_manager_mut(&mut self) -> &mut RewindManager {
        &mut self.rewind_manager
    }

    fn snapshot(&self) -> Result<Vec<u8>, Error> {
        self.save_state()
    }
}

impl Drop for GBA {
    fn drop(&mut self) {
        let _ = self.save();
    }
}

impl ScriptedInput for GBA {
    fn scripted_keypad_ref(&self) -> &Option<Vec<bool>> {
        &self.scripted_keypad
    }

    fn scripted_keypad_mut(&mut self) -> &mut Option<Vec<bool>> {
        &mut self.scripted_keypad
    }
}

impl ScriptTarget for GBA {
    fn read_u8(&mut self, address: u32) -> u8 {
        self.bus.read_u8(address, AccessType::Lua)
    }

    fn read_u16(&mut self, address: u32) -> u16 {
        self.bus.read_u16(address, AccessType::Lua)
    }

    fn read_u32(&mut self, address: u32) -> u32 {
        self.bus.read_u32(address, AccessType::Lua)
    }

    fn write_u8(&mut self, address: u32, value: u8) {
        self.bus.write_u8(address, value, AccessType::Lua);
    }

    fn write_u16(&mut self, address: u32, value: u16) {
        self.bus.write_u16(address, value, AccessType::Lua);
    }

    fn write_u32(&mut self, address: u32, value: u32) {
        self.bus.write_u32(address, value, AccessType::Lua);
    }

    fn read_cpu_register(&self, register_name: String) -> Result<u64, CpuError> {
        match register_name.as_str() {
            "cpsr" => Ok(self.cpu.registers.cpsr as u64),
            "r0" => Ok(self.cpu.registers.r[0] as u64),
            "r1" => Ok(self.cpu.registers.r[1] as u64),
            "r2" => Ok(self.cpu.registers.r[2] as u64),
            "r3" => Ok(self.cpu.registers.r[3] as u64),
            "r4" => Ok(self.cpu.registers.r[4] as u64),
            "r5" => Ok(self.cpu.registers.r[5] as u64),
            "r6" => Ok(self.cpu.registers.r[6] as u64),
            "r7" => Ok(self.cpu.registers.r[7] as u64),
            "r8" => Ok(self.cpu.registers.r[8] as u64),
            "r9" => Ok(self.cpu.registers.r[9] as u64),
            "r10" => Ok(self.cpu.registers.r[10] as u64),
            "r11" => Ok(self.cpu.registers.r[11] as u64),
            "r12" => Ok(self.cpu.registers.r[12] as u64),
            "r13" | "sp" => Ok(self.cpu.registers.r[13] as u64),
            "r14" | "lr" => Ok(self.cpu.registers.r[14] as u64),
            "r15" | "pc" => Ok(self.cpu.next_executing_address() as u64),
            _ => Err(CpuError::UnknownRegister),
        }
    }

    fn write_cpu_register(&mut self, register_name: String, value: u32) -> Result<(), CpuError> {
        match register_name.as_str() {
            "cpsr" => self.cpu.set_cpsr(value),
            "r0" => self.cpu.registers.r[0] = value,
            "r1" => self.cpu.registers.r[1] = value,
            "r2" => self.cpu.registers.r[2] = value,
            "r3" => self.cpu.registers.r[3] = value,
            "r4" => self.cpu.registers.r[4] = value,
            "r5" => self.cpu.registers.r[5] = value,
            "r6" => self.cpu.registers.r[6] = value,
            "r7" => self.cpu.registers.r[7] = value,
            "r8" => self.cpu.registers.r[8] = value,
            "r9" => self.cpu.registers.r[9] = value,
            "r10" => self.cpu.registers.r[10] = value,
            "r11" => self.cpu.registers.r[11] = value,
            "r12" => self.cpu.registers.r[12] = value,
            "r13" | "sp" => self.cpu.registers.r[13] = value,
            "r14" | "lr" => self.cpu.registers.r[14] = value,
            "r15" | "pc" => self.cpu.branch_to(value),
            _ => return Err(CpuError::UnknownRegister),
        }

        Ok(())
    }

    fn to_rgb(&self, value: u32) -> [u8; 3] {
        to_rbg_single(value, self.bus.ppu.frontend.pixel_format)
    }

    fn cpu_register_names(&self) -> &'static [&'static str] {
        &[
            "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11", "r12", "r13", "sp", "r14", "lr",
            "r15", "pc", "cpsr",
        ]
    }

    fn memory_domain_names(&self) -> &'static [&'static str] {
        &["rom", "oam", "palette", "vram", "iwram", "ewram"]
    }

    fn read_domain(&self, domain: &str, offset: usize) -> Result<u32, DomainError> {
        let region: &[u8] = match domain {
            "rom" => &self.bus.gamepak.rom,
            "vram" => &*self.bus.ppu.vram,
            "oam" => &*self.bus.ppu.oam,
            "iwram" => &*self.bus.iwram,
            "ewram" => &*self.bus.ewram,
            "palette" => &*self.bus.ppu.palette_ram,
            _ => return Err(DomainError::UnknownDomain),
        };

        region
            .get(offset)
            .copied()
            .map(|value| value as u32)
            .ok_or(DomainError::OutOfRange { size: region.len() })
    }

    fn write_domain(&mut self, domain: &str, offset: usize, value: u32) -> Result<(), DomainError> {
        self.bus.activity += 1;

        let region: &mut [u8] = match domain {
            "rom" => &mut *self.bus.gamepak.rom,
            "vram" => &mut *self.bus.ppu.vram,
            "oam" => &mut *self.bus.ppu.oam,
            "iwram" => &mut *self.bus.iwram,
            "ewram" => &mut *self.bus.ewram,
            "palette" => &mut *self.bus.ppu.palette_ram,
            _ => return Err(DomainError::UnknownDomain),
        };

        let old_value = region.get_mut(offset);

        match old_value {
            Some(v) => {
                *v = value as u8;
                Ok(())
            }
            None => Err(DomainError::OutOfRange { size: region.len() }),
        }
    }

    fn address_to_domain(&self, address: u32) -> Option<(&'static str, usize)> {
        let (domain, offset) = match address >> 24 {
            0x02 => ("ewram", Bus::ewram_index(address)),
            0x03 => ("iwram", Bus::iwram_index(address)),
            0x05 => ("palette", Bus::palette_index(address)),
            0x06 => ("vram", Bus::vram_index(address)),
            0x07 => ("oam", Bus::oam_index(address)),
            0x08..=0x0D => ("rom", address.get_bit_range(0..25) as usize),
            _ => return None,
        };

        Some((domain, offset))
    }
}
