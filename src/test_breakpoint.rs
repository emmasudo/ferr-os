use crate::breakpoint::*;
use crate::println;
use crate::put_get::*;
use crate::vector_base::*;
unsafe extern "C" {
    //unsafe fn disable_interrupts();
    //fn run_user_code_asm(start: u32, new: u32);
    unsafe fn switch_asm(old: u32, new: u32);
    static interrupt_vec: [u32; 0];
}

/*#[unsafe(no_mangle)]
pub extern "C" fn prefetch_abort_vector(lr: u32, spsr: u32) {
    if was_breakpoint_fault() != 1 {
        panic!("not a breakpoint");
    }
    stop_match();
    println!("breakpoint on addr: {:x}", lr - 4);
    unsafe {
        FAULTS += 1;
    }
}*/
static mut FAULTS: u32 = 0;

pub fn run_test() {
    unsafe {
        vector_base_set(interrupt_vec.as_ptr() as u32);
    }

    breakpoint_init();

    let mut expected_pc: u32 = foo as fn() as *const () as usize as u32;
    println!("expect breakpoint on this addr: {:x}", expected_pc);
    set_match(expected_pc);
    foo();
    unsafe {
        assert!(FAULTS == 1);
        FAULTS = 0;
    }

    for i in 0..10 {
        let x: u32 = 10000;
        expected_pc = put32 as fn(u32, u32) as *const () as usize as u32;
        println!("expect breakpoint on this addr: {:x}", expected_pc);
        set_match(expected_pc);
        put32(&x as *const u32 as usize as u32, i);
        assert!(x == i);
        assert!(read_bvr1() == 0);
        expected_pc = get32 as fn(u32) -> u32 as *const () as usize as u32;
        println!("expect breakpoint on this addr: {:x}", expected_pc);
        set_match(expected_pc);
        let res = get32(&x as *const u32 as usize as u32);
        assert!(res == i);
        assert!(read_bvr1() == 0);
        unsafe {
            let y = FAULTS;
            println!("faults = {}", y);
        }
    }
    println!("success");
}

fn foo() {
    println!("running foo");
}
