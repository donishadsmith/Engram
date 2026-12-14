use psx::components::{
    bus::translate_address,
    cpu::{self, MipsInstruction, dissasembler::Dissasembler},
    psx::Psx,
};
use shared::script::MemoryAccessor;

#[test]
fn test_psx_post() {
    let mut psx = Psx::boot(0f64);

    while psx.bus.post != 7 {
        psx.run();
    }

    assert_eq!(psx.bus.post, 0x07)
}

// $env:PSXTRACE="1"; cargo test -p psx test_psx_explore -- --ignored --nocapture
/*
CURRENT PC 800366AC; PC 800366B0; NEXT PC 800366B4; INSTRUCTION: BEQ r2, r0, #00000018 (24) (00010000010000000000000000000110); STEP: 1999828
IO REGISTER READ: 1f801110
IO REGISTER READ: 1f801110
CURRENT PC 80036564; PC 80036568; NEXT PC 8003656C; INSTRUCTION: BNE r19, r2, #FFFFFFEC (-20) (00010110011000101111111111111011); STEP: 1999846
CURRENT PC 8003656C; PC 80036570; NEXT PC 80036574; INSTRUCTION: BEQ r2, r0, #0000000C (12) (00010000010000000000000000000011); STEP: 1999848
CURRENT PC 8003659C; PC 800365A0; NEXT PC 800365A4; INSTRUCTION: BNE r20, r16, #0000005C (92) (00010110100100000000000000010111); STEP: 1999858
CURRENT PC 80038AB8; PC 80038ABC; NEXT PC 80038AC0; INSTRUCTION: BEQ r2, r0, #000000D8 (216) (00010000010000000000000000110110); STEP: 1999865
CURRENT PC 800365B4; PC 800365B8; NEXT PC 800365BC; INSTRUCTION: BEQ r2, r0, #00000024 (36) (00010000010000000000000000001001); STEP: 1999871
IO REGISTER READ: 1f801814
CURRENT PC 800365D0; PC 800365D4; NEXT PC 800365D8; INSTRUCTION: BGEZ r3, #00000008 (8) (00000100011000010000000000000010); STEP: 1999878
CURRENT PC 800366D4; PC 800366D8; NEXT PC 800366DC; INSTRUCTION: BEQ r0, r0, #FFFFFFC8 (-56) (00010000000000001111111111110010); STEP: 1999889
IO REGISTER READ: 1f801814
CURRENT PC 800366AC; PC 800366B0; NEXT PC 800366B4; INSTRUCTION: BEQ r2, r0, #00000018 (24) (00010000010000000000000000000110); STEP: 1999894
IO REGISTER READ: 1f801110
IO REGISTER READ: 1f801110
CURRENT PC 80036564; PC 80036568; NEXT PC 8003656C; INSTRUCTION: BNE r19, r2, #FFFFFFEC (-20) (00010110011000101111111111111011); STEP: 1999912
CURRENT PC 8003656C; PC 80036570; NEXT PC 80036574; INSTRUCTION: BEQ r2, r0, #0000000C (12) (00010000010000000000000000000011); STEP: 1999914
CURRENT PC 8003659C; PC 800365A0; NEXT PC 800365A4; INSTRUCTION: BNE r20, r16, #0000005C (92) (00010110100100000000000000010111); STEP: 1999924
CURRENT PC 80038AB8; PC 80038ABC; NEXT PC 80038AC0; INSTRUCTION: BEQ r2, r0, #000000D8 (216) (00010000010000000000000000110110); STEP: 1999931
CURRENT PC 800365B4; PC 800365B8; NEXT PC 800365BC; INSTRUCTION: BEQ r2, r0, #00000024 (36) (00010000010000000000000000001001); STEP: 1999937
IO REGISTER READ: 1f801814
CURRENT PC 800365D0; PC 800365D4; NEXT PC 800365D8; INSTRUCTION: BGEZ r3, #00000008 (8) (00000100011000010000000000000010); STEP: 1999944
CURRENT PC 800366D4; PC 800366D8; NEXT PC 800366DC; INSTRUCTION: BEQ r0, r0, #FFFFFFC8 (-56) (00010000000000001111111111110010); STEP: 1999955
IO REGISTER READ: 1f801814
CURRENT PC 800366AC; PC 800366B0; NEXT PC 800366B4; INSTRUCTION: BEQ r2, r0, #00000018 (24) (00010000010000000000000000000110); STEP: 1999960
IO REGISTER READ: 1f801110
IO REGISTER READ: 1f801110
CURRENT PC 80036564; PC 80036568; NEXT PC 8003656C; INSTRUCTION: BNE r19, r2, #FFFFFFEC (-20) (00010110011000101111111111111011); STEP: 1999978
CURRENT PC 8003656C; PC 80036570; NEXT PC 80036574; INSTRUCTION: BEQ r2, r0, #0000000C (12) (00010000010000000000000000000011); STEP: 1999980
CURRENT PC 8003659C; PC 800365A0; NEXT PC 800365A4; INSTRUCTION: BNE r20, r16, #0000005C (92) (00010110100100000000000000010111); STEP: 1999990
CURRENT PC 80038AB8; PC 80038ABC; NEXT PC 80038AC0; INSTRUCTION: BEQ r2, r0, #000000D8 (216) (00010000010000000000000000110110); STEP: 1999997

SPU passed, new loop where kernel is checking for:

https://problemkaputt.de/psxspx-gpu-status-register.htm
1F801814h - GPUSTAT - GPU Status Register (R)

https://psx-spx.consoledev.net/timers/
timer 1, mapped at 0x1f801110 and clocked by either the system clock or the GPU's horizontal blank signal;

so checking if gpu is ready

Sequence:

Boot -> Kernel Initialization (entails copying the fucntion dispatch table to RAM) -> Hardware Ready Checks (SPU -> GPU)
*/
#[ignore]
#[test]
fn test_psx_explore() {
    let mut psx = Psx::boot(0f64);

    while psx.cpu.step < 2000000 {
        psx.run();
    }
}

