unsafe extern "C" {
    static __heap_start__: u8;
    static __dram_end__: u8;
}

use core::ptr::null_mut;

static mut HEAP: *mut u8 = core::ptr::null_mut();

pub fn init() {
    unsafe {
        HEAP = &__heap_start__ as *const u8 as *mut u8;
    }
}

fn align(addr: u32, align: u32) -> u32 {
    (addr + align - 1) & !(align - 1)
}

#[unsafe(no_mangle)]
pub extern "C" fn kmalloc(size: u32) -> *mut u8 {
    unsafe {
        if size == 0 {
            return null_mut();
        }

        let end_of_heap = &__dram_end__ as *const u8 as u32;

        let current_heap = align(HEAP as u32, 16);
        let next = current_heap + size;

        if next > end_of_heap {
            return null_mut();
        }

        HEAP = next as *mut u8;
        current_heap as *mut u8
    }
}
