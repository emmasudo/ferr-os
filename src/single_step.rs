use crate::arch::*;
use crate::breakpoint::*;
use crate::println;
use crate::put_get::*;
use crate::queue::*;
use crate::vector_base::*;
use crate::watchdog;
use crate::watchdog::*;

#[unsafe(no_mangle)]
pub extern "C" fn print_reg(reg: u32) {
    println!("printing reg: {}", reg);
}

#[unsafe(no_mangle)]
pub extern "C" fn print_hello() {
    println!("i made it");
}

struct Checker {
    inst_count: u32,
    switch_on_inst_n: u32,
    switch_addr: u32,
    a: fn(),
    b: fn() -> u32,
    init: fn(),
    check: fn() -> u32,
    switched_p: u32,
    nswitches: u32,
    skips: u32,
    ntrials: u32,
    nerrors: u32,
}

static mut EXPECTED_A: u32 = 0;
static mut EXPECTED_B: u32 = 0;

fn a_func() {
    enqueue(12);
    unsafe {
        EXPECTED_A += 12 as u32;
    }
}

fn b_func() -> u32 {
    if n_elem() < 1 {
        return 0;
    }
    let res = pop();
    if res != 12 {
        panic!("popped the wrong thing");
    }
    unsafe {
        EXPECTED_B += res as u32;
    }
    assert!(is_empty());
    1
}

fn init_func() {
    unsafe {
        EXPECTED_A = 0;
        EXPECTED_B = 0;
    }
}

fn check_func() -> u32 {
    unsafe {
        assert!(EXPECTED_A == EXPECTED_B);
        (EXPECTED_A == EXPECTED_B) as u32
    }
}

static mut CHECKER: Checker = Checker {
    inst_count: 0,
    switch_on_inst_n: 0,
    switch_addr: 0,
    a: a_func,
    b: b_func,
    init: init_func,
    check: check_func,
    switched_p: 0,
    nswitches: 0,
    skips: 0,
    ntrials: 0,
    nerrors: 0,
};

#[unsafe(no_mangle)]
pub extern "C" fn prefetch_abort_vector(lr: u32, spsr: u32) {
    unsafe {
        //let regs = &*regs;

        let hit_pc: u32 = lr - 4;
        //let hit_instr: u32 = *(hit_pc as *const u32);

        /*if hit_instr == 0xE12FFF1E {
            println!("bx lr caused this interrupt");
            stop_mismatch();
            return;
        }*/

        if hit_pc == terminated as fn() as usize as u32 {
            stop_mismatch();
            return;
        }

        /*if (spsr & 0b11111) != 0b10000 {
            panic!("should have been in user mode");
        }*/

        if was_breakpoint_fault() != 1 {
            panic!("not a breakpoint");
        }

        CHECKER.inst_count += 1;

        if CHECKER.switch_on_inst_n == CHECKER.inst_count {
            CHECKER.switch_addr = hit_pc;
            let mut ok = (CHECKER.b)();
            //println!("ok: {}", ok);
            //ok = 0;
            if ok == 1 {
                CHECKER.switched_p = 1;
                CHECKER.nswitches += 1;
                stop_mismatch();
                return;
            } else {
                CHECKER.skips += 1;
                CHECKER.switch_on_inst_n += 1;
            }
        }

        /*println!(
            "breakpoint reached at addr: {:x}, breakpoint was at: {:x}",
            hit_pc,
            read_bvr0()
        );*/

        set_mismatch(hit_pc);

        //set_mismatch(hit_pc);
        //staff_brkpt_mismatch_set(regs.lr - 4);
    }
}

unsafe extern "C" {
    //unsafe fn disable_interrupts();
    //fn run_user_code_asm(start: u32, new: u32);
    unsafe fn switch_asm(old: u32, new: u32);
    static interrupt_vec: [u32; 0];
}

fn test_func() {
    /*unsafe {
        let lr: u32;
        core::arch::asm!("mov {0}, lr", out(reg) lr);
        println!("lr is {:x}", lr);
    }*/
    let mut x = 1;
    x += 2;
    let _ = x;
}

fn terminated() {
    //println!("terminated");
    let current_regs: Registers = Registers::zero_initialize();

    let mut start_regs = START_REGS.duplicate();

    //println!("start_regs cpsr: {}", start_regs.get_cpsr());

    start_regs.set_pc(start_regs.get_lr());

    unsafe {
        switch_asm(
            &current_regs as *const Registers as usize as u32,
            &start_regs as *const Registers as usize as u32,
        );
    }
}

