use crate::timer::*;

pub fn cycle_cnt_init() {
    unsafe { core::arch::asm!("mcr p15, 0, {t}, c15, c12, 0", t = in(reg) 1) }
}

// read cycle counter: should add a write().
pub fn cycle_cnt_read() -> u32 {
    let mut value: u32;
    unsafe { core::arch::asm!("mrc p15, 0, {t}, c15, c12, 1", t = out(reg) value) }
    value
}

pub fn cycles_per_sec() -> u32 {
    cycle_cnt_init();
    let s_cycle = cycle_cnt_read();
    let s_timer = time();
    while time() - s_timer < 1000 * 1000 {}
    let e_cycle = cycle_cnt_read();
    e_cycle - s_cycle
}
