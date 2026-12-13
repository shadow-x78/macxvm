// MacXVM - wall clock (Apache-2.0)
// https://github.com/shadow-x78/macxvm

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
