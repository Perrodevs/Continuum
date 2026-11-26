use sha2::{Digest, Sha256};
use std::fmt::Write;

pub fn digest(bytes: impl AsRef<[u8]>) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes.as_ref()) {
        write!(&mut hex, "{byte:02x}").expect("writing to a String cannot fail");
    }
    hex
}

pub fn digest_file(path: &std::path::Path) -> crate::db::Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).map_err(|_| "Cannot read integrity file.")?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|_| "Cannot read integrity file.")?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    let mut hex = String::with_capacity(64);
    for byte in hasher.finalize() {
        write!(&mut hex, "{byte:02x}").expect("writing to String");
    }
    Ok(hex)
}
