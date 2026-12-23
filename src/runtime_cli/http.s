# A sign-extended imm8 push/pop pair takes three bytes instead of five.
.macro small value, reg
    push $\value
    pop \reg
.endm
# Linux x86-64 syscall ABI. ebx holds the listener, edi the client.
    small 41, %rax                 # socket(AF_INET, SOCK_STREAM, 0)
    small 2, %rdi
    small 1, %rsi
    xor %edx, %edx
    syscall
    test %eax, %eax
    js failed
    mov %eax, %ebx
    mov %eax, %edi
    push %rsi
    mov %rsp, %r10
    small 4, %r8
    small 2, %rdx                  # setsockopt(SOL_SOCKET, SO_REUSEADDR)
    small 54, %rax
    syscall
    lea addr(%rip), %rsi
    small 16, %rdx
    small 49, %rax                 # bind
    syscall
    test %eax, %eax
    js failed
    small 32, %rsi
    small 50, %rax                 # listen
    syscall
    test %eax, %eax
    jns ready
failed:
    small 1, %rdi
    small 60, %rax
    syscall

ready:
    sub $8192, %rsp
accept:
    mov %ebx, %edi
    xor %esi, %esi
    xor %edx, %edx
    small 43, %rax
    syscall
    test %eax, %eax
    js failed
    mov %eax, %edi
    xor %ebp, %ebp                # buffered header bytes
read_more:
    # poll one client for up to two seconds of inactivity
    push %rdi
    movw $1, 4(%rsp)
    mov %rsp, %rdi
    small 1, %rsi
    mov $2000, %edx
    small 7, %rax
    syscall
    pop %rdi
    test %eax, %eax
    jle close
    lea (%rsp,%rbp), %rsi
    mov $8192, %edx
    sub %ebp, %edx
    je close
    xor %eax, %eax                # read
    syscall
    test %eax, %eax
    jle close
    add %eax, %ebp
    # Scan only new bytes, including delimiters split across reads.
scan:
    inc %rsi
    lea -4(%rsi), %rcx
    cmp %rsp, %rcx
    jb next
    cmpl $0x0a0d0a0d, (%rcx)
    je dispatch
next:
    dec %eax
    jne scan
    jmp read_more
dispatch:
    mov %edi, %r9d
    mov $prefix_len, %ecx
    cmp %ecx, %ebp
    jb miss
    mov %rsp, %rdi
    lea prefix(%rip), %rsi
    repe cmpsb
    jne miss
    lea reply(%rip), %rsi
    mov $reply_len, %edx
    jmp send
miss:
    lea missing(%rip), %rsi
    mov $(addr-missing), %edx
send:
    mov %r9d, %edi
    xor %r8d, %r8d
    xor %r9d, %r9d
    mov $0x4000, %r10d            # MSG_NOSIGNAL
write_more:
    small 44, %rax                 # sendto
    syscall
    test %eax, %eax
    jle close
    add %rax, %rsi
    sub %eax, %edx
    jne write_more
close:
    small 3, %rax
    syscall
    jmp accept
missing:
    .ascii "HTTP/1.0 404 Not Found\r\n\r\n"
addr:
    .short 2                      # AF_INET, then compiler-supplied port and IP
