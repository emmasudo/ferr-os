//! Support for the CPU that we're using.

#[inline(always)]
pub fn dsb() {
    unsafe { ::core::arch::asm!("mcr p15, 0, {t}, c7, c10, 4", t = in(reg) 0) }
}

#[inline(always)]
pub fn dmb() {
    unsafe { ::core::arch::asm!("mcr p15, 0, {t}, c7, c10, 5", t = in(reg) 0) }
}

#[inline(always)]
pub fn gcc_mb() {
    unsafe { ::core::arch::asm!("", options(nostack, preserves_flags, nomem)) }
}
