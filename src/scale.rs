//! The one rule for text size, the CSS reference pixel's: 1 px at 96 dpi seen from about 71 cm (0.2646 mm there, an
//! angle of about 0.0213 degrees). A display's physical size gives its class and a default viewing distance; the
//! distance and the pixel pitch give the pixel count that keeps text at the angle a reference-sized text has. The
//! declared constants (settings/scale.json) are the only numbers: how big comfortable text is at the reference, and
//! the distance of each class. The composition's console work may share this file later.
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Class {
    pub name: String,
    pub up_to_inches: f64,
    pub distance_mm: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Rule {
    /// The reference viewing distance, 710 mm.
    pub reference_mm: f64,
    /// The size of one reference pixel there, 0.2645833 mm.
    pub reference_pixel_mm: f64,
    /// How many reference pixels tall comfortable buffer text is (the author's, fitted by trying).
    pub comfortable_css_px: f64,
    pub classes: Vec<Class>,
}

/// The active output: its pixels, its physical size and the desktop's scale for it.
#[derive(Clone, Debug)]
pub struct Display {
    pub name: String,
    pub px: (u32, u32),
    pub mm: (f64, f64),
    pub scale: f64,
}

impl Display {
    pub fn diagonal_inches(&self) -> f64 {
        self.mm.0.hypot(self.mm.1) / 25.4
    }

    /// Millimetres per physical pixel.
    pub fn pixel_pitch_mm(&self) -> f64 {
        self.mm.0.hypot(self.mm.1) / f64::from(self.px.0).hypot(f64::from(self.px.1))
    }
}

/// The text sizes, in Zed's logical px.
#[derive(Debug, PartialEq, Eq)]
pub struct Sizes {
    pub buffer: u32,
    pub ui: u32,
}

/// The buffer sizes a person may ask for, in px.
pub const CHOSEN_RANGE: std::ops::RangeInclusive<u32> = 6..=72;

impl Rule {
    pub fn class_of(&self, display: &Display) -> &Class {
        let inches = display.diagonal_inches();
        self.classes
            .iter()
            .find(|c| inches <= c.up_to_inches)
            .unwrap_or_else(|| self.classes.last().expect("the rule declares a class"))
    }

    /// Buffer text size in logical px for a distance: the angle `comfortable_css_px` reference pixels have at the
    /// reference distance, kept at this distance, over what one logical px is here (pitch times the desktop's scale).
    pub fn buffer_px(&self, display: &Display, distance_mm: f64) -> f64 {
        let wanted_mm =
            self.comfortable_css_px * self.reference_pixel_mm * distance_mm / self.reference_mm;
        wanted_mm / (display.pixel_pitch_mm() * display.scale)
    }

    /// The sizes for the display: the class's distance, or a size chosen by hand.
    pub fn sizes(&self, display: &Display, chosen: Option<u32>) -> Sizes {
        let buffer = chosen.unwrap_or_else(|| {
            self.buffer_px(display, self.class_of(display).distance_mm)
                .round() as u32
        });
        Sizes {
            buffer,
            ui: buffer + 1,
        }
    }

    /// The `comfortable_css_px` that would make `buffer` the automatic size on this display: what a try-out's
    /// choice becomes in settings/scale.json.
    pub fn constant_for(&self, display: &Display, buffer: u32) -> f64 {
        let at_one =
            self.buffer_px(display, self.class_of(display).distance_mm) / self.comfortable_css_px;
        f64::from(buffer) / at_one
    }

    /// The derivation, as lines for a person to read.
    pub fn explain(&self, display: &Display) -> String {
        let class = self.class_of(display);
        format!(
            "display {}: {}x{} px, {:.0}x{:.0} mm ({:.1} inches, pitch {:.4} mm = {:.1} dpi), desktop scale {}\nclass: {} - distance {} mm\nrule: {} reference px ({} mm each at {} mm) kept at that distance gives {:.2} px of buffer text\n",
            display.name,
            display.px.0,
            display.px.1,
            display.mm.0,
            display.mm.1,
            display.diagonal_inches(),
            display.pixel_pitch_mm(),
            25.4 / display.pixel_pitch_mm(),
            display.scale,
            class.name,
            class.distance_mm,
            self.comfortable_css_px,
            self.reference_pixel_mm,
            self.reference_mm,
            self.buffer_px(display, class.distance_mm),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> Rule {
        serde_json::from_str(include_str!("../settings/scale.json")).expect("settings/scale.json")
    }

    /// The anchor: on a 96 dpi display seen from the reference distance, comfortable text is exactly its
    /// declared number of reference pixels - the rule reduces to the CSS pixel.
    #[test]
    fn at_the_reference_the_rule_is_the_css_pixel() {
        let r = rule();
        let display = Display {
            name: "x".into(),
            px: (1920, 1080),
            mm: (1920.0 * 0.2645833, 1080.0 * 0.2645833),
            scale: 1.0,
        };
        let got = r.buffer_px(&display, r.reference_mm);
        assert!((got - r.comfortable_css_px).abs() < 0.01, "{got}");
    }

    /// The author's monitor, captured: 527x296 mm at 1920x1080 (research rust-ide-size-rule-built).
    #[test]
    fn the_lab_monitor_gets_a_desktop_class_size() {
        let r = rule();
        let display = Display {
            name: "HDMI-A-2".into(),
            px: (1920, 1080),
            mm: (527.0, 296.0),
            scale: 1.0,
        };
        assert_eq!(r.class_of(&display).name, "desktop monitor");
        assert_eq!(r.sizes(&display, None), Sizes { buffer: 16, ui: 17 });
        assert_eq!(r.sizes(&display, Some(18)), Sizes { buffer: 18, ui: 19 });
    }

    /// Doubling the desktop's scale halves the logical pixels the same text needs.
    #[test]
    fn the_desktops_scale_is_taken_out() {
        let r = rule();
        let mut display = Display {
            name: "x".into(),
            px: (3840, 2160),
            mm: (527.0, 296.0),
            scale: 1.0,
        };
        let one = r.buffer_px(&display, 650.0);
        display.scale = 2.0;
        let two = r.buffer_px(&display, 650.0);
        assert!((one / two - 2.0).abs() < 1e-9);
    }

    /// What a try-out's choice becomes: the constant that reproduces it.
    #[test]
    fn a_choice_becomes_the_constant_that_reproduces_it() {
        let mut r = rule();
        let display = Display {
            name: "x".into(),
            px: (1920, 1080),
            mm: (527.0, 296.0),
            scale: 1.0,
        };
        let constant = r.constant_for(&display, 18);
        r.comfortable_css_px = constant;
        assert_eq!(r.sizes(&display, None).buffer, 18);
    }
}
