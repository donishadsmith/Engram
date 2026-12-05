use psx::components::{bus::translate_address, psx::Psx};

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
    let instruction = psx.bus.peek::<u32>(psx.cpu.registers.current_pc);
    eprintln!(
        "PC={:8X}; Post={}; Instruction={:032b}; Number of Steps={steps}",
        psx.cpu.registers.current_pc, psx.bus.post, instruction
    );
    assert_eq!(psx.bus.post, 0x07)
}
