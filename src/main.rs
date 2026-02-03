#![no_std]
#![no_main]
#![feature(lang_items)]

#[macro_use]
extern crate uefi;

// functions required to build std (-Z build-std)
mod core_requirements;

mod panic;

// uefi library
// use uefi;

use uefi::tables::system::EfiSystemTable;
use uefi::tables::system::EfiHandle;
use uefi::proto::console::text::EfiSimpleTextOutputProtocol;

use uefi::LOGGER;

// Entry point of the bootloader
//
// EFI_SYSTEM_TABLE is the main table
//
// https://uefi.org/sites/default/files/resources/UEFI%20Spec%202.8B%20May%202020.pdf
// "2.3.4.1 Handoff State"
//
// - Rcx – EFI_HANDLE
// - Rdx – EFI_SYSTEM_TABLE *
//
#[no_mangle]
pub extern fn efi_main(handle: EfiHandle, st: &EfiSystemTable) {

    // Get output from EFI_SYSTEM_TABLE
    //
    // See https://uefi.org/sites/default/files/resources/UEFI%20Spec%202.8B%20May%202020.pdf#G16.1016801
    //
    let output: &mut EfiSimpleTextOutputProtocol = st.get_output_console();
    let stderr: &mut EfiSimpleTextOutputProtocol = st.get_output_console();

    // Reset screen
    output.reset(false);

    // Display AsylumLab header
    output.write_str("====\n");
    output.write_str(" UEFI Bootloader by AsylumLab\n");
    output.write_str(" \n");
    output.write_str(" - https://github.com/asylumlab/\n");
    output.write_str("====\n");
    output.write_str("\n");

    // init
    uefi::init(st);

    // Get BOOT_SERVICES_TABLE
    print!("[i] Get BOOT_SERVICES_TABLE from SYSTEM_TABLE\n");
    let boot_services = st.get_boot_services();
    let s = boot_services.check_signature();
    
    // Check signature
    if s == true {
        print!("[i] BOOT_SERVICES signature OK !\n");
    } else {
        print!("[!] BOOT_SERVICES signature not valid \n\n");
    }

    let nb_table_entries = st.nb_table_entries();
    print!("[i] {} entries in the configuration table\n", nb_table_entries);

    st.list_configuration_entries();

    // print!("[i] Get Memory Map\n\n");
    // Get Memory Map
    //let memory_map = boot_services.get_memory_map();

    // allocate pages
    // let addr = boot_services.allocate_pages(1);
    // print!("{:x}", addr);    
    loop {}
}

#[lang = "eh_personality"]
#[no_mangle]
fn eh_personality() {
    loop{}
}