#[ignore]
#[test]
fn test_psx_tty() {
    // https://psx-spx.consoledev.net/kernelbios/#parameters-registers-stack
    //  A(3Eh) or B(3Fh) puts(src)
    let mut psx = Psx::boot(0f64);

    while psx.cpu.step < 200000 {
        psx.run();

        eprintln!(
            "r9 = {:08X}, r4 = {:08X}, r5 = {:08X}, r6 = {:08X}, r7 = {:08X}",
            psx.cpu.registers.r[9],
            psx.cpu.registers.r[4],
            psx.cpu.registers.r[5],
            psx.cpu.registers.r[6],
            psx.cpu.registers.r[7]
        )
    }
}

/*

Nugget's open bios
Base: 000000A0; Current Index: 000000A0; Instruction: ADDIU r8, r0, #0000290C (00100100000010000010100100001100)
Base: 000000A0; Current Index: 000000A4; Instruction: JR r8 (00000001000000000000000000001000)
Base: 000000A0; Current Index: 000000A8; Instruction: SLL r0, r0, 0 (00000000000000000000000000000000) nop
Base: 000000A0; Current Index: 000000AC; Instruction: SLL r0, r0, 0 (00000000000000000000000000000000) nop


Base: 000000B0; Current Index: 000000B0; Instruction: ADDIU r8, r0, #0000292C (00100100000010000010100100101100)
Base: 000000B0; Current Index: 000000B4; Instruction: JR r8 (00000001000000000000000000001000)
Base: 000000B0; Current Index: 000000B8; Instruction: SLL r0, r0, 0 (00000000000000000000000000000000) nop
Base: 000000B0; Current Index: 000000BC; Instruction: SLL r0, r0, 0 (00000000000000000000000000000000) nop


Base: 000000C0; Current Index: 000000C0; Instruction: ADDIU r8, r0, #0000294C (00100100000010000010100101001100)
Base: 000000C0; Current Index: 000000C4; Instruction: JR r8 (00000001000000000000000000001000)
Base: 000000C0; Current Index: 000000C8; Instruction: SLL r0, r0, 0 (00000000000000000000000000000000) nop
Base: 000000C0; Current Index: 000000CC; Instruction: SLL r0, r0, 0 (00000000000000000000000000000000) nop
*/

#[ignore]
#[test]
fn test_check_psx_table_handlers() {
    let mut psx = Psx::boot(0f64);
    let base = 0x000000A0;

    loop {
        psx.run();

        if psx.bus.read::<u32>(0xC4, MemoryAccessor::Lua) != 0 {
            for offset in (0x00..=0x20).step_by(16) {
                for start in (0..16).step_by(4) {
                    let address = base + offset;
                    let index = (address + start) as u32;
                    let instruction = psx.bus.read::<u32>(index, MemoryAccessor::Lua);
                    let dissembled = Dissasembler(MipsInstruction(instruction)).translate();

                    eprintln!(
                        "Base: {address:08X}; Current Index: {index:08X}; Instruction: {} ({:032b})",
                        dissembled, instruction
                    );
                }

                eprintln!("\n")
            }

            break;
        }
    }
}

/*
Instruction: ADDIU r8, r0, #0000290C (00100100000010000010100100001100); r8 0000290C
JR r8
SLL r0, r0, 0
LUI r8, #00000000
ADDIU r8, r8, #00000200
SLL r10, r9, 2
ADD r10, r10, r8
LW r10, #00000000 r10
ADDIU r8, r0, #000000A0
JR r10
SLL r0, r0, 0
*/

#[ignore]
#[test]
fn test_check_dispatch_sequence() {
    let mut psx = Psx::boot(0f64);
    let base = 0x000000A0;

    let mut check_sequence = false;
    let mut counter = 10;
    loop {
        psx.run();

        let instruction = 0b00100100000010000010100100001100;
        let next_instruction = 0b00000001000000000000000000001000;
        let next_pc_instruction = psx.bus.read::<u32>(psx.cpu.registers.pc, MemoryAccessor::Lua);
        if psx.cpu.dissasembler.0.0 == 0b00100100000010000010100100001100
            && next_pc_instruction == next_instruction
            && !check_sequence
        {
            eprintln!(
                "Instruction: {} ({:032b}); r8 {:08X}",
                psx.cpu.dissasembler.translate(),
                instruction,
                psx.cpu.registers.r[8]
            ); //sanity check

            check_sequence = true;
        }

        if check_sequence {
            eprintln!("{}", Dissasembler(MipsInstruction(next_pc_instruction)).translate());
            // r9=00000099 at this point; func
            // SLL r10, r9, 2  r10 afterwards is r10=00000264; the offset
            // ADD r10, r10, r8 (00000200) is done making it r10=00000464; the address for entry
            // 99 is add_nullcon_driver()
            // eprintln!("r10={:08x}; r8={:08X}\n", psx.cpu.registers.r[10], psx.cpu.registers.r[8]);
            counter -= 1;
        }

        if counter == 0 {
            //eprintln!("Instruction: {}", Dissasembler(MipsInstruction(psx.bus.read::<u32>(0x00000464,
            // MemoryAccessor::Lua))).translate());
            break;
        }
    }
}

