//! Set process and thread priority for Windows.
//!
//! On non-Windows platforms the API will still compile but all functions will
//! return errors, specifically they will return
//! [`PriorityError::OSNotSupported`].
#![warn(clippy::all)]

pub mod win_api_error;

use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::{FromPrimitive, ToPrimitive};
#[cfg(windows)]
use winapi::um::processthreadsapi;

use std::convert::From;
use std::error::Error;
use std::fmt;

pub mod prelude {
    pub use crate::process::*;
    pub use crate::result::*;
    pub use crate::thread::*;
    pub use crate::win_api_error::WinAPIError;
}
pub use self::prelude::*;

pub mod result {
    use super::*;

    #[derive(Clone, PartialEq, Debug)]
    pub enum PriorityError {
        SetProcessPriorityFailed(process::ProcessPriority, WinAPIError),
        SetThreadPriorityFailed(thread::ThreadPriority, WinAPIError),
        PriorityManagerFailedToShareState,
        OSNotSupported,
    }
    impl fmt::Display for PriorityError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                PriorityError::OSNotSupported => write!(
                    f,
                    "This function is not supported for the current Operative System"
                ),
                PriorityError::PriorityManagerFailedToShareState => {
                    write!(f, "Priority manager failed to share state.")
                }
                PriorityError::SetThreadPriorityFailed(p, ..) => {
                    write!(f, "Failed to set thread priority to {}", p)
                }
                PriorityError::SetProcessPriorityFailed(p, ..) => {
                    write!(f, "Failed to set process priority to {}", p)
                }
            }
        }
    }
    impl Error for PriorityError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            match self {
                PriorityError::SetProcessPriorityFailed(.., e) => Some(e),
                PriorityError::SetThreadPriorityFailed(.., e) => Some(e),
                PriorityError::PriorityManagerFailedToShareState => None,
                PriorityError::OSNotSupported => None,
            }
        }
    }
    pub type PriorityResult<T> = Result<T, PriorityError>;
}
pub mod process {
    use super::*;

    #[allow(non_camel_case_types)]
    #[derive(FromPrimitive, ToPrimitive, Debug, Eq, PartialEq, Clone, Copy)]
    pub enum ProcessPriority {
        ABOVE_NORMAL_PRIORITY_CLASS = 0x0000_8000,
        BELOW_NORMAL_PRIORITY_CLASS = 0x0000_4000,
        HIGH_PRIORITY_CLASS = 0x0000_0080,
        IDLE_PRIORITY_CLASS = 0x0000_0040,
        NORMAL_PRIORITY_CLASS = 0x0000_0020,
        PROCESS_MODE_BACKGROUND_BEGIN = 0x0010_0000,
        PROCESS_MODE_BACKGROUND_END = 0x0020_0000,
        REALTIME_PRIORITY_CLASS = 0x0000_0100,
    }
    impl fmt::Display for ProcessPriority {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "{:?}", self)
        }
    }
    impl From<ProcessPriority> for u32 {
        fn from(value: ProcessPriority) -> Self {
            ToPrimitive::to_u32(&value).unwrap()
        }
    }
    impl From<u32> for ProcessPriority {
        fn from(value: u32) -> Self {
            FromPrimitive::from_u32(value).unwrap()
        }
    }

    #[cfg(windows)]
    pub fn set_process_priority(priority: ProcessPriority) -> PriorityResult<()> {
        let current_process = unsafe { processthreadsapi::GetCurrentProcess() }; // Pseudo handle for the current process.

        let success =
            unsafe { processthreadsapi::SetPriorityClass(current_process, priority.into()) };
        if success == 0 {
            Err(PriorityError::SetProcessPriorityFailed(
                priority,
                WinAPIError::from_last_error(),
            ))
        } else {
            Ok(())
        }
    }

    #[cfg(not(windows))]
    pub fn set_process_priority(_priority: ProcessPriority) -> PriorityResult<()> {
        Err(PriorityError::OSNotSupported)
    }

    /// This guard will end background priority for the current process when dropped.
    ///
    /// Note that any processes that are created (via for example [`std::process::Command`])
    /// while the current process is in background mode will also have background
    /// mode enabled.
    pub struct BackgroundProcessPriority {
        _private: (),
    }
    impl BackgroundProcessPriority {
        /// Try to enable background priority for the current process, returns
        /// `Err` if the process already is in background mode and `Ok(guard)`
        /// if background mode was successfully enabled.
        ///
        /// The returned guard will disable background priority when it is dropped.
        pub fn set_background_priority() -> PriorityResult<Self> {
            set_process_priority(ProcessPriority::PROCESS_MODE_BACKGROUND_BEGIN)?;
            Ok(Self { _private: () })
        }
    }
    impl Drop for BackgroundProcessPriority {
        fn drop(&mut self) {
            set_process_priority(ProcessPriority::PROCESS_MODE_BACKGROUND_END).ok();
        }
    }
}

