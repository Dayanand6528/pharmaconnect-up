use image::{ImageBuffer, ImageFormat, Luma};
use printpdf::{BuiltinFont, Color, Mm, PdfDocument, Polygon, Rgb};
use qrcode::{render::svg, Color as QrColor, EcLevel, QrCode};
use std::io::{BufWriter, Cursor};

use crate::error::{ApiError, ApiResult};

/// Generates a deterministic, crisp SVG QR encoding ONLY the public pharmacy URL.
pub fn generate_qr_svg(public_url: &str) -> ApiResult<String> {
    let code = QrCode::with_error_correction_level(public_url.as_bytes(), EcLevel::M)
        .map_err(|e| ApiError::Internal(format!("QR generation error: {}", e)))?;

    let svg_xml = code
        .render::<svg::Color<'_>>()
        .min_dimensions(280, 280)
        .dark_color(svg::Color("#0B2545"))
        .light_color(svg::Color("#FFFFFF"))
        .quiet_zone(true)
        .build();

    Ok(svg_xml)
}

/// Generates a crisp PNG QR code (default 512px+) encoding ONLY the public pharmacy URL.
pub fn generate_qr_png(public_url: &str, module_px: u32) -> ApiResult<Vec<u8>> {
    let code = QrCode::with_error_correction_level(public_url.as_bytes(), EcLevel::M)
        .map_err(|e| ApiError::Internal(format!("QR generation error: {}", e)))?;

    let quiet = 4u32;
    let width = code.width() as u32;
    let total_modules = width + quiet * 2;
    let img_size = total_modules * module_px;

    let mut img: ImageBuffer<Luma<u8>, Vec<u8>> =
        ImageBuffer::from_pixel(img_size, img_size, Luma([255u8]));

    for y in 0..width {
        for x in 0..width {
            if code[(x as usize, y as usize)] == QrColor::Dark {
                for dy in 0..module_px {
                    for dx in 0..module_px {
                        img.put_pixel(
                            (x + quiet) * module_px + dx,
                            (y + quiet) * module_px + dy,
                            Luma([11u8]),
                        );
                    }
                }
            }
        }
    }

    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png)
        .map_err(|e| ApiError::Internal(format!("PNG encode error: {}", e)))?;
    Ok(buf.into_inner())
}

