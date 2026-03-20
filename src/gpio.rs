use crate::put_get::*;

const GPFSEL0: u32 = 0x20200000;
const GPSET0: u32 = 0x2020001C;
const GPSET1: u32 = 0x20200020;
const GPCLR0: u32 = 0x20200028;
const GPCLR1: u32 = 0x2020002C;
const GPLEV0: u32 = 0x20200034;
const GPLEV1: u32 = 0x20200038;
const MAX_PIN: u32 = 53;

pub fn gpio_read(pin: u32) -> u32 {
    if pin <= 31 {
        let reg = get32(GPLEV0);
        (reg & (0x1 << pin)) >> pin
    } else if pin <= MAX_PIN {
        let reg = get32(GPLEV1);
        (reg & (0x1 << (pin - 32))) >> (pin - 32)
    } else {
        //illegal pin
        panic!("illegal pin: {}", pin);
    }
}

pub fn pin_set_alt5(pin: u32) {
    let mut reg: u32 = get32(GPFSEL0 + (4 * (pin / 10)));
    reg &= !(0b111 << (3 * (pin % 10)));
    reg |= 0b010 << (3 * (pin % 10));
    put32(GPFSEL0 + (4 * (pin / 10)), reg);
}

pub fn gpio_set_input(pin: u32) {
    let mut reg: u32 = get32(GPFSEL0 + (4 * (pin / 10)));
    reg &= !(0b111 << (3 * (pin % 10)));
    put32(GPFSEL0 + (4 * (pin / 10)), reg);
}

pub fn gpio_set_output(pin: u32) {
    let mut reg: u32 = get32(GPFSEL0 + (4 * (pin / 10)));
    reg &= !(0b111 << (3 * (pin % 10)));
    reg |= 0b001 << (3 * (pin % 10));
    put32(GPFSEL0 + (4 * (pin / 10)), reg);
}

pub fn gpio_set_on(pin: u32) {
    if pin <= 31 {
        put32(GPSET0, 0x1 << pin);
    } else if pin <= MAX_PIN {
        put32(GPSET1, 0x1 << (pin - 32));
    } else {
        //illegal pin
        panic!("illegal pin: {}", pin);
    }
}

pub fn gpio_set_off(pin: u32) {
    if pin <= 31 {
        put32(GPCLR0, 0x1 << pin);
    } else if pin <= MAX_PIN {
        put32(GPCLR1, 0x1 << (pin - 32));
    } else {
        //illegal pin
        panic!("illegal pin: {}", pin);
    }
}

pub fn gpio_write(pin: u32, val: u32) {
    if val == 0 {
        gpio_set_off(pin);
    } else if val == 1 {
        gpio_set_on(pin);
    } else {
        //illegal val
        panic!("illegal write value: {}", val);
    }
}
