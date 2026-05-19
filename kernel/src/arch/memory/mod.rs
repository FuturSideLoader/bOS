pub mod frame_allocator;
pub mod paging;

use crate::{multiboot::BootInfo, vga};

pub fn init(boot_info: &BootInfo) {
    vga::print("Memory subsystem initialization...\n");

    frame_allocator::init_from_multiboot(boot_info);
    paging::init();

    vga::print("Memory subsystem ready.\n");
}