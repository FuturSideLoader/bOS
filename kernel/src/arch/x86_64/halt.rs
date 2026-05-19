#[inline(always)]
pub fn halt() {
    unsafe {
        core::arch::asm!("hlt");
    }
}

pub fn halt_loop() -> ! {
    loop {
        halt();
    }
}