use crate::arch::*;
use crate::println;
use crate::put_get::*;
use crate::uart::*;
use crate::watchdog::*;

const GET_PROG_INFO: u32 = 0x11112222;
const PUT_PROG_INFO: u32 = 0x33334444;
const GET_CODE: u32 = 0x55556666;
const PUT_CODE: u32 = 0x77778888;
const BOOT_SUCCESS: u32 = 0xBBBBCCCC;
const BOOT_ERROR: u32 = 0xDEADBEEF;

pub fn test_uart() {
    let testbyte: [u8; 1] = [0xAB; 1];
    uart_write_bytes(&testbyte);
    let rx = uart_get8();
    println!("{:x} testbyte and {:x} rx", testbyte[0], rx);
}

fn boot_get32() -> u32 {
    let mut u: u32 = uart_get8() as u32;
    u |= (uart_get8() as u32) << 8;
    u |= (uart_get8() as u32) << 16;
    u |= (uart_get8() as u32) << 24;
    u
}

fn boot_put32(u: u32) {
    let bytes = [
        ((u >> 0) & 0xff) as u8,
        ((u >> 8) & 0xff) as u8,
        ((u >> 16) & 0xff) as u8,
        ((u >> 24) & 0xff) as u8,
    ];
    uart_write_bytes(&bytes);
}

fn boot_err(opcode: u32) {
    boot_put32(opcode);
    uart_flush();
    restart();
}

fn timeout_helper(timeout: u32) -> u32 {
    let s: u32 = get_timer();
    loop {
        let e: u32 = get_timer();
        if uart_has_data() == 1 {
            return 1;
        }
        if (e - s) >= timeout {
            return 0;
        }
    }
}

fn wait_for_data(timeout: u32) {
    loop {
        boot_put32(GET_PROG_INFO);
        if timeout_helper(timeout) == 1 {
            return;
        }
    }
}

fn get_timer() -> u32 {
    dsb();
    let u: u32 = get32(0x20003004);
    dsb();
    u
}

unsafe extern "C" {
    safe static __prog_end__: [u32; 0];
}

fn get_code() -> u32 {
    wait_for_data(300 * 1000);
    if boot_get32() != PUT_PROG_INFO {
        boot_err(BOOT_ERROR);
    }
    let addr: u32 = boot_get32();
    let nbytes: u32 = boot_get32();
    let cksum: u32 = boot_get32();

    //should deal with collisions later

    boot_put32(GET_CODE);
    boot_put32(cksum);

    if boot_get32() != PUT_CODE {
        boot_err(BOOT_ERROR);
    }

    for i in 0..nbytes {
        let byte: u8 = uart_get8();
        put8(addr + i, byte);
    }

    let bytes = unsafe { core::slice::from_raw_parts(addr as *const u8, nbytes as usize) };

    if cksum != crc32fast::hash(bytes) {
        boot_err(BOOT_ERROR);
    }

    boot_put32(BOOT_SUCCESS);

    uart_flush();
    addr
}

unsafe extern "C" {
    fn BRANCHTO(addr: u32);
}

pub fn notmain() {
    let addr = get_code();
    unsafe {
        BRANCHTO(addr);
    }
}
