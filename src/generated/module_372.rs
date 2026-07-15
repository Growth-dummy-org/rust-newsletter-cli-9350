// Auto-generated module 372 for Newsletter

pub const TAG_372: &str = "newsletter-372";

pub fn compute372(values: &[i64]) -> i64 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

pub fn classify372(weight: i64) -> &'static str {
    if weight == 0 {
        "empty"
    } else if weight > 100 {
        "heavy"
    } else {
        "light"
    }
}
