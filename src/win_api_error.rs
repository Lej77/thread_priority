use std::error::*;
use std::fmt;

#[derive(Clone, Debug)]
pub struct WinAPIError {
    pub code: u32,
    pub message: String,
}
impl WinAPIError {
    pub fn from_error_code(code: u32) -> Self {
        WinAPIError {
            code,
            message: Self::get_message_for_error_code(code),
        }
    }
    #[cfg(windows)]
    pub fn from_last_error() -> Self {
        let info = windows_error::WindowsError::from_last_err();
        WinAPIError {
            code: info.errno(),
            message: info.errno_desc(),
        }
    }
    #[cfg(not(windows))]
    pub fn from_last_error() -> Self {
        WinAPIError {
            code: 0,
            message: String::new(),
        }
    }

    #[cfg(windows)]
    pub fn get_message_for_error_code(code: u32) -> String {
        windows_error::format_error(code)
    }
    #[cfg(not(windows))]
    pub fn get_message_for_error_code(code: u32) -> String {
        code.to_string()
    }
}
impl fmt::Display for WinAPIError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "WinAPI Error {}: {}", self.code, self.message)
    }
}
impl PartialEq for WinAPIError {
    fn eq(&self, right: &WinAPIError) -> bool {
        self.code == right.code
    }
}
impl Eq for WinAPIError {}
impl Error for WinAPIError {}

macro_rules! impl_traits
{
    ($name: ident, $conversion: tt; $($t:ty), +) => {
        $(
            impl From<$t> for WinAPIError {
                fn from($name: $t) -> Self {
                    WinAPIError::from_error_code($conversion)
                }
            }

            impl Into<$t> for WinAPIError {
                fn into(self) -> $t {
                    self.code as $t
                }
            }

            impl PartialEq<$t> for WinAPIError {
                fn eq(&self, right: &$t) -> bool {
                    let $name = *right;
                    self.code == $conversion
                }
            }
        )+
    };
    ($($t:ty), +) => { impl_traits!(value, {value as u32}; $($t), +); };
    (safely $($t:ty), +) => { impl_traits!(value, {u32::from(value)}; $($t), +); };
}
impl_traits!(usize, i32, i16, i8, isize);
impl_traits!(safely u32, u16, u8);
