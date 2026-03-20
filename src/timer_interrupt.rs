use crate::arch::*;
use crate::put_get::*;
use crate::vector_base::*;

static IRQ_BASE: u32 = 0x2000b200;
static IRQ_BASIC_PENDING: u32 = IRQ_BASE + 0x00;
static ENABLE_BASIC_IRQ: u32 = IRQ_BASE + 0x18;
static DISABLE_IRQ_1: u32 = IRQ_BASE + 0x1C;
static DISABLE_IRQ_2: u32 = IRQ_BASE + 0x20;

static TIMER_BASE: u32 = 0x2000B400;
static TIMER_LOAD: u32 = TIMER_BASE + 0x00;
static TIMER_CONTROL: u32 = TIMER_BASE + 0x08;
static TIMER_IRQ_CLEAR: u32 = TIMER_BASE + 0x0C;

static TIMER_1MHZ: u32 = 0x20003004;

unsafe extern "C" {
    unsafe fn enable_interrupts();
    unsafe fn disable_interrupts();
    //fn run_user_code_asm(start: u32, new: u32);
    unsafe fn switch_asm(old: u32, new: u32);
    static interrupt_vec: [u32; 0];
}

pub fn interrupt_init() {
    //turn off global interrupts via cpsr
    unsafe {
        disable_interrupts();
    }

    //disable all interrupt sources
    put32(DISABLE_IRQ_1, 0xFFFFFFFF);
    put32(DISABLE_IRQ_2, 0xFFFFFFFF);

    dsb();

    unsafe {
        vector_base_set(interrupt_vec.as_ptr() as u32);
    }
}

pub fn timer_init(prescale: u32, ncycles: u32) {
    dsb();

    put32(ENABLE_BASIC_IRQ, 0x1);

    dsb();

    put32(TIMER_LOAD, ncycles);

    let prescale_mask: u32 = match prescale {
        1 => 0x0,
        16 => 0b01 << 2,
        256 => 0b10 << 2,
        _ => panic!("illegal prescale: {}", prescale),
    };

    static TIMER_CONTROL_32BIT_COUNTER: u32 = 0b1 << 1;
    static TIMER_CONTROL_INTERRUPT_ENABLE: u32 = 0b1 << 5;
    static TIMER_CONTROL_TIMER_ENABLE: u32 = 0b1 << 7;

    put32(
        TIMER_CONTROL,
        prescale_mask
            | TIMER_CONTROL_32BIT_COUNTER
            | TIMER_CONTROL_INTERRUPT_ENABLE
            | TIMER_CONTROL_TIMER_ENABLE,
    );

    dsb();
}

pub fn test_timer() {
    interrupt_init();
    timer_init(16, 0x50);
    unsafe {
        enable_interrupts();
    }
}
