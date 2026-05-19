use crate::arch::x86_64::port::outb;
use crate::sched;
use crate::vga;

const PIT_FREQUENCY: u32 = 1_193_182;
const PIT_COMMAND_PORT: u16 = 0x43;
const PIT_CHANNEL_0_PORT: u16 = 0x40;

static mut TICKS: u64 = 0;
static mut FREQUENCY_HZ: u32 = 100;

pub fn init(frequency_hz: u32) {
    let divisor = PIT_FREQUENCY / frequency_hz;

    unsafe {
        FREQUENCY_HZ = frequency_hz;

        outb(PIT_COMMAND_PORT, 0x36);
        outb(PIT_CHANNEL_0_PORT, (divisor & 0xFF) as u8);
        outb(PIT_CHANNEL_0_PORT, ((divisor >> 8) & 0xFF) as u8);
    }

    vga::print("PIT timer initialized.\n");
}

pub fn tick() {
    unsafe {
        TICKS += 1;
    }

    sched::run_next();
}

pub fn ticks() -> u64 {
    unsafe { TICKS }
}

pub fn seconds() -> u64 {
    unsafe { TICKS / FREQUENCY_HZ as u64 }
}