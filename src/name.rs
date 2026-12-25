use std::hash::{BuildHasher, RandomState};

pub fn random_name() -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let seed = RandomState::new();
    let pick = |i: usize, n: usize| (seed.hash_one(i) % n as u64) as usize;
    let len = 12 + pick(0, 13);
    (1..=len)
        .map(|i| CHARS[pick(i, CHARS.len())] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::random_name;

    #[test]
    fn names_are_random_alphanumeric() {
        let (a, b) = (random_name(), random_name());
        assert_ne!(a, b);
        for name in [a, b] {
            assert!((12..=24).contains(&name.len()));
            assert!(name.chars().all(|c| c.is_ascii_alphanumeric()));
        }
    }
}
