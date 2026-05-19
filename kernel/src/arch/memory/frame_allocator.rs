use crate::vga;

pub const FRAME_SIZE: u64 = 4096;

static mut NEXT_FREE_FRAME: u64 = 0x0040_0000;
static mut END_FRAME: u64 = 0x0100_0000;

pub fn init() {
    vga::print("Physical frame allocator initialized.\n");
    vga::print("Frame start: ");
    vga::print_hex(unsafe { NEXT_FREE_FRAME });
    vga::print("\nFrame end: ");
    vga::print_hex(unsafe { END_FRAME });
    vga::print("\n");
}

pub fn allocate_frame() -> Option<u64> {
    unsafe {
        if NEXT_FREE_FRAME >= END_FRAME {
            return None;
        }

        let frame = NEXT_FREE_FRAME;
        NEXT_FREE_FRAME += FRAME_SIZE;

        Some(frame)
    }
}