use std::{fs, path::Path};

use crate::{game::GameStats};

const STATS_FILENAME: &str = "stats.json";

fn stats_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(STATS_FILENAME)
}

pub fn read_stats() -> GameStats {
    let path = stats_path();
    if !path.exists() {
        return GameStats::new();
    };

    let contents = fs::read_to_string(path).expect("Failed to read stats file");
    serde_json::from_str(&contents).expect("Failed to parse stats JSON")
}

pub fn write_stats(data: GameStats) {
    let json = serde_json::to_string_pretty(&data).expect("Failed to serialize data");
    let path = stats_path();
    fs::write(path, json).expect("Failed to write stats file");
}
