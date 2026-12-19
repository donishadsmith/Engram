use serde::{Deserialize, Serialize};

/*
https://problemkaputt.de/psxspx-unpredictable-things.htm
  1F801100h-1F80110Bh   Timer 0         (w32)   (w32)   OK
  1F801110h-1F80111Bh   Timer 1         (w32)   (w32)   OK
  1F801120h-1F80112Bh   Timer 2         (w32)   (w32)   OK

   (w32) write full 32bits (left-shifted if address isn't word-aligned)

0x1f801104 + 0x10*N: MODE
  0     GATF  Synchronization Enable (0=Free Run, 1=Synchronize via GATM)
  1-2   GATM  Synchronization Mode   (0-3, see lists below)
                Synchronization Modes for Counter 0:
                  0 = Pause counter during Hblank(s)
                  1 = Reset counter to 0000h at Hblank(s)
                  2 = Reset counter to 0000h at Hblank(s) and pause outside of Hblank
                  3 = Pause until Hblank occurs once, then switch to Free Run
                Synchronization Modes for Counter 1:
                  Same as above, but using Vblank instead of Hblank
                Synchronization Modes for Counter 2:
                  0 or 3 = Stop counter at current value (forever, no h/v-blank start)
                  1 or 2 = Free Run (same as when Synchronization Disabled)
  3     ZRET  Reset counter to 0000h    (0=After Counter=FFFFh, 1=After Counter=COMP)
  4     CMP   IRQ when Counter=COMP     (0=Disable, 1=Enable)
  5     OVFL  IRQ when Counter=FFFFh    (0=Disable, 1=Enable)
  6     REPT  IRQ Once/Repeat Mode      (0=One-shot, 1=Repeatedly)
  7     LEVL  IRQ Pulse/Toggle Mode     (0=Short INTF=0 Pulse, 1=Toggle INTF on/off)
  8     EXTC  (Timers 0/1) Clock Source (0=System Clock, 1=Dotclock/Hblank)
  9     PSCL  (Timer 2) Prescaler       (0=Divide by 1, 1=Divide by 8)
  10    INTF  Interrupt Request         (0=Yes, 1=No) (Set after Writing)    (W=1) (R)
  11    EQUF  Reached COMP Value        (0=No, 1=Yes) (Reset after Reading)        (R)
  12    OVFF  Reached FFFFh Value       (0=No, 1=Yes) (Reset after Reading)        (R)
  13-15       Unused/zero               ("NTPS" on PS2 IOP)
  16-31       Garbage (next opcode)

*/

#[derive(Deserialize, Serialize)]
pub struct Timer {
    pub id: u8,
    pub count: u32, // 0x1f801100 + 0x10*N: COUNT; 16-31 is garbage
    pub mode: u32,  // 0x1f801104 + 0x10*N: MODE
    pub comp: u32,  // 0x1f801108 + 0x10*N: COMP; 16-31 is garbage
}

impl Timer {
    pub fn new(id: u8) -> Self {
        Self {
            id,
            count: 0,
            mode: (1 << 3) | (if id == 2 { 0b01 } else { 0 }),
            comp: 0,
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct Timers {
    pub timers: [Timer; 3],
}

impl Timers {
    pub fn new() -> Self {
        let timer0 = Timer::new(0);
        let timer1 = Timer::new(1);
        let timer2 = Timer::new(2);

        Self {
            timers: [timer0, timer1, timer2],
        }
    }
}
