#![no_std]
#![feature(abi_efiapi)]
//#![feature(restricted_std)]

use core::{ffi::c_void};

pub mod log;
pub mod memory;
pub mod proto;
pub mod tables;
pub mod types;
pub mod ucs2;

use crate::proto::console::text::EfiSimpleTextOutputProtocol;

//static mut SYSTEM_TABLE: Option<SystemTable<Boot>> = None;

pub static mut LOGGER: Option<crate::log::Logger> = None;

pub fn init(st: &crate::tables::system::EfiSystemTable) {

    // init logger
    unsafe { init_logger(st); }
}

pub unsafe fn init_logger(st: &crate::tables::system::EfiSystemTable) {
    
    let stdout = st.get_output_console();

    let logger = {
        LOGGER = Some(crate::log::Logger::new(stdout) );
        LOGGER.as_ref().unwrap()
    };

    print!("[i] Init Logger OK\n");

}
