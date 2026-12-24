pub mod app;
pub mod ui;

use anyhow::Result;
use eframe::egui;

pub fn native_options() -> eframe::NativeOptions {
    #[cfg(not(target_os = "android"))]
    {
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1280.0, 820.0])
                .with_min_inner_size([420.0, 680.0])
                .with_title("SysArchX")
                .with_icon(load_icon()),
            ..Default::default()
        }
    }
    #[cfg(target_os = "android")]
    {
        eframe::NativeOptions::default()
    }
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> Result<()> {
    eframe::run_native(
        "SysArchX",
        native_options(),
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(app::SysArchXApp::new(cc)))
        }),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {e}"))?;
    Ok(())
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    let mut options = native_options();
    options.android_app = Some(app);
    if let Err(e) = eframe::run_native(
        "SysArchX",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(app::SysArchXApp::new(cc)))
        }),
    ) {
        eprintln!("eframe error: {e}");
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Try loading Inter/SF Pro and JetBrains/SF Mono from iOS-ASSETS (per requirement)
    let font_candidates = [
        "/home/lazaro/iOS-ASSETS/Core/Inter-Regular.ttf",
        "/home/lazaro/iOS-ASSETS/Core/SFUI.ttf",
        "/home/lazaro/iOS-ASSETS/Core/SFCompact.ttf",
    ];
    let bold_candidates = [
        "/home/lazaro/iOS-ASSETS/Core/Inter-Bold.ttf",
        "/home/lazaro/iOS-ASSETS/Core/SFUISymbols-Regular.otf",
    ];
    let mono_candidates = [
        "/home/lazaro/iOS-ASSETS/Core/JetBrainsMono-Regular.ttf",
        "/home/lazaro/iOS-ASSETS/Core/SFUIMono.ttf",
    ];

    let mut has_main = false;
    for path in font_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("main".to_owned(), egui::FontData::from_owned(bytes).into());
            has_main = true;
            break;
        }
    }
    let mut has_bold = false;
    for path in bold_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("main-bold".to_owned(), egui::FontData::from_owned(bytes).into());
            has_bold = true;
            break;
        }
    }
    let mut has_mono = false;
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("mono".to_owned(), egui::FontData::from_owned(bytes).into());
            has_mono = true;
            break;
        }
    }

    if has_main {
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "main".to_owned());
    }
    if has_bold {
        fonts.families.entry(egui::FontFamily::Name("bold".into())).or_default().insert(0, "main-bold".to_owned());
        fonts.families.entry(egui::FontFamily::Name("bold".into())).or_default().push("main".to_owned());
    } else if has_main {
        fonts.families.entry(egui::FontFamily::Name("bold".into())).or_default().insert(0, "main".to_owned());
    }
    if has_mono {
        fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "mono".to_owned());
    }

    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (egui::TextStyle::Heading, egui::FontId::new(24.0, egui::FontFamily::Proportional)),
        (egui::TextStyle::Name("heading2".into()), egui::FontId::new(18.0, egui::FontFamily::Proportional)),
        (egui::TextStyle::Body, egui::FontId::new(14.0, egui::FontFamily::Proportional)),
        (egui::TextStyle::Button, egui::FontId::new(14.0, egui::FontFamily::Proportional)),
        (egui::TextStyle::Small, egui::FontId::new(12.0, egui::FontFamily::Proportional)),
        (egui::TextStyle::Monospace, egui::FontId::new(13.0, egui::FontFamily::Monospace)),
    ].into();
    ctx.set_style(style);
}

#[cfg(not(target_os = "android"))]
fn load_icon() -> egui::IconData {
    // try generated icon
    let path = "/home/lazaro/SysArchX-Core/assets/icon.png";
    if let Ok(bytes) = std::fs::read(path) {
        if let Ok(img) = image::load_from_memory(&bytes) {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            return egui::IconData { rgba: rgba.into_raw(), width: w, height: h };
        }
    }
    // fallback: simple colored square
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            rgba[i] = 0x0D; rgba[i+1] = 0x11; rgba[i+2] = 0x17; rgba[i+3] = 255;
            let dx = x as f32 - 32.0; let dy = y as f32 - 32.0;
            let d = (dx*dx + dy*dy).sqrt();
            if d < 18.0 {
                rgba[i] = 0x2F; rgba[i+1] = 0x81; rgba[i+2] = 0xF7;
            }
        }
    }
    egui::IconData { rgba, width: size, height: size }
}
