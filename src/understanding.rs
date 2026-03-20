use crate::println;

#[unsafe(no_mangle)]
pub fn stack_direction() {
    let var: u32 = 0;
    //println!("this is the address of var: {:?}", &var as *const u32);
    unsafe {
        helper(&var as *const u32);
    }
}

#[unsafe(no_mangle)]
unsafe fn helper(var: *const u32) {
    let var1: u32 = 0;
    println!("this is the address of var: {:?}", var);
    println!("this is the address of var1: {:?}", &var1 as *const u32);
}

static VAL1: u32 = 0xdeadbeef;
static VAL2: u32 = 0xFAF0FAF0;

unsafe extern "C" {
    fn push_two(addr: u32, val1: u32, val2: u32) -> u32;
}

static ARRAY: [u32; 4] = [1, 2, 3, 4];

pub fn notmain() {
    unsafe {
        let res: u32 = push_two(&ARRAY[2] as *const u32 as usize as u32, VAL1, VAL2);
        println!("res: {:x}, &array[0]: {:?}", res, &ARRAY[0] as *const u32);
    }

    println!(
        "array[0]: {:x}, array[1]: {:x}, array[2]: {:x}, array[3]: {:x},",
        ARRAY[0], ARRAY[1], ARRAY[2], ARRAY[3]
    );
}
