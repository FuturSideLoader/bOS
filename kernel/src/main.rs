#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

mod arch;
mod vga;

use core::panic::PanicInfo;

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    vga::clear_screen();
    vga::print("Welcome to bOS\n");

    arch::init();
    arch::memory::init();

    vga::print("Kernel initialized successfully.\n");

    arch::halt_loop();
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    vga::clear_screen();
    vga::print("bOS kernel panic");

    arch::halt_loop();
}
