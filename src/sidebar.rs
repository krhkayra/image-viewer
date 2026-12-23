use gtk::gdk::{Display, MemoryFormat, MemoryTexture};
use gtk::{prelude::*, Box as GtkBox, Label, ListBox, ListBoxRow, Orientation, Picture};
use gtk::{PolicyType, ScrolledWindow, SelectionMode};
use std::path::{Path, PathBuf};

// The row rule also covers selected and focused rows.
const CSS: &str = "
list.image-sidebar { background: transparent; }
list.image-sidebar > row {
border-radius: 0; outline: none; box-shadow: none;
background: transparent; padding: 0; margin: 2px 0;
}
list.image-sidebar > row:selected { background: alpha(@accent_bg_color, 0.25); }
";

fn thumbnail(path: &Path) -> Option<MemoryTexture> {
    let image = image::open(path).ok()?.thumbnail(140, 100).to_rgba8();
    let (width, height) = (image.width() as i32, image.height() as i32);
    let bytes = gtk::glib::Bytes::from_owned(image.into_raw());
    let stride = width as usize * 4;
    Some(MemoryTexture::new(width, height, MemoryFormat::R8g8b8a8, &bytes, stride))
}

fn append_image_rows(list: &ListBox, files: &[PathBuf]) {
    for path in files {
        let content = GtkBox::builder()
        .orientation(Orientation::Vertical).spacing(5)
        .margin_top(6).margin_bottom(6).margin_start(6).margin_end(6).build();

        let picture = Picture::builder()
        .width_request(140).height_request(100).can_shrink(true).build();
        if let Some(texture) = thumbnail(path) {
            picture.set_paintable(Some(&texture));
        }

        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("Unknown");
        let label = Label::builder()
        .label(name).ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(18).xalign(0.0).build();

        content.append(&picture);
        content.append(&label);

        let row = ListBoxRow::new();
        row.set_child(Some(&content));
        list.append(&row);
    }
}

pub fn refresh_sidebar(list: &ListBox, files: &[PathBuf]) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    append_image_rows(list, files);
}

pub fn build_sidebar(
    files: &[PathBuf],
    on_select: impl Fn(usize) + 'static,
) -> (ScrolledWindow, ListBox) {
    let css = gtk::CssProvider::new();
    css.load_from_data(CSS);
    if let Some(display) = Display::default() {
        let priority = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
        gtk::style_context_add_provider_for_display(&display, &css, priority);
    }

    let list = ListBox::builder().selection_mode(SelectionMode::Single).build();
    list.add_css_class("image-sidebar");
    append_image_rows(&list, files);
    list.connect_row_selected(move |_, row| {
        if let Some(Ok(index)) = row.map(|r| usize::try_from(r.index())) {
            on_select(index);
        }
    });

    let scrolled = ScrolledWindow::builder()
    .hscrollbar_policy(PolicyType::Never).vscrollbar_policy(PolicyType::Automatic)
    .min_content_width(170).child(&list).vexpand(true).build();

    (scrolled, list)
}
