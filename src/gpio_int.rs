use crate::arch::*;
use crate::put_get::*;

static IRQ_BASE: u32 = 0x2000b200;
static IRQ_BASIC_PENDING: u32 = IRQ_BASE + 0x00;
static IRQ_PENDING_1: u32 = IRQ_BASE + 0x04;
static IRQ_PENDING_2: u32 = IRQ_BASE + 0x08;
static FIQ_CONTROL: u32 = IRQ_BASE + 0x0C;
static ENABLE_IRQ_1: u32 = IRQ_BASE + 0x10;
static ENABLE_IRQ_2: u32 = IRQ_BASE + 0x14;
static ENABLE_BASIC_IRQ: u32 = IRQ_BASE + 0x18;
static DISABLE_IRQ_1: u32 = IRQ_BASE + 0x1C;
static DISABLE_IRQ_2: u32 = IRQ_BASE + 0x20;
static DISABLE_BASIC_IRQ: u32 = IRQ_BASE + 0x24;

static GPREN0: u32 = 0x2020004C;
static GPFEN0: u32 = 0x20200058;
static GPEDS0: u32 = 0x20200040;

//returns 1 if gpio_int[0] is enabled and 0 if not
pub fn gpio_int_enabled() -> u32 {
    dsb();
    let val = (get32(ENABLE_IRQ_2) >> (49 - 32)) & 0b1;
    dsb();
    val
}

pub fn gpio_int_enable() {
    dsb();
    put32(ENABLE_IRQ_2, 0b1 << (49 - 32));
    dsb();
}

pub fn gpio_has_interrupt() -> u32 {
    dsb();
    let val = (get32(IRQ_PENDING_2) >> (49 - 32)) & 0b1;
    dsb();
    val
}

pub fn gpio_rising(pin: u32) {
    if pin >= 32 {
        panic!("only pins 0-31 allowed");
    }
    dsb();
    put32(GPREN0, get32(GPREN0) | (0b1 << pin));
    dsb();
}

pub fn gpio_falling(pin: u32) {
    if pin >= 32 {
        panic!("only pins 0-31 allowed");
    }
    dsb();
    put32(GPFEN0, get32(GPFEN0) | (0b1 << pin));
    dsb();
}

pub fn gpio_event_detected(pin: u32) -> u32 {
    if pin >= 32 {
        panic!("only pins 0-31 allowed");
    }
    dsb();
    let val = (get32(GPEDS0) >> pin) & 0b1;
    dsb();
    val
}

pub fn gpio_event_clear(pin: u32) {
    if pin >= 32 {
        panic!("only pins 0-31 allowed");
    }
    dsb();
    put32(GPEDS0, 0b1 << pin);
    dsb();
}
