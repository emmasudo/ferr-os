use crate::println;
static mut WATCH: u32 = 0;

//enable debug monitor mode
//set bit 15 and unset bit 14 of DSCR
pub fn watchpoint_init() {
    unsafe {
        core::arch::asm!("mcr p14, 0, {0}, c0, c1, 0", in(reg) (0b1 << 15));
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));

        core::arch::asm!("mcr p14, 0, {0}, c0, c0, 7", in(reg) 0);
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
}

//set wvr0 to addr
//set appropriate flags in wcr0
pub fn set_watch(addr: u32) {
    assert!(addr.is_multiple_of(4));
    unsafe {
        WATCH = addr;
        core::arch::asm!("mcr p14, 0, {0}, c0, c0, 6", in(reg) addr);
        core::arch::asm!("mcr p14, 0, {0}, c0, c0, 7", in(reg) ((0b1111 << 5) |(0b11111)));
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
}

pub fn read_wvr0() -> u32 {
    let val: u32;
    unsafe {
        core::arch::asm!("mrc p14, 0, {0}, c0, c0, 6", out(reg) val);
    }
    val
}

pub fn read_wcr0() -> u32 {
    let val: u32;
    unsafe {
        core::arch::asm!("mrc p14, 0, {0}, c0, c0, 7", out(reg) val);
    }
    val
}

//check if requested addr is active
pub fn stop_watch(addr: u32) {
    unsafe {
        if addr != WATCH {
            let watch = WATCH;
            panic!(
                "disabling invalid watchpoint {:x}, tracking {:x}",
                addr, watch
            );
        }
        WATCH = 0;
        core::arch::asm!("mcr p14, 0, {0}, c0, c0, 7", in(reg) 0);
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
}

pub fn was_watchpoint_fault() -> u32 {
    let mut val: u32;
    //was it a debug fault
    unsafe {
        core::arch::asm!("mrc p15, 0, {0}, c5, c0, 0", out(reg) val);
    }
    println!("dfsr: {:b}", val);
    if (val & 0b1111) != 0b0010 {
        return 0;
    }
    //was it a watchpoint
    unsafe {
        core::arch::asm!("mrc p14, 0, {0}, c0, c1, 0", out(reg) val);
    }
    println!("dscr: {:b}", val);
    (((val >> 2) & 0b1111) == 0b0010) as u32
}

pub fn was_watchpoint_load() -> u32 {
    if was_watchpoint_fault() != 1 {
        return 10000;
    }
    let val: u32;
    unsafe {
        core::arch::asm!("mrc p15, 0, {0}, c5, c0, 0", out(reg) val);
    }
    (((val >> 11) & 0b1) == 0b0) as u32
}

pub fn watchpoint_fault_pc() -> u32 {
    if was_watchpoint_fault() != 1 {
        return 0;
    }
    let val: u32;
    unsafe {
        core::arch::asm!("mrc p14, 0, {0}, c0, c6, 0", out(reg) val);
    }
    val - 8
}

pub fn watchpoint_fault_addr() -> u32 {
    if was_watchpoint_fault() != 1 {
        return 0;
    }
    let val: u32;
    unsafe {
        core::arch::asm!("mrc p15, 0, {0}, c6, c0, 0", out(reg) val);
    }
    val
}
