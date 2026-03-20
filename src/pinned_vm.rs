struct PinInfo {
    g: bool,
    asid: u8,
    nsa: bool,
    nstid: bool,
    size: u8,
    access: Access,
    v: bool,
    ap1: u8,
    ap2: u8,
    ap3: u8,
    spv: bool,
    domain: u8,
    xn: bool,
    tex: u8,
    c: bool,
    b: bool,
    s: bool,
}

enum Access {
    NoAccess,
    SuperOnly,
    NoUserWrite,
    FullAccess,
    DomainEncoded,
    SuperReadOnly,
    ReadOnly,
    ReadOnly2,
}

unsafe extern "C" {
    unsafe fn switch_asm(old: u32, new: u32);
    static interrupt_vec: [u32; 0];
}

fn pin_init(domain_reg: u32) {
    
}

fn pin_section(idx: u32, va: u32, pa: u32, info: PinInfo) {
    assert!(idx < 8);
    assert!((va & 0xfffff) == 0);
    assert!((pa & 0xfffff) == 0);

    let tlb_va: u32 = if info.g {
        va | (1 << 9)
    } else {
        va | (info.asid as u32)
    };

    let tlb_a: u32 = (info.s as u32)
        | ((info.b as u32) << 1)
        | ((info.c as u32) << 2)
        | ((info.tex as u32) << 3)
        | ((info.xn as u32) << 6)
        | ((info.domain as u32) << 7)
        | if info.spv && info.g {
            (1 << 25)
                | ((info.ap1 as u32) << 26)
                | ((info.ap2 as u32) << 28)
                | ((info.ap3 as u32) << 30)
        } else {
            0
        };

    let tlb_pa: u32 = pa
        | (info.v as u32)
        | ((info.access as u32) << 1)
        | ((info.size as u32) << 6)
        | ((info.nstid as u32) << 8)
        | ((info.nsa as u32) << 9);

    unsafe {
        //select entry in TLB index register
        core::arch::asm!("mcr p15, 5, {0}, c15, c4, 2", in(reg) idx);
        //write TLB va register
        core::arch::asm!("mcr p15, 5, {0}, c15, c5, 2", in(reg) tlb_va);
        //write TLB a register
        core::arch::asm!("mcr p15, 5, {0}, c15, c7, 2", in(reg) tlb_a);
        //write TLB pa register
        core::arch::asm!("mcr p15, 5, {0}, c15, c6, 2", in(reg) tlb_pa);
    }
}


