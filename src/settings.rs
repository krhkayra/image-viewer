use gtk::{prelude::*, ApplicationWindow, Box as GtkBox, CheckButton, ComboBoxText};
use gtk::{Label, Orientation, Separator, SpinButton, Window};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, error::Error, fs, path::PathBuf, rc::Rc};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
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
        std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("image-viewer/config.toml")
    }

    pub fn load() -> Result<Self, Box<dyn Error>> {
        match fs::read_to_string(Self::config_path()) {
            Ok(contents) => Ok(toml::from_str(&contents)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn Error>> {
        let path = Self::config_path();
        fs::create_dir_all(path.parent().ok_or("Invalid configuration path")?)?;
        let temporary = path.with_extension("toml.tmp");
        fs::write(&temporary, toml::to_string_pretty(self)?)?;
        fs::rename(&temporary, &path)?;
        Ok(())
    }
}

fn persist_settings(settings: &RefCell<Settings>, on_change: &dyn Fn()) {
    if let Err(error) = settings.borrow().save() {
        eprintln!("Settings saving failed: {error}");
    }
    on_change();
}

fn add_section(container: &GtkBox, title: &str) {
    let label = Label::builder().label(title).xalign(0.0).build();
    label.add_css_class("heading");
    container.append(&label);
}

fn add_separator(container: &GtkBox) {
    container.append(&Separator::new(Orientation::Horizontal));
}

fn add_check(container: &GtkBox, label: &str, active: bool) -> CheckButton {
    let check = CheckButton::builder().label(label).active(active).build();
    container.append(&check);
    check
}

fn add_spin(container: &GtkBox, label: &str, range: [f64; 3], value: f64) -> SpinButton {
    let spin = SpinButton::with_range(range[0], range[1], range[2]);
    spin.set_value(value);
    container.append(&Label::new(Some(label)));
    container.append(&spin);
    spin
}

pub fn build_settings_window(
    parent: &ApplicationWindow,
    settings: Rc<RefCell<Settings>>,
    on_change: impl Fn() + 'static,
) -> Window {
    let on_change: Rc<dyn Fn()> = Rc::new(on_change);
    let config = settings.borrow().clone();
    let root = GtkBox::builder()
    .orientation(Orientation::Vertical).spacing(12)
    .margin_top(18).margin_bottom(18).margin_start(18).margin_end(18).build();

    add_section(&root, "Window");
    let width = add_spin(&root, "Window width", [400.0, 7680.0, 50.0], config.window_width.into());
    let height = add_spin(&root, "Window height", [300.0, 4320.0, 50.0], config.window_height.into());
    let remember_size = add_check(&root, "Remember window size", config.remember_window_size);
    let start_fullscreen = add_check(&root, "Start in fullscreen", config.start_fullscreen);
    add_separator(&root);

    add_section(&root, "Appearance");
    let theme = ComboBoxText::new();
    theme.append(Some("system"), "System");
    theme.append(Some("light"), "Light");
    theme.append(Some("dark"), "Dark");
    theme.set_active_id(Some(match config.theme {
        ThemeMode::System => "system",
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
    }));
    root.append(&Label::new(Some("Color scheme")));
    root.append(&theme);
    let use_gtk_theme = add_check(&root, "Follow GTK theme", config.use_gtk_theme);
    add_separator(&root);

    add_section(&root, "Interface");
    let sidebar = add_check(&root, "Show sidebar at startup", config.sidebar_visible);
    let status_bar = add_check(&root, "Show status bar at startup", config.status_bar_visible);
    add_separator(&root);

    add_section(&root, "Image");
    let zoom_step = add_spin(&root, "Zoom step", [1.01, 2.0, 0.05], config.zoom_step);
    add_separator(&root);

    add_section(&root, "Slideshow");
    let interval = config.slideshow_interval_seconds.into();
    let slideshow = add_spin(&root, "Interval (seconds)", [1.0, 3600.0, 1.0], interval);
    let remember_dir = add_check(&root, "Remember last directory", config.remember_last_directory);

    // Connect a signal: update one field, save, then notify.
    macro_rules! bind {
        ($widget:ident.$signal:ident, |$s:ident, $w:ident| $update:expr) => {{
            let (settings, on_change) = (settings.clone(), on_change.clone());
            $widget.$signal(move |$w| {
                {
                    let mut $s = settings.borrow_mut();
                    $update;
                }
                persist_settings(&settings, &*on_change);
            });
        }};
    }

    bind!(width.connect_value_changed, |s, w| s.window_width = w.value_as_int());
    bind!(height.connect_value_changed, |s, w| s.window_height = w.value_as_int());
    bind!(remember_size.connect_toggled, |s, w| s.remember_window_size = w.is_active());
    bind!(start_fullscreen.connect_toggled, |s, w| s.start_fullscreen = w.is_active());
    bind!(use_gtk_theme.connect_toggled, |s, w| s.use_gtk_theme = w.is_active());
    bind!(sidebar.connect_toggled, |s, w| s.sidebar_visible = w.is_active());
    bind!(status_bar.connect_toggled, |s, w| s.status_bar_visible = w.is_active());
    bind!(zoom_step.connect_value_changed, |s, w| s.zoom_step = w.value());
    bind!(slideshow.connect_value_changed, |s, w| {
        s.slideshow_interval_seconds = w.value_as_int().max(1) as u32
    });
    bind!(remember_dir.connect_toggled, |s, w| s.remember_last_directory = w.is_active());

    // Handled separately: nothing is saved when there is no selection.
    theme.connect_changed(move |widget| {
        let Some(id) = widget.active_id() else { return };
        settings.borrow_mut().theme = match id.as_str() {
            "light" => ThemeMode::Light,
            "dark" => ThemeMode::Dark,
            _ => ThemeMode::System,
        };
        persist_settings(&settings, &*on_change);
    });

    let window = Window::builder()
    .title("Settings").transient_for(parent)
    .default_width(430).default_height(620).build();
    window.set_child(Some(&root));
    window
}
