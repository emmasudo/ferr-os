use crate::arch::*;
use crate::put_get::*;

const MBOX_READ: u32 = 0x2000B880;
const MBOX_STATUS: u32 = 0x2000B898;
const MBOX_WRITE: u32 = 0x2000B8A0;
const GPU_MEM_OFFSET: u32 = 0x40000000;

pub fn mbox_write(data_addr: u32) {
    assert!(data_addr.is_multiple_of(16));

    dsb();
    while get32(MBOX_STATUS) & ((0b1 as u32) << 31) != 0 {}
    //do we need to or with GPU_MEM_OFFSET?
    put32(MBOX_WRITE, (data_addr | GPU_MEM_OFFSET) | 8);
    dsb();
}

pub fn mbox_read() -> u32 {
    dsb();
    while get32(MBOX_STATUS) & ((1 as u32) << 30) != 0 {}
    let v = get32(MBOX_READ);
    if (v & 0xf) != 8 {
        panic!("impossible, mailbox read for a channel other than 8");
    }
    v
}

pub fn mbox_send(data_addr: u32) {
    gcc_mb();
    mbox_write(data_addr);
    mbox_read();
    gcc_mb();

    unsafe { assert!(*((data_addr + 4) as *const u32) == 0x80000000) };
}

#[repr(C)]
#[repr(align(16))]
struct Message {
    size_bytes: u32,
    sender: u32,
    serial_tag: u32,
    reply_bytes: u32,
    req_code: u32,
    reply_1: u32,
    reply_2: u32,
    end_tag: u32,
}

pub fn get_serialnum() -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x00010004,
        reply_bytes: 8,
        req_code: 0,
        reply_1: 0,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 8));
    assert!(msg.reply_2 == 0);
    msg.reply_1 as u64
}

//in thousandths of celsius
pub fn get_temp() -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x00030006,
        reply_bytes: 8,
        req_code: 0,
        reply_1: 0,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 8));
    assert!(msg.reply_1 == 0);
    msg.reply_2 as u64
}

pub fn get_model() -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x10001,
        reply_bytes: 4,
        req_code: 0,
        reply_1: 0,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 4));
    assert!(msg.reply_2 == 0);
    msg.reply_1 as u64
}

pub fn get_revision() -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x10002,
        reply_bytes: 4,
        req_code: 0,
        reply_1: 0,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 4));
    assert!(msg.reply_2 == 0);
    msg.reply_1 as u64
}

pub fn get_memsize() -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x00010005,
        reply_bytes: 8,
        req_code: 0,
        reply_1: 0,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 8));
    assert!(msg.reply_1 == 0);
    msg.reply_2 as u64
}

pub fn get_max_rate(clk: u32) -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x00030004,
        reply_bytes: 8,
        req_code: 0,
        reply_1: clk,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 8));
    assert!(msg.reply_1 == clk);
    msg.reply_2 as u64
}

pub fn get_meas_rate(clk: u32) -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x00030047,
        reply_bytes: 8,
        req_code: 0,
        reply_1: clk,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 8));
    assert!(msg.reply_1 == clk);
    msg.reply_2 as u64
}

pub fn get_cur_rate(clk: u32) -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x00030002,
        reply_bytes: 8,
        req_code: 0,
        reply_1: clk,
        reply_2: 0,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 8));
    assert!(msg.reply_1 == clk);
    msg.reply_2 as u64
}

pub fn set_rate(clk: u32, rate: u32) -> u64 {
    let msg: Message = Message {
        size_bytes: 32,
        sender: 0,
        serial_tag: 0x00038002,
        reply_bytes: 8,
        req_code: 0,
        reply_1: clk,
        reply_2: rate,
        end_tag: 0,
    };
    mbox_send(&msg as *const Message as u32);
    assert!(msg.sender == 0x80000000);
    assert!(msg.req_code == ((1 << 31) | 8));
    assert!(msg.reply_1 == clk);
    assert!(msg.reply_2 == rate);
    msg.reply_2 as u64
}
