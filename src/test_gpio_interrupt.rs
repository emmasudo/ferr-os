use crate::arch::*;
use crate::cycles::*;
use crate::gpio::*;
use crate::gpio_int::*;
use crate::println;
use crate::put_get::*;
use crate::queue::*;
use crate::timer::wait_n_usec;
use crate::uart::*;
use crate::vector_base::*;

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

static TIMER_BASE: u32 = 0x2000B400;
static TIMER_LOAD: u32 = TIMER_BASE + 0x00;
static TIMER_VALUE: u32 = TIMER_BASE + 0x04;
static TIMER_CONTROL: u32 = TIMER_BASE + 0x08;
static TIMER_IRQ_CLEAR: u32 = TIMER_BASE + 0x0C;
static TIMER_RAW_IRQ: u32 = TIMER_BASE + 0x10;
static TIMER_MASKED_IRQ: u32 = TIMER_BASE + 0x14;
static TIMER_RELOAD: u32 = TIMER_BASE + 0x18;
static TIMER_PRE_DIVIDER: u32 = TIMER_BASE + 0x1C;
static TIMER_FREE_RUNNING_COUNTER: u32 = TIMER_BASE + 0x20;

static mut interrupt_fun: fn(u32) -> u32 = falling_handler;
static mut n_interrupt: u32 = 0;
static mut n_falling: u32 = 0;
static mut n_rising: u32 = 0;

unsafe extern "C" {
    fn disable_interrupts();
    fn enable_interrupts();
    static interrupt_vec: [u32; 0];
}

#[unsafe(no_mangle)]
pub extern "C" fn reset_vector(pc: u32) {
    panic!("unimplemented");
}

#[unsafe(no_mangle)]
pub extern "C" fn undefined_instruction_vector(pc: u32) {
    println!("undefined pc: {}", pc);
    panic!("unimplemented");
}

#[unsafe(no_mangle)]
pub extern "C" fn swi_vector(pc: u32) {
    panic!("unimplemented");
}

/*#[unsafe(no_mangle)]
pub extern "C" fn prefetch_abort_vector(pc: u32) {
    panic!("unimplemented");
}*/

/*#[unsafe(no_mangle)]
pub extern "C" fn data_abort_vector(pc: u32) {
    unsafe {
        let mut val: u32;
        core::arch::asm!("mrc p15, 0, {0}, c6, c0, 0", out(reg) val);
        println!("far: {:x}", val);
        core::arch::asm!("mrc p15, 0, {0}, c5, c0, 0", out(reg) val);
        println!("dfsr: {:b}", val);
    }
    panic!("data abort on pc: {:x}", pc);
}*/

/*#[unsafe(no_mangle)]
pub extern "C" fn interrupt_vector(pc: u32) {
    dsb();
    unsafe {
        if interrupt_fun(pc) == 0 {
            panic!("got interrupt but not handled by registered handlers");
        }
        n_interrupt += 1;
    }
    dsb();
}*/

fn test_init(init_fn: fn(), interrupt_fn: fn(u32) -> u32) {
    gpio_set_output(21);
    gpio_set_input(20);

    unsafe {
        disable_interrupts();
    }

    dsb();

    //disable all interrupt sources
    put32(DISABLE_IRQ_1, 0xFFFFFFFF);
    put32(DISABLE_IRQ_2, 0xFFFFFFFF);

    dsb();

    unsafe {
        vector_base_set(interrupt_vec.as_ptr() as u32);
    }

    init_fn();
    unsafe {
        interrupt_fun = interrupt_fn;
    }

    gpio_event_clear(20);

    unsafe {
        enable_interrupts();
    }

    gpio_int_enable();
}

fn falling_handler(pc: u32) -> u32 {
    if gpio_event_detected(20) == 1 {
        //gpio_event_clear(20);
        dsb();
        let val = gpio_read(20);
        dsb();
        if val == 0 {
            unsafe {
                n_falling += 1;
            }
        }
        !val
    } else {
        0
    }
}

fn falling_init() {
    gpio_write(21, 1);
    gpio_falling(20);
}

pub fn falling_test() {
    test_init(falling_init, falling_handler);
    gpio_write(21, 0);
    assert!(gpio_read(20) == 0);
    assert!(interrupt() == 1);
    assert!(falling() == 1);
}

