//! Pomar para desktop. Interface imediata (egui): sem navegador, sem processo em segundo plano,
//! e só redesenha quando você mexe. Os dados ficam em um arquivo JSON no seu computador.
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod abas;
mod app;
mod paths;

fn main() -> eframe::Result<()> {
    // POMAR_ALTURA: só para capturas de tela (janela mais alta para ver a tela inteira)
    let alt = std::env::var("POMAR_ALTURA").ok().and_then(|a| a.parse::<f32>().ok()).unwrap_or(720.0);
    let larg = std::env::var("POMAR_LARGURA").ok().and_then(|a| a.parse::<f32>().ok()).unwrap_or(1040.0);
    let opts = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([larg, alt]).with_min_inner_size([520.0, 480.0]).with_title("Pomar").with_icon(eframe::egui::IconData { rgba: include_bytes!("../assets/icone-64.rgba").to_vec(), width: 64, height: 64 }),
        ..Default::default()
    };
    eframe::run_native("Pomar", opts, Box::new(|cc| Ok(Box::new(app::PomarApp::new(cc)))))
}
