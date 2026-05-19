use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::{arch, sched, shell, vga};

pub fn execute(command: &str) {
    if command.is_empty() {
        return;
    }

    let (name, args) = split_command(command);

    match name {
        "help" => help(args),
        "clear" | "cls" => vga::clear_screen(),
        "about" | "version" => about(),
        "mem" | "memory" => arch::memory::print_info(),
        "heap" => arch::memory::heap::print_state(),
        "frames" => arch::memory::frame_allocator::print_state(),
        "ticks" => ticks(),
        "uptime" => uptime(),
        "alloc" => alloc_test(),
        "tasks" | "ps" => sched::print_tasks(),
        "history" => shell::print_history(),
        "echo" => echo(args),
        "repeat" => repeat(args),
        "ascii" => ascii(),
        "regs" => regs(),
        "int3" => int3(),
        "pagefault" => pagefault(),
        "panic" => panic!("manual kernel panic from shell"),
        "halt" | "shutdown" => halt(),
        "reboot" | "restart" => reboot(),
        _ => unknown(command),
    }
}

fn help(args: &str) {
    if args == "memory" {
        vga::print("Memory commands:\n");
        vga::print("  mem      - Show memory summary\n");
        vga::print("  heap     - Show heap state\n");
        vga::print("  frames   - Show frame allocator state\n");
        vga::print("  alloc    - Test Rust heap allocation\n");
        return;
    }

    if args == "debug" {
        vga::print("Debug commands:\n");
        vga::print("  regs       - Show basic CPU registers\n");
        vga::print("  int3       - Trigger breakpoint exception\n");
        vga::print("  pagefault  - Trigger page fault\n");
        vga::print("  panic      - Trigger kernel panic\n");
        return;
    }

    if args == "system" {
        vga::print("System commands:\n");
        vga::print("  about    - Show system info\n");
        vga::print("  ticks    - Show timer ticks\n");
        vga::print("  uptime   - Show uptime seconds\n");
        vga::print("  tasks    - Show kernel tasks\n");
        vga::print("  halt     - Stop CPU\n");
        vga::print("  reboot   - Reboot machine\n");
        return;
    }

    vga::print("bOS shell commands:\n");
    vga::print("  help              - Show this help\n");
    vga::print("  help memory       - Memory help\n");
    vga::print("  help debug        - Debug help\n");
    vga::print("  help system       - System help\n");
    vga::print("  clear / cls       - Clear screen\n");
    vga::print("  about / version   - Show bOS information\n");
    vga::print("  mem / memory      - Show memory state\n");
    vga::print("  heap              - Show heap state\n");
    vga::print("  frames            - Show frame allocator state\n");
    vga::print("  ticks             - Show timer ticks\n");
    vga::print("  uptime            - Show uptime seconds\n");
    vga::print("  tasks / ps        - Show kernel tasks\n");
    vga::print("  history           - Show command history\n");
    vga::print("  echo TEXT         - Print text\n");
    vga::print("  repeat N TEXT     - Repeat text N times\n");
    vga::print("  ascii             - Show printable ASCII table\n");
    vga::print("  regs              - Show basic CPU registers\n");
    vga::print("  alloc             - Test heap allocation\n");
    vga::print("  int3              - Trigger breakpoint\n");
    vga::print("  pagefault         - Trigger page fault\n");
    vga::print("  panic             - Trigger kernel panic\n");
    vga::print("  halt / shutdown   - Stop CPU\n");
    vga::print("  reboot / restart  - Reboot machine\n");
}

fn about() {
    vga::print("bOS 0.1.0\n");
    vga::print("Architecture: x86_64\n");
    vga::print("Kernel language: Rust no_std\n");
    vga::print("Bootloader: GRUB Multiboot\n");
    vga::print("Shell: kernel built-in shell\n");
}

fn ticks() {
    vga::print("Timer ticks: ");
    vga::print_hex(crate::arch::x86_64::pit::ticks());
    vga::print("\n");
}

fn uptime() {
    vga::print("Uptime seconds: ");
    vga::print_hex(crate::arch::x86_64::pit::seconds());
    vga::print("\n");
}

