use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;

use everything_core::model::EntryType;
use gtk::prelude::*;

pub const ICON_OPEN: &[u8] = include_bytes!("../assets/menu-open.png");
pub const ICON_FOLDER: &[u8] = include_bytes!("../assets/menu-folder.png");
pub const ICON_FOLDER_PLUS: &[u8] = include_bytes!("../assets/menu-folder-plus.png");
pub const ICON_COPY: &[u8] = include_bytes!("../assets/menu-copy.png");
pub const ICON_DELETE: &[u8] = include_bytes!("../assets/menu-delete.png");
pub const ICON_WINDOW: &[u8] = include_bytes!("../assets/menu-window.png");
pub const ICON_SETTINGS: &[u8] = include_bytes!("../assets/menu-settings.png");
pub const ICON_EXIT: &[u8] = include_bytes!("../assets/menu-exit.png");
pub const ICON_SEARCH: &[u8] = include_bytes!("../assets/menu-search.png");
pub const ICON_CHECK: &[u8] = include_bytes!("../assets/menu-check.png");
pub const ICON_CLOSE: &[u8] = include_bytes!("../assets/menu-close.png");

const ICON_TYPE_FOLDER: &[u8] = include_bytes!("../assets/type-folder.png");
const ICON_TYPE_SYMLINK: &[u8] = include_bytes!("../assets/type-symlink.png");
const ICON_TYPE_FILE: &[u8] = include_bytes!("../assets/type-file.png");
const ICON_TYPE_TEXT: &[u8] = include_bytes!("../assets/type-text.png");
const ICON_TYPE_MARKDOWN: &[u8] = include_bytes!("../assets/type-markdown.png");
const ICON_TYPE_CODE: &[u8] = include_bytes!("../assets/type-code.png");
const ICON_TYPE_CONFIG: &[u8] = include_bytes!("../assets/type-config.png");
const ICON_TYPE_JSON: &[u8] = include_bytes!("../assets/type-json.png");
const ICON_TYPE_ARCHIVE: &[u8] = include_bytes!("../assets/type-archive.png");
const ICON_TYPE_AUDIO: &[u8] = include_bytes!("../assets/type-audio.png");
const ICON_TYPE_VIDEO: &[u8] = include_bytes!("../assets/type-video.png");
const ICON_TYPE_IMAGE: &[u8] = include_bytes!("../assets/type-image.png");
const ICON_TYPE_SPREADSHEET: &[u8] = include_bytes!("../assets/type-spreadsheet.png");
const ICON_TYPE_PRESENTATION: &[u8] = include_bytes!("../assets/type-presentation.png");
const ICON_TYPE_PDF: &[u8] = include_bytes!("../assets/type-pdf.png");
const ICON_TYPE_DOCUMENT: &[u8] = include_bytes!("../assets/type-document.png");
const ICON_TYPE_BINARY: &[u8] = include_bytes!("../assets/type-binary.png");
const ICON_TYPE_SCRIPT: &[u8] = include_bytes!("../assets/type-script.png");
const ICON_TYPE_FONT: &[u8] = include_bytes!("../assets/type-font.png");
const ICON_TYPE_DATABASE: &[u8] = include_bytes!("../assets/type-database.png");
const ICON_TYPE_DISC: &[u8] = include_bytes!("../assets/type-disc.png");
const ICON_TYPE_PACKAGE: &[u8] = include_bytes!("../assets/type-package.png");

thread_local! {
    static FILE_ICON_CACHE: RefCell<HashMap<&'static str, gtk::gdk_pixbuf::Pixbuf>> =
        RefCell::new(HashMap::new());
}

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

fn image_from_bytes(bytes: &'static [u8], size: gtk::IconSize) -> gtk::Image {
    match pixbuf(bytes) {
        Some(pb) => gtk::Image::from_pixbuf(Some(&pb)),
        None => gtk::Image::from_icon_name(Some("image-missing"), size),
    }
}

pub fn menu_item(label: &str, icon: &'static [u8]) -> gtk::MenuItem {
    let item = gtk::MenuItem::new();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let image = image_from_bytes(icon, gtk::IconSize::Menu);
    let text = gtk::Label::new(Some(label));
    text.set_xalign(0.0);
    row.pack_start(&image, false, false, 0);
    row.pack_start(&text, true, true, 0);
    item.add(&row);
    item
}

pub fn set_button_icon(button: &gtk::Button, icon: &'static [u8]) {
    let image = image_from_bytes(icon, gtk::IconSize::Button);
    button.set_image(Some(&image));
    button.set_always_show_image(true);
}

