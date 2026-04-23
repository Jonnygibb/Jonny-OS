#![no_std]
#![no_main]
use core::panic::PanicInfo;

use crate::vga_buffer::print_me;

mod vga_buffer;

// Custom panic handler since theres no std
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop{}
}

// New Entrypoint for the program
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    print_me();
    
    loop{}
}