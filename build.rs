use std::{fmt::Write, fs, process::Command};

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if target_arch != "arm" {
        return;
    }

    let fonts = [
        (
            "small",
            "recovery/fonts/PlusJakartaSans-SemiBold.ttf",
            11.0f32,
        ),
        ("body", "recovery/fonts/PlusJakartaSans-Medium.ttf", 13.0),
        ("title", "recovery/fonts/PlusJakartaSans-SemiBold.ttf", 15.0),
    ];
    let mut font_header = String::from(
        "#ifndef RECOVERY_FONTS_H\n#define RECOVERY_FONTS_H\n#include <stdint.h>\n\
         typedef struct { uint32_t offset; uint8_t width, height; int8_t left, top; uint8_t advance; } recovery_glyph_t;\n\
         typedef struct { const recovery_glyph_t *glyphs; const uint8_t *bits; uint8_t line_height; } recovery_font_t;\n\
         enum { UI_FONT_SMALL, UI_FONT_BODY, UI_FONT_TITLE, UI_FONT_COUNT };\n",
    );
    let mut rust_fonts = String::from(
        "#[allow(dead_code)]\n\
         pub struct UiGlyph { pub offset: usize, pub width: u8, pub height: u8, pub left: i8, pub top: i8, pub advance: u8 }\n\
         #[allow(dead_code)]\n\
         pub struct UiFont { pub glyphs: &'static [UiGlyph], pub bits: &'static [u8], pub line_height: u8 }\n\
         #[allow(dead_code)]\n\
         pub const UI_FONT_SMALL: usize = 0;\n\
         #[allow(dead_code)]\n\
         pub const UI_FONT_BODY: usize = 1;\n\
         #[allow(dead_code)]\n\
         pub const UI_FONT_TITLE: usize = 2;\n",
    );
    let mut font_lines = Vec::new();
    for (name, path, size) in fonts {
        println!("cargo:rerun-if-changed={path}");
        let font = fontdue::Font::from_bytes(fs::read(path).unwrap(), Default::default()).unwrap();
        let line = font.horizontal_line_metrics(size).unwrap();
        let mut glyphs = String::new();
        let mut r_glyphs = String::new();
        let mut bits = Vec::new();
        for code in 0x20u8..=0x7e {
            let (metrics, coverage) = font.rasterize(char::from(code), size);
            let top = line.ascent.round() as i32 - metrics.ymin - metrics.height as i32;
            writeln!(
                glyphs,
                "    {{{}, {}, {}, {}, {}, {}}},",
                bits.len(),
                metrics.width,
                metrics.height,
                metrics.xmin,
                top,
                metrics.advance_width.round() as u8
            )
            .unwrap();
            writeln!(
                r_glyphs,
                "    UiGlyph {{ offset: {}, width: {}, height: {}, left: {}, top: {}, advance: {} }},",
                bits.len(), metrics.width, metrics.height, metrics.xmin, top,
                metrics.advance_width.round() as u8
            )
            .unwrap();
            bits.extend(coverage.chunks(2).map(|pair| {
                let low = u16::from(pair[0]) * 15 / 255;
                let high = pair
                    .get(1)
                    .copied()
                    .map_or(0, |value| u16::from(value) * 15 / 255);
                (low | high << 4) as u8
            }));
        }
        writeln!(
            font_header,
            "static const recovery_glyph_t recovery_glyphs_{name}[95] = {{\n{glyphs}}};"
        )
        .unwrap();
        writeln!(
            rust_fonts,
            "static UI_GLYPHS_{}: [UiGlyph; 95] = [\n{r_glyphs}];",
            name.to_uppercase()
        )
        .unwrap();
        writeln!(
            font_header,
            "static const uint8_t recovery_bits_{name}[] = {{"
        )
        .unwrap();
        writeln!(
            rust_fonts,
            "static UI_BITS_{}: &[u8] = &[",
            name.to_uppercase()
        )
        .unwrap();
        for (index, byte) in bits.iter().enumerate() {
            if index % 16 == 0 {
                font_header.push_str("    ");
                rust_fonts.push_str("    ");
            }
            write!(font_header, "0x{byte:02x},").unwrap();
            write!(rust_fonts, "0x{byte:02x},").unwrap();
            let sep = if index % 16 == 15 { '\n' } else { ' ' };
            font_header.push(sep);
            rust_fonts.push(sep);
        }
        writeln!(font_header, "\n}};").unwrap();
        writeln!(rust_fonts, "\n];").unwrap();
        font_lines.push((name, line.new_line_size.round() as u8));
    }
    font_header.push_str("static const recovery_font_t recovery_fonts[UI_FONT_COUNT] = {\n");
    rust_fonts.push_str("pub static UI_FONTS: [UiFont; 3] = [\n");
    for (name, line_height) in font_lines {
        writeln!(
            font_header,
            "    {{recovery_glyphs_{name}, recovery_bits_{name}, {line_height}}},"
        )
        .unwrap();
        let upper = name.to_uppercase();
        writeln!(
            rust_fonts,
            "    UiFont {{ glyphs: &UI_GLYPHS_{upper}, bits: UI_BITS_{upper}, line_height: {line_height} }},",
        )
        .unwrap();
    }
    font_header.push_str("};\n#endif\n");
    rust_fonts.push_str("];\n");
    fs::write(format!("{out_dir}/recovery_fonts.h"), font_header)
        .expect("failed to write recovery fonts");
    fs::write(format!("{out_dir}/ui_fonts.rs"), rust_fonts).expect("failed to write rust ui fonts");

    println!("cargo:rerun-if-changed=src/icon.png");
    let status = Command::new("npx")
        .args([
            "--yes",
            "--",
            "nwlink@1.0.0",
            "png-nwi",
            "src/icon.png",
            "target/icon.nwi",
        ])
        .status()
        .expect("failed to run nwlink png-nwi");
    assert!(status.success(), "nwlink png-nwi failed");

    for path in [
        "recovery/recovery.c",
        "recovery/display.h",
        "recovery/recovery_layout.h",
        "recovery/stm32h725xx.h",
        "recovery/recovery.ld",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }

    let obj_path = format!("{out_dir}/recovery.o");
    let elf_path = format!("{out_dir}/recovery.elf");
    let bin_path = format!("{out_dir}/recovery.bin");
    let map_path = format!("{out_dir}/recovery.map");

    let mut gcc = Command::new("arm-none-eabi-gcc");
    gcc.args([
        "-mcpu=cortex-m7",
        "-mthumb",
        "-mfloat-abi=soft",
        "-std=c11",
        "-Os",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-ffreestanding",
        "-fno-builtin",
        "-fno-stack-protector",
        "-fno-unwind-tables",
        "-fno-asynchronous-unwind-tables",
        "-fno-pic",
        "-fno-pie",
        "-ffunction-sections",
        "-fdata-sections",
        "-DSTM32H725xx",
        "-Irecovery",
        "-c",
    ]);
    gcc.arg(format!("-I{out_dir}"));
    if let Ok(val) = std::env::var("RECOVERY_PROGRAM_BOOT") {
        gcc.arg(format!("-DRECOVERY_PROGRAM_BOOT={val}"));
    }
    if let Ok(val) = std::env::var("RECOVERY_FINAL_BOOT0") {
        gcc.arg(format!("-DRECOVERY_FINAL_BOOT0={val}"));
    }
    if let Ok(val) = std::env::var("RECOVERY_FINAL_BOOT1") {
        gcc.arg(format!("-DRECOVERY_FINAL_BOOT1={val}"));
    }
    gcc.args(["recovery/recovery.c", "-o", &obj_path]);
    let gcc_status = gcc
        .status()
        .expect("failed to compile recovery.c");
    assert!(gcc_status.success(), "recovery.c compilation failed");

    let gcc_status = Command::new("arm-none-eabi-gcc")
        .args([
            "-mcpu=cortex-m7",
            "-mthumb",
            "-mfloat-abi=soft",
            "-nostdlib",
            "-nostartfiles",
            "-Wl,-T,recovery/recovery.ld",
            "-Wl,--gc-sections",
            &format!("-Wl,-Map,{map_path}"),
            &obj_path,
            "-o",
            &elf_path,
        ])
        .status()
        .expect("failed to run arm-none-eabi-gcc");
    assert!(
        gcc_status.success(),
        "arm-none-eabi-gcc failed for recovery.o"
    );

    let objcopy_status = Command::new("arm-none-eabi-objcopy")
        .args(["-O", "binary", &elf_path, &bin_path])
        .status()
        .expect("failed to run arm-none-eabi-objcopy");
    assert!(objcopy_status.success(), "arm-none-eabi-objcopy failed");

    let raw_recovery = fs::read(&bin_path).expect("failed to read recovery.bin");
    assert!(
        raw_recovery.len() <= 0x0003_0000,
        "recovery.bin exceeds 192 KiB limit: {} bytes",
        raw_recovery.len()
    );
}
