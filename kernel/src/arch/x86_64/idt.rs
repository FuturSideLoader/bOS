use crate::{arch, vga};

#[repr(C)]
pub struct InterruptStackFrame {
    instruction_pointer: u64,
    code_segment: u64,
    cpu_flags: u64,
    stack_pointer: u64,
    stack_segment: u64,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    options: u16,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}

impl IdtEntry {
    const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            options: 0,
            offset_mid: 0,
            offset_high: 0,
            reserved: 0,
        }
    }

    fn set_handler(&mut self, handler: extern "x86-interrupt" fn(&mut InterruptStackFrame)) {
        self.set_addr(handler as u64);
    }

    fn set_handler_with_error_code(
        &mut self,
        handler: extern "x86-interrupt" fn(&mut InterruptStackFrame, u64),
    ) {
        self.set_addr(handler as u64);
    }

    fn set_addr(&mut self, addr: u64) {
        self.offset_low = addr as u16;
        self.selector = 0x08;
        self.options = 0x8E00;
        self.offset_mid = (addr >> 16) as u16;
        self.offset_high = (addr >> 32) as u32;
        self.reserved = 0;
    }
}

#[repr(C, packed)]
struct IdtPointer {
    limit: u16,
    base: u64,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];

pub fn init() {
    unsafe {
        IDT[0].set_handler(divide_by_zero_handler);
        IDT[3].set_handler(breakpoint_handler);
        IDT[6].set_handler(invalid_opcode_handler);

        IDT[8].set_handler_with_error_code(double_fault_handler);
        IDT[13].set_handler_with_error_code(general_protection_fault_handler);
        IDT[14].set_handler_with_error_code(page_fault_handler);

        IDT[32].set_handler(timer_interrupt_handler);

        let pointer = IdtPointer {
            limit: core::mem::size_of::<[IdtEntry; 256]>() as u16 - 1,
            base: core::ptr::addr_of!(IDT) as u64,
        };

        core::arch::asm!("lidt [{}]", in(reg) &pointer);

        IDT[33].set_handler(keyboard_interrupt_handler);
    }
}

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: &mut InterruptStackFrame) {
    crate::arch::x86_64::pit::tick();
    crate::arch::x86_64::pic::notify_end_of_interrupt(32);
}

extern "x86-interrupt" fn divide_by_zero_handler(_stack_frame: &mut InterruptStackFrame) {
    exception_screen("DIVIDE BY ZERO");
}

extern "x86-interrupt" fn breakpoint_handler(_stack_frame: &mut InterruptStackFrame) {
    exception_screen("BREAKPOINT");
}

extern "x86-interrupt" fn invalid_opcode_handler(_stack_frame: &mut InterruptStackFrame) {
    exception_screen("INVALID OPCODE");
}

extern "x86-interrupt" fn double_fault_handler(
    _stack_frame: &mut InterruptStackFrame,
    _error_code: u64,
) {
    exception_screen("DOUBLE FAULT");
}

extern "x86-interrupt" fn general_protection_fault_handler(
    _stack_frame: &mut InterruptStackFrame,
    _error_code: u64,
) {
    exception_screen("GENERAL PROTECTION FAULT");
}

extern "x86-interrupt" fn page_fault_handler(
    _stack_frame: &mut InterruptStackFrame,
    error_code: u64,
) {
    let fault_address: u64;

    unsafe {
        core::arch::asm!("mov {}, cr2", out(reg) fault_address);
    }

    vga::clear_screen();
    vga::print("bOS CPU Exception\n");
    vga::print("-----------------\n");
    vga::print("PAGE FAULT\n");
    vga::print("Fault address: ");
    vga::print_hex(fault_address);
    vga::print("\nError code: ");
    vga::print_hex(error_code);

    arch::halt_loop();
}

fn exception_screen(name: &str) -> ! {
    vga::clear_screen();
    vga::print("bOS CPU Exception\n");
    vga::print("-----------------\n");
    vga::print(name);

    arch::halt_loop();
}

extern "x86-interrupt" fn keyboard_interrupt_handler(_stack_frame: &mut InterruptStackFrame) {
    crate::arch::x86_64::keyboard::handle_interrupt();
    crate::arch::x86_64::pic::notify_end_of_interrupt(33);
}