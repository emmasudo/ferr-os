use crate::arch::*;
use crate::println;
use crate::put_get::*;
use crate::timer_interrupt::*;
use crate::uart::*;
use crate::vector_base::*;
use crate::watchdog::restart;
const MAX_STACK: usize = 2000;
const R4_OFFSET: usize = 0;
const R5_OFFSET: usize = 1;
const LR_OFFSET: usize = 8;

#[repr(align(8))]
#[derive(Copy, Clone)]
struct Thread {
    stack: [u32; MAX_STACK],
    tid: u32,
    regs: [u32; 17],
}

static mut HEAD: usize = 0;
static mut TAIL: usize = 0;
static mut HOLDING: usize = 0;

const MAX: usize = 100;
static mut USED: usize = 0;

static mut THREADS: [Thread; MAX] = [Thread {
    stack: [0; MAX_STACK],
    tid: 0,
    regs: [0; 17],
}; MAX];

static mut RUNQ: [usize; MAX] = [0; MAX];
static mut FREEQ: [usize; MAX] = [0; MAX];

static mut TID: u32 = 1;
static mut SCHEDULER_THREAD: isize = -1;
static mut CURRENT_THREAD: usize = 0;

fn pthread_init() {
    unsafe {
        for i in 0..MAX {
            FREEQ[i] = i;
        }
    }
}

//passes back thread idx which relates to a thread that has what you should assume are garbage values
fn pthread_alloc() -> usize {
    unsafe {
        if USED == MAX {
            panic!("Max amount of threads already allocated");
        }
        let thread_idx = FREEQ[MAX - USED - 1];
        USED += 1;
        THREADS[thread_idx].tid = TID;
        TID += 1;
        assert!((&THREADS[thread_idx].stack as *const u32 as usize as u32).is_multiple_of(8));
        thread_idx
    }
}

fn pthread_free(thread_idx: usize) {
    unsafe {
        FREEQ[MAX - USED] = thread_idx;
        USED -= 1;
    }
}

//it is impossible for the queue to be full before enqueue
fn enqueue(thread_idx: usize) {
    unsafe {
        assert!(HOLDING < MAX);
        RUNQ[TAIL] = thread_idx;
        TAIL = (TAIL + 1) % MAX;
        HOLDING += 1;
    }
}

fn is_empty() -> bool {
    unsafe { HOLDING == 0 }
}

fn pop() -> usize {
    unsafe {
        if is_empty() {
            panic!("runq is empty");
        }
        let old_head: usize = HEAD;
        HEAD = (HEAD + 1) % MAX;
        HOLDING -= 1;
        RUNQ[old_head]
    }
}

fn pthread_start() {
    unsafe {
        println!("starting threads");
        if is_empty() {
            println!("done with all threads");
            return;
        }
        if SCHEDULER_THREAD == -1 {
            SCHEDULER_THREAD = pthread_alloc() as isize;
            THREADS[SCHEDULER_THREAD as usize].regs[16] = 0b10011;
            THREADS[SCHEDULER_THREAD as usize].tid = 0xDEADBEEF;
        }

        CURRENT_THREAD = pop();
        println!("about to jump to: {:x}", THREADS[CURRENT_THREAD].regs[15]);
        switch_asm(
            &THREADS[SCHEDULER_THREAD as usize].regs as *const u32 as usize as u32,
            &THREADS[CURRENT_THREAD].regs as *const u32 as usize as u32,
        );

        println!("done with all threads");
    }
}

