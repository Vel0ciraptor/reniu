// Generación de códigos QR para perfiles de trabajadores

use qrcode::{QrCode, EcLevel};
use image::Luma;

/// Generar QR como PNG bytes
pub fn generate_qr_png(url: &str, size: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let code = QrCode::with_error_correction_level(url.as_bytes(), EcLevel::M)?;
    let image = code.render::<Luma<u8>>()
        .min_dimensions(size, size)
        .build();
    
    let mut buf = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut buf);
    image::ImageEncoder::write_image(
        encoder,
        &image,
        image.width(),
        image.height(),
        image::ExtendedColorType::L8,
    )?;
    
    Ok(buf)
}

/// Generar QR como SVG string
pub fn generate_qr_svg(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let code = QrCode::with_error_correction_level(url.as_bytes(), EcLevel::M)?;
    let svg = code.render::<qrcode::render::svg::Color<'_>>()
        .min_dimensions(200, 200)
        .build();
    Ok(svg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_png_and_svg_qr_codes() {
        let url = "https://www.reniusrl.com/equipo/oscar-zabala";
        let png = generate_qr_png(url, 200).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));

        let svg = generate_qr_svg(url).unwrap();
        assert!(svg.contains("<svg"));
    }
}

