pub mod frame_allocator;
pub mod heap;
pub mod paging;

use crate::{multiboot::BootInfo, vga};

pub fn init(boot_info: &BootInfo) {
    vga::print("Memory subsystem initialization...\n");

    frame_allocator::init_from_multiboot(boot_info);
    paging::init();
    heap::init();

    vga::print("Memory subsystem ready.\n");
}

pub fn print_info() {
    frame_allocator::print_state();
    heap::print_state();
}