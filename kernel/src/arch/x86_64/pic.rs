use crate::arch::x86_64::port::{inb, io_wait, outb};

const PIC1_COMMAND: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_COMMAND: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const PIC_EOI: u8 = 0x20;

pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = 40;

pub fn init() {
    unsafe {
        let pic1_mask = inb(PIC1_DATA);
        let pic2_mask = inb(PIC2_DATA);

        outb(PIC1_COMMAND, 0x11);
        io_wait();
        outb(PIC2_COMMAND, 0x11);
        io_wait();

        outb(PIC1_DATA, PIC_1_OFFSET);
        io_wait();
        outb(PIC2_DATA, PIC_2_OFFSET);
        io_wait();

        outb(PIC1_DATA, 4);
        io_wait();
        outb(PIC2_DATA, 2);
        io_wait();

        outb(PIC1_DATA, 0x01);
        io_wait();
        outb(PIC2_DATA, 0x01);
        io_wait();

        outb(PIC1_DATA, pic1_mask & !0x03);
        outb(PIC2_DATA, pic2_mask);
    }
}

pub fn notify_end_of_interrupt(interrupt_number: u8) {
    unsafe {
        if interrupt_number >= PIC_2_OFFSET {
            outb(PIC2_COMMAND, PIC_EOI);
        }

        outb(PIC1_COMMAND, PIC_EOI);
    }
}