#[repr(C)]
pub struct Registers {
    r: [u32; 13],
    sp: u32,
    lr: u32,
    pc: u32,
    cpsr: u32,
}

impl Registers {
    pub const fn zero_initialize() -> Self {
        Self {
            r: [0; 13],
            sp: 0,
            lr: 0,
            pc: 0,
            cpsr: 0,
        }
    }

    pub fn duplicate(&self) -> Self {
        Self {
            r: self.r,
            sp: self.sp,
            lr: self.lr,
            pc: self.pc,
            cpsr: self.cpsr,
        }
    }

    pub fn set_r(&mut self, n: usize, val: u32) {
        self.r[n] = val;
    }

    pub fn get_r(&self, n: usize) -> u32 {
        self.r[n]
    }

    pub fn set_sp(&mut self, val: u32) {
        self.sp = val;
    }

    pub fn get_sp(&self) -> u32 {
        self.sp
    }

    pub fn set_lr(&mut self, val: u32) {
        self.lr = val;
    }

    pub fn get_lr(&self) -> u32 {
        self.lr
    }

    pub fn set_pc(&mut self, val: u32) {
        self.pc = val;
    }

    pub fn get_pc(&self) -> u32 {
        self.pc
    }

    pub fn set_cpsr(&mut self, val: u32) {
        self.cpsr = val;
    }

    pub fn get_cpsr(&self) -> u32 {
        self.cpsr
    }
}

static START_REGS: Registers = Registers::zero_initialize();

fn run_user_code(func: u32) {
    let cpsr_current: u32;
    unsafe {
        core::arch::asm!("mrs {0}, cpsr", out(reg) cpsr_current);
    }
    //println!("cpsr at run user code {}", cpsr_current);
    assert!((cpsr_current & 0b1111) == 0b0011);
    let cpsr_new = cpsr_current & !0b1111;
    /*unsafe {
        core::arch::asm!("msr cpsr, {0}", in(reg) (cpsr_current & !0b1111));
    }*/

    const N: usize = 1024 * 64;
    let stack: [u64; N] = [0; N];

    let mut regs: Registers = Registers::zero_initialize();
    regs.set_sp(&stack[N - 1] as *const u64 as usize as u32);
    regs.set_lr(terminated as fn() as *const () as usize as u32);
    regs.set_pc(func);
    regs.set_cpsr(cpsr_new);

    assert!((&stack[N - 1] as *const u64 as usize as u32).is_multiple_of(8));

    breakpoint_init();
    start_mismatch();
    unsafe {
        switch_asm(
            &START_REGS as *const Registers as usize as u32,
            &regs as *const Registers as usize as u32,
        );
    }
    //stop_mismatch();
}

pub fn run_code() {
    /*unsafe {
        disable_interrupts();
    }*/
    println!("before vector base");
    unsafe {
        vector_base_set(interrupt_vec.as_ptr() as u32);
    }

    println!("after vector base");

    let res = check();
    unsafe {
        if res != 1 {
            assert!(CHECKER.nerrors > 0);
            panic!("should not have failed");
        } else {
            assert!(CHECKER.nerrors == 0);
            println!("worked");
        }
    }
    //run_user_code(func_ptr as *const () as usize as u32);
    //println!("end");
}

fn check() -> u32 {
    unsafe {
        CHECKER.skips = 0;
        let mut i = 1;
        loop {
            println!("i: {}", i);
            (CHECKER.init)();
            CHECKER.inst_count = 0;
            CHECKER.switched_p = 0;
            CHECKER.switch_on_inst_n = i;
            run_user_code(CHECKER.a as *const () as usize as u32);
            let cpsr_current: u32;
            core::arch::asm!("mrs {0}, cpsr", out(reg) cpsr_current);
            //println!("cpsr current: {}", cpsr_current);
            CHECKER.ntrials += 1;
            if CHECKER.switched_p != 1 {
                (CHECKER.b)();
            }
            if (CHECKER.check)() != 1 {
                println!("ERROR");
                CHECKER.nerrors += 1;
            }
            if CHECKER.switched_p != 1 {
                break;
            }
            i += 1;
        }
        (CHECKER.nerrors == 0) as u32
    }
}
