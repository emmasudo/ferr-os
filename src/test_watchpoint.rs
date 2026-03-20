use core::char::ParseCharError;

use crate::println;
use crate::put_get::*;
use crate::vector_base::*;
use crate::watchpoint::*;
use core::cell::UnsafeCell;

unsafe extern "C" {
    //unsafe fn disable_interrupts();
    //fn run_user_code_asm(start: u32, new: u32);
    unsafe fn switch_asm(old: u32, new: u32);
    static interrupt_vec: [u32; 0];
}

static mut EXPECT_LOAD: u32 = 0;
static mut EXPECT_ADDR: u32 = 0;
static mut LOAD_FAULT: u32 = 0;
static mut STORE_FAULT: u32 = 0;

#[unsafe(no_mangle)]
pub extern "C" fn data_abort_vector(lr: u32, spsr: u32) {
    if was_watchpoint_fault() != 1 {
        panic!("not a watchpoint");
    }
    let pc = watchpoint_fault_pc();
    println!(
        "watchpoint triggered by pc = {:x}, resume at {:x}",
        pc,
        lr - 8
    );

    unsafe {
        let expect_addr = EXPECT_ADDR;

        if was_watchpoint_load() == 1 {
            let load = EXPECT_LOAD;
            println!("expected load = {}", load);
            assert!(EXPECT_LOAD == 1);
            println!("load fault at pc {:x}", pc);
            LOAD_FAULT += 1;
        } else {
            assert!(EXPECT_LOAD == 0);
            println!("store fault at pc {:x}", pc);
            STORE_FAULT += 1;
        }

        let addr = watchpoint_fault_addr();
        println!("faulting address is {:x}", addr);
        if addr != expect_addr {
            panic!("expected fault on {:x} but got {:x}", expect_addr, addr);
        }

        stop_watch(addr);
        println!("disabled {:x}", addr);
    }
}

pub fn run_test() {
    unsafe {
        vector_base_set(interrupt_vec.as_ptr() as u32);
    }

    watchpoint_init();

    let x: core::cell::UnsafeCell<u32> = core::cell::UnsafeCell::new(0);
    let x_addr: u32 = x.get() as usize as u32;

    put32(x_addr, 0xDEADBEEF);
    println!("initial value: addr {:x}, val {:x}", x_addr, get32(x_addr));

    unsafe {
        EXPECT_ADDR = x_addr;
        EXPECT_LOAD = 0;
    }

    println!("setting watchpoint for addr: {:x}", x_addr);
    set_watch(x_addr);
    println!("was able to set watchpoint");
    println!("wvr0: {:x}", read_wvr0());
    println!("wcr0: {:b}", read_wcr0());
    let val: u32 = 0xfaf0faf0;
    put32(x_addr, val);
    println!("after put");
    unsafe {
        let str_fault = STORE_FAULT;
        println!("put32 is over: number of store faults is {}", str_fault);
        if str_fault != 1 {
            panic!("should have only seen 1 store fault");
        }
    }

    let res = get32(x_addr);
    if res == val {
        println!(
            "successfully got a fault on {:x} with val {:x}",
            x_addr, res
        );
    } else {
        panic!("read the wrong value: {:x}", res);
    }

    unsafe {
        EXPECT_ADDR = x_addr;
        EXPECT_LOAD = 1;
    }

    println!("setting watchpoint for addr: {:x}", x_addr);
    set_watch(x_addr);
    let res2 = get32(x_addr);
    unsafe {
        let load_fault = LOAD_FAULT;
        println!("get32 is over: number of load faults is {}", load_fault);
        if load_fault != 1 {
            panic!("should have only seen 1 load fault");
        }
    }

    if res2 != val {
        panic!("expected {:x} but got {:x}", val, res2);
    }
    println!("success!!");
}
