
use crate::proto::console::text::EfiSimpleTextOutputProtocol;

use core::fmt::{self, Write};
use core::ptr::NonNull;

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{

        // let logger = unsafe {&uefi::LOGGER};
        // logger.writer.write_str("Hi");

        let logger = unsafe {$crate::LOGGER.as_ref().unwrap()};
        let mut w = *logger.writer.as_ref().unwrap();

        // if let Some(ptr) = w {
        //     ptr.write_str("test");
        // }
        unsafe {
            let mut w = w.as_mut();
            // w.write_str($($arg)*);

            core::fmt::Write::write_fmt(w, format_args!($($arg)*))
        }
        // unsafe {
        //     w.write_str("test");
        // }
        // unsafe {
        //     if let Some(logger) = &LOGGER {
        //         if let Some(writer) = logger.writer {
                    
        //             let output = &mut *writer.as_ptr();
        //             output.write_str($($arg)*);
        //         }
        //     }
        // }

        // Lock the print arguments so cores don't interleave their print
        // statements
        //let _lock = core!().boot_args.print_lock.lock();

        //let _ = core::fmt::Write::write_fmt(
        //    &mut $crate::print::SerialWriter, format_args!($($arg)*));
    }}
}

pub struct Logger {
    pub writer: Option<NonNull<EfiSimpleTextOutputProtocol>>,
    //writer: Option<NonNull<EfiSimpleTextOutputProtocol<'static>>>,
}

impl Logger {
    pub unsafe fn new(output: &mut EfiSimpleTextOutputProtocol) -> Self {
        Logger {
            writer: NonNull::new(output as *const _ as *mut _),
        }
    }

    // Disable the logger
    pub fn disable(&mut self) {
        self.writer = None;
    }
}
