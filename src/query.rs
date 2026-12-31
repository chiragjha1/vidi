use crate::models::{Comparison, Observation, Program, StateRule};
use std::collections::HashMap;
use std::fs;

const FRAME_DURATION_MS: u64 = 40;

pub fn load_csv(path: &str) -> Result<Vec<Observation>, String> {
    let contents = fs::read_to_string(path).map_err(|e| format!("Failed to read {path}: {e}"))?;
    let mut lines = contents.lines();

    let header = lines
        .next()
        .ok_or_else(|| "CSV file is empty".to_string())?;
    let columns: Vec<&str> = header.split(',').map(|s| s.trim()).collect();

    if columns.len() < 3 || columns[0] != "frame" || columns[1] != "time_ms" {
        return Err(format!("Invalid CSV header: '{header}'"));
    }

    let mut observations = Vec::new();

    for (i, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_num = i + 2;
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if parts.len() != columns.len() {
            return Err(format!("CSV line {line_num}: expected {} columns", columns.len()));
        }

        let frame_number = parts[0]
            .parse::<u64>()
            .map_err(|_| format!("CSV line {line_num}: invalid frame number"))?;
        let timestamp_ms = parts[1]
            .parse::<u64>()
            .map_err(|_| format!("CSV line {line_num}: invalid time_ms"))?;

        let mut values = HashMap::new();
        for col_idx in 2..columns.len() {
            let val = parts[col_idx]
                .parse::<f64>()
                .map_err(|_| format!("CSV line {line_num}: invalid number for '{}'", columns[col_idx]))?;
            values.insert(columns[col_idx].to_string(), val);
        }

        observations.push(Observation {
            frame_number,
            timestamp_ms,
            values,
        });
    }

    Ok(observations)
}

fn rule_matches(rule: &StateRule, obs: &Observation) -> bool {
    let Some(&val) = obs.values.get(&rule.signal_name) else {
        return false;
    };
    match rule.comparison {
        Comparison::GreaterThan => val > rule.threshold,
        Comparison::LessThan => val < rule.threshold,
    }
}

pub fn run_query(program: &Program, csv_path: &str) -> Result<(), String> {
    let observations = load_csv(csv_path)?;

    // Classify every frame into a state name (or "unknown")
    let mut frame_states: Vec<(&Observation, String)> = Vec::new();
    for obs in &observations {
        let mut matched_name: Option<String> = None;
        let mut match_count = 0;

        for rule in &program.states {
            if rule_matches(rule, obs) {
                match_count += 1;
                matched_name = Some(rule.name.clone());
            }
        }

        let state = if match_count == 1 {
            matched_name.unwrap()
        } else {
            "unknown".to_string()
        };
        frame_states.push((obs, state));
    }

    // PRINT DURATION
    let mut totals_ms: HashMap<&str, u64> = HashMap::new();
    for (_, state) in &frame_states {
        *totals_ms.entry(state.as_str()).or_insert(0) += FRAME_DURATION_MS;
    }

    for state_name in &program.print_durations {
        let ms = totals_ms.get(state_name.as_str()).copied().unwrap_or(0);
        println!("DURATION {}: {:.2}s ({} ms)", state_name, ms as f64 / 1000.0, ms);
    }

    // FIND <state> FOR <duration>
    for find in &program.find_rules {
        let mut intervals: Vec<(u64, u64)> = Vec::new();
        let mut current_start: Option<u64> = None;

        for (obs, state) in &frame_states {
            if state == &find.state_name {
                if current_start.is_none() {
                    current_start = Some(obs.timestamp_ms);
                }
            } else if let Some(start) = current_start.take() {
                let end = obs.timestamp_ms;
                if end - start >= find.min_duration_ms {
                    intervals.push((start, end));
                }
            }
        }

        // Don't forget an interval that reaches the very end of the file!
        if let Some(start) = current_start {
            if let Some((last_obs, _)) = frame_states.last() {
                let end = last_obs.timestamp_ms + FRAME_DURATION_MS;
                if end - start >= find.min_duration_ms {
                    intervals.push((start, end));
                }
            }
        }

        println!(
            "FIND {} FOR {}s: {} match(es)",
            find.state_name,
            find.min_duration_ms / 1000,
            intervals.len()
        );
        for (start, end) in intervals {
            println!("  {:.2}s to {:.2}s", start as f64 / 1000.0, end as f64 / 1000.0);
        }
    }

    Ok(())
}