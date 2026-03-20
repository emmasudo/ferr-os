/*use crate::put_get::*;
use crate::println;
use crate::arch::dsb;
use core::cell::SyncUnsafeCell;
use crate::uart::uart_flush;
use crate::watchdog::restart;
use crate::cycles::*;
use crate::vector_base::*;

//interrupts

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

static TIMER_1MHZ: u32 = 0x20003004;

static CNT: SyncUnsafeCell<u32> = SyncUnsafeCell::new(0);
static CLK: SyncUnsafeCell<u32> = SyncUnsafeCell::new(0);
static PERIOD: SyncUnsafeCell<u32> = SyncUnsafeCell::new(0);
static PERIOD_SUM: SyncUnsafeCell<u32> = SyncUnsafeCell::new(0);


pub fn interrupt_init() {

    //turn off global interrupts via cpsr
    unsafe {
        disable_interrupts();
    }

    //disable all interrupt sources
    put32(DISABLE_IRQ_1, 0xFFFFFFFF);
    put32(DISABLE_IRQ_2, 0xFFFFFFFF);

    dsb();

    //move interrupt table to 0x0
    unsafe{
        let n = _interrupt_table_end.as_ptr().offset_from(_interrupt_table.as_ptr());
        core::arch::asm!("");
        for i in 0..n {
            let temp: u32 = _interrupt_table.as_ptr().offset(i).read_volatile();
            (0x0 as *mut u32).offset(i).write_volatile(temp);
        }
        core::arch::asm!("");
    }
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

    put32(TIMER_CONTROL, prescale_mask | TIMER_CONTROL_32BIT_COUNTER | TIMER_CONTROL_INTERRUPT_ENABLE | TIMER_CONTROL_TIMER_ENABLE);

    dsb();

}

#[unsafe(no_mangle)]
pub extern "C" fn interrupt_vector(pc: u32) {
    dsb();

    let pending = get32(IRQ_BASIC_PENDING);

    //if timer interrupt is not pending, return
    if (pending & 0x1) != 0x1 {
        return;
    }

    put32(TIMER_IRQ_CLEAR, 1);

    dsb();

    unsafe {
        CNT.get().write_volatile(CNT.get().read_volatile() + 1);

        gprof_inc(pc);

        //track CLK, PERIOD, PERIOD SUM
        let cur_clk: u32 = get32(TIMER_1MHZ);
        if CLK.get().read_volatile() == 0 {
            PERIOD.get().write_volatile(0);
        } else {
            PERIOD.get().write_volatile(cur_clk - CLK.get().read_volatile());
        }
        PERIOD_SUM.get().write_volatile(PERIOD_SUM.get().read_volatile() + PERIOD.get().read_volatile());
        CLK.get().write_volatile(cur_clk);
    }

    dsb();
}

pub fn test_timer() {
    interrupt_init();
    timer_init(16, 0x50);
    unsafe {
        enable_interrupts();
    }

    let mut iter: u32 = 0;

    unsafe{
        while CNT.get().read_volatile() < 20 {
            println!("iter={}: cnt = {}, time between interrupts = {} usec", iter, CNT.get().read_volatile(), PERIOD.get().read_volatile());
            iter+=1;
        }
    }
}

/*
#[unsafe(no_mangle)]
pub extern "C" fn sys_interrupt_vector(pc: u32) {
    panic!("unimplemented");
}*/

#[unsafe(no_mangle)]
pub extern "C" fn reset_vector(pc: u32) {
    panic!("unimplemented");
}

/*
#[unsafe(no_mangle)]
pub extern "C" fn sys_reset_vector(pc: u32) {
    panic!("unimplemented");
}*/

#[unsafe(no_mangle)]
pub extern "C" fn undefined_instruction_vector(pc: u32) {
    panic!("unimplemented");
}

/*
#[unsafe(no_mangle)]
pub extern "C" fn sys_undefined_instruction_vector(pc: u32) {
    panic!("unimplemented");
}*/

#[unsafe(no_mangle)]
pub extern "C" fn syscall_vector(pc: u32, r0: u32) -> i32 {
    dsb();
    unsafe {
        let syscall: u32 = (pc as *mut u32).read_volatile() & 0xffffff;
        println!("syscall: {}", syscall);
        if syscall == 1 {
            let mut char_ptr = r0 as *const u8;
            let mut len = 0;
            while *char_ptr != 0 {
                char_ptr = char_ptr.add(1);
                len += 1;
            }
            println!("msg: {}", core::str::from_utf8_unchecked(core::slice::from_raw_parts(r0 as *const u8, len)));
            return 0;
        } else {
            println!("expected syscall 1 but got {}", syscall);
            return -1;
        }
    }

}