/// Set priority for individual threads.
pub mod thread {
    use super::*;

    /// Cache thread priority to allow skipping external function call when correct priority is already set.
    pub mod cached {
        use super::*;
        use std::cell::RefCell;

        struct ThreadPriorityManager {
            last_set_priority: Option<ThreadPriority>,
            is_background: Option<bool>,
        }
        impl ThreadPriorityManager {
            pub fn new() -> Self {
                Self {
                    last_set_priority: None,
                    is_background: None,
                }
            }

            /// Invalidate cached thread priority state.
            pub fn invalidate(&mut self) {
                self.last_set_priority = None;
                self.is_background = None;
            }

            fn set_is_background(&mut self, is_background: bool) -> PriorityResult<()> {
                if let Some(current_value) = self.is_background {
                    if current_value == is_background {
                        return Ok(());
                    }
                }

                super::set_thread_priority(if is_background {
                    ThreadPriority::THREAD_MODE_BACKGROUND_BEGIN
                } else {
                    ThreadPriority::THREAD_MODE_BACKGROUND_END
                })?;
                self.is_background = Some(is_background);

                Ok(())
            }

            /// Set thread priority.
            pub fn set_thread_priority(&mut self, priority: ThreadPriority) -> PriorityResult<()> {
                if priority == ThreadPriority::THREAD_MODE_BACKGROUND_BEGIN {
                    self.set_is_background(true)?;
                } else if priority == ThreadPriority::THREAD_MODE_BACKGROUND_END {
                    self.set_is_background(false)?;
                } else {
                    self.set_is_background(false).ok();
                    // If we fail to remove background priority it might be because we aren't in background mode:
                    self.is_background = Some(false);

                    if let Some(last_set) = &self.last_set_priority {
                        if *last_set == priority {
                            return Ok(());
                        }
                    }
                    super::set_thread_priority(priority)?;
                    self.last_set_priority = Some(priority);
                }

                Ok(())
            }
        }
        impl Default for ThreadPriorityManager {
            fn default() -> Self {
                ThreadPriorityManager::new()
            }
        }

        thread_local!(
            /// A manager that caches the last set thread priority for the current thread.
            static THREAD_PRIORITY_MANAGER: RefCell<ThreadPriorityManager> = Default::default();
        );

        /// Borrow the thread local state and call a function that uses it. Return an error if the shared state couldn't be borrowed.
        fn borrow_mut_shared_state<R>(
            f: impl FnOnce(&mut ThreadPriorityManager) -> PriorityResult<R>,
        ) -> PriorityResult<R> {
            THREAD_PRIORITY_MANAGER
                .try_with(|manager| {
                    let mut smart_borrow = manager
                        .try_borrow_mut()
                        .map_err(|_| PriorityError::PriorityManagerFailedToShareState)?;
                    f(&mut smart_borrow)
                })
                .map_err(|_| PriorityError::PriorityManagerFailedToShareState)?
        }

        /// Invalidate cached thread priority state.
        pub fn invalidate() -> PriorityResult<()> {
            borrow_mut_shared_state(|v| {
                v.invalidate();
                Ok(())
            })
        }

        /// Set thread priority.
        pub fn set_thread_priority(priority: ThreadPriority) -> PriorityResult<()> {
            borrow_mut_shared_state(|v| v.set_thread_priority(priority))
        }
    }

