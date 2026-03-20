fn main() {
    //cc::Build::new().compiler("arm-none-eabi-gcc").flags(["-mcpu=arm1176jzf-s", "-mtune=arm1176jzf-s"]).file("interrupts-asm.S").compile("interrupt_asm");
    //println!("cargo:rerun-if-changed=interrupts-asm.S");
    cc::Build::new()
        .compiler("arm-none-eabi-gcc")
        .flags(["-mcpu=arm1176jzf-s", "-mtune=arm1176jzf-s"])
        .file("interrupts-new.S")
        .compile("interrupt_asm");
    println!("cargo:rerun-if-changed=interrupts-new.S");
    cc::Build::new()
        .compiler("arm-none-eabi-gcc")
        .flags(["-mcpu=arm1176jzf-s", "-mtune=arm1176jzf-s"])
        .file("threads-asm.S")
        .compile("threads_asm");
    println!("cargo:rerun-if-changed=threads-asm.S");

    //cc::Build::new().compiler("arm-none-eabi-gcc").flags(["-mcpu=arm1176jzf-s", "-mtune=arm1176jzf-s"]).file("start-asm.S").compile("start_asm");
    //println!("cargo:rerun-if-changed=start-asm.S");
    //println!("cargo:rustc-link-lib=static=staff-uart");
    println!("cargo:rustc-link-search=./wasm/");
    println!("cargo:rustc-link-lib=static=ffmpeg");
    //println!("cargo:rerun-if-changed=libstaff-uart.a");
    //if you want to use staff kmalloc, need to be in hardfloat mode (which currently requires
    //rewritting uart in rust
//    println!("cargo:rustc-link-arg=pi-sd.o");
//    println!("cargo:rerun-if-changed=pi-sd.o");
}
