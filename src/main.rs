use chrono::{Datelike, Local};
use chrono_tz::America::New_York;
use std::{collections::HashSet, env, error::Error, fs, io, thread, time::Duration};

const YEAR: usize = 2026;

fn get_session_cookie() -> Result<String, env::VarError> {
    dotenv::dotenv().ok();
    return env::var("session");
}

fn files() -> Result<Vec<String>, io::Error> {
    fs::read_dir("./inputs")?
        .map(|entry| {
            entry.map(|e| {
                e.path()
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            })
        })
        .collect()
}

/// Ensures all input files from December first of year until end date same year are present, or fetches
///
/// # Arguments
///
/// - `end_day` (`u32`) - last date to fetch
///
/// # Returns
///
/// - `Result<(), Box<dyn Error>>` - Any errors created when fetching
///
///
/// # Examples
///
/// ```
///    let end = Local::now().with_timezone(&New_York).day();
///    let _ = fetch_inputs(end);
/// ```
fn fetch_inputs(end_day: u32) -> Result<(), Box<dyn Error>> {
    let end_day = end_day.clamp(1, 12);

    let present: HashSet<u32> = files()?.iter().filter_map(|f| f.parse().ok()).collect();

    let missing: Vec<u32> = (1..=end_day).filter(|d| !present.contains(d)).collect();
    if missing.is_empty() {
        return Ok(());
    }

    // Only needed once we know there is something to download
    let session = get_session_cookie()?;

    for day in missing {
        println!("Fetching {day}");
        thread::sleep(Duration::from_secs(1));
        let url = format!("https://adventofcode.com/{YEAR}/day/{day}/input");
        let body = ureq::get(&url)
            .header("Cookie", format!("session={session}"))
            .header(
                "User-Agent",
                "github.com/LumberKnot/advent_of_code_26 by jens.lucas@gmail.com",
            )
            .call()?
            .body_mut()
            .read_to_string()?;
        fs::write(format!("./inputs/{day}.txt"), body)?;
    }
    Ok(())
}
fn main() {
    let end = Local::now().with_timezone(&New_York).day();
    let _ = fetch_inputs(end);
}
