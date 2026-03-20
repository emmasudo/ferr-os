pub fn put32(addr: u32, val: u32) {
    unsafe {
        core::ptr::write_volatile(addr as *mut u32, val);
    }
}

pub fn put8(addr: u32, val: u8) {
    let new_addr: u32 = addr & !(0b11);
    let shift: u32 = (addr & 0b11) * 8;
    let mut payload: u32 = get32(new_addr);
    payload &= !(0xff << shift);
    payload |= (val as u32) << shift;
    put32(new_addr, payload);
}

pub fn get32(addr: u32) -> u32 {
    unsafe { core::ptr::read_volatile(addr as *mut u32) }
}
