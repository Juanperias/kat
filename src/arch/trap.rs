use crate::csr;

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.stvec")]
pub extern "C" fn trap_handler() -> ! {
    let scause = csr!("scause"); 
    let sepc = csr!("sepc");
    let stval = csr!("stval");
    let scause_str = match scause {
        0 => "Instruction address misaligned",
        1 => "Instruction access fault",
        2 => "Illegal instruction",
        3 => "Breakpoint",
        4 => "Load address misaligned",
        5 => "Load access fault",
        6 => "Store/AMO address misaligned",
        7 => "Store/AMO access fault",
        8 => "Environment call from U-mode",
        9 => "Environment call from S-mode",
        12 => "Instruction page fault",
        13 => "Load page fault",
        15 => "Store/AMO page fault",
        18 => "Software check",
        19 => "Hardware error",
        _ => "unknown scause",
    };
    
    panic!("trap handler: {} at {:#x}, stval = {:#x}", scause_str, sepc, stval)
}
