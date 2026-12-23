use std::{fs, io, path::Path};

use crate::game::{GameError, GameStats};

const STATS_FILENAME: &str = "stats.json";

fn stats_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(STATS_FILENAME)
}

pub fn read_stats() -> Result<GameStats, io::Error> {
    let path = stats_path();
    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Stats file not found",
        ));
    };

    let contents = fs::read_to_string(path)?;
    serde_json::from_str(&contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub fn write_stats(data: GameStats) -> Result<String, GameError> {
    let json = serde_json::to_string_pretty(&data)?;
    let path = stats_path();
    fs::write(path, json)?;
    Ok(String::from("Success"))
}
