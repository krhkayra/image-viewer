
use gtk::gdk::{MemoryFormat, MemoryTexture};
use gtk::prelude::*;
use gtk::{
    Box as GtkBox,
    Label,
    ListBox,
    ListBoxRow,
    Orientation,
    Picture,
    ScrolledWindow,
    SelectionMode,
};

use std::path::PathBuf;

fn append_image_rows(list: &ListBox, files: &[PathBuf]) {
    for path in files {
        let row = ListBoxRow::new();

        let content = GtkBox::new(Orientation::Vertical, 5);

        content.set_margin_top(6);
        content.set_margin_bottom(6);
        content.set_margin_start(6);
        content.set_margin_end(6);

        // Thumbnail.
        let picture = Picture::new();

        picture.set_size_request(140, 100);
        picture.set_can_shrink(true);

        if let Ok(image) = image::open(path) {
            let thumbnail = image.thumbnail(140, 100).to_rgba8();

            let width = thumbnail.width() as i32;
            let height = thumbnail.height() as i32;

            let pixels = thumbnail.into_raw();
            let bytes = gtk::glib::Bytes::from_owned(pixels);

            let texture = MemoryTexture::new(
                width,
                height,
                MemoryFormat::R8g8b8a8,
                &bytes,
                width as usize * 4,
            );

            picture.set_paintable(Some(&texture));
        }

        // Filename.
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Unknown");

        let label = Label::new(Some(filename));

        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_max_width_chars(18);
        label.set_xalign(0.0);

        content.append(&picture);
        content.append(&label);

        row.set_child(Some(&content));
        list.append(&row);
    }
}

pub fn refresh_sidebar(list: &ListBox, files: &[PathBuf]) {
    // Remove existing rows.
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    // Populate sidebar with the new directory's images.
    append_image_rows(list, files);
}

pub fn build_sidebar(
    files: &[PathBuf],
    on_select: impl Fn(usize) + 'static,
) -> (ScrolledWindow, ListBox) {
    // Custom sidebar styling.
    let css = gtk::CssProvider::new();

    css.load_from_data(
        "
        list.image-sidebar {
            background: transparent;
        }

        list.image-sidebar > row {
            border-radius: 0;
            outline: none;
            box-shadow: none;
            background: transparent;
            padding: 0;
            margin: 2px 0;
        }

        list.image-sidebar > row:selected,
        list.image-sidebar > row:selected:focus {
            border-radius: 0;
            outline: none;
            box-shadow: none;
            background: alpha(@accent_bg_color, 0.25);
        }

        list.image-sidebar > row:focus {
            outline: none;
            box-shadow: none;
        }
        "
    );

    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    // Image list.
    let list = ListBox::new();

    list.set_selection_mode(SelectionMode::Single);
    list.add_css_class("image-sidebar");

    append_image_rows(&list, files);

    // Selection callback.
    list.connect_row_selected(move |_, row| {
        if let Some(row) = row {
            let index = row.index();

            if index >= 0 {
                on_select(index as usize);
            }
        }
    });

    // Scroll container.
    let scrolled = ScrolledWindow::new();

    scrolled.set_policy(
        gtk::PolicyType::Never,
        gtk::PolicyType::Automatic,
    );

    scrolled.set_min_content_width(170);
    scrolled.set_child(Some(&list));
    scrolled.set_vexpand(true);

    (scrolled, list)
}

