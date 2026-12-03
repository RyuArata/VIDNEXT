mod config;
mod cropper;
mod mpv_player;
mod scanner;
mod theme;
mod thumbnails;
mod ui;

use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4::CssProvider;

const APP_ID: &str = "id.ryuarata.Vidnext";

fn main() -> gtk4::glib::ExitCode {
    let app = gtk4::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|_| {
        if let Some(settings) = gtk4::Settings::default() {
            settings.set_gtk_application_prefer_dark_theme(true);
        }
        let provider = CssProvider::new();
        provider.load_from_string(theme::APP_CSS);
        if let Some(display) = Display::default() {
            gtk4::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
    });

    app.connect_activate(|app| {
        ui::build_ui(app);
    });

    app.run()
}
