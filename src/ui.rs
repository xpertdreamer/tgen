use std::path::PathBuf;

use gtk::{
    gio, Application, ApplicationWindow, Builder, CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION, gdk::Display, prelude::GtkWindowExt};

const APPLICATION_WINDOW_NAME: &str = "tgen";
const STYLE_PATH: &str = "ui/style.css";
const UI_PATH: &str = "ui/tgen.ui";

fn find_asset(path: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(path));
            // TODO: other expected pathes like /usr/bin
        }
    }

    candidates.push(PathBuf::from(path));
    candidates.into_iter().find(|p| p.exists())
}

fn load_style() -> Result<(), String> {
    let path = find_asset(STYLE_PATH)
        .ok_or(format!("Provided '.css' file not found: {STYLE_PATH}"))?;

    let display = Display::default().ok_or("Could not connect to display")?;
    let file = gio::File::for_path(&path);

    let provider = CssProvider::new();
    provider.load_from_file(&file);

    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        STYLE_PROVIDER_PRIORITY_APPLICATION
    );

    Ok(())
}

fn load_window() -> ApplicationWindow {
    let builder: Builder = if let Some(path) = find_asset(UI_PATH) {
        Builder::from_file(path)
    } else {
        panic!("Provided '.ui' file not found: {UI_PATH}");
    };

    let window: ApplicationWindow = builder
        .object("application_window")
        .expect("Could not find matching 'application_window' in tgen.ui");

    window
}

pub fn build_ui(app: &Application) {
    if let Err(e) = load_style() {
        eprintln!("Error loading styles: {e}");
    }

    let window = load_window();

    window.set_application(Some(app));
    window.set_title(Some(APPLICATION_WINDOW_NAME));

    window.present();
}
