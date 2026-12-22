
use gtk::prelude::*;
use gtk::{
    ApplicationWindow,
    Box as GtkBox,
    CheckButton,
    ComboBoxText,
    Label,
    Orientation,
    Separator,
    SpinButton,
    Window,
};

use serde::{Deserialize, Serialize};

use std::cell::RefCell;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::System
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub window_width: i32,
    pub window_height: i32,
    pub remember_window_size: bool,
    pub start_fullscreen: bool,

    pub theme: ThemeMode,
    pub use_gtk_theme: bool,

    pub sidebar_visible: bool,
    pub status_bar_visible: bool,

    pub zoom_step: f64,
    pub remember_last_directory: bool,

    pub slideshow_interval_seconds: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            window_width: 1100,
            window_height: 700,
            remember_window_size: true,
            start_fullscreen: false,

            theme: ThemeMode::System,
            use_gtk_theme: true,

            sidebar_visible: false,
            status_bar_visible: false,

            zoom_step: 1.1,
            remember_last_directory: true,

            slideshow_interval_seconds: 5,
        }
    }
}

impl Settings {
    pub fn config_path() -> PathBuf {
        let config_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".config"))
            })
            .unwrap_or_else(|| PathBuf::from("."));

        config_dir
            .join("image-viewer")
            .join("config.toml")
    }

    pub fn load() -> Result<Self, Box<dyn Error>> {
        let path = Self::config_path();

        let contents = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error.into()),
        };

        Ok(toml::from_str(&contents)?)
    }

    pub fn save(&self) -> Result<(), Box<dyn Error>> {
        let path = Self::config_path();

        let directory = path
            .parent()
            .ok_or("Invalid configuration path")?;

        fs::create_dir_all(directory)?;

        let contents = toml::to_string_pretty(self)?;
        let temporary_path = path.with_extension("toml.tmp");

        fs::write(&temporary_path, contents)?;
        fs::rename(&temporary_path, &path)?;

        Ok(())
    }
}

fn persist_settings(
    settings: &Rc<RefCell<Settings>>,
    on_change: &Rc<dyn Fn()>,
) {
    if let Err(error) = settings.borrow().save() {
        eprintln!("Settings saving failed: {error}");
    }

    on_change();
}

fn add_section(container: &GtkBox, title: &str) {
    let label = Label::new(Some(title));
    label.set_xalign(0.0);
    label.add_css_class("heading");

    container.append(&label);
}

