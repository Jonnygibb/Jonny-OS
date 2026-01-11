#![no_std]
#![no_main]
use core::panic::PanicInfo;

// Custom panic handler since theres no std
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop{}
}

// New Entrypoint for the program
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop{}
}