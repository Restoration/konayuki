//! Cover-art color extraction for the Amberol-style window gradient.

use gtk::gdk;
use gtk::prelude::*;

/// CSS painting the window with a gradient built from the texture's dominant
/// colors, plus the transparency overrides that let it show through.
pub fn background_css(texture: &gdk::Texture) -> String {
    let (dark, light) = dominant_colors(texture);
    format!(
        "window#konayuki-window {{ background: linear-gradient(170deg, {} 0%, {} 100%); }}\n\
         window#konayuki-window listview {{ background: transparent; }}",
        css_color(&light, 0.35),
        css_color(&dark, 0.55),
    )
}

/// The texture's (darkest-third, lightest-third) average colors.
///
/// Downloads the pixels once, samples a bounded subset, sorts by luminance,
/// and averages the extremes — cheap and stable, no real clustering needed
/// for a two-stop gradient.
fn dominant_colors(texture: &gdk::Texture) -> (gdk::RGBA, gdk::RGBA) {
    let width = texture.width() as usize;
    let height = texture.height() as usize;
    let mut data = vec![0u8; width * height * 4];
    texture.download(&mut data, width * 4);

    // At most ~1024 samples regardless of art size.
    let step = (width * height / 1024).max(1);
    let mut pixels: Vec<[f32; 3]> = data
        .chunks_exact(4)
        .step_by(step)
        .map(|px| {
            // download() yields premultiplied BGRA; cover art is opaque in
            // practice, so skip un-premultiplying.
            let b = f32::from(px[0]) / 255.0;
            let g = f32::from(px[1]) / 255.0;
            let r = f32::from(px[2]) / 255.0;
            [r, g, b]
        })
        .collect();
    pixels.sort_by(|a, b| luminance(a).total_cmp(&luminance(b)));

    let third = (pixels.len() / 3).max(1);
    let dark = average(&pixels[..third]);
    let light = average(&pixels[pixels.len() - third..]);
    (dark, light)
}

fn luminance(rgb: &[f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

fn average(pixels: &[[f32; 3]]) -> gdk::RGBA {
    let n = pixels.len() as f32;
    let sum = pixels.iter().fold([0.0f32; 3], |acc, px| {
        [acc[0] + px[0], acc[1] + px[1], acc[2] + px[2]]
    });
    gdk::RGBA::new(sum[0] / n, sum[1] / n, sum[2] / n, 1.0)
}

fn css_color(color: &gdk::RGBA, alpha: f32) -> String {
    format!(
        "rgba({},{},{},{alpha})",
        (color.red() * 255.0).round(),
        (color.green() * 255.0).round(),
        (color.blue() * 255.0).round(),
    )
}

#[cfg(test)]
mod tests {
    use gtk::glib;

    use super::*;

    #[test]
    fn dominant_colors_split_dark_and_light() {
        // 2x2 opaque BGRA: two black pixels, two white pixels.
        #[rustfmt::skip]
        let data: Vec<u8> = vec![
            0, 0, 0, 255,       0, 0, 0, 255,
            255, 255, 255, 255, 255, 255, 255, 255,
        ];
        let bytes = glib::Bytes::from_owned(data);
        let texture =
            gdk::MemoryTexture::new(2, 2, gdk::MemoryFormat::B8g8r8a8Premultiplied, &bytes, 8);

        let (dark, light) = dominant_colors(texture.upcast_ref());
        assert!(dark.red() < 0.01 && dark.green() < 0.01 && dark.blue() < 0.01);
        assert!(light.red() > 0.99 && light.green() > 0.99 && light.blue() > 0.99);
    }

    #[test]
    fn background_css_names_the_window_and_both_stops() {
        // Solid blue texture (BGRA).
        let data: Vec<u8> = [[255u8, 0, 0, 255]; 4].concat();
        let bytes = glib::Bytes::from_owned(data);
        let texture =
            gdk::MemoryTexture::new(2, 2, gdk::MemoryFormat::B8g8r8a8Premultiplied, &bytes, 8);

        let css = background_css(texture.upcast_ref());
        assert!(css.contains("window#konayuki-window"));
        assert!(css.contains("linear-gradient"));
        assert!(css.contains("rgba(0,0,255,"));
    }
}
