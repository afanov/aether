use std::{env, fs, io::Cursor, path::PathBuf, process::Command};

const ICON: &str = "assets/icon.png";
const SIDE: u32 = 96;
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "none" {
        println!("cargo::rerun-if-changed={ICON}");
        let icon = out.join("icon.wp2icon");
        fs::write(&icon, encode_icon()).unwrap();
        println!("cargo::rustc-env=WP2_ICON={}", icon.display());
    } else {
        for dir in ["sim", "sdk/cmf-wp2-app", "fw/wp2-core"] {
            println!("cargo::rerun-if-changed=../../../.sdk/cmf-watch-sdk/{dir}");
        }
        let lib = build_simulator(out.join("sim"));
        println!("cargo::rustc-link-search=native={}", lib.display());
        println!("cargo::rustc-link-arg-bins=-Wl,-rpath,{}", lib.display());
    }
}

fn build_simulator(target_dir: PathBuf) -> PathBuf {
    let status = Command::new(env::var_os("CARGO").unwrap())
        .args(["build", "--release", "--quiet", "--target-dir"])
        .arg(&target_dir)
        .current_dir("../../../.sdk/cmf-watch-sdk/sim")
        .env("CARGO_ENCODED_RUSTFLAGS", "")
        // This builds an external workspace. Keep Aether's Clippy invocation in Aether.
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .status()
        .unwrap();
    assert!(status.success(), "failed to build the simulator");
    target_dir.join("release")
}

fn encode_icon() -> Vec<u8> {
    let png = fs::read(ICON).unwrap();
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!(
        (info.width, info.height, info.color_type, info.bit_depth),
        (SIDE, SIDE, png::ColorType::Rgba, png::BitDepth::Eight),
        "{ICON} must be a {SIDE}x{SIDE} 8-bit RGBA PNG"
    );

    let size = SIDE * SIDE * 3;
    let mut icon = Vec::with_capacity(16 + size as usize);
    icon.extend_from_slice(b"WP2I\x01\x05");
    for v in [SIDE as u16, SIDE as u16, 0] {
        icon.extend_from_slice(&v.to_le_bytes());
    }
    icon.extend_from_slice(&size.to_le_bytes());

    for (i, px) in rgba.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (i % SIDE as usize, i / SIDE as usize);
        let t = (BAYER[(y & 3) * 4 + (x & 3)] as f64 + 0.5) / 16.0;
        let q = |v: u8, max: u16| ((v as f64 * max as f64 / 255.0 + t) as u16).min(max);
        let rgb565 = if px[3] == 0 { 0 } else { q(px[0], 31) << 11 | q(px[1], 63) << 5 | q(px[2], 31) };
        icon.extend_from_slice(&rgb565.to_le_bytes());
        icon.push(px[3]);
    }
    icon
}
