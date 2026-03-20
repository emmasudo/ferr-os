unsafe extern "C" {
    unsafe fn call_imb();
}

//enable debug monitor mode
//set bit 15 and unset bit 14 of DSCR
pub fn breakpoint_init() {
    unsafe {
        core::arch::asm!("mcr p14, 0, {0}, c0, c1, 0", in(reg) (0b1 << 15));
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
    stop_match();
    stop_mismatch();
}

//write addr to bvr1
//enable match breakpoint in bcr1
pub fn set_match(addr: u32) {
    assert!(addr.is_multiple_of(4));
    stop_match();
    unsafe {
        core::arch::asm!("mcr p14, 0, {0}, c0, c1, 4", in(reg) addr);
        core::arch::asm!("mcr p14, 0, {0}, c0, c1, 5", in(reg) ((0b1111 << 5) |(0b111)));
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
    assert!(read_bvr1() == addr);
}

pub fn stop_match() {
    unsafe {
        core::arch::asm!("mcr p14, 0, {0}, c0, c1, 5", in(reg) 0);
        core::arch::asm!("mcr p14, 0, {0}, c0, c1, 4", in(reg) 0);
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
}

pub fn read_bvr1() -> u32 {
    let addr: u32;
    unsafe {
        core::arch::asm!("mrc p14, 0, {0}, c0, c1, 4", out(reg) addr);
    }
    addr
}

//write addr to bvr0
//enable mismatch breakpoint in bcr0
pub fn set_mismatch(addr: u32) {
    assert!(addr.is_multiple_of(4));
    stop_mismatch();
    unsafe {
        core::arch::asm!("mcr p14, 0, {0}, c0, c0, 4", in(reg) addr);
        core::arch::asm!("mcr p14, 0, {0}, c0, c0, 5", in(reg) ((0b10 << 21) | (0b1111 << 5) |(0b111)));
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
    assert!(read_bvr0() == addr);
}

pub fn read_bvr0() -> u32 {
    let addr: u32;
    unsafe {
        core::arch::asm!("mrc p14, 0, {0}, c0, c0, 4", out(reg) addr);
    }
    addr
}

pub fn start_mismatch() {
    breakpoint_init();
    set_mismatch(0);
}

//dsiable breakpoint in bcr0
pub fn stop_mismatch() {
    unsafe {
        core::arch::asm!("mcr p14, 0, {0}, c0, c0, 5", in(reg) 0);
        core::arch::asm!("mcr p15, 0, {0}, c7, c5, 4", in(reg) (0));
    }
}

pub fn was_breakpoint_fault() -> u32 {
    let mut val: u32;
    //was it a debug fault
    unsafe {
        core::arch::asm!("mrc p15, 0, {0}, c5, c0, 1", out(reg) val);
    }
    if (val & 0b1111) != 0b0010 {
        return 0;
    }
    //was it a breakpoint
    unsafe {
        core::arch::asm!("mrc p14, 0, {0}, c0, c1, 0", out(reg) val);
    }
    (((val >> 2) & 0b1111) == 0b0001) as u32
}
