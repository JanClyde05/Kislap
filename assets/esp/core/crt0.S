// Where a sketch begins, and where it goes when an interrupt comes.
//
// The memory is as the loader left it: what a sketch has set is in place and everything
// else is zero, so there is nothing to copy or to clear.

    .section .text.kislap_start, "ax"
    .globl _start
    .type _start, @function
_start:
    .option push
    .option norelax
    la gp, __global_pointer$
    .option pop
    la sp, __stack_top
    la t0, kislap_trap
    csrw mtvec, t0
    // The floating point is switched on.
    li t0, 0x6000
    csrs mstatus, t0
    call __libc_init_array
    // Interrupts may come.
    li t0, 8
    csrs mstatus, t0
    call main
    li a7, 1
    ecall
1:  j 1b
    .size _start, . - _start

// An interrupt: everything a routine may change is put on the stack, the routines that
// wait are run, and it is all put back.
    .align 2
    .globl kislap_trap
    .type kislap_trap, @function
kislap_trap:
    addi sp, sp, -160
    sw ra, 0(sp)
    sw t0, 4(sp)
    sw t1, 8(sp)
    sw t2, 12(sp)
    sw a0, 16(sp)
    sw a1, 20(sp)
    sw a2, 24(sp)
    sw a3, 28(sp)
    sw a4, 32(sp)
    sw a5, 36(sp)
    sw a6, 40(sp)
    sw a7, 44(sp)
    sw t3, 48(sp)
    sw t4, 52(sp)
    sw t5, 56(sp)
    sw t6, 60(sp)
    fsw ft0, 64(sp)
    fsw ft1, 68(sp)
    fsw ft2, 72(sp)
    fsw ft3, 76(sp)
    fsw ft4, 80(sp)
    fsw ft5, 84(sp)
    fsw ft6, 88(sp)
    fsw ft7, 92(sp)
    fsw fa0, 96(sp)
    fsw fa1, 100(sp)
    fsw fa2, 104(sp)
    fsw fa3, 108(sp)
    fsw fa4, 112(sp)
    fsw fa5, 116(sp)
    fsw fa6, 120(sp)
    fsw fa7, 124(sp)
    fsw ft8, 128(sp)
    fsw ft9, 132(sp)
    fsw ft10, 136(sp)
    fsw ft11, 140(sp)
    csrr t0, mepc
    sw t0, 144(sp)
    call kislap_serve
    lw t0, 144(sp)
    csrw mepc, t0
    lw ra, 0(sp)
    lw t0, 4(sp)
    lw t1, 8(sp)
    lw t2, 12(sp)
    lw a0, 16(sp)
    lw a1, 20(sp)
    lw a2, 24(sp)
    lw a3, 28(sp)
    lw a4, 32(sp)
    lw a5, 36(sp)
    lw a6, 40(sp)
    lw a7, 44(sp)
    lw t3, 48(sp)
    lw t4, 52(sp)
    lw t5, 56(sp)
    lw t6, 60(sp)
    flw ft0, 64(sp)
    flw ft1, 68(sp)
    flw ft2, 72(sp)
    flw ft3, 76(sp)
    flw ft4, 80(sp)
    flw ft5, 84(sp)
    flw ft6, 88(sp)
    flw ft7, 92(sp)
    flw fa0, 96(sp)
    flw fa1, 100(sp)
    flw fa2, 104(sp)
    flw fa3, 108(sp)
    flw fa4, 112(sp)
    flw fa5, 116(sp)
    flw fa6, 120(sp)
    flw fa7, 124(sp)
    flw ft8, 128(sp)
    flw ft9, 132(sp)
    flw ft10, 136(sp)
    flw ft11, 140(sp)
    addi sp, sp, 160
    mret
    .size kislap_trap, . - kislap_trap

// Where a thread of the sketch begins: a0 is its function, a1 what it is given. One that
// comes back from its function is over.
    .align 2
    .globl kislap_task_start
    .type kislap_task_start, @function
kislap_task_start:
    mv t0, a0
    mv a0, a1
    jalr t0
    li a0, 0
    li a7, 76
    ecall
1:  j 1b
    .size kislap_task_start, . - kislap_task_start
