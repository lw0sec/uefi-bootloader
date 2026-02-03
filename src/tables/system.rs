
use core::{ffi::c_void};

use crate::tables::header::EfiTableHeader;
use crate::tables::boot::EfiBootServices;
use crate::tables::configuration::EfiConfigurationTable;

use crate::proto::console::text::EfiSimpleTextOutputProtocol;

pub const EfiSystemTableSignature: u64 = 0x5453595320494249;

use crate::print;

// EFI_STATUS : Status code. Type UINTN.
#[repr(C)]
pub struct EfiStatus(*const c_void);

// EFI_HANDLE : A collection of related interfaces. Type VOID *.
#[repr(C)]
pub struct EfiHandle(*const c_void);

#[repr(C)]
pub struct EfiSystemTable {
    table_header: EfiTableHeader,

    firmware_vendor: *const u16,
    
    firmware_revision: u32,
    
    console_in_handle: EfiHandle,
    
    con_in: *mut EfiSimpleTextOutputProtocol,
    
    console_out_handle: EfiHandle,
    
    con_out: *mut EfiSimpleTextOutputProtocol,
    
    standard_error_handle: EfiHandle,
    
    std_err: *mut EfiSimpleTextOutputProtocol,

    runtime_services: *const u8,

    boot_services: *mut EfiBootServices,

    nb_table_entries: u64,

    configuration_table: *const u8,
}

impl EfiSystemTable {

    pub fn check_signature(&self) -> bool {
        self.table_header.signature() == EfiSystemTableSignature
    }

    pub fn get_output_console(&self) -> &mut EfiSimpleTextOutputProtocol {
        unsafe {&mut *self.con_out}
    }

    pub fn get_stderr(&self) -> &mut EfiSimpleTextOutputProtocol {
        unsafe {&mut *self.std_err}
    }

    pub fn get_boot_services(&self) -> &mut EfiBootServices {
        unsafe {&mut *self.boot_services}
    }

    pub fn nb_table_entries(&self) -> u64 {
        self.nb_table_entries
    }

    pub fn list_configuration_entries(&self) {
        let cfg_ptr = self.configuration_table;

        let mut i: usize = 0;
        while i < self.nb_table_entries() as usize {
            let cfg_table: &EfiConfigurationTable;
            unsafe {
                cfg_table = ((cfg_ptr.add(i * core::mem::size_of::<EfiConfigurationTable>())) as *mut EfiConfigurationTable).as_ref().unwrap();
            }

            print!("{:x} {:x} {:x}\n", cfg_table.guid().a, cfg_table.guid().b, cfg_table.guid().c);

            i += 1;
        }

    }


}