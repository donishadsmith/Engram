use psx::{components::{bus::translate_address, psx::Psx}};

#[test]
fn test_psx_post() {
    let mut psx = Psx::boot(0f64);

    while psx.bus.post != 7 {
        psx.run();
    }

    assert_eq!(psx.bus.post, 0x07)
}


// set PSXTRACE="1" && cargo test test_psx_explore -p psx
#[test]
fn test_psx_explore() {
    let mut psx = Psx::boot(0f64);

    while psx.cpu.step < 200000 {
        psx.run();
    }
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