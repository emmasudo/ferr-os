use crate::println;
use crate::uart::*;

pub fn hello_test() {
    uart_init();

    uart_disable();

    sw_uart_init(14, 15, 6076, 0);
    let string = "hello";
    for byte in string.bytes() {
        sw_uart_put8(byte);
    }

    uart_init();
}

pub fn loopback_test() {
    uart_init();
    sw_uart_init(19, 20, 6076, 0);
    let string = "hello_this_is_us_doing_loopback";
    for byte in string.bytes() {
        sw_uart_put8(byte);
        let c = uart_get8();
        if c != byte {
            panic!("sent {} got {}", byte as char, c as char);
        } else {
            println!("sent {} got {}", byte as char, c as char);
        }
    }
}
