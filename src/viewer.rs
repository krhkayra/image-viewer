
use gtk::cairo::Filter;
use gtk::prelude::*;
use gtk::{
    Application,
    ApplicationWindow,
    Box as GtkBox,
    DrawingArea,
    EventControllerKey,
    EventControllerScroll,
    EventControllerScrollFlags,
    FileChooserAction,
    FileChooserNative,
    FileFilter,
    GestureDrag,
    Label,
    Orientation,
};

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::image_loader;
use crate::settings::Settings;
use crate::sidebar;

struct ViewerState {
    surface: Option<gtk::cairo::ImageSurface>,
    image_width: f64,
    image_height: f64,

    zoom: f64,
    pan_x: f64,
    pan_y: f64,

    rotation: i32,

    files: Vec<PathBuf>,
    current_index: usize,
}

fn update_status(label: &Label, state: &ViewerState) {
    let filename = state
        .files
        .get(state.current_index)
        .and_then(|path| path.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("No image");

    label.set_text(&format!(
        "{filename}  |  {} × {}  |  Zoom: {:.0}%  |  Rotation: {}°",
        state.image_width as u32,
        state.image_height as u32,
        state.zoom * 100.0,
        state.rotation,
    ));
}

fn collect_images(path: &Path) -> (Vec<PathBuf>, usize) {
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));

    let mut files = Vec::new();

    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let file_path = entry.path();

            if !file_path.is_file() {
                continue;
            }

            let supported = file_path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp" | "bmp"
                    )
                })
                .unwrap_or(false);

            if supported {
                files.push(file_path);
            }
        }
    }

    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    let target = fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf());

    let current_index = files.iter().position(|file| {
        fs::canonicalize(file)
            .unwrap_or_else(|_| file.clone())
            == target
    });

    let index = match current_index {
        Some(index) => index,
        None => {
            files.push(path.to_path_buf());
            files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

            files
                .iter()
                .position(|file| file == path)
                .unwrap_or(0)
        }
    };

    (files, index)
}

