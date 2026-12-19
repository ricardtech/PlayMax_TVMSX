use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=VERSION");
    let raw = fs::read_to_string("VERSION")
        .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string());
    let ver = raw.trim();
    let parts: Vec<u32> = ver
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect();
    let code: u32 = match parts.as_slice() {
        [maj, min, pat, ..] => maj * 10000 + min * 100 + pat,
        [maj, min] => maj * 10000 + min * 100,
        [maj] => maj * 10000,
        _ => 80200,
    };
    println!("cargo:rustc-env=APP_VERSION={ver}");
    println!("cargo:rustc-env=APP_VERSION_CODE={code}");
}
