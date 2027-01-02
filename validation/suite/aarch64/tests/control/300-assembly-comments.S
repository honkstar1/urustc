# A comment of its own line. 2b 3f: "words" in it mean nothing
   # one after blanks; brk #1
# 12 "other.S"
#12
.text
.globl sum
.type sum, %function
sum: # one behind a label
mov x2, #5 // a number has its # here
add x0, x0, x1; # one behind a semicolon; brk #3
add x0, x0, x2 /* # in
# this one */
.macro twice reg, amount
# inside a macro; brk #4
.rept 2
  # and in a repetition
add \reg, \reg, #\amount
.endr
.endm
twice x0, 10
ret
.size sum, .-sum
