use gtk::cairo::{Context, Filter, ImageSurface};
use gtk::gdk::{Key, ModifierType};
use gtk::{glib::Propagation, prelude::*, Application, ApplicationWindow, Box as GtkBox};
use gtk::{DrawingArea, EventControllerKey, EventControllerScroll, EventControllerScrollFlags};
use gtk::{FileChooserAction, FileChooserNative, FileFilter, GestureDrag, Label, ListBox, Orientation};
use std::{cell::{Cell, RefCell}, cmp::Ordering, fs, iter::{from_fn, Peekable}};
use std::{path::{Path, PathBuf}, rc::Rc, str::Chars};

use crate::{image_loader, settings::Settings, sidebar};

/// Clone variables into closures.
macro_rules! cloned {
    ([$($v:ident),*] $e:expr) => {{ $(let $v = $v.clone();)* $e }};
}

#[derive(Default)]
struct ViewerState {
    surface: Option<ImageSurface>,
    image_width: f64,
    image_height: f64,
    zoom: f64,
    pan_x: f64,
    pan_y: f64,
    rotation: i32,
    files: Vec<PathBuf>,
    current_index: usize,
}

impl ViewerState {
    fn load(&mut self, path: &Path) -> bool {
        let image = match image_loader::load_image(path) {
            Ok(image) => image,
            Err(error) => {
                eprintln!("Image loading failed: {error}");
                return false;
            }
        };
        (self.image_width, self.image_height) = (image.width as f64, image.height as f64);
        self.surface = Some(image.surface);
        (self.zoom, self.rotation, self.pan_x, self.pan_y) = (1.0, 0, 0.0, 0.0);
        true
    }

    fn display_size(&self) -> (f64, f64) {
        let (w, h) = (self.image_width, self.image_height);
        if self.rotation % 180 == 0 { (w, h) } else { (h, w) }
    }

    fn fit_scale(&self, width: i32, height: i32) -> f64 {
        let (w, h) = self.display_size();
        (f64::from(width) / w).min(f64::from(height) / h)
    }

    fn zoom_by(&mut self, factor: f64) {
        self.zoom = (self.zoom * factor).clamp(0.05, 20.0);
    }

    fn draw(&self, cr: &Context, width: i32, height: i32) {
        let Some(surface) = &self.surface else { return };
        if self.image_width <= 0.0 || self.image_height <= 0.0 { return; }
        let scale = self.fit_scale(width, height) * self.zoom;
        let _ = cr.save();
        cr.translate(f64::from(width) / 2.0 + self.pan_x, f64::from(height) / 2.0 + self.pan_y);
        cr.rotate(f64::from(self.rotation).to_radians());
        cr.scale(scale, scale);
        let _ = cr.set_source_surface(surface, -self.image_width / 2.0, -self.image_height / 2.0);
        cr.source().set_filter(Filter::Bilinear);
        let _ = cr.paint();
        let _ = cr.restore();
    }
}

#[derive(Clone)]
struct Viewer {
    state: Rc<RefCell<ViewerState>>,
    area: DrawingArea,
    status: Label,
}

impl Viewer {
    /// Update the status bar and redraw the image.
    fn refresh(&self) {
        let s = self.state.borrow();
        let name = s.files.get(s.current_index).and_then(|p| file_name(p)).unwrap_or("No image");
        self.status.set_text(&format!(
            "{name}  |  {} × {}  |  Zoom: {:.0}%  |  Rotation: {}°",
            s.image_width as u32, s.image_height as u32, s.zoom * 100.0, s.rotation,
        ));
        self.area.queue_draw();
    }
}

fn file_name(path: &Path) -> Option<&str> {
    path.file_name()?.to_str()
}

fn set_title(window: &ApplicationWindow, path: &Path) {
    let name = file_name(path).unwrap_or("Image Viewer");
    window.set_title(Some(&format!("{name} — Image Viewer")));
}

fn select_row(list: &ListBox, index: usize) {
    if let Some(row) = list.row_at_index(index as i32) { list.select_row(Some(&row)); }
}

fn zoom_step(settings: &RefCell<Settings>) -> f64 {
    let step = settings.borrow().zoom_step;
    if step.is_finite() && step > 1.0 { step } else { 1.1 }
}

fn take_number(chars: &mut Peekable<Chars>) -> String {
    from_fn(|| chars.next_if(char::is_ascii_digit)).collect()
}

/// Case-insensitive natural ordering: image2 comes before image10.
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        let (Some(&x), Some(&y)) = (a.peek(), b.peek()) else {
            return a.peek().is_some().cmp(&b.peek().is_some());
        };
        let order = if x.is_ascii_digit() && y.is_ascii_digit() {
            let (m, n) = (take_number(&mut a), take_number(&mut b));
            let (s, t) = (m.trim_start_matches('0'), n.trim_start_matches('0'));
            // Numeric value first (length, then digits), then fewer leading zeroes.
            (s.len(), s, m.len()).cmp(&(t.len(), t, n.len()))
        } else {
            a.next();
            b.next();
            x.to_lowercase().cmp(y.to_lowercase())
        };
        if order != Ordering::Equal { return order; }
    }
}