    #[allow(non_camel_case_types)]
    #[derive(FromPrimitive, ToPrimitive, Debug, Eq, PartialEq, Clone, Copy)]
    #[derive(Default)]
    pub enum ThreadPriority {
        /// Begin background processing mode. The system lowers the resource scheduling priorities of the thread so that it can perform background work without significantly affecting activity in the foreground.
        ///
        /// This value can be specified only if hThread is a handle to the current thread. The function fails if the thread is already in background processing mode.
        ///
        /// Windows Server 2003:  This value is not supported.
        THREAD_MODE_BACKGROUND_BEGIN = 0x0001_0000,

        /// End background processing mode. The system restores the resource scheduling priorities of the thread as they were before the thread entered background processing mode.
        ///
        /// This value can be specified only if hThread is a handle to the current thread. The function fails if the thread is not in background processing mode.
        ///
        /// Windows Server 2003:  This value is not supported.
        THREAD_MODE_BACKGROUND_END = 0x0002_0000,

        /// Priority 1 point above the priority class.
        THREAD_PRIORITY_ABOVE_NORMAL = 1,

        /// Priority 1 point below the priority class.
        THREAD_PRIORITY_BELOW_NORMAL = -1,

        /// Priority 2 points above the priority class.
        THREAD_PRIORITY_HIGHEST = 2,

        /// Base priority of 1 for IDLE_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, ABOVE_NORMAL_PRIORITY_CLASS, or HIGH_PRIORITY_CLASS processes, and a base priority of 16 for REALTIME_PRIORITY_CLASS processes.
        THREAD_PRIORITY_IDLE = -15,
        /// Priority 2 points below the priority class.
        THREAD_PRIORITY_LOWEST = -2,
        /// Normal priority for the priority class.
        #[default]
        THREAD_PRIORITY_NORMAL = 0,
        /// Base priority of 15 for IDLE_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, ABOVE_NORMAL_PRIORITY_CLASS, or HIGH_PRIORITY_CLASS processes, and a base priority of 31 for REALTIME_PRIORITY_CLASS processes.
        THREAD_PRIORITY_TIME_CRITICAL = 15,
    }
    impl fmt::Display for ThreadPriority {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "{:?}", self)
        }
    }
    impl From<ThreadPriority> for i32 {
        fn from(value: ThreadPriority) -> Self {
            ToPrimitive::to_i32(&value).unwrap()
        }
    }
    impl From<i32> for ThreadPriority {
        fn from(value: i32) -> Self {
            FromPrimitive::from_i32(value).unwrap()
        }
    }

    #[cfg(windows)]
    pub fn set_thread_priority(priority: ThreadPriority) -> PriorityResult<()> {
        let current_thread = unsafe { processthreadsapi::GetCurrentThread() };
        let success =
            unsafe { processthreadsapi::SetThreadPriority(current_thread, priority.into()) };

        if success == 0 {
            Err(PriorityError::SetThreadPriorityFailed(
                priority,
                WinAPIError::from_last_error(),
            ))
        } else {
            Ok(())
        }
    }
    #[cfg(not(windows))]
    pub fn set_thread_priority(_priority: ThreadPriority) -> PriorityResult<()> {
        Err(PriorityError::OSNotSupported)
    }

    pub struct BackgroundThreadPriority {
        _private: (),
    }
    impl BackgroundThreadPriority {
        pub fn set_background_priority() -> PriorityResult<Self> {
            set_thread_priority(ThreadPriority::THREAD_MODE_BACKGROUND_BEGIN)?;
            Ok(Self { _private: () })
        }
    }
    impl Drop for BackgroundThreadPriority {
        fn drop(&mut self) {
            set_thread_priority(ThreadPriority::THREAD_MODE_BACKGROUND_END).ok();
        }
    }

    pub fn run_with_background_priority<V, E>(
        callback: impl FnOnce(PriorityResult<()>) -> Result<V, E>,
    ) -> Result<V, E> {
        let result = BackgroundThreadPriority::set_background_priority();
        match result {
            Err(e) => callback(Err(e)),
            Ok(guard) => {
                let value = callback(Ok(()));
                drop(guard);
                value
            }
        }
    }
}
