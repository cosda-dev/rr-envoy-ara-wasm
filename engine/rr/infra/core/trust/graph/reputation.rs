pub fn update_reputation(current: f32, delta: f32) -> f32 {
    let updated = current + delta;
    if updated < 0.0 {
        0.0
    } else if updated > 1.0 {
        1.0
    } else {
        updated
    }
}
