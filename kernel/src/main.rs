#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

mod arch;
mod multiboot;
mod vga;

use core::panic::PanicInfo;

#[no_mangle]
pub extern "C" fn kernel_main(multiboot_magic: u32, multiboot_info_address: u32) -> ! {
    vga::clear_screen();
    vga::print("Welcome to bOS\n");

    let boot_info = multiboot::BootInfo::new(multiboot_magic, multiboot_info_address);

    if !boot_info.is_valid() {
        vga::print("Invalid Multiboot magic.\n");
        arch::halt_loop();
    }

    boot_info.print_summary();
    boot_info.print_memory_map();

    arch::init();
    arch::memory::init(&boot_info);

    vga::print("Kernel initialized successfully.\n");

    arch::halt_loop();
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    vga::clear_screen();
    vga::print("bOS kernel panic");

    arch::halt_loop();
}
