pub struct Fnv(u64);

impl Fnv {
    pub fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }

    pub fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= *b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }

    pub fn finish(&self) -> u64 {
        self.0
    }
}

pub fn short_hash(h: u64) -> String {
    format!("{h:016x}")
}

pub fn fnv(bytes: &[u8]) -> u64 {
    let mut h = Fnv::new();
    h.write(bytes);
    h.finish()
}

pub fn hash8(bytes: &[u8]) -> String {
    short_hash(fnv(bytes))[..8].to_string()
}

pub fn css_owner_hash(kind: &str, name: &str) -> String {
    let mut h = Fnv::new();
    h.write(kind.as_bytes());
    h.write(b":");
    h.write(name.as_bytes());
    short_hash(h.finish())
}

pub fn css_owner(kind: &str, name: &str) -> String {
    format!("s{}", &css_owner_hash(kind, name)[..6])
}
