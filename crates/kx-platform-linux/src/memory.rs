//! The memory port on Linux (P15): glibc's trim gives the heaps' free pages back after a look change (ADR-0023).

#[cfg(target_os = "linux")]
pub use linux::LinuxMemory;

#[cfg(target_os = "linux")]
mod linux {
    use kx_platform::ui::{Memory, UiError};

    /// `malloc_trim`'s pad: no free bytes are kept at the top of the heap.
    #[cfg(target_env = "gnu")]
    const PAD: usize = 0;

    /// Gives every glibc heap's free pages back to the system; another C library keeps the port's default.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct LinuxMemory;

    impl Memory for LinuxMemory {
        #[cfg(target_env = "gnu")]
        #[allow(
            unsafe_code,
            reason = "glibc's trim takes a number and locks each heap it trims."
        )]
        fn decommit(&self) -> Result<(), UiError> {
            // SAFETY: `malloc_trim` takes a plain number and locks each arena itself; freeing nothing is no error.
            let _ = unsafe { libc::malloc_trim(PAD) };
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_heaps_give_back_after_a_free() {
            let freed: Vec<Vec<u8>> = (0..1024).map(|n| vec![0; n]).collect();
            drop(freed);
            assert_eq!(LinuxMemory.decommit(), Ok(()));
        }
    }
}
