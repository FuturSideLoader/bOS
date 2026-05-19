use crate::vga;

pub const MULTIBOOT_BOOTLOADER_MAGIC: u32 = 0x2BADB002;

#[repr(C)]
pub struct MultibootInfo {
    pub flags: u32,
    pub mem_lower: u32,
    pub mem_upper: u32,
    pub boot_device: u32,
    pub cmdline: u32,
    pub mods_count: u32,
    pub mods_addr: u32,
    pub syms: [u8; 16],
    pub mmap_length: u32,
    pub mmap_addr: u32,
}

#[repr(C, packed)]
pub struct MemoryMapEntry {
    pub size: u32,
    pub base_addr_low: u32,
    pub base_addr_high: u32,
    pub length_low: u32,
    pub length_high: u32,
    pub entry_type: u32,
}

impl MemoryMapEntry {
    pub fn base_address(&self) -> u64 {
        ((self.base_addr_high as u64) << 32) | self.base_addr_low as u64
    }

    pub fn length(&self) -> u64 {
        ((self.length_high as u64) << 32) | self.length_low as u64
    }

    pub fn end_address(&self) -> u64 {
        self.base_address() + self.length()
    }

    pub fn is_available(&self) -> bool {
        self.entry_type == 1
    }
}

pub struct BootInfo {
    magic: u32,
    info_address: u32,
}

impl BootInfo {
    pub fn new(magic: u32, info_address: u32) -> Self {
        Self {
            magic,
            info_address,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.magic == MULTIBOOT_BOOTLOADER_MAGIC && self.info_address != 0
    }

    pub fn info(&self) -> &'static MultibootInfo {
        unsafe { &*(self.info_address as *const MultibootInfo) }
    }

    pub fn has_memory_map(&self) -> bool {
        self.info().flags & (1 << 6) != 0
    }

    pub fn info_start_address(&self) -> u64 {
        self.info_address as u64
    }

    pub fn info_reserved_end_address(&self) -> u64 {
        let info_start = self.info_start_address();
        let info_struct_end = info_start + core::mem::size_of::<MultibootInfo>() as u64;

        if !self.has_memory_map() {
            return info_struct_end;
        }

        let info = self.info();
        let mmap_end = info.mmap_addr as u64 + info.mmap_length as u64;

        if mmap_end > info_struct_end {
            mmap_end
        } else {
            info_struct_end
        }
    }

    pub fn print_summary(&self) {
        let info = self.info();

        vga::print("Multiboot valid.\n");
        vga::print("Flags: ");
        vga::print_hex(info.flags as u64);
        vga::print("\n");

        if info.flags & 1 != 0 {
            vga::print("Lower memory KiB: ");
            vga::print_hex(info.mem_lower as u64);
            vga::print("\nUpper memory KiB: ");
            vga::print_hex(info.mem_upper as u64);
            vga::print("\n");
        }

        if self.has_memory_map() {
            vga::print("Memory map available.\n");
            vga::print("mmap address: ");
            vga::print_hex(info.mmap_addr as u64);
            vga::print("\nmmap length: ");
            vga::print_hex(info.mmap_length as u64);
            vga::print("\n");
        } else {
            vga::print("No memory map available.\n");
        }
    }

    pub fn print_memory_map(&self) {
        if !self.has_memory_map() {
            vga::print("Cannot print memory map: unavailable.\n");
            return;
        }

        let info = self.info();
        let mut current = info.mmap_addr as u64;
        let end = current + info.mmap_length as u64;

        vga::print("GRUB memory map:\n");

        while current < end {
            let entry = unsafe { &*(current as *const MemoryMapEntry) };

            vga::print("Base=");
            vga::print_hex(entry.base_address());
            vga::print(" Length=");
            vga::print_hex(entry.length());
            vga::print(" Type=");
            vga::print_hex(entry.entry_type as u64);

            if entry.is_available() {
                vga::print(" AVAILABLE");
            } else {
                vga::print(" RESERVED");
            }

            vga::print("\n");

            current += entry.size as u64 + 4;
        }
    }

    pub fn for_each_memory_area<F>(&self, mut callback: F)
    where
        F: FnMut(u64, u64, bool),
    {
        if !self.has_memory_map() {
            return;
        }

        let info = self.info();
        let mut current = info.mmap_addr as u64;
        let end = current + info.mmap_length as u64;

        while current < end {
            let entry = unsafe { &*(current as *const MemoryMapEntry) };

            callback(entry.base_address(), entry.length(), entry.is_available());

            current += entry.size as u64 + 4;
        }
    }
}
