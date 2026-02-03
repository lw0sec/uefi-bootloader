

use core::{ffi::c_void};
use core::fmt;

use crate::tables::system::EfiStatus;

use crate::types::chars::Char16;
use crate::types::chars::CStr16;

// used to encode from UTF-8 string to UCS-2
use crate::ucs2::encoder::encode_with;

#[repr(C)]
pub struct EfiSimpleTextOutputProtocol {
    //clear_screen: extern fn(this: &mut EfiSimpleTextOutputProtocol) -> uefi::EfiStatus
    reset: extern "efiapi" fn(this: &mut EfiSimpleTextOutputProtocol, extended: bool) -> EfiStatus,
    output_string: unsafe extern "efiapi" fn(this: &mut EfiSimpleTextOutputProtocol, string: *const Char16) -> EfiStatus,
    test_string: unsafe extern fn(this: &mut EfiSimpleTextOutputProtocol) -> EfiStatus,
    query_mode: extern fn(this: &mut EfiSimpleTextOutputProtocol) -> EfiStatus,
    set_mode: extern fn(this: &mut EfiSimpleTextOutputProtocol) -> EfiStatus,
    set_attribute: extern fn(this: &mut EfiSimpleTextOutputProtocol) -> EfiStatus,
    clear_screen: extern "efiapi" fn(this: &mut EfiSimpleTextOutputProtocol) -> EfiStatus,
    set_cursor_position: extern "efiapi" fn(this: &mut EfiSimpleTextOutputProtocol, column: usize, row: usize) -> EfiStatus,
    enable_cursor: extern fn(this: &mut EfiSimpleTextOutputProtocol) -> EfiStatus,
    data: u8,
}

impl EfiSimpleTextOutputProtocol {
    // reset and clear the text output
    pub fn reset(&mut self, extended: bool) -> EfiStatus {
        (self.reset)(self, extended)
    }

    pub fn clear(&mut self) -> EfiStatus {
        (self.clear_screen)(self)
    }

    pub fn output_string(&mut self, string: &CStr16) -> EfiStatus {
        unsafe { (self.output_string)(self, string.as_ptr()) }
    }

    pub fn write_str(&mut self, s: &str) -> fmt::Result {

        // Buffer containing UCS-2 encoded data
        const BUF_SIZE: usize = 128;
        let mut buf = [0u16; BUF_SIZE + 1];

        // Index in buffer
        let mut i = 0;

        // Write the buffer to output and set index to 0
        let mut flush_buffer = |buf: &mut [u16], i: &mut usize| {
            buf[*i] = 0;
            let codes = &buf[..=*i];
            *i = 0;

            let text = CStr16::from_u16_with_nul(codes).unwrap();
            self.output_string(text);
        };

        let mut add_char = |ch| {
            // UEFI only supports UCS-2 characters, not UTF-16,
            // so there are no multibyte characters.
            buf[i] = ch;
            i += 1;

            if i == BUF_SIZE {
                flush_buffer(&mut buf, &mut i);
                Ok(())
            } else {
                Ok(())
            }
        };

        let add_ch = |ch| {
            if ch == '\n' as u16 {
                add_char('\r' as u16)?;
            }
            add_char(ch)
        };

        encode_with(s, add_ch);
        flush_buffer(&mut buf, &mut i);
        Ok(())
    }
    
}

impl fmt::Write for EfiSimpleTextOutputProtocol {
    fn write_str(&mut self, s: &str) -> fmt::Result {

        self.write_str(s);
        Ok(())

    }
}
