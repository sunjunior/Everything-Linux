use std::io::Cursor;

use gtk::prelude::*;

pub const ICON_OPEN: &[u8] = include_bytes!("../assets/menu-open.png");
pub const ICON_FOLDER: &[u8] = include_bytes!("../assets/menu-folder.png");
pub const ICON_COPY: &[u8] = include_bytes!("../assets/menu-copy.png");
pub const ICON_DELETE: &[u8] = include_bytes!("../assets/menu-delete.png");
pub const ICON_WINDOW: &[u8] = include_bytes!("../assets/menu-window.png");
pub const ICON_SETTINGS: &[u8] = include_bytes!("../assets/menu-settings.png");
pub const ICON_EXIT: &[u8] = include_bytes!("../assets/menu-exit.png");
pub const ICON_SEARCH: &[u8] = include_bytes!("../assets/menu-search.png");
pub const ICON_CHECK: &[u8] = include_bytes!("../assets/menu-check.png");
pub const ICON_CLOSE: &[u8] = include_bytes!("../assets/menu-close.png");

const CSS: &str = r#"
window.everything-window {
    background-color: #11151e;
    background-image: linear-gradient(135deg, #1d2536 0%, #11151e 58%, #191e2b 100%);
    color: #e6ebf5;
}

.app-shell {
    background-color: transparent;
}

entry.search-entry {
    background-color: rgba(255, 255, 255, 0.08);
    color: #f0f4fb;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 10px;
    padding: 7px 10px;
    box-shadow: none;
}

entry.search-entry:focus {
    background-color: rgba(255, 255, 255, 0.11);
    border-color: #7fa8ff;
}

entry.search-entry selection {
    background-color: #4166b0;
    color: #ffffff;
}

scrolledwindow.result-card {
    background-color: rgba(12, 17, 27, 0.58);
    border: 1px solid rgba(255, 255, 255, 0.11);
    border-radius: 12px;
}

scrolledwindow.result-card viewport {
    background-color: transparent;
}

scrolledwindow.result-card treeview {
    background-color: transparent;
    color: #e6ebf5;
}

treeview.view {
    background-color: transparent;
}

treeview.view:selected {
    background-color: #3f68ba;
    color: #ffffff;
}

treeview.view:hover {
    background-color: rgba(255, 255, 255, 0.06);
}

.status-label {
    color: rgba(226, 234, 248, 0.72);
}

.settings-heading {
    color: #f3f6fd;
    font-weight: bold;
}

.settings-list {
    background-color: transparent;
}

.settings-list row {
    background-color: transparent;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.settings-list label {
    color: #e6ebf5;
}

.settings-list button {
    padding: 2px 8px;
    min-height: 24px;
    border-radius: 6px;
}
"#;

pub fn install() {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_property("gtk-application-prefer-dark-theme", true);
    }
    let provider = gtk::CssProvider::new();
    let _ = provider.load_from_data(CSS.as_bytes());
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

pub fn pixbuf(bytes: &'static [u8]) -> Option<gtk::gdk_pixbuf::Pixbuf> {
    gtk::gdk_pixbuf::Pixbuf::from_read(Cursor::new(bytes)).ok()
}

fn fallback_image(bytes: &'static [u8], size: gtk::IconSize) -> gtk::Image {
    match pixbuf(bytes) {
        Some(pb) => gtk::Image::from_pixbuf(Some(&pb)),
        None => gtk::Image::from_icon_name(Some("image-missing"), size),
    }
}

fn themed_image(theme_name: &str, fallback: &'static [u8], size: gtk::IconSize) -> gtk::Image {
    let has_icon = gtk::IconTheme::default()
        .map(|theme| theme.has_icon(theme_name))
        .unwrap_or(false);
    if has_icon {
        gtk::Image::from_icon_name(Some(theme_name), size)
    } else {
        fallback_image(fallback, size)
    }
}

pub fn menu_item(label: &str, theme_name: &str, fallback: &'static [u8]) -> gtk::MenuItem {
    let item = gtk::MenuItem::new();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let image = themed_image(theme_name, fallback, gtk::IconSize::Menu);
    let text = gtk::Label::new(Some(label));
    text.set_xalign(0.0);
    row.pack_start(&image, false, false, 0);
    row.pack_start(&text, true, true, 0);
    item.add(&row);
    item
}

pub fn set_button_icon(button: &gtk::Button, theme_name: &str, fallback: &'static [u8]) {
    let image = themed_image(theme_name, fallback, gtk::IconSize::Button);
    button.set_image(Some(&image));
    button.set_always_show_image(true);
}
