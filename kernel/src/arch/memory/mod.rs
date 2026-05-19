pub mod frame_allocator;
pub mod paging;

use crate::vga;

pub fn init() {
    vga::print("Memory subsystem initialization...\n");

    paging::print_current_page_table();
    frame_allocator::init();

    vga::print("Memory subsystem ready.\n");
}