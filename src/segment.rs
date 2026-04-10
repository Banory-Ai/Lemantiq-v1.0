use serde::Deserialize;
use std::io::BufRead;

#[derive(Deserialize)]
pub struct Segment {
    pub path: String,
    pub page: u32,
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}

pub fn read_segments<R: BufRead>(r: R) -> impl Iterator<Item = Segment> {
    r.lines().filter_map(|l| l.ok()).filter_map(|l| serde_json::from_str(&l).ok())
}