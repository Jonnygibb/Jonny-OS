#![no_std]
#![no_main]
use core::panic::PanicInfo;

// Custom panic handler since theres no std
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop{}
}

static HELLO: &[u8] = b"Hello World!";

// New Entrypoint for the program
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // Raw pointer to the x86_64 vga buffer
    let vga_buffer = 0xb8000 as *mut u8;

    // Iterate over the slice and write into the buffer
    for (i, &byte) in HELLO.iter().enumerate() {
        unsafe {
            *vga_buffer.offset(i as isize * 2) = byte;
            *vga_buffer.offset(i as isize * 2 + 1) = 0xb;
        }
    }
    
    loop{}
}