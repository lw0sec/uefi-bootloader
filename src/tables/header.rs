
#[repr(C)]
pub struct EfiTableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserve: u32
}

impl EfiTableHeader {
    pub fn signature(&self) -> u64 {
        self.signature
    }
}
