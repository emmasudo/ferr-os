/*

use crate::interrupt::*;
use crate::println;
use core::cell::SyncUnsafeCell;

static HIST_N: u32 = 10;
static HIST: SyncUnsafeCell<[u32; HIST_N as usize]> = SyncUnsafeCell::new([0; HIST_N as usize]);

unsafe extern "C" {

    safe static __code_start__: [u32; 0];
    safe static __code_end__: [u32; 0];
}

fn gprof_inc(pc: u32) {
    unsafe{
        if pc >= __code_start__.as_ptr() as usize as u32 && pc <= __code_end__.as_ptr() as usize as u32 { 
            let first_element = HIST.get() as *mut u32;
            let element = first_element.offset(((pc - __code_start__.as_ptr() as usize as u32) / 4) as isize);
            element.write_volatile(element.read_volatile() + 1);
        }
    }
}

pub fn notmain() {
    unsafe{
        let code_start = __code_start__.as_ptr() as usize as u32;
        gprof_inc(code_start);
        let first_element = HIST.get() as *mut u32;
    
        for i in 0..HIST_N {
            println!("pc {} is {}", (i * 4) + code_start, first_element.offset(i as isize).read_volatile());
        }
    }
    unsafe{
        println!("n: {}", __code_end__.as_ptr().offset_from(__code_start__.as_ptr()));
    }
}
*/