fn type_icon(kind: EntryType, path: &Path) -> (&'static str, &'static [u8]) {
    match kind {
        EntryType::Dir => ("folder", ICON_TYPE_FOLDER),
        EntryType::Symlink => ("symlink", ICON_TYPE_SYMLINK),
        EntryType::Other => ("file", ICON_TYPE_FILE),
        EntryType::File => {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            let ext = ext.as_str();
            match ext {
                "md" | "markdown" | "mdx" => ("markdown", ICON_TYPE_MARKDOWN),
                "pdf" => ("pdf", ICON_TYPE_PDF),
                "doc" | "docx" | "odt" | "rtf" | "pages" => ("document", ICON_TYPE_DOCUMENT),
                "txt" | "text" | "log" | "nfo" | "me" | "asc" => ("text", ICON_TYPE_TEXT),
                "rs" | "py" | "pyw" | "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "go"
                | "java" | "kt" | "kts" | "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "cs"
                | "rb" | "php" | "swift" | "scala" | "lua" | "vue" | "svelte" | "html" | "htm"
                | "css" | "scss" | "sass" | "less" | "xml" | "dart" | "zig" | "nim" | "hs"
                | "ml" | "ex" | "exs" | "erl" | "clj" | "gradle" => ("code", ICON_TYPE_CODE),
                "json" | "jsonc" | "json5" => ("json", ICON_TYPE_JSON),
                "toml" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "env" | "properties" => {
                    ("config", ICON_TYPE_CONFIG)
                }
                "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "7z" | "rar" | "lz4"
                | "lzma" | "cab" | "jar" | "war" => ("archive", ICON_TYPE_ARCHIVE),
                "mp3" | "flac" | "wav" | "ogg" | "oga" | "m4a" | "aac" | "opus" | "wma"
                | "aiff" | "mid" | "midi" | "alac" => ("audio", ICON_TYPE_AUDIO),
                "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" | "wmv" | "m4v" | "mpg" | "mpeg"
                | "ogv" | "3gp" | "mts" | "m2ts" => ("video", ICON_TYPE_VIDEO),
                "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" | "tif"
                | "tiff" | "psd" | "raw" | "heic" | "avif" | "xcf" => ("image", ICON_TYPE_IMAGE),
                "xls" | "xlsx" | "xlsm" | "csv" | "tsv" | "ods" | "numbers" => {
                    ("spreadsheet", ICON_TYPE_SPREADSHEET)
                }
                "ppt" | "pptx" | "odp" | "key" => ("presentation", ICON_TYPE_PRESENTATION),
                "bin" | "exe" | "so" | "o" | "a" | "dll" | "dylib" | "out" | "class" | "wasm"
                | "pyc" | "pyo" | "ko" => ("binary", ICON_TYPE_BINARY),
                "sh" | "bash" | "zsh" | "fish" | "bat" | "cmd" | "ps1" => {
                    ("script", ICON_TYPE_SCRIPT)
                }
                "ttf" | "otf" | "woff" | "woff2" | "eot" => ("font", ICON_TYPE_FONT),
                "db" | "sqlite" | "sqlite3" | "sql" | "mdb" | "accdb" => {
                    ("database", ICON_TYPE_DATABASE)
                }
                "iso" | "img" | "dmg" | "vmdk" | "vdi" | "qcow2" => ("disc", ICON_TYPE_DISC),
                "deb" | "rpm" | "apk" | "appimage" | "pkg" | "flatpak" | "snap" | "msi"
                | "xbps" => ("package", ICON_TYPE_PACKAGE),
                _ => {
                    if ext.is_empty() {
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or_default()
                            .to_ascii_lowercase();
                        match name.as_str() {
                            "makefile" | "dockerfile" | "justfile" => ("code", ICON_TYPE_CODE),
                            "readme" | "license" | "changelog" | "authors" | "notice" => {
                                ("text", ICON_TYPE_TEXT)
                            }
                            _ => ("file", ICON_TYPE_FILE),
                        }
                    } else {
                        ("file", ICON_TYPE_FILE)
                    }
                }
            }
        }
    }
}

pub fn file_type_pixbuf(kind: EntryType, path: &Path) -> Option<gtk::gdk_pixbuf::Pixbuf> {
    let (key, bytes) = type_icon(kind, path);
    FILE_ICON_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(pb) = cache.get(key) {
            return Some(pb.clone());
        }
        let pb = pixbuf(bytes)?;
        cache.insert(key, pb.clone());
        Some(pb)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(kind: EntryType, name: &str) -> &'static str {
        type_icon(kind, Path::new(name)).0
    }

    #[test]
    fn maps_common_file_extensions_and_directories() {
        assert_eq!(key(EntryType::Dir, "folder"), "folder");
        assert_eq!(key(EntryType::Symlink, "link.txt"), "symlink");
        assert_eq!(key(EntryType::File, "notes.txt"), "text");
        assert_eq!(key(EntryType::File, "README.md"), "markdown");
        assert_eq!(key(EntryType::File, "archive.zip"), "archive");
        assert_eq!(key(EntryType::File, "firmware.bin"), "binary");
        assert_eq!(key(EntryType::File, "song.mp3"), "audio");
        assert_eq!(key(EntryType::File, "clip.mp4"), "video");
        assert_eq!(key(EntryType::File, "photo.png"), "image");
        assert_eq!(key(EntryType::File, "main.rs"), "code");
        assert_eq!(key(EntryType::File, "config.toml"), "config");
        assert_eq!(key(EntryType::File, "unknown.xyz"), "file");
    }
}
