pub mod halt;
pub mod idt;
pub mod keyboard;
pub mod pic;
pub mod pit;
pub mod port;

pub fn init() {
    idt::init();
    pic::init();
    pit::init(100);
    keyboard::init();
    enable_interrupts();
}

pub fn enable_interrupts() {
    unsafe {
        core::arch::asm!("sti");
    }
}

pub fn disable_interrupts() {
    unsafe {
        core::arch::asm!("cli");
    }
}