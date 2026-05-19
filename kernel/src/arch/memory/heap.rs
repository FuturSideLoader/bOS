use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr::null_mut;

use crate::arch::memory::{frame_allocator, paging};
use crate::vga;

pub const HEAP_START: u64 = 0x0000_0000_4000_0000;
pub const HEAP_SIZE: u64 = 1024 * 1024;
pub const HEAP_END: u64 = HEAP_START + HEAP_SIZE;

#[global_allocator]
static ALLOCATOR: LockedBumpAllocator = LockedBumpAllocator::new();

pub fn init() {
    let mut current = HEAP_START;

    while current < HEAP_END {
        let frame = match frame_allocator::allocate_frame() {
            Some(frame) => frame,
            None => {
                vga::print("Heap init failed: no frame.\n");
                return;
            }
        };

        if !paging::map_4kb_page(current, frame, paging::KERNEL_PAGE_FLAGS) {
            vga::print("Heap init failed: map failed.\n");
            return;
        }

        current += paging::PAGE_SIZE;
    }

    unsafe {
        ALLOCATOR.init(HEAP_START as usize, HEAP_SIZE as usize);
    }

    vga::print("Kernel heap initialized.\n");
}

pub fn print_state() {
    let stats = ALLOCATOR.stats();

    vga::print("Heap state:\n");
    vga::print("  start: ");
    vga::print_hex(stats.heap_start as u64);
    vga::print("\n  end: ");
    vga::print_hex(stats.heap_end as u64);
    vga::print("\n  next: ");
    vga::print_hex(stats.next as u64);
    vga::print("\n  used: ");
    vga::print_hex(stats.used as u64);
    vga::print("\n  free: ");
    vga::print_hex(stats.free as u64);
    vga::print("\n");
}

pub struct HeapStats {
    pub heap_start: usize,
    pub heap_end: usize,
    pub next: usize,
    pub used: usize,
    pub free: usize,
}

pub struct LockedBumpAllocator {
    inner: UnsafeCell<BumpAllocator>,
}

unsafe impl Sync for LockedBumpAllocator {}

impl LockedBumpAllocator {
    pub const fn new() -> Self {
        Self {
            inner: UnsafeCell::new(BumpAllocator::new()),
        }
    }

    pub unsafe fn init(&self, heap_start: usize, heap_size: usize) {
        (*self.inner.get()).init(heap_start, heap_size);
    }

    pub fn stats(&self) -> HeapStats {
        unsafe { (*self.inner.get()).stats() }
    }
}

unsafe impl GlobalAlloc for LockedBumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        (*self.inner.get()).alloc(layout)
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

pub struct BumpAllocator {
    heap_start: usize,
    heap_end: usize,
    next: usize,
    initialized: bool,
}

impl BumpAllocator {
    pub const fn new() -> Self {
        Self {
            heap_start: 0,
            heap_end: 0,
            next: 0,
            initialized: false,
        }
    }

    pub fn init(&mut self, heap_start: usize, heap_size: usize) {
        self.heap_start = heap_start;
        self.heap_end = heap_start + heap_size;
        self.next = heap_start;
        self.initialized = true;
    }

    pub fn alloc(&mut self, layout: Layout) -> *mut u8 {
        if !self.initialized {
            return null_mut();
        }

        let alloc_start = align_up(self.next, layout.align());

        let alloc_end = match alloc_start.checked_add(layout.size()) {
            Some(end) => end,
            None => return null_mut(),
        };

        if alloc_end > self.heap_end {
            return null_mut();
        }

        self.next = alloc_end;

        alloc_start as *mut u8
    }

    pub fn stats(&self) -> HeapStats {
        let used = if self.initialized {
            self.next - self.heap_start
        } else {
            0
        };

        let free = if self.initialized {
            self.heap_end - self.next
        } else {
            0
        };

        HeapStats {
            heap_start: self.heap_start,
            heap_end: self.heap_end,
            next: self.next,
            used,
            free,
        }
    }
}

fn align_up(value: usize, alignment: usize) -> usize {
    (value + alignment - 1) & !(alignment - 1)
}
