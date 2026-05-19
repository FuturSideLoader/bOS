use crate::vga;

pub fn print_current_page_table() {
    let cr3_value = read_cr3();

    vga::print("Current PML4 table: ");
    vga::print_hex(cr3_value);
    vga::print("\n");
}

fn read_cr3() -> u64 {
    let value: u64;

    unsafe {
        core::arch::asm!("mov {}, cr3", out(reg) value);
    }

    value
}