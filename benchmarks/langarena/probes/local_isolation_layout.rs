#![forbid(unsafe_code)]

pub fn opcode_size() -> usize {
    std::mem::size_of::<kujo::bytecode::OpCode>()
}
pub fn value_size() -> usize {
    std::mem::size_of::<kujo::interpreter::Value>()
}
pub fn chunk_size() -> usize {
    std::mem::size_of::<kujo::bytecode::BytecodeChunk>()
}
