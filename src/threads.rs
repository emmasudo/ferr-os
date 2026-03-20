use crate::println;
use crate::watchdog::restart;
const MAX_STACK: usize = 2000;
const R4_OFFSET: usize = 0;
const R5_OFFSET: usize = 1;
const LR_OFFSET: usize = 8;

//WATCH OUT! THIS ONLY WORKS BECAUSE SP + TID IS 8 BYTES TOGETHER
#[repr(align(8))]
#[derive(Copy, Clone)]
struct Thread {
    sp: u32,
    tid: u32,
    stack: [u32; MAX_STACK],
}

static mut HEAD: usize = 0;
static mut TAIL: usize = 0;
static mut HOLDING: usize = 0;

const MAX: usize = 100;
static mut USED: usize = 0;

static mut THREADS: [Thread; MAX] = [Thread {
    sp: 0,
    tid: 0,
    stack: [0; MAX_STACK],
}; MAX];

static mut RUNQ: [usize; MAX] = [0; MAX];
static mut FREEQ: [usize; MAX] = [0; MAX];

static mut TID: u32 = 1;
static mut SCHEDULER_THREAD: isize = -1;
static mut CURRENT_THREAD: usize = 0;

fn thread_init() {
    unsafe {
        for i in 0..MAX {
            FREEQ[i] = i;
        }
    }
}

//passes back thread idx which relates to a thread that has what you should assume are garbage values
fn thread_alloc() -> usize {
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

fn thread_free(thread_idx: usize) {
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

fn thread_start() {
    unsafe {
        println!("starting threads");
        if is_empty() {
            println!("done with all threads");
            return;
        }
        if SCHEDULER_THREAD == -1 {
            SCHEDULER_THREAD = thread_alloc() as isize;
        }

        CURRENT_THREAD = pop();

        cswitch(
            &THREADS[SCHEDULER_THREAD as usize].sp as *const u32 as usize as u32,
            THREADS[CURRENT_THREAD].sp,
        );

        println!("done with all threads");
    }
}

fn thread_fork(func_addr: u32, arg_addr: u32) -> usize {
    unsafe {
        let thread_idx = thread_alloc();
        let trampoline_addr: u32 = trampoline as *const () as usize as u32;
        let stack_ptr: usize = MAX_STACK - 9;
        THREADS[thread_idx].stack[stack_ptr + LR_OFFSET] = trampoline_addr;
        THREADS[thread_idx].stack[stack_ptr + R4_OFFSET] = func_addr;
        THREADS[thread_idx].stack[stack_ptr + R5_OFFSET] = arg_addr;
        THREADS[thread_idx].sp =
            &THREADS[thread_idx].stack[stack_ptr] as *const u32 as usize as u32;
        println!(
            "fork: tid={}, code={:x}, arg={:x}, sp={:x}",
            THREADS[thread_idx].tid, func_addr, arg_addr, THREADS[thread_idx].sp
        );
        enqueue(thread_idx);
        thread_idx
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn thread_exit() {
    unsafe {
        let old_idx: usize = CURRENT_THREAD;
        thread_free(CURRENT_THREAD);
        if is_empty() {
            println!("done running threads, back to scheduler");
            CURRENT_THREAD = SCHEDULER_THREAD as usize;
            cswitch(
                &THREADS[old_idx].sp as *const u32 as usize as u32,
                THREADS[CURRENT_THREAD].sp,
            );
        } else {
            let thread_idx = pop();
            CURRENT_THREAD = thread_idx;
            cswitch(
                &THREADS[old_idx].sp as *const u32 as usize as u32,
                THREADS[CURRENT_THREAD].sp,
            );
        }
        println!("SHOULD NOT HAVE REACHED IN THREAD EXIT");
    }
}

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
}

fn easy_thread_code(arg_addr: u32) {
    unsafe {
        let x: u32 = *(arg_addr as *const u32);
        println!(
            "in thread tid = {} with x = {:x}",
            THREADS[CURRENT_THREAD].tid, x
        );
        println!("success got to the first thread rebooting");
        restart();
    }
}

static mut thread_count: u32 = 0;
static mut thread_sum: u32 = 0;

fn thread_code(arg_addr: u32) {
    unsafe {
        let x: u32 = *(arg_addr as *const u32);
        println!(
            "in thread tid = {} with x = {:x}",
            THREADS[CURRENT_THREAD].tid, x
        );
        thread_yield();
        thread_count += 1;
        thread_yield();
        thread_sum += x;
        thread_yield();
        thread_exit();
    }
}

static mut args: [u32; 30] = [0; 30];

pub fn thread_test() {
    unsafe {
        thread_init();
        //let x: u32 = 0xdeadbeef;
        let mut sum: u32 = 0;
        for i in 0..30 {
            args[i as usize] = i;
            thread_fork(
                thread_code as *const () as usize as u32,
                &args[i as usize] as *const u32 as usize as u32,
            );
            sum += i;
        }
        thread_start();
        let tc: u32 = thread_count;
        let ts: u32 = thread_sum;
        println!(
            "thread count = {}, thread sum = {}, real sum = {}",
            tc, ts, sum
        );
        //let thread_idx: usize = thread_alloc();
        //println!("thread stack addr: {:x}", &THREADS[thread_idx].stack as *const u32 as usize as u32);
    }
}

unsafe extern "C" {
    fn get_sp() -> u32;
    fn cswitch(old_sp: u32, new_sp: u32);
    fn trampoline();
}