#[unsafe(no_mangle)]
pub extern "C" fn sys_syscall_vector(pc: u32, r0: u32) -> i32 {
    dsb();
    unsafe {
        if spsr_get() & 0b11111 != 0b10000 {
            println!("expected spsr to indicate user mode, instead got: {}", spsr_get() | 0b11111);
        }
        let syscall: u32 = (pc as *mut u32).read_volatile() & 0xffffff;
        println!("syscall: {}", syscall);
        if syscall == 1 {
            let mut char_ptr = r0 as *const u8;
            let mut len = 0;
            while *char_ptr != 0 {
                char_ptr = char_ptr.add(1);
                len += 1;
            }
            println!("msg: {}", core::str::from_utf8_unchecked(core::slice::from_raw_parts(r0 as *const u8, len)));
            return 0;
        } else if syscall == 2 {
            println!("exiting!");
            //clean_reboot?
            restart();
        } else {
            println!("expected syscall 1 but got {}", syscall);
            return -1;
        }
    }
}



#[unsafe(no_mangle)]
pub extern "C" fn prefetch_abort_vector(pc: u32) {
    panic!("unimplemented");
}

/*
#[unsafe(no_mangle)]
pub extern "C" fn sys_prefetch_abort_vector(pc: u32) {
    panic!("unimplemented");
}
*/

#[unsafe(no_mangle)]
pub extern "C" fn data_abort_vector(pc: u32) {
    panic!("unimplemented");
}

/*
#[unsafe(no_mangle)]
pub extern "C" fn sys_data_abort_vector(pc: u32) {
    panic!("unimplemented");
}*/

#[unsafe(no_mangle)]
pub extern "C" fn fast_interrupt_vector(pc: u32) {
    panic!("unimplemented");
}

/*
#[unsafe(no_mangle)]
pub extern "C" fn sys_fast_interrupt_vector(pc: u32) {
    panic!("unimplemented");
}*/

unsafe extern "C" {
    fn disable_interrupts();
    fn enable_interrupts();
    fn syscall_hello(msg: *const u8) -> i32;
    fn syscall_illegal() -> i32;
    fn run_user_code_asm(func: u32, stack: u32);
    fn cpsr_get() -> u32;
    fn spsr_get() -> u32;
    static _interrupt_table: [u32;0];
    static _interrupt_table_end: [u32;0];
    static _sys_interrupt_table: [u32;0];
    static _sys_interrupt_table_end: [u32;0];
    static _interrupt_vector_slow: [u32; 0];
    static _interrupt_vector_fast: [u32; 0];
    fn sys_plus1(arg: u32);
}

static HIST_N: u32 = 8000;
static HIST: SyncUnsafeCell<[u32; HIST_N as usize]> = SyncUnsafeCell::new([0; HIST_N as usize]);
static ENABLE_GPROF: SyncUnsafeCell<bool> = SyncUnsafeCell::new(true);

unsafe extern "C" {

    safe static __code_start__: [u32; 0];
    safe static __code_end__: [u32; 0];
}

fn gprof_inc(pc: u32) {
    unsafe{
        if ENABLE_GPROF.get().read_volatile() == true && pc >= __code_start__.as_ptr() as usize as u32 && pc <= __code_end__.as_ptr() as usize as u32 {
            let first_element = HIST.get() as *mut u32;
            let element = first_element.offset(((pc - __code_start__.as_ptr() as usize as u32) / 4) as isize);
            element.write_volatile(element.read_volatile() + 1);
        }
    }
}

fn gprof_dump(min_val: u32) {
    unsafe {
        ENABLE_GPROF.get().write_volatile(false);
        let code_start = __code_start__.as_ptr() as usize as u32;
        let first_element = HIST.get() as *mut u32;

        for i in 0..HIST_N {
            let count = first_element.offset(i as isize).read_volatile();
            if count > min_val{
                println!("pc {} is {}", (i * 4) + code_start, count);
            }
        }
        ENABLE_GPROF.get().write_volatile(true);
    }
}

