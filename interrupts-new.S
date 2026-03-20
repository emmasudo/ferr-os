#define INT_STACK_ADDR 0x9000000 

.globl switch_no_lr_sp
switch_no_lr_sp:
  stmia r0, {r0-r12} @save r0-r15
  swi #0
  str r13, [r0, #52]
  str r14, [r0, #56]
  @mrs r2, cpsr @put cpsr in r2
  @str r2, [r0, #64] @store cpsr in the static variable
  ldr r2, [r1, #64] @put new cpsr in r2
  @swi #0
  msr cpsr, r2 @set new cpsr (now in user mode)
  @add r1, r1, #8
  ldmia r1, {r0-r15} @restore r0-r14 (which does not include pc)
  @ldr r15, [r1, #52]


.globl switch_asm
switch_asm:
  stmia r0, {r0-r14} @save r0-r15
  @mrs r2, cpsr @put cpsr in r2
  @str r2, [r0, #64] @store cpsr in the static variable
  ldr r2, [r1, #64] @put new cpsr in r2
  @swi #0
  msr cpsr, r2 @set new cpsr (now in user mode)
  @add r1, r1, #8
  ldmia r1, {r0-r15} @restore r0-r14 (which does not include pc)
  @ldr r15, [r1, #52]

.globl enable_interrupts  
enable_interrupts:
    mrs r0,cpsr         @ move cpsr to r0
    bic r0,r0,#(1<<7)	@ clear 7th bit.
    msr cpsr_c,r0		@ move r0 back to PSR
    bx lr		        @ return.

@ disable them
.globl disable_interrupts
disable_interrupts:
    mrs r0,cpsr		       
    orr r0,r0,#(1<<7)	@ set 7th bit
    msr cpsr_c,r0
    bx lr

.align 5
.globl interrupt_vec
interrupt_vec:
  ldr pc, =unhandled_reset
  ldr pc, =unhandled_undefined_instruction
  ldr pc, =swi_asm
  ldr pc, =prefetch_abort_asm
  ldr pc, =data_abort_asm
  ldr pc, =interrupt_asm

@ only <interrupt_vector> should run since we only enable general interrupts
interrupt_asm:
  mov sp, #INT_STACK_ADDR   
  sub   lr, lr, #4
  push  {r0-r12,lr}         @ XXX: pushing too many registers: only need caller
  mov   r0, lr              @ Pass old pc
  bl    interrupt_vector    @ C function
  pop   {r0-r12,lr}         @ pop integer registers
  movs    pc, lr        @ moves the link register into the pc and implicitly
                        @ loads the PC with the result, then copies the
                        @ SPSR to the CPSR.

prefetch_abort_asm:
  mov sp, #INT_STACK_ADDR
  push {r0-r14}
  mov r0, lr
  mrs r1, spsr
  bl prefetch_abort_vector
  pop {r0-r14}
  subs pc, r14, #4

data_abort_asm: 
  mov sp, #INT_STACK_ADDR
  push {r0-r14}
  mov r0, lr
  mrs r1, spsr
  bl data_abort_vector
  pop {r0-r14}
  subs pc, r14, #8

swi_asm:
  bx lr

#define unexpected(fn, offset)      \
    mov sp, #INT_STACK_ADDR;        \
    sub   r0, lr, #(offset);        \
    bl    fn

unhandled_reset:
    unexpected(reset_vector, 4);
unhandled_undefined_instruction:
    unexpected(undefined_instruction_vector,4)

