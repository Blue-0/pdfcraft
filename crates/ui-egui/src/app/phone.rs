//! A small screen, a phone held upright: the side panels give the page the whole width.
//!
//! The docked panels (Tools and the right panels) take a share of the window each, which leaves a
//! page a few finger widths wide on a phone. Entering a narrow window closes them once; the user
//! can still open one from the rail or a menu, and it stays as they leave it until the window
//! becomes wide and narrow again. Pinch zoom and touch scrolling are the page view's own.

use super::PdfCraftApp;

/// Windows narrower than this many points (a phone upright; a tablet is wider) get the page alone.
pub(crate) const PHONE_MAX_WIDTH: f32 = 600.0;

/// Whether a window `width` points wide is a phone's.
pub(crate) fn is_phone_width(width: f32) -> bool {
    width.is_finite() && width > 0.0 && width < PHONE_MAX_WIDTH
}

impl PdfCraftApp {
    /// Closes the side panels when the window has just become phone-sized.
    pub(crate) fn fit_panels_to_screen(&mut self, ctx: &egui::Context) {
        let phone = is_phone_width(ctx.content_rect().width());
        if phone && !self.phone_layout {
            self.set_left_open(false);
            self.set_right(None);
        }
        self.phone_layout = phone;
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;

    use super::*;

    fn harness(size: egui::Vec2) -> Harness<'static, PdfCraftApp> {
        let mut h = Harness::builder().with_size(size).build_eframe(move |cc| {
            PdfCraftApp::install_runtime(&cc.egui_ctx);
            let mut app = PdfCraftApp::for_unit_tests();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            app
        });
        h.run_steps(6);
        h
    }

    #[test]
    fn a_phone_sized_window_starts_with_the_page_alone() {
        let wide = harness(egui::vec2(1400.0, 900.0));
        assert!(wide.state().left_open(), "a desktop window keeps the Tools panel");
        let phone = harness(egui::vec2(400.0, 800.0));
        assert!(!phone.state().left_open() && phone.state().right().is_none(), "the panels crowd a phone");
    }

    #[test]
    fn a_panel_opened_on_a_phone_stays_open() {
        let mut phone = harness(egui::vec2(400.0, 800.0));
        phone.state_mut().set_left_open(true);
        phone.run_steps(6);
        assert!(phone.state().left_open(), "the user's choice is not undone on the next frame");
    }

    #[test]
    fn width_alone_decides() {
        assert!(is_phone_width(PHONE_MAX_WIDTH - 1.0) && !is_phone_width(PHONE_MAX_WIDTH + 1.0));
        assert!(!is_phone_width(0.0) && !is_phone_width(f32::NAN));
    }
}
