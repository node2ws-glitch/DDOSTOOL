use std::{fs, path::Path};

fn main() {
    // Tauri's Windows resource compiler requires src-tauri/icons/icon.ico.
    // Generate a tiny valid fallback icon so clean CI checkouts can build.
    let icon_dir = Path::new("icons");
    let icon_path = icon_dir.join("icon.ico");
    if !icon_path.exists() {
        fs::create_dir_all(icon_dir).expect("failed to create icons directory");
        let mut ico: Vec<u8> = vec![
            0, 0, 1, 0, 1, 0, // ICONDIR: one image
            1, 1, 0, 0, 1, 0, 32, 0, // ICONDIRENTRY
            48, 0, 0, 0, 22, 0, 0, 0, // image size and offset
            40, 0, 0, 0, // BITMAPINFOHEADER size
            1, 0, 0, 0, // width
            2, 0, 0, 0, // doubled height (XOR + AND)
            1, 0, 32, 0, // planes, bit count
            0, 0, 0, 0, // compression
            4, 0, 0, 0, // image size
            0, 0, 0, 0, 0, 0, 0, 0, // pixels per meter
            0, 0, 0, 0, 0, 0, 0, 0, // palette fields
            255, 190, 40, 255, // blue BGRA pixel
            0, 0, 0, 0, // AND mask row
        ];
        // Keep the exact ICO payload length explicit for resource compilers.
        debug_assert_eq!(ico.len(), 70);
        fs::write(&icon_path, &ico).expect("failed to write fallback Windows icon");
        ico.clear();
    }
    println!("cargo:rerun-if-changed=icons/icon.ico");
    tauri_build::build()
}
