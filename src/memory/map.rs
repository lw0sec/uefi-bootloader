
use core::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EfiMemoryType {
    EfiReservedMemoryType,
    EfiLoaderCode,
    EfiLoaderData,
    EfiBootServicesCode,
    EfiBootServicesData,
    EfiRuntimeServicesCode,
    EfiRuntimeServicesData,
    EfiConventionalMemory,
    EfiUnusableMemory,
    EfiACPIReclaimMemory,
    EfiACPIMemoryNVS,
    EfiMemoryMappedIO,
    EfiMemoryMappedIOPortSpace,
    EfiPalCode,
    EfiPersistentMemory,
    EfiMaxMemoryType
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EfiPhysicalAddress(*const u8);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EfiVirtualAddress(*const u8);

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct EfiMemoryDescriptor {
    memory_type: EfiMemoryType,
    physical_start: EfiPhysicalAddress,
    virtual_start: EfiVirtualAddress,
    number_pages: u64,
    attribute: u64
}

impl EfiMemoryDescriptor {

    pub fn memory_type(&self) -> EfiMemoryType {
        self.memory_type
    }

    pub fn physical_start(&self) -> EfiPhysicalAddress {
        self.physical_start
    }

    pub fn virtual_start(&self) -> EfiVirtualAddress {
        self.virtual_start
    }

    pub fn number_pages(&self) -> u64 {
        self.number_pages
    }
    
}