#[ignore]
// A(3Ch) or B(3Dh) putchar(char)
#[test]
fn test_check_putchar() {
    let mut check_sequence = false;
    let mut counter = 100;
    let mut psx = Psx::boot(0f64);

    loop {
        psx.run();
        if (psx.cpu.registers.r[9] == 0x3C || psx.cpu.registers.r[9] == 0x3D) & !check_sequence {
            check_sequence = true
        }

        if check_sequence {
            let executing_instruction = psx
                .bus
                .read::<u32>(psx.cpu.registers.executing_address, MemoryAccessor::Lua);
            eprintln!("{}", Dissasembler(MipsInstruction(executing_instruction)).translate());
            counter -= 1;
        }

        if counter == 0 {
            break;
        }
    }
}

/*
Letter: :; Step: 258012, Excecuting Address: BFC04574
Letter: 0; Step: 258109, Excecuting Address: BFC045D8
Letter: :; Step: 258293, Excecuting Address: BFC04574
Letter: 0; Step: 258390, Excecuting Address: BFC045D8
Letter: %; Step: 260597, Excecuting Address: BFC07124
Letter: P; Step: 260903, Excecuting Address: BFC04838
Letter: S; Step: 261143, Excecuting Address: BFC04838
Letter: -; Step: 261383, Excecuting Address: BFC04838
Letter: X; Step: 261623, Excecuting Address: BFC04838
Letter:  ; Step: 261863, Excecuting Address: BFC04838
Letter: R; Step: 262103, Excecuting Address: BFC04838
Letter: e; Step: 262343, Excecuting Address: BFC04838
Letter: a; Step: 262583, Excecuting Address: BFC04838
Letter: l; Step: 262823, Excecuting Address: BFC04838
Letter: t; Step: 263063, Excecuting Address: BFC04838
Letter: i; Step: 263303, Excecuting Address: BFC04838
Letter: m; Step: 263543, Excecuting Address: BFC04838
Letter: e; Step: 263783, Excecuting Address: BFC04838
Letter:  ; Step: 264023, Excecuting Address: BFC04838
Letter: K; Step: 264263, Excecuting Address: BFC04838
Letter: e; Step: 264503, Excecuting Address: BFC04838
Letter: r; Step: 264743, Excecuting Address: BFC04838
Letter: n; Step: 264983, Excecuting Address: BFC04838
Letter: e; Step: 265223, Excecuting Address: BFC04838
Letter: l; Step: 265463, Excecuting Address: BFC04838
Letter:  ; Step: 265703, Excecuting Address: BFC04838
Letter: O; Step: 265943, Excecuting Address: BFC04838
Letter: p; Step: 266183, Excecuting Address: BFC04838
Letter: e; Step: 266423, Excecuting Address: BFC04838
Letter: n; Step: 266663, Excecuting Address: BFC04838
Letter: B; Step: 266903, Excecuting Address: BFC04838
Letter: i; Step: 267143, Excecuting Address: BFC04838
Letter: o; Step: 267383, Excecuting Address: BFC04838
Letter: s; Step: 267623, Excecuting Address: BFC04838
Letter:  ; Step: 267863, Excecuting Address: BFC04838
Letter: -; Step: 268103, Excecuting Address: BFC04838
Letter:  ; Step: 268343, Excecuting Address: BFC04838
Letter: b; Step: 268583, Excecuting Address: BFC04838
Letter: u; Step: 268823, Excecuting Address: BFC04838
Letter: i; Step: 269063, Excecuting Address: BFC04838
Letter: l; Step: 269303, Excecuting Address: BFC04838
Letter: d; Step: 269543, Excecuting Address: BFC04838
Letter:  ; Step: 269783, Excecuting Address: BFC04838
Letter: i; Step: 270023, Excecuting Address: BFC04838
Letter: d; Step: 270263, Excecuting Address: BFC04838
Letter:  ; Step: 270503, Excecuting Address: BFC04838
Letter: -; Step: 270761, Excecuting Address: BFC071E8
Letter: .; Step: 270790, Excecuting Address: BFC07270
Letter: /; Step: 270793, Excecuting Address: BFC07378
Letter: l; Step: 270796, Excecuting Address: BFC073A0
Letter: u; Step: 270918, Excecuting Address: BFC04838
Letter: n; Step: 271158, Excecuting Address: BFC04838
Letter: k; Step: 271398, Excecuting Address: BFC04838
Letter: n; Step: 271638, Excecuting Address: BFC04838
Letter: o; Step: 271878, Excecuting Address: BFC04838
Letter: w; Step: 272118, Excecuting Address: BFC04838
Letter: n; Step: 272358, Excecuting Address: BFC04838
Letter: %; Step: 272612, Excecuting Address: BFC07124
Letter: .; Step: 272956, Excecuting Address: BFC04838
Letter: C; Step: 273453, Excecuting Address: BFC04838
Letter: o; Step: 273693, Excecuting Address: BFC04838
Letter: p; Step: 273933, Excecuting Address: BFC04838
Letter: y; Step: 274173, Excecuting Address: BFC04838
Letter: r; Step: 274413, Excecuting Address: BFC04838
Letter: i; Step: 274653, Excecuting Address: BFC04838
Letter: g; Step: 274893, Excecuting Address: BFC04838
Letter: h; Step: 275133, Excecuting Address: BFC04838
Letter: t; Step: 275373, Excecuting Address: BFC04838
Letter:  ; Step: 275613, Excecuting Address: BFC04838
Letter: (; Step: 275853, Excecuting Address: BFC04838
Letter: C; Step: 276093, Excecuting Address: BFC04838
Letter: ); Step: 276333, Excecuting Address: BFC04838
Letter:  ; Step: 276573, Excecuting Address: BFC04838
Letter: 2; Step: 276813, Excecuting Address: BFC04838
Letter: 0; Step: 277053, Excecuting Address: BFC04838
Letter: 1; Step: 277293, Excecuting Address: BFC04838
Letter: 9; Step: 277533, Excecuting Address: BFC04838
Letter: -; Step: 277773, Excecuting Address: BFC04838
Letter: 2; Step: 278013, Excecuting Address: BFC04838
Letter: 0; Step: 278253, Excecuting Address: BFC04838
Letter: 2; Step: 278493, Excecuting Address: BFC04838
Letter: 6; Step: 278733, Excecuting Address: BFC04838
Letter:  ; Step: 278973, Excecuting Address: BFC04838
Letter: P; Step: 279213, Excecuting Address: BFC04838
Letter: C; Step: 279453, Excecuting Address: BFC04838
Letter: S; Step: 279693, Excecuting Address: BFC04838
Letter: X; Step: 279933, Excecuting Address: BFC04838
Letter: -; Step: 280173, Excecuting Address: BFC04838
Letter: R; Step: 280413, Excecuting Address: BFC04838
Letter: e; Step: 280653, Excecuting Address: BFC04838
Letter: d; Step: 280893, Excecuting Address: BFC04838
Letter: u; Step: 281133, Excecuting Address: BFC04838
Letter: x; Step: 281373, Excecuting Address: BFC04838
Letter:  ; Step: 281613, Excecuting Address: BFC04838
Letter: a; Step: 281853, Excecuting Address: BFC04838
Letter: u; Step: 282093, Excecuting Address: BFC04838
Letter: t; Step: 282333, Excecuting Address: BFC04838
Letter: h; Step: 282573, Excecuting Address: BFC04838
Letter: o; Step: 282813, Excecuting Address: BFC04838
Letter: r; Step: 283053, Excecuting Address: BFC04838
Letter: s; Step: 283293, Excecuting Address: BFC04838
Letter: .; Step: 283533, Excecuting Address: BFC04838
Letter: %; Step: 284119, Excecuting Address: BFC07124
Letter: K; Step: 284239, Excecuting Address: BFC04838
Letter: E; Step: 284479, Excecuting Address: BFC04838
Letter: R; Step: 284719, Excecuting Address: BFC04838
Letter: N; Step: 284959, Excecuting Address: BFC04838
Letter: E; Step: 285199, Excecuting Address: BFC04838
Letter: L; Step: 285439, Excecuting Address: BFC04838
Letter:  ; Step: 285679, Excecuting Address: BFC04838
Letter: S; Step: 285919, Excecuting Address: BFC04838
Letter: E; Step: 286159, Excecuting Address: BFC04838
Letter: T; Step: 286399, Excecuting Address: BFC04838
Letter: U; Step: 286639, Excecuting Address: BFC04838
Letter: P; Step: 286879, Excecuting Address: BFC04838
Letter: !; Step: 287119, Excecuting Address: BFC04838
Letter:  ; Step: 287678, Excecuting Address: BFC07A94
Letter: /; Step: 287700, Excecuting Address: 00001F14
Letter: (; Step: 287702, Excecuting Address: 00001F1C
Letter: %; Step: 288208, Excecuting Address: BFC07124
Letter: C; Step: 288652, Excecuting Address: BFC04838
Letter: o; Step: 288892, Excecuting Address: BFC04838
Letter: n; Step: 289132, Excecuting Address: BFC04838
Letter: f; Step: 289372, Excecuting Address: BFC04838
Letter: i; Step: 289612, Excecuting Address: BFC04838
Letter: g; Step: 289852, Excecuting Address: BFC04838
Letter: u; Step: 290092, Excecuting Address: BFC04838
Letter: r; Step: 290332, Excecuting Address: BFC04838
Letter: a; Step: 290572, Excecuting Address: BFC04838
Letter: t; Step: 290812, Excecuting Address: BFC04838
Letter: i; Step: 291052, Excecuting Address: BFC04838
Letter: o; Step: 291292, Excecuting Address: BFC04838
Letter: n; Step: 291532, Excecuting Address: BFC04838
Letter:  ; Step: 291772, Excecuting Address: BFC04838
Letter: :; Step: 292012, Excecuting Address: BFC04838
Letter:  ; Step: 292252, Excecuting Address: BFC04838
Letter: E; Step: 292492, Excecuting Address: BFC04838
Letter: v; Step: 292732, Excecuting Address: BFC04838
Letter: C; Step: 292972, Excecuting Address: BFC04838
Letter: B; Step: 293212, Excecuting Address: BFC04838
Letter:  ; Step: 293474, Excecuting Address: BFC04ECC
Letter: 0; Step: 294387, Excecuting Address: BFC04838
Letter: x; Step: 294627, Excecuting Address: BFC04838
Letter: -; Step: 294885, Excecuting Address: BFC071E8
Letter: .; Step: 294937, Excecuting Address: BFC07270
Letter: /; Step: 294940, Excecuting Address: BFC07378
Letter: l; Step: 294943, Excecuting Address: BFC073A0
Letter: 0; Step: 295053, Excecuting Address: BFC0759C
Letter: 1; Step: 295065, Excecuting Address: BFC0759C
Letter: 0; Step: 295352, Excecuting Address: BFC04838
Letter: %; Step: 295606, Excecuting Address: BFC07124
Letter:  ; Step: 295664, Excecuting Address: BFC04ECC
Letter: p; Step: 298442, Excecuting Address: BFC05738
Letter: %; Step: 298696, Excecuting Address: BFC07124
Letter: T; Step: 298757, Excecuting Address: BFC04838
Letter: C; Step: 298997, Excecuting Address: BFC04838
Letter: B; Step: 299237, Excecuting Address: BFC04838
Letter:  ; Step: 299499, Excecuting Address: BFC04ECC
Letter: 0; Step: 300638, Excecuting Address: BFC04838
Letter: x; Step: 300878, Excecuting Address: BFC04838
Letter: -; Step: 301136, Excecuting Address: BFC071E8
Letter: .; Step: 301188, Excecuting Address: BFC07270
Letter: /; Step: 301191, Excecuting Address: BFC07378
Letter: l; Step: 301194, Excecuting Address: BFC073A0
Letter: 4; Step: 301304, Excecuting Address: BFC0759C
Letter: 0; Step: 301357, Excecuting Address: BFC04838
Letter: 4; Step: 301597, Excecuting Address: BFC04838
Letter: %; Step: 301851, Excecuting Address: BFC07124
:0:0%PS-X Realtime Kernel OpenBios - build id -./lunknown%.Copyright (C) 2019-2026 PCSX-Redux authors.%KERNEL SETUP! /(%Configuration : EvCB 0x-./l010% p%TCB 0x-./l404%
*/