fn pthread_fork(func_addr: u32, arg_addr: u32) -> usize {
    unsafe {
        let thread_idx = pthread_alloc();
        THREADS[thread_idx].regs[0] = arg_addr;
        THREADS[thread_idx].regs[13] =
            &THREADS[thread_idx].stack[MAX_STACK - 1] as *const u32 as usize as u32;
        THREADS[thread_idx].regs[14] = pthread_exit as *const () as usize as u32;
        THREADS[thread_idx].regs[15] = func_addr;
        THREADS[thread_idx].regs[16] = 0b10011;
        println!(
            "fork: tid={}, code={:x}, arg={:x}, sp={:x}",
            THREADS[thread_idx].tid, func_addr, arg_addr, THREADS[thread_idx].regs[13]
        );
        enqueue(thread_idx);
        thread_idx
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn pthread_exit() {
    unsafe {
        let old_idx: usize = CURRENT_THREAD;
        pthread_free(CURRENT_THREAD);
        if is_empty() {
            println!("done running threads, back to scheduler");
            CURRENT_THREAD = SCHEDULER_THREAD as usize;
            THREADS[CURRENT_THREAD].regs[15] = THREADS[CURRENT_THREAD].regs[14];
            switch_asm(
                &THREADS[old_idx].regs as *const u32 as usize as u32,
                &THREADS[CURRENT_THREAD].regs as *const u32 as usize as u32,
            );
        } else {
            let thread_idx = pop();
            CURRENT_THREAD = thread_idx;
            switch_asm(
                &THREADS[old_idx].regs as *const u32 as usize as u32,
                &THREADS[CURRENT_THREAD].regs as *const u32 as usize as u32,
            );
        }
        println!("SHOULD NOT HAVE REACHED IN THREAD EXIT");
    }
}

/*
//maybe don't need yielding for preemptive
fn thread_yield() {
    unsafe {
        if is_empty() {
            return;
        }
        let old_idx: usize = CURRENT_THREAD;
        let thread_idx: usize = pop();
        enqueue(CURRENT_THREAD);
        CURRENT_THREAD = thread_idx;
        println!(
            "switching from tid={} to tid={}",
            THREADS[old_idx].tid, THREADS[CURRENT_THREAD].tid
        );
        cswitch(
            &THREADS[old_idx].sp as *const u32 as usize as u32,
            THREADS[CURRENT_THREAD].sp,
        );
    }
}    stmia r0, {r0-r14}      @ save old thread regs
    ldr r2, [r1, #64]       @ load CPSR for new thread
    msr spsr_cxsf, r2       @ write CPSR to SPSR
    ldmia r1, {r0-r14}^     @ restore user registers (r0-r14)
    ldr lr, [r1, #60]       @ load target PC into LR
    movs pc, lr             @ branch to user thread, restore CPSR from SPSR
*/

pub fn pthread_test() {
    //interrupt_init();
    //timer_init(16, 0x50);
    unsafe {
        vector_base_set(interrupt_vec.as_ptr() as u32);
        pthread_init();
        let arg1: u32 = 1;
        let arg2: u32 = 2;
        let arg3: u32 = 3;
        pthread_fork(
            pthread_code as *const () as usize as u32,
            &arg1 as *const u32 as usize as u32,
        );
        pthread_fork(
            pthread_code as *const () as usize as u32,
            &arg2 as *const u32 as usize as u32,
        );
        pthread_fork(
            pthread_code as *const () as usize as u32,
            &arg3 as *const u32 as usize as u32,
        );
        //enable_interrupts();
        interrupt_init();
        timer_init(16, 0x50);
        disable_interrupts();
        pthread_start();
    }
}

fn pthread_code(arg_addr: u32) {
    unsafe {
        disable_interrupts();
        println!("inside pthread code");
        let x: u32 = *(arg_addr as *const u32);
        println!(
            "in thread tid = {} with x = {:x}",
            THREADS[CURRENT_THREAD].tid, x
        );
        enable_interrupts();
        for i in 0..10000 {
            disable_interrupts();
            println!("thread: {}, i = {}", x, i);
            enable_interrupts();
        }
        pthread_code_end();
    }
}

fn pthread_code_end() {}

unsafe extern "C" {
    fn switch_asm(old_regs: u32, new_regs: u32);
    fn switch_no_lr_sp(old_regs: u32, new_regs: u32);
    unsafe fn enable_interrupts();
    unsafe fn disable_interrupts();
    static interrupt_vec: [u32; 0];
}

static IRQ_BASE: u32 = 0x2000b200;
static IRQ_BASIC_PENDING: u32 = IRQ_BASE + 0x00;
static ENABLE_BASIC_IRQ: u32 = IRQ_BASE + 0x18;
static DISABLE_IRQ_1: u32 = IRQ_BASE + 0x1C;
static DISABLE_IRQ_2: u32 = IRQ_BASE + 0x20;

static TIMER_BASE: u32 = 0x2000B400;
static TIMER_LOAD: u32 = TIMER_BASE + 0x00;
static TIMER_CONTROL: u32 = TIMER_BASE + 0x08;
static TIMER_IRQ_CLEAR: u32 = TIMER_BASE + 0x0C;

#[unsafe(no_mangle)]
pub extern "C" fn interrupt_vector(pc: u32) {
    dsb();

    let pending = get32(IRQ_BASIC_PENDING);

    //if timer interrupt is not pending, return
    if (pending & 0x1) != 0x1 {
        return;
    }

    put32(TIMER_IRQ_CLEAR, 1);

    if pc < pthread_code as *const () as usize as u32
        || pc > (pthread_code as *const () as usize as u32) + 0x200
    {
        return;
    }

    dsb();

    unsafe {
        if is_empty() {
            return;
        }
        let old_idx: usize = CURRENT_THREAD;
        let thread_idx: usize = pop();
        enqueue(CURRENT_THREAD);
        CURRENT_THREAD = thread_idx;
        println!(
            "switching from tid={} to tid={}",
            THREADS[old_idx].tid, THREADS[CURRENT_THREAD].tid
        );
        println!("target addr: {:x}", THREADS[CURRENT_THREAD].regs[15]);
        println!("save old thread addr: {}", pc);
        THREADS[old_idx].regs[15] = pc;
        switch_no_lr_sp(
            &THREADS[old_idx].regs as *const u32 as usize as u32,
            &THREADS[CURRENT_THREAD].regs as *const u32 as usize as u32,
        );
    }
}
