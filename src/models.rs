 use std::collections::HashMap;
 
 pub struct Region {
    pub name: String,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
 }

 pub enum MeasurementType {
    MeanRed,
    MeanGreen,
    MeanBlue,
 }

 pub struct Signal {
    pub name: String,
    pub measurement_type: MeasurementType,
    pub region_name: String
 }

 pub enum Comparison{
    GreaterThan,
    LessThan,
 }

 pub struct StateRule{
    pub name: String,
    pub signal_name: String,
    pub comparison: Comparison,
    pub threshold: f64
 }

 pub struct Observation{
    pub frame_number: u64,
    pub timestamp_ms: u64,
    pub values: HashMap<String, f64>
 }

 