// lazy and jank way
#[ignore]
#[test]
fn test_check_openbios_tty_jankily() {
    let mut psx = Psx::boot(0f64);
    let mut previous_char: Option<u32> = None;
    let mut chars: Vec<char> = Vec::new();

    for step in (0..302539) {
        psx.run();

        if (0x20u32..=0x7Eu32).contains(&psx.cpu.registers.r[4]) {
            let current_char = psx.cpu.registers.r[4];
            if (current_char as u8).is_ascii() && Some(current_char) != previous_char {
                chars.push((current_char as u8 as char));
                eprintln!(
                    "Letter: {}; Step: {step}, Excecuting Address: {:08X}",
                    (current_char as u8 as char),
                    psx.cpu.registers.executing_address
                );
                previous_char = Some(current_char);
            }
        }
    }

    let message: String = chars.into_iter().collect();
    eprintln!("{}", message);
}

// common denominator id executing address at BFC04838

/*
running 1 test
Letter: P; Step: 260906, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: S; Step: 261146, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: -; Step: 261386, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: X; Step: 261626, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 261866, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: R; Step: 262106, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 262346, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: a; Step: 262586, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: l; Step: 262826, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 263066, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: i; Step: 263306, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: m; Step: 263546, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 263786, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 264026, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: K; Step: 264266, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 264506, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 264746, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 264986, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 265226, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: l; Step: 265466, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 265706, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: O; Step: 265946, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: p; Step: 266186, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 266426, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 266666, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: B; Step: 266906, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: i; Step: 267146, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: o; Step: 267386, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: s; Step: 267626, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 267866, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: -; Step: 268106, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 268346, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: b; Step: 268586, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: u; Step: 268826, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: i; Step: 269066, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: l; Step: 269306, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: d; Step: 269546, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 269786, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: i; Step: 270026, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: d; Step: 270266, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 270506, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: u; Step: 270921, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 271161, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: k; Step: 271401, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 271641, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: o; Step: 271881, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: w; Step: 272121, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 272361, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: .; Step: 272959, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 
; Step: 273199, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 273456, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: o; Step: 273696, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: p; Step: 273936, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: y; Step: 274176, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 274416, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: i; Step: 274656, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: g; Step: 274896, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: h; Step: 275136, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 275376, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 275616, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: (; Step: 275856, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 276096, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: ); Step: 276336, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 276576, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 2; Step: 276816, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 277056, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 1; Step: 277296, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 9; Step: 277536, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: -; Step: 277776, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 2; Step: 278016, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 278256, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 2; Step: 278496, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 6; Step: 278736, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 278976, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: P; Step: 279216, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 279456, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: S; Step: 279696, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: X; Step: 279936, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: -; Step: 280176, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: R; Step: 280416, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 280656, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: d; Step: 280896, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: u; Step: 281136, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: x; Step: 281376, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 281616, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: a; Step: 281856, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: u; Step: 282096, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 282336, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: h; Step: 282576, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: o; Step: 282816, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 283056, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: s; Step: 283296, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: .; Step: 283536, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 
; Step: 283776, Post: 5, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: K; Step: 284242, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: E; Step: 284482, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: R; Step: 284722, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: N; Step: 284962, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: E; Step: 285202, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: L; Step: 285442, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 285682, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: S; Step: 285922, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: E; Step: 286162, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: T; Step: 286402, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: U; Step: 286642, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: P; Step: 286882, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: !; Step: 287122, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 
; Step: 287362, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 
; Step: 288398, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 288655, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: o; Step: 288895, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 289135, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: f; Step: 289375, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: i; Step: 289615, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: g; Step: 289855, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: u; Step: 290095, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 290335, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: a; Step: 290575, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 290815, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: i; Step: 291055, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: o; Step: 291295, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 291535, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 291775, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: :; Step: 292015, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 292255, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: E; Step: 292495, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: v; Step: 292735, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 292975, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: B; Step: 293215, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:         ; Step: 293455, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 294390, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: x; Step: 294630, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 1; Step: 295115, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 295355, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:         ; Step: 295645, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:         ; Step: 296580, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: T; Step: 298760, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 299000, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: B; Step: 299240, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:         ; Step: 299480, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 300641, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: x; Step: 300881, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 301360, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 4; Step: 301600, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 
; Step: 301883, Post: 6, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 1313129, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: u; Step: 1313369, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 1313609, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 1313849, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 1314089, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 1314329, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 1314569, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 1314809, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: h; Step: 1315049, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 1315289, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: a; Step: 1315529, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: p; Step: 1315769, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 1316009, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: s; Step: 1316249, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 1316489, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: a; Step: 1316729, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 1316969, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 1317209, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: :; Step: 1317449, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 1317689, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1318312, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: x; Step: 1318552, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 8; Step: 1318792, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1319032, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1319272, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 4; Step: 1319512, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: c; Step: 1319752, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 2; Step: 1319992, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: b; Step: 1320232, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1320472, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 
; Step: 1320755, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: C; Step: 1321246, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: u; Step: 1321486, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 1321726, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: r; Step: 1321966, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 1322206, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 1322446, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: t; Step: 1322686, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 1322926, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: h; Step: 1323166, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 1323406, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: a; Step: 1323646, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: p; Step: 1323886, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 1324126, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: e; Step: 1324366, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: n; Step: 1324606, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: d; Step: 1324846, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: :; Step: 1325086, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter:  ; Step: 1325326, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1325949, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: x; Step: 1326189, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 8; Step: 1326429, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1326669, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1326909, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 4; Step: 1327149, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: c; Step: 1327389, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 2; Step: 1327629, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: c; Step: 1327869, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 0; Step: 1328109, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4
Letter: 
; Step: 1328392, Post: 7, Excecuting Address: BFC00468, PC: B0, Next PC: 000000B4


PS-X Realtime Kernel OpenBios - build id unknown.
Copyright (C) 2019-2026 PCSX-Redux authors.
KERNEL SETUP!

Configuration : EvCB    0x10            TCB     0x04
Current heap start: 0x8004c2b0
Current heap end: 0x8004c2c0
*/
#[ignore]
#[test]
fn test_check_openbios_tty_less_jankily() {
    let mut psx = Psx::boot(0f64);
    let mut chars: Vec<char> = Vec::new();

    for step in (0..2000000) {
        psx.run();

        if psx.cpu.registers.pc == 0xB0 && psx.cpu.registers.r[9] == 0x3D {
            let current_char = psx.cpu.registers.r[4];
            chars.push((current_char as u8 as char));
            eprintln!(
                "Letter: {}; Step: {step}, Post: {}, Excecuting Address: {:08X}, PC: {:0X}, Next PC: {:08X}",
                (current_char as u8 as char),
                psx.bus.post,
                psx.cpu.registers.executing_address,
                psx.cpu.registers.pc,
                psx.cpu.registers.next_pc
            );
        }
    }

    let message: String = chars.into_iter().collect();
    eprintln!("\n\n{}", message);
}
/*
#[test]
fn test_psx_post() {
    let mut psx = Psx::boot(0f64);

    let mut steps: u64 = 0;
    while psx.bus.post != 7 {
        steps += 1;
        psx.run();
    }

    // 12/04/26 - commit = psx post 7
    // PC=BFC07D14; Post=1; Instruction=10100010000000100010000001000001; Number of Steps=57772
    // PC=BFC07D3C; Post=2; Instruction=10100010000000100010000001000001; Number of Steps=57789
    // PC=BFC07D48; Post=3; Instruction=10100010000000100010000001000001; Number of Steps=249885
    // PC=BFC07D8C; Post=4; Instruction=10100010000000100010000001000001; Number of Steps=254016
    // PC=BFC04D7C; Post=5; Instruction=10100010000000100010000001000001; Number of Steps=257904
    // PC=BFC04D8C; Post=6; Instruction=10100010000000100010000001000001; Number of Steps=258531
    // PC=BFC07F30; Post=7; Instruction=10100010000000100010000001000001; Number of Steps=302539
    // Beyond: unsurprisingly infinite loop but good enough for 7 and under since it can terminate
    //let instruction = psx.bus.peek::<u32>(psx.cpu.registers.current_pc);
    let instruction = psx.cpu.dissasembler.0.0;
    let dissasembled = psx.cpu.dissasembler.translate();
    // PC=BFC07F30; Post=7; Instruction: SB r2, #00002041 r16 (10100010000000100010000001000001); Number of Steps=302539
    //eprintln!(
    //    "PC={:8X}; Post={}; Instruction={:032b}; Number of Steps={steps}",
    //    psx.cpu.registers.current_pc, psx.bus.post, instruction
    //);

    eprintln!(
        "PC={:8X}; Post={}; Instruction: {dissasembled} ({:032b}); Number of Steps={steps}",
        psx.cpu.registers.current_pc, psx.bus.post, instruction
    );
    assert_eq!(psx.bus.post, 0x07)
}


#[ignore]
#[test]
fn test_psx_step() {
    let mut psx = Psx::boot(0f64);

    let mut steps: u64 = 0;
    for _ in (0..900014) {
        steps += 1;
        psx.run();

        if psx.cpu.registers.next_pc == 0xBFC22630 {
            break;
        }
    }

    // 12/04/26 - commit = psx post 7
    // PC=BFC07D14; Post=1; Instruction=10100010000000100010000001000001; Number of Steps=57772
    // PC=BFC07D3C; Post=2; Instruction=10100010000000100010000001000001; Number of Steps=57789
    // PC=BFC07D48; Post=3; Instruction=10100010000000100010000001000001; Number of Steps=249885
    // PC=BFC07D8C; Post=4; Instruction=10100010000000100010000001000001; Number of Steps=254016
    // PC=BFC04D7C; Post=5; Instruction=10100010000000100010000001000001; Number of Steps=257904
    // PC=BFC04D8C; Post=6; Instruction=10100010000000100010000001000001; Number of Steps=258531
    // PC=BFC07F30; Post=7; Instruction=10100010000000100010000001000001; Number of Steps=302539
    let instruction = psx.cpu.dissasembler.0.0;
    let dissasembled = psx.cpu.dissasembler.translate();
    // PC=BFC07F30; Post=7; Instruction: SB r2, #00002041 r16 (10100010000000100010000001000001); Number of Steps=302539
    // PC=BFC094FC; Post=7; Instruction: LBU r3, #00000000 r5 (10010000101000110000000000000000); Number of Steps=400000
    // PC=BFC0950C; Post=7; Instruction: ADDIU r4, r4, #00000001 (00100100100001000000000000000001); Number of Steps=500000
    // PC=BFC0950C; Post=7; Instruction: ADDIU r4, r4, #00000001 (00100100100001000000000000000001); Number of Steps=550000
    // PC=BFC0950C; Post=7; Instruction: ADDIU r4, r4, #00000001 (00100100100001000000000000000001); Number of Steps=600000
    // Current PC=BFC09508; PC=BFC0950C; Next PC=BFC094FC, Post=7; Instruction: BNE r5, r7, #FFFFFFF0 (-16) (00010100101001111111111111111100); Number of Steps=700000;  r5 BFC1DCAB;  r7 BFC22634
    // Current PC=BFC0950C; PC=BFC094FC; Next PC=BFC09500, Post=7; Instruction: ADDIU r4, r4, #00000004 (00100100100001000000000000000001); Number of Steps=700001; r5 BFC1DCAB;  r7 BFC22634
    // Current PC=BFC094FC; PC=BFC09500; Next PC=BFC09504, Post=7; Instruction: LBU r3, #00000000 r5 (10010000101000110000000000000000); Number of Steps=700002; r5 BFC1DCAB;  r7 BFC22634
    // Current PC=BFC09500; PC=BFC09504; Next PC=BFC09508, Post=7; Instruction: ADDIU r5, r5, #00000004 (00100100101001010000000000000001); Number of Steps=700003; r5 BFC1DCAC;  r7 BFC22634
    // Current PC=BFC09504; PC=BFC09508; Next PC=BFC0950C, Post=7; Instruction: SB r3, #00000000 r4 (10100000100000110000000000000000); Number of Steps=700004; r5 BFC1DCAC;  r7 BFC22634
    // Current PC=BFC09508; PC=BFC0950C; Next PC=BFC094FC, Post=7; Instruction: BNE r5, r7, #FFFFFFF0 (-16) (00010100101001111111111111111100); Number of Steps=700005; r5 BFC1DCAC;  r7 BFC22634
    // Current PC=80039364; PC=80039368; Next PC=80039358, Post=7; Instruction: BEQ r2, r0, #FFFFFFF0 (-16) (00010000010000001111111111111100); Number of Steps=900000; r2 00000000;  r0 00000000; same instruction occurs 5 steps later at 900005
    // Current PC=80039368; PC=80039358; Next PC=8003935C, Post=7; Instruction: SLL r0, r0, 0 (00000000000000000000000000000000); Number of Steps=900001 ; r0 00000000; r2 00000000;  r0 00000000; Load Delay 2- r2, value: 00000000
    // Current PC=80039358; PC=8003935C; Next PC=80039360, Post=7; Instruction: LHU r2, #00001DAE r3 (10010100011000100001110110101110); Number of Steps=900002; r3 1F800000; address 1F801DAE (this is the SPU Status Register (SPUSTAT)); Load Delay 2- r2, value: 00000000
    // Current PC=80039364; PC=80039368; Next PC=80039358, Post=7; Instruction: BEQ r2, r0, #FFFFFFF0 (-16) (00010000010000001111111111111100); Number of Steps=1000000 r0 00000000; r2 00000000
    // Current PC=80039364; PC=80039368; Next PC=80039358, Post=7; Instruction: BEQ r2, r0, #FFFFFFF0 (-16) (00010000010000001111111111111100); Number of Steps=2000000   r0 00000000; r2 00000000
    // Current PC=80039364; PC=80039368; Next PC=80039358, Post=7; Instruction: BEQ r2, r0, #FFFFFFF0 (-16) (00010000010000001111111111111100); Number of Steps=5000000   r0 00000000; r2 00000000
    //
    //eprintln!(
    //    "PC={:8X}; Post={}; Instruction={:032b}; Number of Steps={steps}",
    //    psx.cpu.registers.current_pc, psx.bus.post, instruction
    //);

    /*
        from https://problemkaputt.de/psx-spx.htm#spucontrolandstatusregister
        1F801DAAh - SPU Control Register (SPUCNT)
        15    SPU Soft Reset          (0=Reset/KeyOff, 1=Normal)  ;\Don't care
        14    Mute SPU                (0=Mute, 1=Unmute)          ;/for CD Audio)
        13-10 Noise Frequency Shift   (0..0Fh = Low .. High Frequency)
        9-8   Noise Frequency Step    (0..03h = Step "4,5,6,7")
        7     Reverb Master Enable    (0=Disabled, 1=Enabled)
        6     IRQ9 Enable (0=Disabled/Acknowledge, 1=Enabled; only when Bit15=1)
        5-4   Sound RAM Transfer Mode (0=Stop, 1=ManualWrite, 2=DMAwrite, 3=DMAread)
        3     External Audio Reverb   (0=Off, 1=On)
        2     CD Audio Reverb         (0=Off, 1=On) (for CD-DA and XA-ADPCM)
        1     External Audio Enable   (0=Off, 1=On)
        0     CD Audio Enable         (0=Off, 1=On) (for CD-DA and XA-ADPCM)
        Changes to bit0-5 aren't applied immediately; after writing to SPUCNT, it'd be usually recommended to wait until the LSBs of SPUSTAT are updated accordingly. Before setting a new Transfer Mode, it'd be recommended first to set the "Stop" mode (and, again, wait until Stop is applied in SPUSTAT).
        If and as long as SPUCNT.bit15=0: All voices are Keyed Off, writes to Key On are ignored, and all voices are forced to ADSR volume=0000h.

        1F801DAEh - SPU Status Register (SPUSTAT) (R)
        15-12 Unknown/Unused (seems to be usually zero)
        11    Writing to First/Second half of Capture Buffers (0=First, 1=Second)
        10    Data Transfer Busy Flag          (0=Ready, 1=Busy)
        9     Data Transfer DMA Read Request   (0=No, 1=Yes)
        8     Data Transfer DMA Write Request  (0=No, 1=Yes)
        7     Data Transfer DMA Read/Write Request ;seems to be same as SPUCNT.Bit5
        6     IRQ9 Flag                        (0=No, 1=Interrupt Request)
        5-0   Current SPU Mode   (same as SPUCNT.Bit5-0, but, applied a bit delayed)
        When switching SPUCNT to DMA-read mode, status bit9 and bit7 aren't set immediately (apparently the SPU is first internally collecting the data in the Fifo, before transferring it).
        Bit11 indicates if data is currently written to the first or second half of the four 1K-byte capture buffers (for CD Audio left/right, and voice 1/3). Note: Bit11 works only if Bit2 and/or Bit3 of Port 1F801DACh are set.
        The SPUSTAT register should be treated read-only (writing is possible in so far that the written value can be read-back for a short moment, however, thereafter the hardware is overwriting that value).
     */

    // After putting a fake value for the spu status register:
    // Current PC=80039338; PC=8003933C; Next PC=8003932C, Post=7; Instruction: BNE r3, r0, #FFFFFFF0 (-16) (00010100011000001111111111111100); Number of Steps=900004; r2 1F800000;  r0 00000000
    // Current PC=80039338; PC=8003933C; Next PC=8003932C, Post=7; Instruction: BNE r3, r0, #FFFFFFF0 (-16) (00010100011000001111111111111100); Number of Steps=900009 r2 1F800000;  r0 00000000 r3 00000030;
    // Current PC=8003932C; PC=80039330; Next PC=80039334, Post=7; Instruction: LHU r3, #00001DAE r2 (10010100010000110001110110101110); Number of Steps=900011 r2 1F800000;  r0 00000000 r3 00000030; address 1F801DAE;
    // Current PC=80039338; PC=8003933C; Next PC=8003932C, Post=7; Instruction: BNE r3, r0, #FFFFFFF0 (-16) (00010100011000001111111111111100); Number of Steps=900014 r2 1F800000;  r0 00000000 r3 00000030;

    eprintln!(
        "Current PC={:8X}; PC={:8X}; Next PC={:8X}, Post={}; Instruction: {dissasembled} ({:032b}); Number of Steps={steps}",
        psx.cpu.registers.current_pc, psx.cpu.registers.pc, psx.cpu.registers.next_pc, psx.bus.post, instruction
    );

    eprintln!("r2 {:08X};  r0 {:08X}", psx.cpu.registers.r[2], psx.cpu.registers.r[0]);
    eprintln!("r3 {:08X}; ", psx.cpu.registers.r[3]);
    eprintln!("address {:08X}; ", psx.cpu.registers.r[2] + 0x00001DAE);
    if let Some((register, value)) = &psx.cpu.registers.load_delay_1 {
        eprintln!("Load Delay 1- r{register}, value: {value:08X}")
    }

    if let Some((register, value)) = &psx.cpu.registers.load_delay_2 {
        eprintln!("Load Delay 2- r{register}, value: {value:08X}")
    }
}