pub fn build_settings_window(
    parent: &ApplicationWindow,
    settings: Rc<RefCell<Settings>>,
    on_change: impl Fn() + 'static,
) -> Window {
    let on_change: Rc<dyn Fn()> = Rc::new(on_change);

    let window = Window::builder()
        .title("Settings")
        .transient_for(parent)
        .default_width(430)
        .default_height(620)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 12);

    root.set_margin_top(18);
    root.set_margin_bottom(18);
    root.set_margin_start(18);
    root.set_margin_end(18);

    // Window settings.
    add_section(&root, "Window");

    let width = SpinButton::with_range(400.0, 7680.0, 50.0);
    let height = SpinButton::with_range(300.0, 4320.0, 50.0);

    {
        let config = settings.borrow();
        width.set_value(config.window_width as f64);
        height.set_value(config.window_height as f64);
    }

    let remember_size = CheckButton::with_label("Remember window size");
    let start_fullscreen = CheckButton::with_label("Start in fullscreen");

    {
        let config = settings.borrow();
        remember_size.set_active(config.remember_window_size);
        start_fullscreen.set_active(config.start_fullscreen);
    }

    root.append(&Label::new(Some("Window width")));
    root.append(&width);

    root.append(&Label::new(Some("Window height")));
    root.append(&height);

    root.append(&remember_size);
    root.append(&start_fullscreen);

    root.append(&Separator::new(Orientation::Horizontal));

    // Appearance settings.
    add_section(&root, "Appearance");

    let theme = ComboBoxText::new();

    theme.append(Some("system"), "System");
    theme.append(Some("light"), "Light");
    theme.append(Some("dark"), "Dark");

    {
        let config = settings.borrow();

        let active = match config.theme {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        };

        theme.set_active_id(Some(active));
    }

    let use_gtk_theme = CheckButton::with_label("Follow GTK theme");

    {
        let config = settings.borrow();
        use_gtk_theme.set_active(config.use_gtk_theme);
    }

    root.append(&Label::new(Some("Color scheme")));
    root.append(&theme);
    root.append(&use_gtk_theme);

    root.append(&Separator::new(Orientation::Horizontal));

    // Interface settings.
    add_section(&root, "Interface");

    let sidebar = CheckButton::with_label("Show sidebar at startup");
    let status_bar = CheckButton::with_label("Show status bar at startup");

    {
        let config = settings.borrow();

        sidebar.set_active(config.sidebar_visible);
        status_bar.set_active(config.status_bar_visible);
    }

    root.append(&sidebar);
    root.append(&status_bar);

    root.append(&Separator::new(Orientation::Horizontal));

    // Image settings.
    add_section(&root, "Image");

    let zoom_step = SpinButton::with_range(1.01, 2.0, 0.05);

    {
        let config = settings.borrow();
        zoom_step.set_value(config.zoom_step);
    }

    root.append(&Label::new(Some("Zoom step")));
    root.append(&zoom_step);

    root.append(&Separator::new(Orientation::Horizontal));

    // Slideshow settings.
    add_section(&root, "Slideshow");

    let slideshow_interval =
        SpinButton::with_range(1.0, 3600.0, 1.0);

    {
        let config = settings.borrow();

        slideshow_interval.set_value(
            config.slideshow_interval_seconds as f64,
        );
    }

    root.append(&Label::new(Some("Interval (seconds)")));
    root.append(&slideshow_interval);

    // Remember last directory.
    let remember_directory =
        CheckButton::with_label("Remember last directory");

    {
        let config = settings.borrow();
        remember_directory.set_active(config.remember_last_directory);
    }

    root.append(&remember_directory);

    // Save callbacks.
    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        width.connect_value_changed(move |widget| {
            settings.borrow_mut().window_width =
                widget.value_as_int();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        height.connect_value_changed(move |widget| {
            settings.borrow_mut().window_height =
                widget.value_as_int();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        remember_size.connect_toggled(move |widget| {
            settings.borrow_mut().remember_window_size =
                widget.is_active();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        start_fullscreen.connect_toggled(move |widget| {
            settings.borrow_mut().start_fullscreen =
                widget.is_active();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        theme.connect_changed(move |widget| {
            let selected = widget.active_id();

            if let Some(selected) = selected {
                settings.borrow_mut().theme = match selected.as_str() {
                    "light" => ThemeMode::Light,
                    "dark" => ThemeMode::Dark,
                    _ => ThemeMode::System,
                };

                persist_settings(&settings, &on_change);
            }
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        use_gtk_theme.connect_toggled(move |widget| {
            settings.borrow_mut().use_gtk_theme =
                widget.is_active();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        sidebar.connect_toggled(move |widget| {
            settings.borrow_mut().sidebar_visible =
                widget.is_active();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        status_bar.connect_toggled(move |widget| {
            settings.borrow_mut().status_bar_visible =
                widget.is_active();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        zoom_step.connect_value_changed(move |widget| {
            settings.borrow_mut().zoom_step = widget.value();

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        slideshow_interval.connect_value_changed(move |widget| {
            settings.borrow_mut().slideshow_interval_seconds =
                widget.value_as_int().max(1) as u32;

            persist_settings(&settings, &on_change);
        });
    }

    {
        let settings = settings.clone();
        let on_change = on_change.clone();

        remember_directory.connect_toggled(move |widget| {
            settings.borrow_mut().remember_last_directory =
                widget.is_active();

            persist_settings(&settings, &on_change);
        });
    }

    window.set_child(Some(&root));

    window
}

