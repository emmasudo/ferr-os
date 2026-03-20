use crate::put_get::*;
use crate::timer::*;

pub fn measure_put32(addr: u32) -> u32 {
    let s = time();
    put32(addr, 0);
    let e = time();
    e - s
}

pub fn measure_get32(addr: u32) -> u32 {
    let s = time();
    get32(addr);
    let e = time();
    e - s
}

pub fn measure_ptr_write(ptr: *mut u32) -> u32 {
    let s = time();
    unsafe {
        *ptr = 4;
    }
    let e = time();
    e - s
}

pub fn measure_ptr_read(ptr: *mut u32) -> u32 {
    let s = time();
    unsafe {
        let x: u32 = *ptr;
    }
    let e = time();
    e - s
}

pub fn measure_hash() -> u32 {
    let s = time();
    for _ in 0..10 {
        let bytes: [u8; 1024 * 1024] = [0; 1024 * 1024];
        crc32fast::hash(&bytes);
    }
    let e = time();
    e - s
}
