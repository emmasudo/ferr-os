const MAX: usize = 100;

static mut HEAD: usize = 0;
static mut TAIL: usize = 0;
static mut HOLDING: usize = 0;
static mut RUNQ: [usize; MAX] = [0; MAX];

//it is impossible for the queue to be full before enqueue
pub fn enqueue(thread_idx: usize) {
    unsafe {
        assert!(HOLDING < MAX);
        RUNQ[TAIL] = thread_idx;
        TAIL = (TAIL + 1) % MAX;
        HOLDING += 1;
    }
}

pub fn is_empty() -> bool {
    unsafe { HOLDING == 0 }
}

pub fn n_elem() -> usize {
    unsafe { HOLDING }
}

pub fn pop() -> usize {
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
