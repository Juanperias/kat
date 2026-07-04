#![no_main]
#![no_std]

extern crate alloc;
mod kalloc;
mod arch;

#[macro_use]
mod print;

use kalloc::linked_list_allocator::init_allocator;
use core::arch::asm;

use crate::arch::{csr, trap};

unsafe extern "C" {
    static mut __bss: u8;
    static __bss_end: u8;
}

#[unsafe(no_mangle)]  
#[allow(unused_unsafe)]
#[unsafe(link_section = ".text.boot")]
pub extern "C" fn boot() -> ! {
    unsafe {
        asm!("la sp, __stack_top");

        let bss_start = &raw mut __bss;
       

        let size = (&raw const __bss_end).addr() - bss_start.addr(); 

        core::ptr::write_bytes(bss_start, 0, size);
    
      
        csr!("stvec", trap::trap_handler as *const () as usize);
        init_allocator();

        asm!("j {main}",  main = sym main, options(noreturn));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    println!("Welcome to Kat...");
    
    unsafe { asm!("unimp"); }

    loop {}
}

#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    println!("Kernel panic!!\n{:?}", info.message());    

    loop {
        unsafe {
            core::arch::asm!("wfi");
        }
    }
}