fn sort_images(files: &mut [PathBuf]) {
    files.sort_by(|a, b| {
        let a = a.file_name().unwrap_or_default().to_string_lossy();
        let b = b.file_name().unwrap_or_default().to_string_lossy();
        natural_cmp(&a, &b).then_with(|| a.cmp(&b))
    });
}

fn collect_images(path: &Path) -> (Vec<PathBuf>, usize) {
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let supported = |p: &PathBuf| {
        let ext = p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
        p.is_file() && matches!(ext.as_deref(), Some("jpg" | "jpeg" | "png" | "webp" | "bmp"))
    };
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut files: Vec<PathBuf> = entries.map(|e| e.path()).filter(supported).collect();
    sort_images(&mut files);

    let canonical = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let target = canonical(path);
    if let Some(index) = files.iter().position(|f| canonical(f) == target) {
        return (files, index);
    }
    files.push(path.to_path_buf());
    sort_images(&mut files);
    let index = files.iter().position(|f| canonical(f) == target).unwrap_or(0);
    (files, index)
}

fn open_image_dialog(window: &ApplicationWindow, viewer: &Viewer, list: &ListBox) {
    let dialog = FileChooserNative::new(
        Some("Open Image"), Some(window), FileChooserAction::Open, Some("Open"), Some("Cancel"),
    );
    let filter = FileFilter::new();
    filter.set_name(Some("Supported images"));
    for mime in ["image/jpeg", "image/png", "image/webp", "image/bmp"] {
        filter.add_mime_type(mime);
    }
    dialog.add_filter(&filter);

    dialog.connect_response(cloned!([window, viewer, list] move |dialog, response| {
        let accepted = response == gtk::ResponseType::Accept;
        if let Some(path) = accepted.then(|| dialog.file()).flatten().and_then(|f| f.path()) {
            if viewer.state.borrow_mut().load(&path) {
                let (files, index) = collect_images(&path);
                {
                    let mut s = viewer.state.borrow_mut();
                    (s.files, s.current_index) = (files.clone(), index);
                }
                // No state borrow from here on: select_row triggers the sidebar callback.
                sidebar::refresh_sidebar(&list, &files);
                select_row(&list, index);
                set_title(&window, &path);
                viewer.refresh();
            }
        }
        dialog.destroy();
    }));
    dialog.show();
}