pub fn build_window(
    app: &Application,
    path: Option<PathBuf>,
    settings: Rc<RefCell<Settings>>,
) {
    let (files, current_index) = match &path {
        Some(path) => collect_images(path),
        None => (Vec::new(), 0),
    };

    let state = Rc::new(RefCell::new(ViewerState {
        surface: None,
        image_width: 0.0,
        image_height: 0.0,

        zoom: 1.0,
        pan_x: 0.0,
        pan_y: 0.0,

        rotation: 0,

        files,
        current_index,
    }));

    // Load initial image.
    if let Some(path) = path {
        match image_loader::load_image(&path) {
            Ok(image) => {
                let mut state = state.borrow_mut();

                state.image_width = image.width as f64;
                state.image_height = image.height as f64;
                state.surface = Some(image.surface);
            }

            Err(error) => {
                eprintln!("Image loading failed: {error}");
            }
        }
    }

    // Main drawing area.
    let area = DrawingArea::new();

    area.set_content_width(900);
    area.set_content_height(650);
    area.set_hexpand(true);
    area.set_vexpand(true);

    // Image rendering.
    let draw_state = state.clone();

    area.set_draw_func(move |_, cr, width, height| {
        let state = draw_state.borrow();

        let Some(surface) = &state.surface else {
            return;
        };

        if state.image_width <= 0.0 || state.image_height <= 0.0 {
            return;
        }

        let rotated = state.rotation % 180 != 0;

        let display_width = if rotated {
            state.image_height
        } else {
            state.image_width
        };

        let display_height = if rotated {
            state.image_width
        } else {
            state.image_height
        };

        let fit_x = width as f64 / display_width;
        let fit_y = height as f64 / display_height;

        let scale = fit_x.min(fit_y) * state.zoom;

        let _ = cr.save();

        cr.translate(
            width as f64 / 2.0 + state.pan_x,
            height as f64 / 2.0 + state.pan_y,
        );

        cr.rotate((state.rotation as f64).to_radians());
        cr.scale(scale, scale);

        let _ = cr.set_source_surface(
            surface,
            -state.image_width / 2.0,
            -state.image_height / 2.0,
        );

        cr.source().set_filter(Filter::Bilinear);

        let _ = cr.paint();
        let _ = cr.restore();
    });

    // Status bar.
    let status = Label::new(None);

    status.set_xalign(0.0);
    status.set_ellipsize(gtk::pango::EllipsizeMode::End);
    status.set_margin_start(10);
    status.set_margin_end(10);
    status.set_margin_top(6);
    status.set_margin_bottom(6);
    status.add_css_class("statusbar");

    {
        let state = state.borrow();
        update_status(&status, &state);
    }

    // Initial interface visibility.
    let initial_sidebar_visible = settings.borrow().sidebar_visible;
    let initial_status_visible = settings.borrow().status_bar_visible;

    let initial_panel_visible =
        initial_sidebar_visible || initial_status_visible;

    status.set_visible(initial_status_visible);

    // Mouse wheel zoom.
    let scroll = EventControllerScroll::new(
        EventControllerScrollFlags::VERTICAL,
    );

    let scroll_state = state.clone();
    let scroll_area = area.clone();
    let scroll_status = status.clone();
    let scroll_settings = settings.clone();

    scroll.connect_scroll(move |_, _, dy| {
        let zoom_step = scroll_settings.borrow().zoom_step;

        let zoom_step = if zoom_step.is_finite() && zoom_step > 1.0 {
            zoom_step
        } else {
            1.1
        };

        let mut state = scroll_state.borrow_mut();

        let factor = if dy < 0.0 {
            zoom_step
        } else {
            1.0 / zoom_step
        };

        state.zoom = (state.zoom * factor).clamp(0.05, 20.0);

        drop(state);

        {
            let state = scroll_state.borrow();
            update_status(&scroll_status, &state);
        }

        scroll_area.queue_draw();

        gtk::glib::Propagation::Stop
    });

    area.add_controller(scroll);

    // Mouse drag / pan.
    let drag = GestureDrag::new();

    let drag_start = Rc::new(RefCell::new((0.0, 0.0)));

    let start_state = state.clone();
    let start_position = drag_start.clone();

    drag.connect_drag_begin(move |_, _, _| {
        let state = start_state.borrow();

        *start_position.borrow_mut() = (
            state.pan_x,
            state.pan_y,
        );
    });

    let update_state = state.clone();
    let update_position = drag_start.clone();
    let drag_area = area.clone();

    drag.connect_drag_update(move |_, dx, dy| {
        let start = *update_position.borrow();

        let mut state = update_state.borrow_mut();

        state.pan_x = start.0 + dx;
        state.pan_y = start.1 + dy;

        drop(state);

        drag_area.queue_draw();
    });

    area.add_controller(drag);

    // Main window.
    let (window_width, window_height, start_fullscreen) = {
        let settings = settings.borrow();

        (
            settings.window_width,
            settings.window_height,
            settings.start_fullscreen,
        )
    };

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Image Viewer")
        .default_width(window_width.max(400))
        .default_height(window_height.max(300))
        .build();

    // Sidebar.
    let sidebar_visible = Rc::new(Cell::new(initial_panel_visible));

    let sidebar_state = state.clone();
    let sidebar_area = area.clone();
    let sidebar_status = status.clone();
    let weak_window = window.downgrade();

    let (sidebar_widget, sidebar_list) = sidebar::build_sidebar(
        &state.borrow().files,
        move |index| {
            let path = {
                let state = sidebar_state.borrow();
                state.files.get(index).cloned()
            };

            let Some(path) = path else {
                return;
            };

            match image_loader::load_image(&path) {
                Ok(image) => {
                    let mut state = sidebar_state.borrow_mut();

                    state.surface = Some(image.surface);
                    state.image_width = image.width as f64;
                    state.image_height = image.height as f64;

                    state.zoom = 1.0;
                    state.pan_x = 0.0;
                    state.pan_y = 0.0;
                    state.rotation = 0;

                    state.current_index = index;

                    drop(state);

                    if let Some(window) = weak_window.upgrade() {
                        let filename = path
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or("Image Viewer");

                        window.set_title(Some(
                            &format!("{filename} — Image Viewer")
                        ));
                    }

                    {
                        let state = sidebar_state.borrow();
                        update_status(&sidebar_status, &state);
                    }

                    sidebar_area.queue_draw();
                }

                Err(error) => {
                    eprintln!("Image loading failed: {error}");
                }
            }
        },
    );

    sidebar_widget.set_visible(initial_sidebar_visible);

    // Main horizontal layout.
    let layout = GtkBox::new(Orientation::Horizontal, 0);

    layout.append(&sidebar_widget);
    layout.append(&area);

    // Root vertical layout.
    let root = GtkBox::new(Orientation::Vertical, 0);

    root.append(&layout);
    root.append(&status);

    window.set_child(Some(&root));

    // Settings window.
    let settings_window: Rc<RefCell<Option<gtk::Window>>> =
        Rc::new(RefCell::new(None));

    // Keyboard controls.
    let keyboard = EventControllerKey::new();

    let key_state = state.clone();
    let key_area = area.clone();
    let key_window = window.clone();
    let key_sidebar = sidebar_widget.clone();
    let key_sidebar_list = sidebar_list.clone();
    let key_status = status.clone();
    let key_settings = settings.clone();

    let key_settings_window = settings_window.clone();

    let fullscreen_state = Rc::new(Cell::new(false));
    let key_fullscreen = fullscreen_state.clone();
    let key_sidebar_visible = sidebar_visible.clone();

    keyboard.connect_key_pressed(move |_, keyval, _, modifiers| {
        let character = keyval.to_unicode();

        // Open image using the native file chooser.
        if matches!(character, Some('o') | Some('O')) {
            let dialog = FileChooserNative::new(
                Some("Open Image"),
                Some(&key_window),
                FileChooserAction::Open,
                Some("Open"),
                Some("Cancel"),
            );

            let filter = FileFilter::new();
            filter.set_name(Some("Supported images"));

            filter.add_mime_type("image/jpeg");
            filter.add_mime_type("image/png");
            filter.add_mime_type("image/webp");
            filter.add_mime_type("image/bmp");

            dialog.add_filter(&filter);

            let image_state = key_state.clone();
            let image_area = key_area.clone();
            let image_status = key_status.clone();
            let image_window = key_window.clone();
            let image_sidebar_list = key_sidebar_list.clone();

            dialog.connect_response(move |dialog, response| {
                if response == gtk::ResponseType::Accept {
                    if let Some(file) = dialog.file() {
                        if let Some(path) = file.path() {
                            match image_loader::load_image(&path) {
                                Ok(image) => {
                                    // Collect images from the selected image's directory.
                                    let (files, index) = collect_images(&path);

                                    // Update viewer state.
                                    {
                                        let mut state = image_state.borrow_mut();

                                        state.surface = Some(image.surface);
                                        state.image_width = image.width as f64;
                                        state.image_height = image.height as f64;

                                        state.zoom = 1.0;
                                        state.pan_x = 0.0;
                                        state.pan_y = 0.0;
                                        state.rotation = 0;

                                        state.files = files;
                                        state.current_index = index;
                                    }

                                    // Read the updated image list.
                                    let (files, current_index) = {
                                        let state = image_state.borrow();

                                        (
                                            state.files.clone(),
                                            state.current_index,
                                        )
                                    };

                                    // Replace the old sidebar contents.
                                    sidebar::refresh_sidebar(
                                        &image_sidebar_list,
                                        &files,
                                    );

                                    // Select the newly opened image.
                                    if let Some(row) = image_sidebar_list
                                        .row_at_index(current_index as i32)
                                    {
                                        image_sidebar_list.select_row(Some(&row));
                                    }

                                    // Update window title.
                                    let filename = path
                                        .file_name()
                                        .and_then(|name| name.to_str())
                                        .unwrap_or("Image Viewer");

                                    image_window.set_title(Some(
                                        &format!("{filename} — Image Viewer")
                                    ));

                                    // Update status bar.
                                    {
                                        let state = image_state.borrow();
                                        update_status(&image_status, &state);
                                    }

                                    // Redraw image.
                                    image_area.queue_draw();
                                }

                                Err(error) => {
                                    eprintln!("Image loading failed: {error}");
                                }
                            }
                        }
                    }
                }

                dialog.destroy();
            });

            dialog.show();

            return gtk::glib::Propagation::Stop;
        }

        // Open settings.
        if matches!(character, Some('s') | Some('S')) {
            let existing = key_settings_window.borrow().clone();

            if let Some(existing) = existing {
                existing.present();
            } else {
                let settings_ref = key_settings.clone();
                let sidebar_ref = key_sidebar.clone();
                let status_ref = key_status.clone();
                let visibility_ref = key_sidebar_visible.clone();

                let on_change = move || {
                    let config = settings_ref.borrow();

                    sidebar_ref.set_visible(config.sidebar_visible);
                    status_ref.set_visible(config.status_bar_visible);

                    visibility_ref.set(
                        config.sidebar_visible || config.status_bar_visible
                    );
                };

                let settings_window =
                    crate::settings::build_settings_window(
                        &key_window,
                        key_settings.clone(),
                        on_change,
                    );

                // Hide instead of destroying the settings window.
                let settings_window_for_close = settings_window.clone();

                settings_window.connect_close_request(move |_| {
                    settings_window_for_close.set_visible(false);
                    gtk::glib::Propagation::Stop
                });

                settings_window.present();

                *key_settings_window.borrow_mut() =
                    Some(settings_window);
            }

            return gtk::glib::Propagation::Stop;
        }

        // Previous / next image.
        let direction = match character {
            Some('h') | Some('H') => Some(-1),
            Some('l') | Some('L') => Some(1),
            _ if keyval == gtk::gdk::Key::Left => Some(-1),
            _ if keyval == gtk::gdk::Key::Right => Some(1),
            _ => None,
        };

        if let Some(direction) = direction {
            let next_index = {
                let state = key_state.borrow();
                let len = state.files.len();

                if len == 0 {
                    return gtk::glib::Propagation::Proceed;
                }

                (state.current_index as isize + direction)
                    .rem_euclid(len as isize) as usize
            };

            if let Some(row) = key_sidebar_list.row_at_index(
                next_index as i32,
            ) {
                key_sidebar_list.select_row(Some(&row));
            }

            return gtk::glib::Propagation::Stop;
        }

        // Toggle sidebar and status bar.
        if keyval == gtk::gdk::Key::Tab {
            let visible = !key_sidebar_visible.get();

            key_sidebar_visible.set(visible);
            key_sidebar.set_visible(visible);
            key_status.set_visible(visible);

            return gtk::glib::Propagation::Stop;
        }

        let mut state = key_state.borrow_mut();

        match character {
            // Zoom out.
            Some('j') | Some('J') => {
                let step = key_settings.borrow().zoom_step;

                let step = if step.is_finite() && step > 1.0 {
                    step
                } else {
                    1.1
                };

                state.zoom = (state.zoom / step).clamp(0.05, 20.0);
            }

            // Zoom in.
            Some('k') | Some('K') => {
                let step = key_settings.borrow().zoom_step;

                let step = if step.is_finite() && step > 1.0 {
                    step
                } else {
                    1.1
                };

                state.zoom = (state.zoom * step).clamp(0.05, 20.0);
            }

            // Fit to window.
            Some('0') => {
                state.zoom = 1.0;
                state.pan_x = 0.0;
                state.pan_y = 0.0;
            }

            // Actual size.
            Some('1') => {
                let width = key_area.width() as f64;
                let height = key_area.height() as f64;

                let rotated = state.rotation % 180 != 0;

                let display_width = if rotated {
                    state.image_height
                } else {
                    state.image_width
                };

                let display_height = if rotated {
                    state.image_width
                } else {
                    state.image_height
                };

                if display_width > 0.0 && display_height > 0.0 {
                    let fit_x = width / display_width;
                    let fit_y = height / display_height;

                    let fit_scale = fit_x.min(fit_y);

                    if fit_scale > 0.0 {
                        state.zoom = 1.0 / fit_scale;
                    }
                }

                state.pan_x = 0.0;
                state.pan_y = 0.0;
            }

            // Rotate clockwise / counterclockwise.
            Some('r') | Some('R') => {
                if modifiers.contains(
                    gtk::gdk::ModifierType::SHIFT_MASK
                ) {
                    state.rotation =
                        (state.rotation - 90).rem_euclid(360);
                } else {
                    state.rotation =
                        (state.rotation + 90).rem_euclid(360);
                }

                state.pan_x = 0.0;
                state.pan_y = 0.0;
            }

            // Fullscreen.
            Some('f') | Some('F') => {
                drop(state);

                let fullscreen = key_fullscreen.get();

                if fullscreen {
                    key_window.unfullscreen();
                } else {
                    key_window.fullscreen();
                }

                key_fullscreen.set(!fullscreen);

                return gtk::glib::Propagation::Stop;
            }

            // Escape fullscreen.
            _ if keyval == gtk::gdk::Key::Escape => {
                drop(state);

                if key_fullscreen.get() {
                    key_window.unfullscreen();
                    key_fullscreen.set(false);
                }

                return gtk::glib::Propagation::Stop;
            }

            _ => {
                return gtk::glib::Propagation::Proceed;
            }
        }

        drop(state);

        {
            let state = key_state.borrow();
            update_status(&key_status, &state);
        }

        key_area.queue_draw();

        gtk::glib::Propagation::Stop
    });

    window.add_controller(keyboard);

    // Select initially opened image.
    if !state.borrow().files.is_empty() {
        if let Some(row) = sidebar_list.row_at_index(
            current_index as i32,
        ) {
            sidebar_list.select_row(Some(&row));
        }
    }

    // Save settings when the main window closes.
    let close_settings = settings.clone();
    let close_sidebar_visible = sidebar_visible.clone();
    let close_fullscreen = fullscreen_state.clone();

    window.connect_close_request(move |window| {
        let mut settings = close_settings.borrow_mut();

        if settings.remember_window_size && !close_fullscreen.get() {
            settings.window_width = window.width();
            settings.window_height = window.height();
        }

        let visible = close_sidebar_visible.get();

        settings.sidebar_visible = visible;
        settings.status_bar_visible = visible;

        if let Err(error) = settings.save() {
            eprintln!("Settings saving failed: {error}");
        }

        gtk::glib::Propagation::Proceed
    });

    window.present();

    // Apply initial fullscreen preference.
    if start_fullscreen {
        window.fullscreen();
        fullscreen_state.set(true);
    }
}