#[ignore]
#[test]
fn test_psx_post_explore_step() {
    let mut psx = Psx::boot(0f64);

    let targets = ["MFC", "CFC", "CTC", "COP", "LWC", "SWC"];
    let mut steps: u64 = 0;
    let mut hit = false;
    while !(hit && steps > 302539) {
        steps += 1;
        psx.run();

        let dissasembled = psx.cpu.dissasembler.translate();
        for target in targets.iter() {
            hit = dissasembled.contains(target);
            if hit {
                break;
            }
        }
    }

    let instruction = psx.cpu.dissasembler.0.0;
    let dissasembled = psx.cpu.dissasembler.translate();

    // PC=BFC086A8; Post=7; Instruction: ADDIU r29, r29, #FFFFFFD0 (00100111101111011111111111010000); Number of Steps=302540
    // PC=BFC086AC; Post=7; Instruction: LUI r5, #BFC10000 (00111100000001011011111111000001); Number of Steps=302541
    // PC=BFC086B0; Post=7; Instruction: SW r16, #00000020 r29 (10101111101100000000000000100000); Number of Steps=302542
    // PC=BFC059A4; Post=0; Instruction: MFC0 r8, r12 (01000000000010000110000000000000); Number of Steps=100
    // while !(hit && steps > 302539) PC=BFC059A4; Post=7; Instruction: MFC0 r8, r12 (01000000000010000110000000000000); Number of Steps=814646
    // loops after
    eprintln!(
        "PC={:8X}; Post={}; Instruction: {dissasembled} ({:032b}); Number of Steps={steps}",
        psx.cpu.registers.current_pc, psx.bus.post, instruction
    );
    //assert_eq!(psx.bus.post, 0x07)
}
    */
