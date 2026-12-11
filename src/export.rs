//! Writing PNG and ICO files.

use crate::model::IconSpec;
use crate::render;
use std::path::Path;

pub fn png_bytes(rgba: &[u8], w: u32, h: u32) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(rgba).map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf)
}

pub fn icon_png(spec: &IconSpec, size: u32) -> Result<Vec<u8>, String> {
    let pm = render::render(spec, size);
    png_bytes(&render::to_rgba(&pm), pm.width(), pm.height())
}

pub fn write_png(path: &Path, spec: &IconSpec, size: u32) -> Result<(), String> {
    let bytes = icon_png(spec, size)?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}

/// A 32-bit BMP image as stored inside an ICO (bottom-up, with an AND mask).
fn bmp_entry(rgba: &[u8], size: u32) -> Vec<u8> {
    let s = size as usize;
    let mask_row = s.div_ceil(32) * 4;
    let pixel_bytes = s * s * 4;
    let mask_bytes = mask_row * s;
    let mut out = Vec::with_capacity(40 + pixel_bytes + mask_bytes);
    let push32 = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    let push16 = |out: &mut Vec<u8>, v: u16| out.extend_from_slice(&v.to_le_bytes());
    push32(&mut out, 40);
    push32(&mut out, size);
    push32(&mut out, size * 2);
    push16(&mut out, 1);
    push16(&mut out, 32);
    push32(&mut out, 0);
    push32(&mut out, (pixel_bytes + mask_bytes) as u32);
    push32(&mut out, 0);
    push32(&mut out, 0);
    push32(&mut out, 0);
    push32(&mut out, 0);
    for y in (0..s).rev() {
        for x in 0..s {
            let i = (y * s + x) * 4;
            out.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
        }
    }
    for y in (0..s).rev() {
        let mut row = vec![0u8; mask_row];
        for x in 0..s {
            if rgba[(y * s + x) * 4 + 3] < 128 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend_from_slice(&row);
    }
    out
}

/// An ICO file holding the icon at every requested size
/// (BMP for small sizes, PNG for 256 so the file stays small).
pub fn ico_bytes(spec: &IconSpec, sizes: &[u32]) -> Result<Vec<u8>, String> {
    let mut sizes: Vec<u32> = sizes.iter().copied().filter(|s| (1..=256).contains(s)).collect();
    sizes.sort_unstable();
    sizes.dedup();
    if sizes.is_empty() {
        return Err("Pick at least one size for the ICO file.".into());
    }
    let mut images = Vec::new();
    for &s in &sizes {
        let pm = render::render(spec, s);
        let rgba = render::to_rgba(&pm);
        let data = if s >= 256 { png_bytes(&rgba, s, s)? } else { bmp_entry(&rgba, s) };
        images.push((s, data));
    }
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (s, data) in &images {
        let dim = if *s >= 256 { 0u8 } else { *s as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &images {
        out.extend_from_slice(data);
    }
    Ok(out)
}

pub fn write_ico(path: &Path, spec: &IconSpec, sizes: &[u32]) -> Result<(), String> {
    let bytes = ico_bytes(spec, sizes)?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}
