//! Whether the window is attached to the GPU device, through the app going
//! to the background and coming back.
//!
//! On Android the window's surface is taken away while the app is in the
//! background, and a new one is made when it comes back. SDL's Vulkan
//! driver keeps drawing to the surface it made at the start unless the
//! driver reports that surface lost, and some phones never do: the game
//! runs on but its frames go to a surface nobody shows, and the screen
//! stays black. So the backend lets go of the window when the app goes to
//! the background, and claims it again when the app comes back, which
//! makes a surface and swapchain from the window that is there now.

/// Where the window stands with the GPU device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Screen {
    /// Claimed: frames are shown in the window.
    Claimed,
    /// Let go of while the app is in the background. Frames draw only
    /// their passes to render targets.
    Background,
    /// The app is back, but the window could not be claimed yet. Every
    /// frame tries again, and until one manages it, frames draw only
    /// their passes to render targets.
    Unclaimed,
}

impl Screen {
    /// Whether the window has to be let go of as the app goes to the
    /// background.
    pub(crate) fn releases_for_background(self) -> bool {
        self == Self::Claimed
    }

    /// Whether the window should be claimed now that the app is back in
    /// the foreground.
    pub(crate) fn claims_for_foreground(self) -> bool {
        self != Self::Claimed
    }

    /// Whether a frame about to be shown should first try to claim the
    /// window. Never while the app is in the background, when the window
    /// may have no surface to make a swapchain for.
    pub(crate) fn claims_before_frame(self) -> bool {
        self == Self::Unclaimed
    }

    /// Whether a frame's passes to the screen can be drawn.
    pub(crate) fn shows_frames(self) -> bool {
        self == Self::Claimed
    }

    /// Where the window stands after trying to claim it.
    pub(crate) fn after_claiming(claimed: bool) -> Self {
        if claimed {
            Self::Claimed
        } else {
            Self::Unclaimed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_claimed_window_is_let_go_of_in_the_background_and_shows_no_frames_there() {
        assert!(Screen::Claimed.releases_for_background());
        assert!(Screen::Claimed.shows_frames());
        // Already let go of: there is nothing to release twice.
        assert!(!Screen::Background.releases_for_background());
        assert!(!Screen::Unclaimed.releases_for_background());
        assert!(!Screen::Background.shows_frames());
    }

    #[test]
    fn coming_back_claims_the_window_again() {
        assert!(Screen::Background.claims_for_foreground());
        assert!(Screen::Unclaimed.claims_for_foreground());
        assert!(!Screen::Claimed.claims_for_foreground());
        assert_eq!(Screen::after_claiming(true), Screen::Claimed);
    }

    #[test]
    fn a_failed_claim_is_tried_again_each_frame_but_never_in_the_background() {
        let failed = Screen::after_claiming(false);
        assert_eq!(failed, Screen::Unclaimed);
        assert!(failed.claims_before_frame());
        assert!(!failed.shows_frames());
        assert!(!Screen::Background.claims_before_frame());
        assert!(!Screen::Claimed.claims_before_frame());
    }
}
