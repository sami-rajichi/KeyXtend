//! Whether Windows draws as the book needs it: with its animations and without high contrast.

use kx_platform::ui::SysLook;

/// Refuses a system look in which the pictures would not be the book's.
pub fn plain(system: &SysLook) -> Result<(), String> {
    if system.contrast.is_some() {
        return Err(
            "Windows' high contrast is on, so the looks would not be the book's: turn it off"
                .into(),
        );
    }
    if system.anim_off {
        return Err(
            "Windows' animation effects are off, so no burst would show: turn them on (Settings, Accessibility, Visual \
             effects)"
                .into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use kx_platform::ui::SysColors;

    use super::*;

    #[test]
    fn a_screen_without_animations_or_in_high_contrast_is_refused() {
        assert_eq!(plain(&SysLook::default()), Ok(()));
        let still = SysLook {
            anim_off: true,
            ..SysLook::default()
        };
        assert!(plain(&still).expect_err("still").contains("animation"));
        let ink = [0; 4];
        let sharp = SysLook {
            contrast: Some(SysColors {
                window: ink,
                window_text: ink,
                highlight: ink,
                highlight_text: ink,
                button: ink,
                button_text: ink,
                gray_text: ink,
            }),
            ..SysLook::default()
        };
        assert!(plain(&sharp).expect_err("sharp").contains("contrast"));
    }
}
