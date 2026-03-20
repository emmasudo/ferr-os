use crate::arch::dsb;
use crate::gpio::*;
use crate::println;
use crate::put_get::*;

const AUXENB: u32 = 0x20215004;
const CNTL: u32 = 0x20215060;
const BAUD: u32 = 0x20215068;
const LCR: u32 = 0x2021504C;
const IIR: u32 = 0x20215048;
const IER: u32 = 0x20215044;
const LSR: u32 = 0x20215054;
const IO: u32 = 0x20215040;

#[unsafe(no_mangle)]
pub extern "C" fn print(s: *const u8, len: usize) {
    unsafe {
        let c_str_ref: &core::ffi::CStr = core::ffi::CStr::from_ptr(s);
        println!("{:?}", c_str_ref);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn print_int(n: u32) {
        println!("{:?}", n);
}


/*
unsafe extern "C" {
    fn staff_uart_init(baud_rate: u32);
    fn staff_uart_write_bytes(bytes: *const u8, len: usize);
    fn staff_uart_flush();
}

pub fn init() {
    unsafe { staff_uart_init(115200) }
}

pub fn flush() {
    unsafe { staff_uart_flush() }
}

pub fn write_bytes(bytes: &[u8]) {
    unsafe { staff_uart_write_bytes(bytes.as_ptr(), bytes.len()) }
}
*/

pub fn uart_has_data() -> u32 {
    get32(0x20215054) & 0b1
}

pub fn uart_get8() -> u8 {
    while uart_has_data() == 0 {}
    (get32(0x20215040) & 0xFF) as u8
}

pub fn uart_init() {
    dsb();
    //set pins to alt5
    pin_set_alt5(14);
    pin_set_alt5(15);
    dsb();
    //enable UART in AUX
    put32(AUXENB, get32(AUXENB) | 0b1);
    dsb();
    //disable TX/RX, flow control, other things
    put32(CNTL, 0);
    //clear TX/RX
    put32(IIR, 0b11000111);
    //disable interrupts
    put32(IER, 0);
    //set baud (270)
    put32(BAUD, 270);
    //set data size to 8 bit
    put32(LCR, 0b11);
    //enable TX/RX
    put32(CNTL, 0b11);
    dsb();
}

pub fn uart_disable() {
    uart_flush();
    //disable UART in AUX
    put32(AUXENB, get32(AUXENB) & !0b1);
    //disable TX/RX, flow control, other things
    //put32(CNTL, 0);
    //clear TX/RX
    //put32(IIR, 0b11000111);
}

fn uart_can_put8() -> u32 {
    get32(LSR) & (0b1 << 5)
}

pub fn uart_put8(payload: u8) {
    dsb();
    while uart_can_put8() == 0 {}
    put32(IO, payload as u32);
    dsb();
}

pub fn uart_write_bytes(bytes: &[u8]) {
    dsb();
    for byte in bytes {
        uart_put8(*byte);
    }
    dsb();
}

pub fn sw_uart_write_bytes(bytes: &[u8]) {
    dsb();
    for byte in bytes {
        uart_put8(*byte);
    }
    dsb();
}

fn uart_tx_isempty() -> u32 {
    get32(LSR) & (0b1 << 6)
}

pub fn uart_flush() {
    dsb();
    while uart_tx_isempty() == 0 {}
    dsb();
}

static mut CYCLES: u32 = 0;
static mut USEC: u32 = 0;
static mut TX: u32 = 0;
static mut RX: u32 = 0;

pub fn sw_uart_init(tx_pin: u32, rx_pin: u32, cyc_per_bit: u32, usec_per_bit: u32) {
    cycle_cnt_init();
    gpio_set_output(tx_pin);
    gpio_set_input(rx_pin);
    gpio_set_on(tx_pin);
    unsafe {
        CYCLES = cyc_per_bit;
        USEC = usec_per_bit;
        TX = tx_pin;
        RX = rx_pin;
    }
}

pub fn sw_uart_put8(payload: u8) {
    unsafe {
        gpio_set_off(TX);
        wait_n_cycles(CYCLES);
        for i in 0..8 {
            gpio_write(TX, ((payload as u32) >> i) & 0b1);
            wait_n_cycles(CYCLES);
        }
        gpio_set_on(TX);
        wait_n_cycles(CYCLES);
    }
}

pub fn wait_n_cycles(n: u32) {
    //cycle_cnt_init();
    let s: u32 = cycle_cnt_read();
    while (cycle_cnt_read() - s) < n {}
    /*loop {
        let e: u32 = cycle_cnt_read();
        if (e - s) >= n {
            return;
        }
    }*/
}

pub fn sw_uart_get8() -> u8 {
    unsafe {
        //wait for start
        loop {
            if gpio_read(RX) == 0 {
                break;
            }
        }
        //wait T/2
        let mut s: u32 = get_timer();
        loop {
            let e: u32 = get_timer();
            if (e - s) >= (USEC / 2) {
                break;
            }
        }
        s = get_timer();
        let mut count = 1;
        let mut result: u8 = 0;
        loop {
            let e: u32 = get_timer();
            if count == 9 {
                break;
            }
            if (e - s).is_multiple_of(USEC) {
                result |= (gpio_read(RX) as u8) << (count - 1);
                println!("{}", result);
                count += 1;
            }
        }
        result
    }
}

fn get_timer() -> u32 {
    dsb();
    let u: u32 = get32(0x20003004);
    dsb();
    u
}

pub fn cycle_cnt_init() {
    unsafe { core::arch::asm!("mcr p15, 0, {t}, c15, c12, 0", t = in(reg) 1) }
}

// read cycle counter: should add a write().
fn cycle_cnt_read() -> u32 {
    let mut value: u32;
    unsafe { core::arch::asm!("mrc p15, 0, {t}, c15, c12, 1", t = out(reg) value) }
    value
}