fn alloc_test() {
    let boxed_value = Box::new(0xB055_u64);

    let mut values: Vec<u64> = Vec::new();
    values.push(1);
    values.push(2);
    values.push(3);
    values.push(*boxed_value);

    vga::print("Heap allocation OK.\n");
    vga::print("Box value: ");
    vga::print_hex(*boxed_value);
    vga::print("\nVec length: ");
    vga::print_hex(values.len() as u64);
    vga::print("\n");

    arch::memory::heap::print_state();
}

fn echo(args: &str) {
    vga::print(args);
    vga::print("\n");
}

fn repeat(args: &str) {
    let (count_text, text) = split_command(args);

    let count = parse_u64(count_text);

    if count == 0 {
        vga::print("Usage: repeat N TEXT\n");
        return;
    }

    let mut i = 0;

    while i < count {
        vga::print(text);
        vga::print("\n");
        i += 1;
    }
}

fn ascii() {
    let mut value = 32u8;

    while value < 127 {
        vga::print_hex(value as u64);
        vga::print(" = ");
        vga::print_char(value);
        vga::print("\n");

        value += 1;
    }
}

fn regs() {
    let mut rax: u64;
    let mut rbx: u64;
    let mut rcx: u64;
    let mut rdx: u64;
    let mut rsp: u64;
    let mut rbp: u64;

    unsafe {
        core::arch::asm!("mov {}, rax", out(reg) rax);
        core::arch::asm!("mov {}, rbx", out(reg) rbx);
        core::arch::asm!("mov {}, rcx", out(reg) rcx);
        core::arch::asm!("mov {}, rdx", out(reg) rdx);
        core::arch::asm!("mov {}, rsp", out(reg) rsp);
        core::arch::asm!("mov {}, rbp", out(reg) rbp);
    }

    vga::print("CPU registers:\n");
    print_reg("RAX", rax);
    print_reg("RBX", rbx);
    print_reg("RCX", rcx);
    print_reg("RDX", rdx);
    print_reg("RSP", rsp);
    print_reg("RBP", rbp);
}

fn print_reg(name: &str, value: u64) {
    vga::print("  ");
    vga::print(name);
    vga::print(" = ");
    vga::print_hex(value);
    vga::print("\n");
}

fn int3() {
    unsafe {
        core::arch::asm!("int3");
    }
}

fn pagefault() {
    unsafe {
        let ptr = 0xDEAD_BEEF as *mut u64;
        *ptr = 42;
    }
}

fn halt() -> ! {
    vga::print("Halting bOS...\n");
    arch::halt_loop();
}

fn reboot() -> ! {
    vga::print("Rebooting...\n");

    unsafe {
        crate::arch::x86_64::port::outb(0x64, 0xFE);
    }

    arch::halt_loop();
}

fn unknown(command: &str) {
    vga::print("Unknown command: ");
    vga::print(command);
    vga::print("\nType 'help' to list commands.\n");
}

fn split_command(command: &str) -> (&str, &str) {
    let bytes = command.as_bytes();
    let mut split_index = 0;

    while split_index < bytes.len() && bytes[split_index] != b' ' {
        split_index += 1;
    }

    if split_index >= bytes.len() {
        return (command, "");
    }

    let name = unsafe {
        core::str::from_utf8_unchecked(&bytes[..split_index])
    };

    let args = trim(unsafe {
        core::str::from_utf8_unchecked(&bytes[split_index + 1..])
    });

    (name, args)
}

fn trim(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut end = bytes.len();

    while start < end && bytes[start] == b' ' {
        start += 1;
    }

    while end > start && bytes[end - 1] == b' ' {
        end -= 1;
    }

    unsafe { core::str::from_utf8_unchecked(&bytes[start..end]) }
}

fn parse_u64(text: &str) -> u64 {
    let bytes = text.as_bytes();
    let mut value = 0u64;

    if bytes.is_empty() {
        return 0;
    }

    for byte in bytes {
        if *byte < b'0' || *byte > b'9' {
            return 0;
        }

        value = value * 10 + (*byte - b'0') as u64;
    }

    value
}
