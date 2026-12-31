.text
.globl _start
_start:
    andl $-16, %esp
    subl $4, %esp
    pushl $9
    pushl $b
    pushl $a
    call dot
    movl %eax, %ebx
    movl $1, %eax
    int $0x80
.section .rodata
a:  .byte -8,2,3,4,5,6,7,8,-9
b:  .byte -1,2,1,0,1,0,1,2,1
