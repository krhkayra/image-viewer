
mod image_loader;
mod sidebar;
mod viewer;
mod settings;

use gtk::prelude::*;
use gtk::{Application, gio};

use std::cell::RefCell;
use std::rc::Rc;

use settings::Settings;

const APP_ID: &str = "org.example.ImageViewer";

fn main() {
    let settings = match Settings::load() {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!("Settings loading failed: {error}");
            Settings::default()
        }
    };

    let settings = Rc::new(RefCell::new(settings));

    let app = Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    let activate_settings = settings.clone();

    app.connect_activate(move |app| {
        viewer::build_window(
            app,
            None,
            activate_settings.clone(),
        );
    });

    let open_settings = settings.clone();

    app.connect_open(move |app, files, _hint| {
        if let Some(file) = files.first() {
            if let Some(path) = file.path() {
                viewer::build_window(
                    app,
                    Some(path),
                    open_settings.clone(),
                );
            } else {
                eprintln!("Only local image files are supported currently.");
            }
        }
    });

    app.run();
}

