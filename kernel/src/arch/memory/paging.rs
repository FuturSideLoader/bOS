use crate::vga;
use crate::arch::memory::frame_allocator;

const PAGE_TABLE_ENTRY_COUNT: usize = 512;

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct PageTableEntry {
    value: u64,
}

impl PageTableEntry {
    pub const fn empty() -> Self {
        Self { value: 0 }
    }

    pub fn new(frame_address: u64, flags: u64) -> Self {
        Self {
            value: frame_address | flags,
        }
    }

    pub fn is_present(&self) -> bool {
        self.value & PageTableFlags::PRESENT != 0
    }

    pub fn address(&self) -> u64 {
        self.value & 0x000F_FFFF_FFFF_F000
    }

    pub fn flags(&self) -> u64 {
        self.value & 0xFFF
    }
}

#[repr(C, align(4096))]
pub struct PageTable {
    entries: [PageTableEntry; PAGE_TABLE_ENTRY_COUNT],
}

impl PageTable {
    pub const fn new() -> Self {
        Self {
            entries: [PageTableEntry::empty(); PAGE_TABLE_ENTRY_COUNT],
        }
    }

    pub fn entry(&self, index: usize) -> &PageTableEntry {
        &self.entries[index]
    }

    pub fn entry_mut(&mut self, index: usize) -> &mut PageTableEntry {
        &mut self.entries[index]
    }

    pub fn clear(&mut self) {
        for entry in self.entries.iter_mut() {
            *entry = PageTableEntry::empty();
    }
}
}

pub struct PageTableFlags;

impl PageTableFlags {
    pub const PRESENT: u64 = 1 << 0;
    pub const WRITABLE: u64 = 1 << 1;
    pub const USER_ACCESSIBLE: u64 = 1 << 2;
    pub const WRITE_THROUGH: u64 = 1 << 3;
    pub const NO_CACHE: u64 = 1 << 4;
    pub const ACCESSED: u64 = 1 << 5;
    pub const DIRTY: u64 = 1 << 6;
    pub const HUGE_PAGE: u64 = 1 << 7;
    pub const GLOBAL: u64 = 1 << 8;
}

pub fn init() {
    vga::print("Paging initialized.\n");
}

pub fn print_current_page_table() {
    let cr3_value = read_cr3();

    vga::print("Current PML4 table: ");
    vga::print_hex(cr3_value);
    vga::print("\n");
}

pub struct VirtualAddress {
    value: u64,
}

impl VirtualAddress {
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    pub fn pml4_index(&self) -> usize {
        ((self.value >> 39) & 0x1FF) as usize
    }

    pub fn pdpt_index(&self) -> usize {
        ((self.value >> 30) & 0x1FF) as usize
    }

    pub fn pd_index(&self) -> usize {
        ((self.value >> 21) & 0x1FF) as usize
    }

    pub fn pt_index(&self) -> usize {
        ((self.value >> 12) & 0x1FF) as usize
    }

    pub fn page_offset(&self) -> u64 {
        self.value & 0xFFF
    }

    pub fn is_page_aligned(&self) -> bool {
        self.page_offset() == 0
    }
}

pub fn print_virtual_address_indexes(address: u64) {
    let virtual_address = VirtualAddress::new(address);

    vga::print("Virtual address: ");
    vga::print_hex(address);
    vga::print("\nPML4 index: ");
    vga::print_hex(virtual_address.pml4_index() as u64);
    vga::print("\nPDPT index: ");
    vga::print_hex(virtual_address.pdpt_index() as u64);
    vga::print("\nPD index: ");
    vga::print_hex(virtual_address.pd_index() as u64);
    vga::print("\nPT index: ");
    vga::print_hex(virtual_address.pt_index() as u64);
    vga::print("\nPage offset: ");
    vga::print_hex(virtual_address.page_offset());
    vga::print("\n");
}

pub fn print_page_table_info() {
    vga::print("Page table entry size: ");
    vga::print_hex(core::mem::size_of::<PageTableEntry>() as u64);
    vga::print("\n");

    vga::print("Page table size: ");
    vga::print_hex(core::mem::size_of::<PageTable>() as u64);
    vga::print("\n");
}

fn read_cr3() -> u64 {
    let value: u64;

    unsafe {
        core::arch::asm!("mov {}, cr3", out(reg) value);
    }

    value
}

pub const PAGE_SIZE: u64 = 4096;

pub const KERNEL_PAGE_FLAGS: u64 =
    PageTableFlags::PRESENT | PageTableFlags::WRITABLE;

pub struct PhysicalAddress {
    value: u64,
}

impl PhysicalAddress {
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    pub fn value(&self) -> u64 {
        self.value
    }

    pub fn is_page_aligned(&self) -> bool {
        self.value & 0xFFF == 0
    }
}

pub fn map_page(virtual_address: u64, physical_address: u64, flags: u64) -> bool {
    let virtual_address = VirtualAddress::new(virtual_address);
    let physical_address = PhysicalAddress::new(physical_address);

    if !virtual_address.is_page_aligned() {
        vga::print("map_page failed: virtual address is not page-aligned\n");
        return false;
    }

    if !physical_address.is_page_aligned() {
        vga::print("map_page failed: physical address is not page-aligned\n");
        return false;
    }

    vga::print("map_page request\n");
    vga::print("Virtual: ");
    vga::print_hex(virtual_address.value);
    vga::print("\nPhysical: ");
    vga::print_hex(physical_address.value());
    vga::print("\nFlags: ");
    vga::print_hex(flags);
    vga::print("\n");

    true
}

pub fn active_pml4_table() -> &'static mut PageTable {
    let cr3_value = read_cr3();
    let table_address = cr3_value & 0x000F_FFFF_FFFF_F000;

    unsafe {
        &mut *(table_address as *mut PageTable)
    }
}

