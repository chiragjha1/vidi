use crate::models::{Program, Region};
use crate::sensor;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::process::{Command, Stdio};

const FRAME_WIDTH: usize = 640;
const FRAME_HEIGHT: usize = 360;
const FRAME_SIZE_BYTES: usize = FRAME_WIDTH * FRAME_HEIGHT * 3; // 691,200 bytes
const FRAME_DURATION_MS: u64 = 40; // 25 fps

pub fn scan_video(program: &Program, video_path: &str, csv_path: &str) -> Result<(), String> {
    // Build a quick lookup map from region name -> Region
    let region_map: HashMap<&str, &Region> = program
        .regions
        .iter()
        .map(|r| (r.name.as_str(), r))
        .collect();

    // Check that every SIGNAL points to a real REGION before starting FFmpeg
    for signal in &program.signals {
        if !region_map.contains_key(signal.region_name.as_str()) {
            return Err(format!(
                "Signal '{}' references undefined region '{}'",
                signal.name, signal.region_name
            ));
        }
    }

    // Start FFmpeg and stream raw RGB24 frames to stdout
    let mut child = Command::new("ffmpeg")
        .args([
            "-v", "error",
            "-i", video_path,
            "-f", "rawvideo",
            "-pix_fmt", "rgb24",
            "-",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start ffmpeg: {e}"))?;

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Failed to capture ffmpeg stdout".to_string())?;

    // Open output CSV file and write header
    let file = File::create(csv_path).map_err(|e| format!("Failed to create {csv_path}: {e}"))?;
    let mut writer = BufWriter::new(file);

    write!(writer, "frame,time_ms").map_err(|e| e.to_string())?;
    for signal in &program.signals {
        write!(writer, ",{}", signal.name).map_err(|e| e.to_string())?;
    }
    writeln!(writer).map_err(|e| e.to_string())?;

    // One reusable buffer for a single 640x360 RGB24 frame
    let mut buffer = vec![0u8; FRAME_SIZE_BYTES];
    let mut frame_index: u64 = 0;

    loop {
        match stdout.read_exact(&mut buffer) {
            Ok(()) => {
                let time_ms = frame_index * FRAME_DURATION_MS;
                write!(writer, "{},{}", frame_index, time_ms).map_err(|e| e.to_string())?;

                for signal in &program.signals {
                    let region = region_map[signal.region_name.as_str()];
                    let mean = sensor::measure_region(
                        &buffer,
                        FRAME_WIDTH,
                        FRAME_HEIGHT,
                        region,
                        &signal.measurement_type,
                    )?;
                    write!(writer, ",{:.2}", mean).map_err(|e| e.to_string())?;
                }
                writeln!(writer).map_err(|e| e.to_string())?;
                frame_index += 1;
            }
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                // Reached the end of the video stream cleanly
                break;
            }
            Err(e) => {
                return Err(format!("Error reading frame {frame_index}: {e}"));
            }
        }
    }

    writer.flush().map_err(|e| e.to_string())?;
    let status = child.wait().map_err(|e| format!("ffmpeg wait error: {e}"))?;
    if !status.success() {
        return Err(format!("ffmpeg exited with status: {status}"));
    }

    println!("Scanned {frame_index} frames into {csv_path}");
    Ok(())
}