pub fn build_window(app: &Application, path: Option<PathBuf>, settings: Rc<RefCell<Settings>>) {
    let (files, current_index) = path.as_deref().map(collect_images).unwrap_or_default();
    let mut initial = ViewerState { zoom: 1.0, files, current_index, ..Default::default() };
    if let Some(path) = &path { initial.load(path); }

    let area = DrawingArea::builder()
    .content_width(900).content_height(650).hexpand(true).vexpand(true).build();
    let status = Label::builder()
    .xalign(0.0).ellipsize(gtk::pango::EllipsizeMode::End)
    .margin_start(10).margin_end(10).margin_top(6).margin_bottom(6).build();
    status.add_css_class("statusbar");

    let state = Rc::new(RefCell::new(initial));
    let viewer = Viewer { state: state.clone(), area: area.clone(), status: status.clone() };
    viewer.refresh();
    area.set_draw_func(cloned!([state] move |_, cr, w, h| state.borrow().draw(cr, w, h)));

    let (width, height, start_fullscreen, show_sidebar, show_status) = {
        let s = settings.borrow();
        (s.window_width, s.window_height, s.start_fullscreen, s.sidebar_visible, s.status_bar_visible)
    };

    // Mouse wheel zoom
    let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
    scroll.connect_scroll(cloned!([viewer, settings] move |_, _, dy| {
        let step = zoom_step(&settings);
        viewer.state.borrow_mut().zoom_by(if dy < 0.0 { step } else { 1.0 / step });
        viewer.refresh();
        Propagation::Stop
    }));
    area.add_controller(scroll);

    // Drag to pan
    let drag = GestureDrag::new();
    let origin = Rc::new(Cell::new((0.0, 0.0)));
    drag.connect_drag_begin(cloned!([state, origin] move |_, _, _| {
        let s = state.borrow();
        origin.set((s.pan_x, s.pan_y));
    }));
    drag.connect_drag_update(cloned!([viewer] move |_, dx, dy| {
        let (x, y) = origin.get();
        {
            let mut s = viewer.state.borrow_mut();
            (s.pan_x, s.pan_y) = (x + dx, y + dy);
        }
        viewer.area.queue_draw();
    }));
    area.add_controller(drag);

    let window = ApplicationWindow::builder()
    .application(app).title("Image Viewer")
    .default_width(width.max(400)).default_height(height.max(300)).build();

    let weak_window = window.downgrade();
    let on_select = cloned!([viewer] move |index: usize| {
        let path = viewer.state.borrow().files.get(index).cloned();
        let Some(path) = path else { return };
        if !viewer.state.borrow_mut().load(&path) { return; }
        viewer.state.borrow_mut().current_index = index;
        if let Some(window) = weak_window.upgrade() { set_title(&window, &path); }
        viewer.refresh();
    });
    let (side, list) = sidebar::build_sidebar(&state.borrow().files, on_select);
    side.set_visible(show_sidebar);
    status.set_visible(show_status);

    let layout = GtkBox::new(Orientation::Horizontal, 0);
    layout.append(&side);
    layout.append(&area);
    let root = GtkBox::new(Orientation::Vertical, 0);
    root.append(&layout);
    root.append(&status);
    window.set_child(Some(&root));

    let panels = Rc::new(Cell::new(show_sidebar || show_status));
    let fullscreen = Rc::new(Cell::new(false));
    let set_fullscreen = cloned!([window, fullscreen] move |on: bool| {
        if on { window.fullscreen() } else { window.unfullscreen() }
        fullscreen.set(on);
    });
    let settings_window: Rc<RefCell<Option<gtk::Window>>> = Rc::default();

    let keyboard = EventControllerKey::new();
    keyboard.connect_key_pressed(cloned!(
        [viewer, window, list, side, settings, panels, fullscreen, set_fullscreen]
        move |_, key, _, modifiers| {
            let ch = key.to_unicode().map(|c| c.to_ascii_lowercase());
            match (key, ch) {
                (_, Some('o')) => open_image_dialog(&window, &viewer, &list),
                                         (_, Some('s')) => {
                                             let existing = settings_window.borrow().clone();
                                             if let Some(existing) = existing {
                                                 existing.present();
                                             } else {
                                                 let status = viewer.status.clone();
                                                 let on_change = cloned!([settings, side, panels] move || {
                                                     let s = settings.borrow();
                                                     side.set_visible(s.sidebar_visible);
                                                     status.set_visible(s.status_bar_visible);
                                                     panels.set(s.sidebar_visible || s.status_bar_visible);
                                                 });
                                                 let dialog = crate::settings::build_settings_window(
                                                     &window, settings.clone(), on_change,
                                                 );
                                                 dialog.connect_close_request(|w| {
                                                     w.set_visible(false);
                                                     Propagation::Stop
                                                 });
                                                 dialog.present();
                                                 *settings_window.borrow_mut() = Some(dialog);
                                             }
                                         }
                                         (Key::Left | Key::Right, _) | (_, Some('h' | 'l')) => {
                                             let (len, current) = {
                                                 let s = viewer.state.borrow();
                                                 (s.files.len(), s.current_index)
                                             };
                                             if len == 0 { return Propagation::Proceed; }
                                             let back = key == Key::Left || ch == Some('h');
                                             select_row(&list, (current + if back { len - 1 } else { 1 }) % len);
                                         }
                                         (Key::Tab, _) => {
                                             panels.set(!panels.get());
                                             side.set_visible(panels.get());
                                             viewer.status.set_visible(panels.get());
                                         }
                                         (_, Some('f')) => set_fullscreen(!fullscreen.get()),
                                         (Key::Escape, _) => if fullscreen.get() { set_fullscreen(false) },
                                         _ => {
                                             {
                                                 let mut s = viewer.state.borrow_mut();
                                                 match ch {
                                                     Some('j') => s.zoom_by(1.0 / zoom_step(&settings)),
                                         Some('k') => s.zoom_by(zoom_step(&settings)),
                                         Some('0') => (s.zoom, s.pan_x, s.pan_y) = (1.0, 0.0, 0.0),
                                         Some('1') => {
                                             let (w, h) = s.display_size();
                                             let fit = s.fit_scale(viewer.area.width(), viewer.area.height());
                                             if w > 0.0 && h > 0.0 && fit > 0.0 { s.zoom = 1.0 / fit; }
                                             (s.pan_x, s.pan_y) = (0.0, 0.0);
                                         }
                                         Some('r') => {
                                             let shift = modifiers.contains(ModifierType::SHIFT_MASK);
                                             let turn = if shift { -90 } else { 90 };
                                             s.rotation = (s.rotation + turn).rem_euclid(360);
                                             (s.pan_x, s.pan_y) = (0.0, 0.0);
                                         }
                                         _ => return Propagation::Proceed,
                                                 }
                                             }
                                             viewer.refresh();
                                         }
            }
            Propagation::Stop
        }
    ));
    window.add_controller(keyboard);

    let selected = {
        let s = state.borrow();
        (!s.files.is_empty()).then_some(s.current_index)
    };
    if let Some(index) = selected { select_row(&list, index); }

    window.connect_close_request(cloned!([fullscreen] move |window| {
        let mut s = settings.borrow_mut();
        if s.remember_window_size && !fullscreen.get() {
            (s.window_width, s.window_height) = (window.width(), window.height());
        }
        (s.sidebar_visible, s.status_bar_visible) = (panels.get(), panels.get());
        if let Err(error) = s.save() {
            eprintln!("Settings saving failed: {error}");
        }
        Propagation::Proceed
    }));

    window.present();
    if start_fullscreen { set_fullscreen(true); }
}
