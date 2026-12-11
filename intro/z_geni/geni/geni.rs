use rand::Rng;

const CHARACTER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

fn create_geni(long: usize) -> String {
    let mut geni = rand::rng();

    (0..long)
        .map(|_| {
            let apalah = geni.random_range(0..CHARACTER.len());
            CHARACTER[apalah] as char
        })
        .collect()
}

fn main() {
    let key = format!("sk_{}", create_geni(24));
    println!("API key: {}", key);
}