/**
 * @file      main.rs
 * @brief     Application entry point.
 * @details   Configures the eframe native window and launches the ELICIO
 *            binary-analysis GUI.
 *
 * @copyright  (C) 2026 Manoel Augusto de Souza Serafim - Core Labs
 *             All rights reserved.
 *
 * @author     Manoel Serafim
 * @email      manoel.serafim@proton.me
 * @github     https://github.com/manoel-serafim
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */

mod analysis;
mod app;
mod constants;
mod export;
mod math;
mod metrics;
mod models;
mod palette;
mod ui;
mod padding;

use app::App;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ELICIO")
            .with_inner_size([1440.0, 880.0])
            .with_min_inner_size([900.0, 600.0]),
        follow_system_theme: false,
        default_theme:       eframe::Theme::Light,
        ..Default::default()
    };
    eframe::run_native(
        "ELICIO",
        native_options,
        Box::new(|_cc| Box::new(App::default())),
    )
}
