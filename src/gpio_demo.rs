use crate::gpio::*;
use crate::println;

pub fn panic_test() {
    gpio_set_output(54);
}

pub fn one_blink() {
    gpio_set_output(20);
    loop {
        gpio_write(20, 1);
        wait(5000000);
        gpio_write(20, 0);
        wait(5000000);
    }
}

pub fn two_blink() {
    gpio_set_output(20);
    gpio_set_output(27);
    loop {
        gpio_write(20, 1);
        gpio_write(27, 0);
        wait(5000000);
        gpio_write(20, 0);
        gpio_write(27, 1);
        wait(5000000);
    }
}

pub fn loopback() {
    gpio_set_output(20);
    gpio_set_output(27);
    gpio_set_output(9);
    gpio_set_input(8);
    loop {
        gpio_write(9, 1);
        let mut read = gpio_read(8);
        println!("{}", read);
        gpio_write(20, read);
        gpio_write(27, read);
        wait(5000000);
        gpio_write(9, 0);
        read = gpio_read(8);
        println!("{}", read);
        gpio_write(20, read);
        gpio_write(27, read);
        wait(5000000);
    }
}

pub fn act_blink() {
    gpio_set_output(47);
    loop {
        gpio_write(47, 0);
        wait(5000000);
        gpio_write(47, 1);
        wait(5000000);
    }
}

pub fn all_blink() {
    gpio_set_output(47);
    gpio_set_output(20);
    gpio_set_output(27);
    loop {
        gpio_write(47, 0);
        gpio_write(20, 1);
        gpio_write(27, 1);
        wait(5000000);
        gpio_write(47, 1);
        gpio_write(20, 0);
        gpio_write(27, 0);
        wait(5000000);
    }
}

fn wait(iter: u32) {
    unsafe {
        for _ in 0..iter {
            core::arch::asm!("nop");
        }
    }
}
