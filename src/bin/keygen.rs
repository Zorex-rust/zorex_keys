use rand::Rng;
use zorex_keys::key::{is_format_ok, PREFIX};

fn rand_body(len: usize) -> String {
    const CH: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    (0..len).map(|_| CH[rng.gen_range(0..CH.len())] as char).collect()
}

fn main() {
    let count: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    for _ in 0..count {
        let mut k;
        loop {
            k = format!("{}{}", PREFIX, rand_body(9));
            if is_format_ok(&k) { break; }
        }
        println!("{k}");
    }
}
