//! What the display is, asked of its owners: the kernel's connector for its EDID (the panel's own physical size, in
//! the detailed timing - millimetres - else the centimetres of the base block), and the desktop (KDE's
//! kscreen-doctor) for the mode and the scale it draws at; the connector's mode list is only the fallback for the
//! pixels. Nothing is typed in by us, and a fact that could not be asked is said, not assumed silently.
use crate::scale::Display;
use anyhow::{anyhow, Context, Result};
use serde_json::Value;
use std::path::Path;
use std::process::Command;

/// The panel's width and height in millimetres, from a 128-byte EDID base block.
pub fn edid_size_mm(edid: &[u8]) -> Option<(f64, f64)> {
    if edid.len() < 128 || edid[..8] != [0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0] {
        return None;
    }
    // the first detailed timing descriptor, at byte 54 (a pixel clock that is not zero marks it as a timing, not a
    // text descriptor), carries the image size in mm in bytes 12, 13 and 14 of it
    let d = &edid[54..72];
    if d[0] != 0 || d[1] != 0 {
        let (w, h) = (
            u32::from(d[12]) | (u32::from(d[14] & 0xf0) << 4),
            u32::from(d[13]) | (u32::from(d[14] & 0x0f) << 8),
        );
        if w > 0 && h > 0 {
            return Some((f64::from(w), f64::from(h)));
        }
    }
    let (cm_w, cm_h) = (edid[21], edid[22]);
    (cm_w > 0 && cm_h > 0).then(|| (f64::from(cm_w) * 10.0, f64::from(cm_h) * 10.0))
}

/// The pixels of the first mode a connector lists (the preferred one): `WIDTHxHEIGHT`.
pub fn mode_px(modes: &str) -> Option<(u32, u32)> {
    let (w, h) = modes.lines().next()?.split_once('x')?;
    Some((w.parse().ok()?, h.trim_end_matches('i').parse().ok()?))
}

/// What the desktop says of a named output: its scale and the pixels of its current mode.
pub struct Desktop {
    pub scale: f64,
    pub px: Option<(u32, u32)>,
}

pub fn desktop_of(kscreen_json: &str, output: &str) -> Option<Desktop> {
    let v: Value = serde_json::from_str(kscreen_json).ok()?;
    let o = v["outputs"]
        .as_array()?
        .iter()
        .find(|o| o["name"] == output && o["enabled"] == true)?;
    let current = o["currentModeId"].as_str();
    let px = o["modes"].as_array().and_then(|modes| {
        let m = modes.iter().find(|m| m["id"].as_str() == current)?;
        Some((
            u32::try_from(m["size"]["width"].as_u64()?).ok()?,
            u32::try_from(m["size"]["height"].as_u64()?).ok()?,
        ))
    });
    Some(Desktop {
        scale: o["scale"].as_f64()?,
        px,
    })
}

/// The first connected, enabled connector under `drm_dir` (/sys/class/drm), with what the desktop says of it.
pub fn active(drm_dir: &Path) -> Result<Display> {
    let mut connectors: Vec<_> = std::fs::read_dir(drm_dir)
        .with_context(|| format!("{}", drm_dir.display()))?
        .flatten()
        .filter(|e| e.path().join("status").exists())
        .collect();
    connectors.sort_by_key(|e| e.file_name());
    for entry in connectors {
        let path = entry.path();
        let read = |f: &str| std::fs::read_to_string(path.join(f)).unwrap_or_default();
        if read("status").trim() != "connected" || read("enabled").trim() != "enabled" {
            continue;
        }
        let name = entry
            .file_name()
            .to_string_lossy()
            .split_once('-')
            .map(|(_, n)| n.to_string())
            .unwrap_or_default();
        let edid = std::fs::read(path.join("edid")).unwrap_or_default();
        let mm = edid_size_mm(&edid)
            .ok_or_else(|| anyhow!("{name}: the EDID gives no physical size"))?;
        let desktop = Command::new("kscreen-doctor")
            .arg("-j")
            .output()
            .ok()
            .and_then(|o| desktop_of(&String::from_utf8_lossy(&o.stdout), &name));
        let (scale, desktop_px) = match desktop {
            Some(d) => (d.scale, d.px),
            None => {
                eprintln!("rust-ide-zed: kscreen-doctor does not describe {name}: assuming scale 1 and the connector's first mode");
                (1.0, None)
            }
        };
        let px = desktop_px
            .or_else(|| mode_px(&read("modes")))
            .ok_or_else(|| anyhow!("{name}: no mode known"))?;
        return Ok(Display {
            name,
            px,
            mm,
            scale,
        });
    }
    Err(anyhow!(
        "no connected, enabled output under {}",
        drm_dir.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first 128 bytes of the lab monitor's EDID (captured 2026-12-03 from /sys/class/drm/card1-HDMI-A-2/edid,
    /// its serial number zeroed).
    const EDID: &[u8] = include_bytes!("../tests/fixtures/edid-hdmi-a-2.bin");

    #[test]
    fn the_lab_monitors_edid_says_527_by_296_mm() {
        assert_eq!(edid_size_mm(EDID), Some((527.0, 296.0)));
    }

    #[test]
    fn a_text_descriptor_falls_back_to_the_base_blocks_centimetres() {
        let mut edid = EDID.to_vec();
        edid[54] = 0;
        edid[55] = 0;
        assert_eq!(edid_size_mm(&edid), Some((530.0, 300.0)));
    }

    #[test]
    fn something_that_is_no_edid_is_refused() {
        assert_eq!(edid_size_mm(&[0; 128]), None);
        assert_eq!(edid_size_mm(&EDID[..64]), None);
    }

    #[test]
    fn a_mode_line_gives_pixels() {
        assert_eq!(mode_px("1920x1080\n1600x900\n"), Some((1920, 1080)));
        assert_eq!(mode_px(""), None);
    }

    /// kscreen-doctor's JSON, trimmed from a capture on the lab machine (2026-12-03).
    const KSCREEN: &str = r#"{"outputs":[{"name":"HDMI-A-2","enabled":true,"scale":1,"currentModeId":"2",
        "modes":[{"id":"1","size":{"width":1280,"height":720}},{"id":"2","size":{"width":1920,"height":1080}}]},
        {"name":"DP-1","enabled":true,"scale":1.5,"currentModeId":"9","modes":[]}]}"#;

    #[test]
    fn the_desktop_gives_the_current_mode_and_the_scale() {
        let d = desktop_of(KSCREEN, "HDMI-A-2").expect("described");
        assert_eq!((d.scale, d.px), (1.0, Some((1920, 1080))));
        let d = desktop_of(KSCREEN, "DP-1").expect("described");
        assert_eq!((d.scale, d.px), (1.5, None));
        assert!(desktop_of(KSCREEN, "eDP-1").is_none());
    }
}
