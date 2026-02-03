
use core::ffi::c_void;


use crate::tables::header::EfiTableHeader;

use crate::memory::map::EfiMemoryDescriptor;
use crate::memory::map::EfiMemoryType;

use crate::print;

pub const EfiBootServicesSignature: u64 = 0x56524553544f4f42;

pub struct EfiFnPtr(extern "efiapi" fn());

pub struct EfiAllocatePages(extern "efiapi" fn(t: EfiAllocateType, mem_type: EfiMemoryType, pages: u64, addr: *const u8));

pub enum EfiAllocateType {
    AllocateAnyPages,
    AllocateMaxAddress,
    AllocateAddress,
    MaxAllocateType
}

type EfiGetMemoryMap = extern "efiapi" fn(map_size: *const u64, memory_map: *mut EfiMemoryDescriptor, mapkey: *const u64, descriptor_size: *const u64, descriptor_version: *const u64);

#[repr(C)]
pub struct EfiBootServices {
    header: EfiTableHeader,

    raise_tpl: *const u8,
    restore_tpl: *const u8,

    allocate_pages: extern "efiapi" fn(t: EfiAllocateType, mem_type: EfiMemoryType, pages: u64, addr: *const u64),
    free_pages: EfiFnPtr,
    get_memory_map: EfiGetMemoryMap,
    allocate_pool: EfiFnPtr,
    free_pool: EfiFnPtr,

    create_event: EfiFnPtr,
    set_timer: EfiFnPtr,
    wait_for_event: EfiFnPtr,
    signal_event: EfiFnPtr,
    close_event: EfiFnPtr,
    check_event: EfiFnPtr,

    install_protocol_interface: EfiFnPtr,
    reinstall_protocol_interface: EfiFnPtr,
    uninstall_protocol_interface: EfiFnPtr,
    handle_protocol: EfiFnPtr,
    reserver: *const c_void,
    register_protocol_notify: EfiFnPtr,
    locate_handle: EfiFnPtr,
    locate_device_path: EfiFnPtr,
    install_configuration_table: EfiFnPtr,

    load_image: EfiFnPtr,
    start_image: EfiFnPtr,
    exit: EfiFnPtr,
    unload_image: EfiFnPtr,
    exit_boot_services: EfiFnPtr,
}

impl EfiBootServices {

    pub fn check_signature(&self) -> bool {
        self.header.signature() == EfiBootServicesSignature
    }

    pub fn allocate_pages(&self, size: u64) -> u64 {
        let mut addr: u64 = 0;
        (self.allocate_pages)(EfiAllocateType::AllocateAnyPages, EfiMemoryType::EfiLoaderData, size, &addr);
        addr
    }

    pub fn get_memory_map(&self) {

        let mut buf_size: u64 = 4096;
        let mut buf = [0u8; 4096 + 1];

        let mut map_key: u64 = 0;
        let mut descriptor_size: u64 = 0;
        let mut descriptor_version: u64 = 0;

        // call efi function
        (self.get_memory_map)(&buf_size, buf.as_mut_ptr() as *mut EfiMemoryDescriptor, &map_key, &descriptor_size, &descriptor_version);

        // Display EfiConventionalMemory type
        //
        // EfiConventionalMemory is free (unallocated) memory
        print!("[i] EfiConventionalMemory : free (unallocated) memory\n");
        let mut i: usize = 0;
        while i < buf_size as usize {

            // cast from slice ref to EfiMemoryDescriptor ptr
            let ptr = &buf[i] as *const u8 as *const EfiMemoryDescriptor;
            
            unsafe {
                if (*ptr).memory_type() == EfiMemoryType::EfiConventionalMemory {
                    print!(" |--- {:?}\t{:?}\t{:?} nb_pages: {}\n",
                        (*ptr).memory_type(),
                        (*ptr).physical_start(),
                        (*ptr).virtual_start(),
                        (*ptr).number_pages());
                }
            }
            i += descriptor_size as usize;
        }
        print!("\n");

        // Display EfiLoaderCode and EfiLoaderData type
        //
        // Data and code portions of loaded UEFI application
        print!("[i] EfiLoaderCode and EfiLoaderData : portions of loaded UEFI application\n");
        let mut i: usize = 0;
        while i < buf_size as usize {

            // cast from slice ref to EfiMemoryDescriptor ptr
            let ptr = &buf[i] as *const u8 as *const EfiMemoryDescriptor;

            unsafe {
                if (*ptr).memory_type() == EfiMemoryType::EfiLoaderCode
                    || (*ptr).memory_type() == EfiMemoryType::EfiLoaderData {
                    print!(" |--- {:?}\t\t{:?}\t{:?} nb_pages: {}\n",
                        (*ptr).memory_type(),
                        (*ptr).physical_start(),
                        (*ptr).virtual_start(),
                        (*ptr).number_pages());
                }
            }
            i += descriptor_size as usize;
        }
        print!("\n");

        // Display EfiBootServicesCode and EfiBootServicesData type
        //
        // Data and code portions of loaded UEFI Boot Services driver
        print!("[i] EfiBootServicesCode and EfiBootServicesData : portions of loaded UEFI Boot Services driver\n");
        let mut i: usize = 0;
        while i < buf_size as usize {

            // cast from slice ref to EfiMemoryDescriptor ptr
            let ptr = &buf[i] as *const u8 as *const EfiMemoryDescriptor;

            unsafe {
                if (*ptr).memory_type() == EfiMemoryType::EfiBootServicesCode
                    || (*ptr).memory_type() == EfiMemoryType::EfiBootServicesData {
                    print!(" |--- {:?}\t\t{:?}\t{:?} nb_pages: {}\n",
                        (*ptr).memory_type(),
                        (*ptr).physical_start(),
                        (*ptr).virtual_start(),
                        (*ptr).number_pages());
                }
            }
            i += descriptor_size as usize;
        }

    }
}
