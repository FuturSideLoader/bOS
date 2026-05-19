pub mod x86_64;
pub mod memory;

pub fn init() {
    x86_64::init();
}

pub fn halt_loop() -> ! {
    x86_64::halt::halt_loop();
}
