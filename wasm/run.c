#include "ffmpeg.h"
#include "matmul.h"
#include "libc.h"

void start_ffmpeg() {
    const char msg[] = "Reached start ffmpeg\n";
    print((const uint8_t*)msg, 21);
    wasm_rt_init();
    w2c_ffmpeg module = {0};
    w2c_wasi__snapshot__preview1 wasi_snapshot = {0};
    wasi_snapshot.owner = &module;

    wasm2c_ffmpeg_instantiate(&module, &wasi_snapshot);
    
    w2c_ffmpeg_0x5Fstart(&module);
}


void start_matmul() {
    const char msg[] = "Reached matmul\n";
    print((const uint8_t*)msg, 0);
    wasm_rt_init();
    w2c_0x24matmul0x2Ewasm module;

    wasm_rt_set_fuel(1000000);
    wasm2c_0x24matmul0x2Ewasm_instantiate(&module);
    w2c_0x24matmul0x2Ewasm_populate(&module);
    uint32_t res = w2c_0x24matmul0x2Ewasm_matmul(&module);
    const char msg1[] = "Ran matmul\n";
    print((const uint8_t*)msg1, 21);
    print_int(res);
}
