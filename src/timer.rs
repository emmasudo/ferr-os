use crate::arch::dsb;
use crate::put_get::get32;

pub fn time() -> u32 {
    dsb();
    let u: u32 = get32(0x20003004);
    dsb();
    u
}

pub fn wait_n_usec(n: u32) {
    let s = time();
    while time() - s < n {}
}