pub fn print_active_pml4_info() {
    let pml4 = active_pml4_table();

    vga::print("Active PML4 entries:\n");

    for i in 0..512 {
        let entry = pml4.entry(i);

        if entry.is_present() {
            vga::print("PML4[");
            vga::print_hex(i as u64);
            vga::print("] -> ");
            vga::print_hex(entry.address());
            vga::print(" flags=");
            vga::print_hex(entry.flags());
            vga::print("\n");
        }
    }
}

pub const HUGE_PAGE_SIZE: u64 = 2 * 1024 * 1024;

pub fn print_current_2mb_mappings() {
    let pml4 = active_pml4_table();

    vga::print("Current 2 MiB mappings:\n");

    for pml4_index in 0..512 {
        let pml4_entry = pml4.entry(pml4_index);

        if !pml4_entry.is_present() {
            continue;
        }

        let pdpt = unsafe {
            &mut *(pml4_entry.address() as *mut PageTable)
        };

        for pdpt_index in 0..512 {
            let pdpt_entry = pdpt.entry(pdpt_index);

            if !pdpt_entry.is_present() {
                continue;
            }

            let pd = unsafe {
                &mut *(pdpt_entry.address() as *mut PageTable)
            };

            for pd_index in 0..512 {
                let pd_entry = pd.entry(pd_index);

                if !pd_entry.is_present() {
                    continue;
                }

                if pd_entry.flags() & PageTableFlags::HUGE_PAGE == 0 {
                    continue;
                }

                let virtual_address =
                    ((pml4_index as u64) << 39)
                    | ((pdpt_index as u64) << 30)
                    | ((pd_index as u64) << 21);

                vga::print("VA ");
                vga::print_hex(virtual_address);
                vga::print(" -> PA ");
                vga::print_hex(pd_entry.address());
                vga::print(" flags=");
                vga::print_hex(pd_entry.flags());
                vga::print("\n");
            }
        }
    }
}

pub fn map_2mb_page(virtual_address: u64, physical_address: u64, flags: u64) -> bool {
    if virtual_address & (HUGE_PAGE_SIZE - 1) != 0 {
        vga::print("map_2mb_page failed: virtual address is not 2 MiB aligned\n");
        return false;
    }

    if physical_address & (HUGE_PAGE_SIZE - 1) != 0 {
        vga::print("map_2mb_page failed: physical address is not 2 MiB aligned\n");
        return false;
    }

    let virtual_address = VirtualAddress::new(virtual_address);
    let pml4 = active_pml4_table();

    let pml4_entry = pml4.entry(virtual_address.pml4_index());

    if !pml4_entry.is_present() {
        vga::print("map_2mb_page failed: missing PML4 entry\n");
        return false;
    }

    let pdpt = unsafe {
        &mut *(pml4_entry.address() as *mut PageTable)
    };

    let pdpt_entry = pdpt.entry(virtual_address.pdpt_index());

    if !pdpt_entry.is_present() {
        vga::print("map_2mb_page failed: missing PDPT entry\n");
        return false;
    }

    let pd = unsafe {
        &mut *(pdpt_entry.address() as *mut PageTable)
    };

    let pd_entry = pd.entry_mut(virtual_address.pd_index());

    *pd_entry = PageTableEntry::new(
        physical_address,
        flags | PageTableFlags::PRESENT | PageTableFlags::HUGE_PAGE,
    );

    flush_tlb_single(
        (virtual_address.pml4_index() as u64) << 39
            | (virtual_address.pdpt_index() as u64) << 30
            | (virtual_address.pd_index() as u64) << 21,
    );

    true
}

pub fn map_4kb_page(virtual_address: u64, physical_address: u64, flags: u64) -> bool {
    if virtual_address & 0xFFF != 0 {
        vga::print("map_4kb_page failed: virtual address not aligned.\n");
        return false;
    }

    if physical_address & 0xFFF != 0 {
        vga::print("map_4kb_page failed: physical address not aligned.\n");
        return false;
    }

    let virtual_address = VirtualAddress::new(virtual_address);
    let pml4 = active_pml4_table();

    let pdpt = match ensure_next_table(pml4, virtual_address.pml4_index()) {
        Some(table) => table,
        None => return false,
    };

    let pd = match ensure_next_table(pdpt, virtual_address.pdpt_index()) {
        Some(table) => table,
        None => return false,
    };

    let pt = match ensure_next_table(pd, virtual_address.pd_index()) {
        Some(table) => table,
        None => return false,
    };

    let entry = pt.entry_mut(virtual_address.pt_index());
    *entry = PageTableEntry::new(physical_address, flags | PageTableFlags::PRESENT);

    flush_tlb_single(virtual_address.value);

    true
}

fn ensure_next_table(table: &mut PageTable, index: usize) -> Option<&'static mut PageTable> {
    let entry = table.entry_mut(index);

    if entry.is_present() {
        return Some(unsafe { &mut *(entry.address() as *mut PageTable) });
    }

    let frame = frame_allocator::allocate_frame()?;
    let new_table = unsafe { &mut *(frame as *mut PageTable) };

    new_table.clear();

    *entry = PageTableEntry::new(frame, PageTableFlags::PRESENT | PageTableFlags::WRITABLE);

    Some(new_table)
}

fn flush_tlb_single(address: u64) {
    unsafe {
        core::arch::asm!("invlpg [{}]", in(reg) address);
    }
}

pub fn create_empty_page_table() -> Option<&'static mut PageTable> {
    let frame = frame_allocator::allocate_frame()?;

    let table = unsafe {
        &mut *(frame as *mut PageTable)
    };

    table.clear();

    Some(table)
}
