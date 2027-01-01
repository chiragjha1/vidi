use crate::models::{Comparison, FindRule, MeasurementType, Program, Region, Signal, StateRule};
use std::fs;

pub fn parse_file(path: &str) -> Result<Program, String> {
    let contents = fs::read_to_string(path).map_err(|e| format!("Failed to read {path}: {e}"))?;

    let mut program = Program {
        regions: Vec::new(),
        signals: Vec::new(),
        states: Vec::new(),
        print_durations: Vec::new(),
        find_rules: Vec::new(),
    };

    for (index, line) in contents.lines().enumerate() {
        let line_num = index + 1;
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "REGION" => {
                if parts.len() != 6 {
                    return Err(format!("Line {line_num}: REGION expects 5 arguments"));
                }
                let x = parts[2].parse::<usize>().map_err(|_| format!("Line {line_num}: invalid x"))?;
                let y = parts[3].parse::<usize>().map_err(|_| format!("Line {line_num}: invalid y"))?;
                let width = parts[4].parse::<usize>().map_err(|_| format!("Line {line_num}: invalid width"))?;
                let height = parts[5].parse::<usize>().map_err(|_| format!("Line {line_num}: invalid height"))?;

                if width == 0 || height == 0 {
                    return Err(format!("Line {line_num}: REGION width and height must be > 0"));
                }

                program.regions.push(Region {
                    name: parts[1].to_string(),
                    x,
                    y,
                    width,
                    height,
                });
            }
            "SIGNAL" => {
                if parts.len() != 4 {
                    return Err(format!("Line {line_num}: SIGNAL expects 3 arguments"));
                }
                let measurement_type = match parts[2] {
                    "MEAN_RED" => MeasurementType::MeanRed,
                    "MEAN_GREEN" => MeasurementType::MeanGreen,
                    "MEAN_BLUE" => MeasurementType::MeanBlue,
                    other => return Err(format!("Line {line_num}: unknown measurement '{other}'")),
                };

                program.signals.push(Signal {
                    name: parts[1].to_string(),
                    measurement_type,
                    region_name: parts[3].to_string(),
                });
            }
            "STATE" => {
                if parts.len() != 5 {
                    return Err(format!("Line {line_num}: STATE expects 4 arguments"));
                }
                let comparison = match parts[3] {
                    ">" => Comparison::GreaterThan,
                    "<" => Comparison::LessThan,
                    other => return Err(format!("Line {line_num}: invalid operator '{other}'")),
                };
                let threshold = parts[4].parse::<f64>().map_err(|_| format!("Line {line_num}: invalid threshold"))?;

                program.states.push(StateRule {
                    name: parts[1].to_string(),
                    signal_name: parts[2].to_string(),
                    comparison,
                    threshold,
                });
            }
            "PRINT" => {
                if parts.len() != 3 || parts[1] != "DURATION" {
                    return Err(format!("Line {line_num}: expected PRINT DURATION <state>"));
                }
                program.print_durations.push(parts[2].to_string());
            }
            "FIND" => {
                if parts.len() != 4 || parts[2] != "FOR" {
                    return Err(format!("Line {line_num}: expected FIND <state> FOR <seconds>s"));
                }
                let secs_str = parts[3]
                    .strip_suffix('s')
                    .ok_or_else(|| format!("Line {line_num}: duration must end with 's' (e.g. 4s)"))?;
                let secs = secs_str.parse::<u64>().map_err(|_| format!("Line {line_num}: invalid duration"))?;

                program.find_rules.push(FindRule {
                    state_name: parts[1].to_string(),
                    min_duration_ms: secs * 1000,
                });
            }
            unknown => {
                return Err(format!("Line {line_num}: unknown command '{unknown}'"));
            }
        }
    }

    Ok(program)
}