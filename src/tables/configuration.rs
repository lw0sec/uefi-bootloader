
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct EfiGuid {
    pub a: u32,
    pub b: u16,
    pub c: u16,
    pub d: [u8; 8],
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct EfiConfigurationTable {
    guid: EfiGuid,
    table: *const u8,
}

impl EfiConfigurationTable {
    pub fn guid(&self) -> EfiGuid {
        self.guid
    }
}