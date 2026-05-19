#![no_std]
#![no_main]

use core::panic::PanicInfo;

const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
const VGA_COLOR: u8 = 0x0f;

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    clear_screen();
    print("Welcome to bOS");

    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}

fn clear_screen() {
    for i in 0..80 * 25 {
        unsafe {
            *VGA_BUFFER.offset(i * 2) = b' ';
            *VGA_BUFFER.offset(i * 2 + 1) = VGA_COLOR;
        }
    }
}

fn print(text: &str) {
    for (i, byte) in text.bytes().enumerate() {
        unsafe {
            *VGA_BUFFER.offset((i * 2) as isize) = byte;
            *VGA_BUFFER.offset((i * 2 + 1) as isize) = VGA_COLOR;
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}
