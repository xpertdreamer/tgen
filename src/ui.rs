use gtk::{Application, ApplicationWindow, prelude::GtkWindowExt};

const APPLICATION_WINDOW_NAME: &str = "tgen";

pub fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title(APPLICATION_WINDOW_NAME)
        .build();

    window.present();
}
