pub fn vector_base_get() -> u32 {
    let mut value: u32;
    unsafe { core::arch::asm!("mrc p15, 0, {t}, c12, c0, 0", t = out(reg) value) }
    value
}

//set new one, return old one
pub fn vector_base_set(addr: u32) -> u32 {
    let old = vector_base_get();
    if old == addr {
        return old;
    }
    if !addr.is_multiple_of(32) {
        panic!("vector base address is not 32 byte aligned");
    }
    if addr == 0 {
        panic!("address cannot be null");
    }
    unsafe { core::arch::asm!("mcr p15, 0, {t}, c12, c0, 0", t = in(reg) addr) }
    assert!(addr == vector_base_get());
    old
}
