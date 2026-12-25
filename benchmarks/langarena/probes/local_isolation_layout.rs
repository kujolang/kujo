#![forbid(unsafe_code)]

#[inline(never)]
pub fn opcode_size() -> usize {
    std::mem::size_of::<kujo::bytecode::OpCode>()
}
#[inline(never)]
pub fn value_size() -> usize {
    std::mem::size_of::<kujo::interpreter::Value>()
}
#[inline(never)]
pub fn chunk_size() -> usize {
    std::mem::size_of::<kujo::bytecode::BytecodeChunk>()
}
