#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! `deskcraft-app`: Standalone binary entrypoint.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

fn main() -> std::process::ExitCode {
    craft_biz_ui::app::main_with(
        deskcraft_app::default_db(),
        deskcraft_app::open,
        "desk_demo_seed",
    )
}
