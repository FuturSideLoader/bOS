pub mod frame_allocator;
pub mod paging;

use crate::{multiboot::BootInfo, vga};

pub fn init(boot_info: &BootInfo) {
    vga::print("Memory subsystem initialization...\n");

    paging::print_current_page_table();
    paging::print_page_table_info();
    paging::print_active_pml4_info();

    frame_allocator::init_from_multiboot(boot_info);

    if let Some(frame) = frame_allocator::allocate_frame() {
        vga::print("Allocated frame: ");
        vga::print_hex(frame);
        vga::print("\n");
    } else {
        vga::print("No free physical frame available.\n");
    }

    vga::print("Memory subsystem ready.\n");
}