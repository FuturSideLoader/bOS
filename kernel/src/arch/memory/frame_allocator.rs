use crate::{multiboot::BootInfo, vga};

pub const FRAME_SIZE: u64 = 4096;
const MAX_RESERVED_REGIONS: usize = 16;

static mut NEXT_FREE_FRAME: u64 = 0;
static mut END_FRAME: u64 = 0;

static mut RESERVED_REGIONS: [ReservedRegion; MAX_RESERVED_REGIONS] =
    [ReservedRegion::empty(); MAX_RESERVED_REGIONS];

static mut RESERVED_REGION_COUNT: usize = 0;

extern "C" {
    static __kernel_start: u8;
    static __kernel_end: u8;
}

#[derive(Clone, Copy)]
struct ReservedRegion {
    start: u64,
    end: u64,
}

impl ReservedRegion {
    const fn empty() -> Self {
        Self { start: 0, end: 0 }
    }

    fn new(start: u64, end: u64) -> Self {
        Self { start, end }
    }

    fn overlaps(&self, start: u64, end: u64) -> bool {
        start < self.end && end > self.start
    }
}

pub fn init_from_multiboot(boot_info: &BootInfo) {
    reset_reserved_regions();

    reserve_region(kernel_start_address(), kernel_end_address());
    reserve_region(
        boot_info.info_start_address(),
        boot_info.info_reserved_end_address(),
    );

    print_reserved_regions();

    if !boot_info.has_memory_map() {
        vga::print("Frame allocator failed: no memory map.\n");
        return;
    }

    let mut selected_base = 0;
    let mut selected_end = 0;

    boot_info.for_each_memory_area(|base, length, available| {
        if !available {
            return;
        }

        let area_start = align_up(base, FRAME_SIZE);
        let area_end = base + length;

        let candidate = find_free_range_in_area(area_start, area_end);

        if let Some((free_start, free_end)) = candidate {
            if selected_base == 0 {
                selected_base = free_start;
                selected_end = free_end;
            }
        }
    });

    if selected_base == 0 || selected_end == 0 {
        vga::print("Frame allocator failed: no usable memory area.\n");
        return;
    }

    unsafe {
        NEXT_FREE_FRAME = selected_base;
        END_FRAME = selected_end;
    }

    vga::print("Frame allocator initialized with reserved regions.\n");
    vga::print("Frame start: ");
    vga::print_hex(unsafe { NEXT_FREE_FRAME });
    vga::print("\nFrame end: ");
    vga::print_hex(unsafe { END_FRAME });
    vga::print("\n");
}

pub fn allocate_frame() -> Option<u64> {
    unsafe {
        while NEXT_FREE_FRAME < END_FRAME {
            let frame = NEXT_FREE_FRAME;
            NEXT_FREE_FRAME += FRAME_SIZE;

            if !is_reserved(frame, frame + FRAME_SIZE) {
                return Some(frame);
            }
        }

        None
    }
}

pub fn print_state() {
    vga::print("Frame allocator state:\n");
    vga::print("NEXT_FREE_FRAME: ");
    vga::print_hex(unsafe { NEXT_FREE_FRAME });
    vga::print("\nEND_FRAME: ");
    vga::print_hex(unsafe { END_FRAME });
    vga::print("\n");
}

fn reset_reserved_regions() {
    unsafe {
        RESERVED_REGION_COUNT = 0;
        RESERVED_REGIONS = [ReservedRegion::empty(); MAX_RESERVED_REGIONS];
    }
}

fn reserve_region(start: u64, end: u64) {
    let aligned_start = align_down(start, FRAME_SIZE);
    let aligned_end = align_up(end, FRAME_SIZE);

    unsafe {
        if RESERVED_REGION_COUNT >= MAX_RESERVED_REGIONS {
            vga::print("Warning: reserved region list full.\n");
            return;
        }

        RESERVED_REGIONS[RESERVED_REGION_COUNT] =
            ReservedRegion::new(aligned_start, aligned_end);

        RESERVED_REGION_COUNT += 1;
    }
}

fn print_reserved_regions() {
    vga::print("Reserved memory regions:\n");

    unsafe {
        for i in 0..RESERVED_REGION_COUNT {
            let region = RESERVED_REGIONS[i];

            vga::print("Reserved ");
            vga::print_hex(region.start);
            vga::print(" - ");
            vga::print_hex(region.end);
            vga::print("\n");
        }
    }
}

fn is_reserved(start: u64, end: u64) -> bool {
    unsafe {
        for i in 0..RESERVED_REGION_COUNT {
            if RESERVED_REGIONS[i].overlaps(start, end) {
                return true;
            }
        }
    }

    false
}

fn find_free_range_in_area(area_start: u64, area_end: u64) -> Option<(u64, u64)> {
    let mut current = area_start;

    while current + FRAME_SIZE <= area_end {
        if !is_reserved(current, current + FRAME_SIZE) {
            return Some((current, area_end));
        }

        current += FRAME_SIZE;
    }

    None
}

fn kernel_start_address() -> u64 {
    unsafe { &__kernel_start as *const u8 as u64 }
}

fn kernel_end_address() -> u64 {
    unsafe { &__kernel_end as *const u8 as u64 }
}

fn align_up(value: u64, alignment: u64) -> u64 {
    (value + alignment - 1) & !(alignment - 1)
}

fn align_down(value: u64, alignment: u64) -> u64 {
    value & !(alignment - 1)
}

pub fn reserve_region_public(start: u64, end: u64) {
    reserve_region(start, end);
}
