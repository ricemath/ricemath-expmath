//! Says if this processor has an x86-64 level.
//!
//! Use: `cpu v3` or `cpu v4`. The exit code is 0 when the processor has the level,
//! 1 when it has not, and 2 for a wrong argument. Build it with plain `rustc`.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_level(level: &str) -> Option<bool> {
    let v3 = std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe");
    match level {
        "v3" => Some(v3),
        "v4" => Some(
            v3 && std::arch::is_x86_feature_detected!("avx512f")
                && std::arch::is_x86_feature_detected!("avx512bw")
                && std::arch::is_x86_feature_detected!("avx512cd")
                && std::arch::is_x86_feature_detected!("avx512dq")
                && std::arch::is_x86_feature_detected!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_level(level: &str) -> Option<bool> {
    matches!(level, "v3" | "v4").then_some(false)
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has_level(&level) {
        Some(true) => println!("{level}: yes"),
        Some(false) => {
            println!("{level}: no");
            std::process::exit(1);
        }
        None => {
            eprintln!("use: cpu v3|v4");
            std::process::exit(2);
        }
    }
}