pub fn notmain() {
    interrupt_init();
    timer_init(16, 0x100);
    unsafe {
        enable_interrupts();
    }

    let mut iter: u32 = 0;

    unsafe{
        while CNT.get().read_volatile() < 200 {
            println!("iter={}: cnt = {}, time between interrupts = {} usec", iter, CNT.get().read_volatile(), PERIOD.get().read_volatile());
            iter+=1;
            if iter % 10 == 0 {
                gprof_dump(2);
            }
        }
    }

    unsafe{
        println!("n: {}", __code_end__.as_ptr().offset_from(__code_start__.as_ptr()));
    }
}

pub fn syscall_test() {
    interrupt_init();
    unsafe {
        let mut res: i32 = syscall_hello(b"hello world".as_ptr());
        println!("result of calling syscall 1: {}", res);

        res = syscall_illegal();
        println!("result of calling syscall 2: {}", res);
    }
}


/*
fn cpsr_get() -> u32 {
    dsb();
    let cpsr: u32;
    unsafe {
        core::arch::asm!("mrs {0}, cpsr", out(reg) cpsr, options(nomem, nostack, preserves_flags));
    }
    dsb();
    cpsr
}

fn spsr_get() -> u32 {
    dsb();
    let spsr: u32;
    unsafe {
        core::arch::asm!("mrs {0}, spsr", out(reg) spsr, options(nomem, nostack, preserves_flags));
    }
    dsb();
    spsr
}*/

fn run_user_code(func: u32, stack: u32) {
    if !stack.is_multiple_of(8) {
        panic!("stack address must be 8 byte aligned");
    }
    unsafe {
        run_user_code_asm(func, stack);
    }
}

const N: usize = 1024*64;
static STACK: [u64; N] = [0; N];

fn user_fn() {

    let var: u64 = 0;
    if &var < &STACK[0] || &var > &STACK[N-1] {
        println!("local variables are not within stack");
    }
    unsafe {
        if cpsr_get() & 0b11111 != 0b10000 {
            println!("cpsr indicates that we are not in user mode");
        } else {
            println!("cpsr indicates that we are in user mode");
        }
    }
    uart_flush();
    unsafe {
        println!("about to call syscall 1 (hello)");
        syscall_hello(b"hello\0".as_ptr());
        //flush();
        println!("about to call syscall 2 (illegal)");
        syscall_illegal();
    }
}

fn user_interrupt_init() {
    //turn off global interrupts via cpsr
    unsafe {
        disable_interrupts();
    }

    //disable all interrupt sources
    put32(DISABLE_IRQ_1, 0xFFFFFFFF);
    put32(DISABLE_IRQ_2, 0xFFFFFFFF);

    dsb();

    //move sys interrupt table to 0x0
    unsafe{
        let n = _sys_interrupt_table_end.as_ptr().offset_from(_sys_interrupt_table.as_ptr());
        core::arch::asm!("");
        for i in 0..n {
            let temp: u32 = _sys_interrupt_table.as_ptr().offset(i).read_volatile();
            (0x0 as *mut u32).offset(i).write_volatile(temp);
        }
        core::arch::asm!("");
    }

}


pub fn real_syscall_test() {
    user_interrupt_init();
    let func_ptr: fn() = user_fn;
    //println!("func_ptr: {:?}, func_ptr as u32: {}", func_ptr, func_ptr as *const () as usize as u32);

    run_user_code(func_ptr as *const () as usize as u32, &STACK[N-1] as *const u64 as usize as u32);

    //run_user_code(func_ptr as *const () as usize as u32, &STACK[N-1] as *const u64 as usize as u32);
}


pub fn time_tests() {
    unsafe {
        disable_interrupts();
    }

    //disable all interrupt sources
    put32(DISABLE_IRQ_1, 0xFFFFFFFF);
    put32(DISABLE_IRQ_2, 0xFFFFFFFF);

    dsb();
    unsafe {
        test_swi(_sys_interrupt_table.as_ptr() as u32);
        test_swi(_interrupt_vector_slow.as_ptr() as u32);
        test_swi(_interrupt_vector_fast.as_ptr() as u32);
    }
}

fn test_swi(addr: u32) {
    vector_base_set(addr);
    let mut s = cycle_cnt_read();
    unsafe {sys_plus1(1);}
    let mut e = cycle_cnt_read();
    println!("1 took {} cycles", e - s);

    let mut s = cycle_cnt_read();
    unsafe {
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
        sys_plus1(1);
    }
    let mut e = cycle_cnt_read();
    println!("10 took {} cycles", e - s);

}

*/
