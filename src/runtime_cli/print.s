    lea message(%rip), %rsi
    mov $1, %edi
again:
    mov %edi, %eax               # write(stdout, ...)
    syscall
    test %eax, %eax
    jle failed
    add %rax, %rsi
    sub %eax, %edx
    jne again
    xor %edi, %edi
failed:
    mov $60, %eax
    syscall
message:
