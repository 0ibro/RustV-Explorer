//! Small, testable Rust memory policy intended for a future Firefox integration.
//!
//! This crate does not yet control Firefox tabs by itself. Gecko must call the
//! C ABI exported below from its tab lifecycle / tab-unloading code.

/// Tab is selected in the browser window.
pub const TAB_ACTIVE: u32 = 1 << 0;
/// User pinned the tab.
pub const TAB_PINNED: u32 = 1 << 1;
/// Audio is currently playing or the tab owns an active audio session.
pub const TAB_AUDIBLE: u32 = 1 << 2;
/// A video or other media session is actively playing.
pub const TAB_MEDIA_PLAYING: u32 = 1 << 3;
/// A download is currently being handled by this tab.
pub const TAB_DOWNLOADING: u32 = 1 << 4;
/// The page has unsaved form input or a before-unload handler.
pub const TAB_HAS_UNSAVED_STATE: u32 = 1 << 5;
/// Developer tools are attached to this tab.
pub const TAB_DEVTOOLS_ATTACHED: u32 = 1 << 6;
/// The tab is sharing the screen, camera, or microphone.
pub const TAB_SHARING_DEVICE: u32 = 1 << 7;

const PROTECTED_FLAGS: u32 = TAB_ACTIVE
    | TAB_PINNED
    | TAB_AUDIBLE
    | TAB_MEDIA_PLAYING
    | TAB_DOWNLOADING
    | TAB_HAS_UNSAVED_STATE
    | TAB_DEVTOOLS_ATTACHED
    | TAB_SHARING_DEVICE;

/// Configurable policy. Times are measured in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryPolicy {
    /// Free-memory percentage below which the pressure timeout is used.
    pub low_memory_threshold_percent: u8,
    /// Normal background-tab idle time before it may be discarded.
    pub idle_before_discard_seconds: u32,
    /// Idle time before discarding under memory pressure.
    pub pressure_idle_seconds: u32,
}

impl Default for MemoryPolicy {
    fn default() -> Self {
        Self {
            low_memory_threshold_percent: 15,
            idle_before_discard_seconds: 300,
            pressure_idle_seconds: 60,
        }
    }
}

impl MemoryPolicy {
    /// Returns true only when a background tab is safe to consider for discard.
    /// The caller must still ask Gecko whether the page can be discarded and
    /// must preserve session restore data before actually unloading it.
    pub fn should_discard(&self, flags: u32, free_memory_percent: u8, idle_seconds: u32) -> bool {
        if flags & PROTECTED_FLAGS != 0 {
            return false;
        }

        let threshold = if free_memory_percent < self.low_memory_threshold_percent {
            self.pressure_idle_seconds
        } else {
            self.idle_before_discard_seconds
        };

        idle_seconds >= threshold
    }
}

/// C ABI for integration from Gecko / C++.
///
/// `flags` is a bitwise OR of the TAB_* constants above. This function only
/// decides whether a tab is eligible; it does not unload tabs or touch Gecko.
#[no_mangle]
pub extern "C" fn rustv_should_discard_tab(
    flags: u32,
    free_memory_percent: u8,
    idle_seconds: u32,
) -> u8 {
    u8::from(MemoryPolicy::default().should_discard(
        flags,
        free_memory_percent.min(100),
        idle_seconds,
    ))
}

/// Lets the native side check that it loaded a compatible ABI.
#[no_mangle]
pub extern "C" fn rustv_memory_policy_abi_version() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_background_tab_waits_five_minutes() {
        let policy = MemoryPolicy::default();
        assert!(!policy.should_discard(0, 60, 299));
        assert!(policy.should_discard(0, 60, 300));
    }

    #[test]
    fn memory_pressure_shortens_wait_to_one_minute() {
        let policy = MemoryPolicy::default();
        assert!(!policy.should_discard(0, 14, 59));
        assert!(policy.should_discard(0, 14, 60));
    }

    #[test]
    fn exactly_fifteen_percent_is_not_pressure() {
        let policy = MemoryPolicy::default();
        assert!(!policy.should_discard(0, 15, 60));
        assert!(!policy.should_discard(0, 15, 299));
        assert!(policy.should_discard(0, 15, 300));
    }

    #[test]
    fn protected_tabs_are_never_discarded() {
        let policy = MemoryPolicy::default();
        for flag in [
            TAB_ACTIVE,
            TAB_PINNED,
            TAB_AUDIBLE,
            TAB_MEDIA_PLAYING,
            TAB_DOWNLOADING,
            TAB_HAS_UNSAVED_STATE,
            TAB_DEVTOOLS_ATTACHED,
            TAB_SHARING_DEVICE,
        ] {
            assert!(!policy.should_discard(flag, 0, u32::MAX));
        }
    }

    #[test]
    fn unknown_flags_do_not_block_discard() {
        let policy = MemoryPolicy::default();
        assert!(policy.should_discard(1 << 31, 50, 300));
    }

    #[test]
    fn c_abi_returns_one_or_zero() {
        assert_eq!(rustv_should_discard_tab(0, 40, 300), 1);
        assert_eq!(rustv_should_discard_tab(TAB_ACTIVE, 0, 999), 0);
        assert_eq!(rustv_memory_policy_abi_version(), 1);
    }
}