/// Generates a print-ready A4 counter poster PDF with vector QR code, pharmacy name,
/// public URL, scan instructions, and clear non-payment / non-government labelling.
/// (Devanagari text uses transliterated bilingual-ready caption with built-in fonts;
///  full Devanagari glyph shaping is supported in the browser print poster view.)
pub fn generate_counter_poster_pdf(
    pharmacy_name: &str,
    district: &str,
    public_url: &str,
    last_updated_ist: &str,
) -> ApiResult<Vec<u8>> {
    let (doc, page1, layer1) = PdfDocument::new(
        format!("{} - Information QR Poster", pharmacy_name),
        Mm(210.0),
        Mm(297.0),
        "PosterLayer",
    );
    let layer = doc.get_page(page1).get_layer(layer1);

    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| ApiError::Internal(format!("PDF font error: {}", e)))?;
    let font_reg = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| ApiError::Internal(format!("PDF font error: {}", e)))?;

    let navy = Color::Rgb(Rgb::new(0.043, 0.145, 0.271, None));
    let green = Color::Rgb(Rgb::new(0.086, 0.396, 0.204, None));
    let white = Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None));
    let slate = Color::Rgb(Rgb::new(0.28, 0.33, 0.41, None));
    let border_gray = Color::Rgb(Rgb::new(0.80, 0.84, 0.88, None));

    // Top Navy Header Band
    let header_rect = Polygon {
        rings: vec![vec![
            (printpdf::Point::new(Mm(0.0), Mm(247.0)), false),
            (printpdf::Point::new(Mm(210.0), Mm(247.0)), false),
            (printpdf::Point::new(Mm(210.0), Mm(297.0)), false),
            (printpdf::Point::new(Mm(0.0), Mm(297.0)), false),
        ]],
        mode: printpdf::path::PaintMode::Fill,
        winding_order: printpdf::path::WindingOrder::NonZero,
    };
    layer.set_fill_color(navy.clone());
    layer.add_polygon(header_rect);

    layer.set_fill_color(white.clone());
    layer.use_text(
        "PHARMACY PUBLIC INFORMATION QR",
        20.0,
        Mm(22.0),
        Mm(277.0),
        &font_bold,
    );
    layer.use_text(
        "Pharmacy Soochna QR  |  NOT a UPI / Payment QR (Bhugtan QR nahi hai)",
        11.0,
        Mm(22.0),
        Mm(261.0),
        &font_reg,
    );

    // Pharmacy Name & District
    layer.set_fill_color(navy.clone());
    let display_name = truncate_ascii(pharmacy_name, 46);
    layer.use_text(&display_name, 22.0, Mm(22.0), Mm(228.0), &font_bold);
    layer.set_fill_color(slate.clone());
    layer.use_text(
        &format!("District: {}, Uttar Pradesh", truncate_ascii(district, 40)),
        12.0,
        Mm(22.0),
        Mm(216.0),
        &font_reg,
    );

    // Green accent bar
    let accent_rect = Polygon {
        rings: vec![vec![
            (printpdf::Point::new(Mm(22.0), Mm(209.0)), false),
            (printpdf::Point::new(Mm(188.0), Mm(209.0)), false),
            (printpdf::Point::new(Mm(188.0), Mm(211.0)), false),
            (printpdf::Point::new(Mm(22.0), Mm(211.0)), false),
        ]],
        mode: printpdf::path::PaintMode::Fill,
        winding_order: printpdf::path::WindingOrder::NonZero,
    };
    layer.set_fill_color(green.clone());
    layer.add_polygon(accent_rect);

    // QR Code Frame (104x104 mm centered)
    let qr_box_size = 104.0f32;
    let qr_left = (210.0 - qr_box_size) / 2.0;
    let qr_bottom = 96.0f32;
    let frame_rect = Polygon {
        rings: vec![vec![
            (printpdf::Point::new(Mm(qr_left - 4.0), Mm(qr_bottom - 4.0)), false),
            (printpdf::Point::new(Mm(qr_left + qr_box_size + 4.0), Mm(qr_bottom - 4.0)), false),
            (printpdf::Point::new(Mm(qr_left + qr_box_size + 4.0), Mm(qr_bottom + qr_box_size + 4.0)), false),
            (printpdf::Point::new(Mm(qr_left - 4.0), Mm(qr_bottom + qr_box_size + 4.0)), false),
        ]],
        mode: printpdf::path::PaintMode::Stroke,
        winding_order: printpdf::path::WindingOrder::NonZero,
    };
    layer.set_outline_color(border_gray);
    layer.set_outline_thickness(1.5);
    layer.add_polygon(frame_rect);

    // Vector QR Modules
    let code = QrCode::with_error_correction_level(public_url.as_bytes(), EcLevel::M)
        .map_err(|e| ApiError::Internal(format!("PDF QR error: {}", e)))?;
    let w = code.width();
    let module_mm = qr_box_size / (w as f32);
    layer.set_fill_color(navy.clone());
    for y in 0..w {
        for x in 0..w {
            if code[(x, y)] == QrColor::Dark {
                let x0 = qr_left + (x as f32) * module_mm;
                let y1 = qr_bottom + qr_box_size - (y as f32) * module_mm;
                let y0 = y1 - module_mm;
                let sq = Polygon {
                    rings: vec![vec![
                        (printpdf::Point::new(Mm(x0), Mm(y0)), false),
                        (printpdf::Point::new(Mm(x0 + module_mm), Mm(y0)), false),
                        (printpdf::Point::new(Mm(x0 + module_mm), Mm(y1)), false),
                        (printpdf::Point::new(Mm(x0), Mm(y1)), false),
                    ]],
                    mode: printpdf::path::PaintMode::Fill,
                    winding_order: printpdf::path::WindingOrder::NonZero,
                };
                layer.add_polygon(sq);
            }
        }
    }

    // Instructions & Public URL
    layer.set_fill_color(navy.clone());
    layer.use_text(
        "Scan with any phone camera to view pharmacy details",
        13.0,
        Mm(33.0),
        Mm(80.0),
        &font_bold,
    );
    layer.set_fill_color(slate.clone());
    layer.use_text(
        "Kisi bhi phone camera se scan karke licence, pharmacist aur medicine availability dekhein",
        9.5,
        Mm(24.0),
        Mm(72.0),
        &font_reg,
    );

    layer.set_fill_color(green);
    layer.use_text(
        &truncate_ascii(public_url, 62),
        11.0,
        Mm(26.0),
        Mm(58.0),
        &font_bold,
    );

    layer.set_fill_color(slate);
    layer.use_text(
        &format!("Stock Last Updated (IST): {}", last_updated_ist),
        9.5,
        Mm(22.0),
        Mm(42.0),
        &font_reg,
    );
    layer.use_text(
        "Disclaimer: Information transparency page only. Not a government certification portal",
        8.5,
        Mm(22.0),
        Mm(28.0),
        &font_reg,
    );
    layer.use_text(
        "and not an online medicine store. Availability can change; please confirm before visiting.",
        8.5,
        Mm(22.0),
        Mm(22.0),
        &font_reg,
    );
    layer.use_text(
        "TIP: For Devanagari Hindi print poster, use the Print Poster button inside the dashboard.",
        8.0,
        Mm(22.0),
        Mm(14.0),
        &font_reg,
    );

    let mut out = Vec::new();
    doc.save(&mut BufWriter::new(&mut out))
        .map_err(|e| ApiError::Internal(format!("PDF save error: {}", e)))?;
    Ok(out)
}

fn truncate_ascii(s: &str, max_len: usize) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if c.is_ascii() && !c.is_control() { c } else { ' ' })
        .take(max_len)
        .collect();
    cleaned.trim().to_string()
}
