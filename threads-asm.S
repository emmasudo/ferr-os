.globl get_sp
get_sp:
    mov r0, sp
    bx lr

@ void rpi_cswitch(uint32_t **old_sp_save, const uint32_t *new_sp);
@   - called to context switch from currently running thread
@     (so must save registers) to next thread (so must load
@     registers).  eg:
@        rpi_cswitch(&cur_th->saved_sp, next_th->saved_sp);
.globl cswitch
cswitch:
    push {r4-r11, lr}
    str sp, [r0]
    mov sp, r1
    pop {r4-r11, lr}
    @mov r0, r5
    @blx rpi_get_reg
    bx lr

@ [Make sure you can answer: why do we need this
@ weird little routine?]
@
@ use this to setup each thread for the first time.
@ setup the stack so that when cswitch runs it will:
@	- load address of <rpi_init_trampoline> into LR
@	- <code> into r1, 
@	- <arg> into r0
@ 
.globl trampoline
trampoline:
    mov r1, r4
    mov r0, r5
    @blx rpi_get_reg
    @mov r0, sp
    @blx rpi_print_regs
    blx r1
    bl thread_exit
    @bx lr
