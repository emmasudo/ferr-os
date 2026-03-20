#![no_std]
#![no_main]
#![feature(sync_unsafe_cell)]

mod arch;
mod bootloader;
mod breakpoint;
mod cycles;
mod gpio;
mod gpio_demo;
mod gpio_int;
mod interrupt;
mod llvm_infra;
mod mailbox;
mod measure;
mod panic_infra;
mod pinned_vm;
mod print;
mod pthreads;
mod put_get;
mod queue;
mod single_step;
mod start;
mod sw_interrupt_tests;
mod test_breakpoint;
mod test_gpio_interrupt;
mod test_watchpoint;
mod threads;
mod timer;
mod timer_interrupt;
mod uart;
mod understanding;
mod vector_base;
mod watchdog;
mod watchpoint;
mod sd;
mod kmalloc;

unsafe extern "C" {
    fn start_matmul();
    fn start_ffmpeg();
    unsafe fn enable_interrupts();
    static interrupt_vec: [u32; 0];
}


/*unsafe extern "C" {
    fn switch_asm(old_regs: u32, new_regs: u32);
    fn switch_no_lr_sp(old_regs: u32, new_regs: u32);
    unsafe fn enable_interrupts();
    unsafe fn disable_interrupts();
    static interrupt_vec: [u32; 0];
}*/

//use crate::interrupt::*;
//
fn main() {
    uart::uart_init();
    kmalloc::init();
    let start: u32 = timer::time();
    unsafe {vector_base::vector_base_set(interrupt_vec.as_ptr() as u32);
    enable_interrupts();
    }
    for _ in 0..5000 {
        println!("busylooping");
    }
    println!("starting");
    unsafe {start_matmul();}
    for _ in 0..100 {
        println!("waiting for next");
    }
    unsafe {start_ffmpeg();}
    loop {}
    //single_step::run_code();
}
