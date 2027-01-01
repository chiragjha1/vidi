use crate::models::{MeasurementType, Region};

pub fn measure_region(
    frame_rgb: &[u8],
    frame_width: usize,
    frame_height: usize,
    region: &Region,
    measurement_type: &MeasurementType,
) -> Result<f64, String> {
    if region.x + region.width > frame_width || region.y + region.height > frame_height {
        return Err(format!(
            "Region '{}' is outside frame bounds ({}x{})",
            region.name, frame_width, frame_height
        ));
    }

    let channel_offset = match measurement_type {
        MeasurementType::MeanRed => 0,
        MeasurementType::MeanGreen => 1,
        MeasurementType::MeanBlue => 2,
    };

    let mut sum: u64 = 0;
    let mut count: u64 = 0;

    for y in region.y..(region.y + region.height) {
        for x in region.x..(region.x + region.width) {
            let pixel_offset = (y * frame_width + x) * 3;
            let value = frame_rgb[pixel_offset + channel_offset] as u64;
            sum += value;
            count += 1;
        }
    }

    Ok(sum as f64 / count as f64)
}