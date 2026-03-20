arm-none-eabi-gcc -c -Os -mlong-calls -ffreestanding -nostdlib -nostartfiles -mcpu=arm1176jzf-s -marm -mfpu=vfp -mfloat-abi=hard ffmpeg.c -o ffmpeg.o


# Ferr-OS: A Rust Kernel for WebAssembly Programs

Ferr-OS is a Raspberry Pi kernel written in Rust that can run WebAssembly binaries.
First, the Wasm binary is decompiled to C using the WebAssembly Binary Toolkit’s wasm2c.
This C file makes system calls using the WASI API which then get translated to Ferr-OS system calls using a WASI translation layer.
As an example, this repo shows Ferr-OS running ffmpeg.
Other than the ffmpeg C file, Ferr-OS needs a WASI translation file (wasi.c), a wasm-rt file (wasm-impl.c), and a libc implementation (libc.c).
This all gets compiled to armv6 using gcc.
In the simplest example, Ferr-OS executes the following ffmpeg command:

`ffmpeg -i music.wav -ar 8000 -f wav pipe:1`

This command reads in music.wav, compresses it with 8000 samples per second, and outputs the resulting wav file to stdout.
Thus, there is no file system - ffmpeg accesses the music file by reading from a known address in memory and outputs the modified file to stdout.

I could easily extend this simple example to call a limited set of Ferr-OS system calls (with a real filesystem once I actually implement an sd card driver in Rust) and run provided programs in userspace.

Also worth mentioning wBPF, the CS244C final project that Max Cura, Haibib Kerim, Ari Reid, and I worked on this quarter.
wBPF is a tool that makes programs written in arbitrary languages “safe” by converting to Wasm as an intermediary and passing through a static verifier and a dynamic instrumentation step.
In this project, we show that even after making the changes from the original language -> Wasm -> original language, the final program runs at near native speeds. 
