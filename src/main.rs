use gtk::{gio::prelude::{ApplicationExt, ApplicationExtManual}, *};

mod ui;

fn main() -> glib::ExitCode {
    if gtk::init().is_err() {
        eprintln!("Cannot initialize gtk application");
        return glib::ExitCode::FAILURE;
    }

    let app = Application::builder().application_id("org.gtk.Tgen").build();

    app.connect_activate(ui::build_ui);

    app.run()
}