fn rising_handler(pc: u32) -> u32 {
    if gpio_event_detected(20) == 1 {
        //gpio_event_clear(20);
        dsb();
        let val = gpio_read(20);
        dsb();
        if val == 1 {
            unsafe {
                n_rising += 1;
            }
        }
        val
    } else {
        0
    }
}

fn rising_init() {
    gpio_write(21, 0);
    gpio_rising(20);
}

pub fn rising_test() {
    test_init(rising_init, rising_handler);
    assert!(gpio_read(20) == 0);
    gpio_write(21, 1);
    assert!(gpio_read(20) == 1);
    assert!(interrupt() == 1);
    assert!(rising() == 1);
}

fn rise_fall_handler(pc: u32) -> u32 {
    let val = rising_handler(pc) | falling_handler(pc);
    gpio_event_clear(20);
    val
}

fn rise_fall_init() {
    rising_init();
    falling_init();
    assert!(gpio_read(20) == 1);
}

pub fn rise_fall_test() {
    test_init(rise_fall_init, rise_fall_handler);
    assert!(gpio_read(20) == 1);
    gpio_write(21, 0);
    assert!(interrupt() == 1);
    assert!(falling() == 1);
    assert!(rising() == 0);
    assert!(gpio_read(20) == 0);
    gpio_write(21, 1);
    assert!(interrupt() == 2);
    assert!(falling() == 1);
    assert!(rising() == 1);
}

fn timer_test_handler(pc: u32) -> u32 {
    dsb();
    let pending = get32(IRQ_BASIC_PENDING);

    //if timer interrupt is not pending, return
    if (pending & 0x1) != 0x1 {
        return 0;
    }

    put32(TIMER_IRQ_CLEAR, 1);
    dsb();
    1
}

fn timer_init_fn() {
    timer_init(1, 0x4);
}

pub fn timer_test() {
    test_init(timer_init_fn, timer_test_handler);
    assert!(falling() == 0);
    assert!(rising() == 0);
    assert!(interrupt() > 0);
    unsafe {
        n_interrupt = 0;
    }
    wait_n_usec(10000);
    println!("10000 usecs = {}", interrupt());
    assert!(falling() == 0);
    assert!(rising() == 0);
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

fn rise_fall_timer_handler(pc: u32) -> u32 {
    rise_fall_handler(pc) | timer_test_handler(pc)
}

fn rise_fall_timer_init() {
    rise_fall_init();
    timer_init_fn();
}

pub fn rise_fall_timer_test() {
    test_init(rise_fall_timer_init, rise_fall_timer_handler);
    assert!(interrupt() > 0);
    assert!(falling() == 0);
    assert!(rising() == 0);
    assert!(gpio_read(20) == 1);

    for i in 1..(1024 * 32) {
        gpio_write(21, 0);
        assert!(i == falling());
        gpio_write(21, 1);
        assert!(i == rising());
        if i != 0 && i % 1024 == 0 {
            println!(
                "passed {} tests so far ({} total interrupts)",
                i,
                interrupt()
            );
        }
    }

    assert!(falling() <= interrupt());
    assert!(rising() <= interrupt());
}

pub fn rising() -> u32 {
    unsafe { n_rising }
}

pub fn falling() -> u32 {
    unsafe { n_falling }
}

pub fn interrupt() -> u32 {
    unsafe { n_interrupt }
}

fn logic_handler(pc: u32) -> u32 {
    if gpio_event_detected(20) == 1 {
        gpio_event_clear(20);
        let val = gpio_read(20);
        enqueue(cycle_cnt_read() as usize);
        if val == 1 {
            enqueue(0);
            unsafe {
                n_rising += 1;
            }
        } else {
            enqueue(1);
            unsafe {
                n_falling += 1;
            }
        }
        1
    } else {
        0
    }
}

fn logic_init() {
    gpio_rising(20);
    gpio_falling(20);
}

pub fn logic_analyzer() {
    test_init(logic_init, logic_handler);
    sw_uart_init(21, 20, 6076, 0);
    let b = 0b01010101;
    sw_uart_put8(b);
    wait_n_usec(10000);
    if is_empty() {
        panic!("circular queue is empty");
    }
    let mut last = pop();
    pop();
    let mut nbit = 0;
    while !is_empty() {
        let cycles = pop();
        let v = pop();
        println!("nbit: {}, bit: {}, cycles: {}", nbit, v, cycles - last);
        last = cycles;
        nbit += 1;
    }
}
