declare function @asm_x87_environment(%environment : ptr, %value : ptr, %result : ptr) -> void
assembly @asm_x87_environment_body intel readwrite 1 0 0 0 {
 text "fnstenv [rdi]\nmov eax, dword ptr [rdi]\nor word ptr [rdi], 0xc00\nfldenv [rdi]\nfld qword ptr [rsi]\nfrndint\nfstp qword ptr [rdx]\nmov dword ptr [rdi], eax\nfldenv [rdi]\nret"
}
assembly_function @asm_x87_environment {
 block ^entry:
  asm @asm_x87_environment_body()
  unreachable
}
declare function @asm_x87_functions(%value : ptr, %result : ptr) -> void
assembly @asm_x87_functions_body intel readwrite 1 0 0 0 {
 text "fld qword ptr [rdi]\nfsqrt\nfst dword ptr [rsi]\nfldz\nfcomip st, st(1)\nfstp st(0)\nfld1\nfld1\nfpatan\nfldpi\nfdivrp st(1), st\nfstp qword ptr [rsi + 8]\nret"
}
assembly_function @asm_x87_functions {
 block ^entry:
  asm @asm_x87_functions_body()
  unreachable
}
declare function @asm_x87_select(%left : ptr, %right : ptr, %result : ptr) -> void
assembly @asm_x87_select_body att readwrite 1 0 0 0 {
 text "fldl (%rdi)\nfldl (%rsi)\nfucomi %st(1), %st\nfcmovb %st(1), %st\nfstpl (%rdx)\nfcomps (%rdi)\nfnstsw %ax\nret"
}
assembly_function @asm_x87_select {
 block ^entry:
  asm @asm_x87_select_body()
  unreachable
}
declare function @asm_x87_integers(%values : ptr, %result : ptr) -> void
assembly @asm_x87_integers_body intel readwrite 1 0 0 0 {
 text "fild word ptr [rdi]\nfiadd dword ptr [rdi + 4]\nfimul word ptr [rdi]\nfist dword ptr [rsi]\nfld st(0)\nfbstp tbyte ptr [rsi + 16]\nfistp qword ptr [rsi + 8]\nfbld tbyte ptr [rsi + 16]\nfistp word ptr [rsi + 4]\nret"
}
assembly_function @asm_x87_integers {
 block ^entry:
  asm @asm_x87_integers_body()
  unreachable
}
declare function @asm_x87_reversed(%values : ptr, %result : ptr) -> void
assembly @asm_x87_reversed_body intel readwrite 1 0 0 0 {
 text "fld qword ptr [rdi]\nfdivr qword ptr [rdi + 8]\nfld qword ptr [rdi]\nfsubr st, st(1)\nfstp qword ptr [rsi]\nfld qword ptr [rdi]\nfsub st(1), st\nfsubp\nfstp qword ptr [rsi + 8]\nret"
}
assembly_function @asm_x87_reversed {
 block ^entry:
  asm @asm_x87_reversed_body()
  unreachable
}
declare function @asm_x87_reversed_att(%values : ptr, %result : ptr) -> void
assembly @asm_x87_reversed_att_body att readwrite 1 0 0 0 {
 text "fldl (%rdi)\nfdivrl 8(%rdi)\nfldl (%rdi)\nfsubr %st(1), %st\nfstpl (%rsi)\nfldl (%rdi)\nfsubr %st, %st(1)\nfsubrp\nfstpl 8(%rsi)\nret"
}
assembly_function @asm_x87_reversed_att {
 block ^entry:
  asm @asm_x87_reversed_att_body()
  unreachable
}
declare function @asm_x87_waits() -> ptr
assembly @asm_x87_waits_body intel read 1 0 0 0 {
 text "lea rax, [rip + 1f]\nret\n1: fstcw word ptr [eax]\nfstenv fs:[r8]\nfclex"
}
assembly_function @asm_x87_waits {
 block ^entry:
  asm @asm_x87_waits_body()
  unreachable
}
