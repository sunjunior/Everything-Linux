use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use gtk::glib;
use gtk::prelude::*;

use everything_core::config::normalize_roots;
use everything_core::sdk::LocalEngine;

use crate::theme;

thread_local! {
    static OPEN_WINDOW: RefCell<Option<Rc<SettingsUi>>> = RefCell::new(None);
}

struct SettingsUi {
    window: gtk::Window,
    list: gtk::ListBox,
    status: gtk::Label,
    add: gtk::Button,
    cancel: gtk::Button,
    apply: gtk::Button,
    staged: RefCell<Vec<PathBuf>>,
    initial: Vec<PathBuf>,
    busy: Cell<bool>,
    local: Arc<OnceLock<Arc<LocalEngine>>>,
}

fn show_error<P: IsA<gtk::Window>>(parent: &P, title: &str, message: &str) {
    let dialog = gtk::MessageDialog::new(
        Some(parent),
        gtk::DialogFlags::MODAL,
        gtk::MessageType::Error,
        gtk::ButtonsType::Close,
        message,
    );
    dialog.set_title(title);
    dialog.run();
    dialog.close();
}

impl SettingsUi {
    fn new(
        app: &gtk::Application,
        local: Arc<OnceLock<Arc<LocalEngine>>>,
        roots: Vec<PathBuf>,
    ) -> Rc<Self> {
        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        window.set_application(Some(app));
        window.set_title("设置 - Everything (Linux)");
        window.set_default_size(560, 380);
        window.style_context().add_class("everything-window");
        window.set_position(gtk::WindowPosition::Center);
        window.set_icon_name(Some("system-search"));

        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 10);
        vbox.set_margin_top(14);
        vbox.set_margin_bottom(12);
        vbox.set_margin_start(14);
        vbox.set_margin_end(14);
        vbox.style_context().add_class("settings-shell");

        let heading = gtk::Label::new(Some("索引路径（至少保留一个）"));
        heading.style_context().add_class("settings-heading");
        heading.set_xalign(0.0);

        let list = gtk::ListBox::new();
        list.style_context().add_class("settings-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        let scroll = gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
        scroll.style_context().add_class("result-card");
        scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scroll.set_min_content_height(180);
        scroll.set_vexpand(true);
        scroll.add(&list);

        let add = gtk::Button::with_label("添加目录…");
        theme::set_button_icon(&add, "folder-open", theme::ICON_FOLDER);
        let add_row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        add_row.pack_start(&add, false, false, 0);

        let status = gtk::Label::new(Some(""));
        status.style_context().add_class("status-label");
        status.set_xalign(0.0);
        status.set_hexpand(true);
        status.set_line_wrap(true);

        let cancel = gtk::Button::with_label("取消");
        theme::set_button_icon(&cancel, "window-close", theme::ICON_CLOSE);
        let apply = gtk::Button::with_label("应用");
        theme::set_button_icon(&apply, "object-select", theme::ICON_CHECK);
        let bottom = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        bottom.pack_start(&status, true, true, 0);
        bottom.pack_end(&apply, false, false, 0);
        bottom.pack_end(&cancel, false, false, 0);

        vbox.pack_start(&heading, false, false, 0);
        vbox.pack_start(&scroll, true, true, 0);
        vbox.pack_start(&add_row, false, false, 0);
        vbox.pack_start(&bottom, false, false, 0);
        window.add(&vbox);

        let ui = Rc::new(Self {
            window,
            list,
            status,
            add,
            cancel,
            apply,
            staged: RefCell::new(roots.clone()),
            initial: roots,
            busy: Cell::new(false),
            local,
        });

        {
            let button = ui.add.clone();
            let weak = Rc::downgrade(&ui);
            button.connect_clicked(move |_| {
                if let Some(ui) = weak.upgrade() {
                    ui.choose_directory();
                }
            });
        }
        {
            let button = ui.cancel.clone();
            let weak = Rc::downgrade(&ui);
            button.connect_clicked(move |_| {
                if let Some(ui) = weak.upgrade() {
                    if !ui.busy.get() {
                        ui.window.close();
                    }
                }
            });
        }
        {
            let button = ui.apply.clone();
            let weak = Rc::downgrade(&ui);
            button.connect_clicked(move |_| {
                if let Some(ui) = weak.upgrade() {
                    ui.apply_roots();
                }
            });
        }
        {
            let window = ui.window.clone();
            let weak = Rc::downgrade(&ui);
            window.connect_delete_event(move |_, _| {
                if weak.upgrade().is_some_and(|ui| ui.busy.get()) {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            });
        }
        ui.window.connect_destroy(|_| {
            OPEN_WINDOW.with(|slot| {
                *slot.borrow_mut() = None;
            });
        });

        ui.refresh();
        ui
    }

    fn can_apply(&self) -> bool {
        if self.busy.get() {
            return false;
        }
        let staged = self.staged.borrow();
        !staged.is_empty() && staged.as_slice() != self.initial.as_slice()
    }

    fn refresh(self: &Rc<Self>) {
        for child in self.list.children() {
            self.list.remove(&child);
        }
        let staged = self.staged.borrow().clone();
        for path in &staged {
            let row = gtk::ListBoxRow::new();
            let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            hbox.set_margin_top(4);
            hbox.set_margin_bottom(4);
            hbox.set_margin_start(4);
            hbox.set_margin_end(4);

            let label = gtk::Label::new(Some(&path.to_string_lossy()));
            label.set_xalign(0.0);
            label.set_hexpand(true);
            label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            label.set_tooltip_text(Some(&path.to_string_lossy()));
            label.set_selectable(false);

            let remove = gtk::Button::with_label("移除");
            theme::set_button_icon(&remove, "list-remove", theme::ICON_CLOSE);
            {
                let weak = Rc::downgrade(self);
                let target = path.clone();
                remove.connect_clicked(move |_| {
                    let Some(ui) = weak.upgrade() else {
                        return;
                    };
                    if ui.busy.get() {
                        return;
                    }
                    ui.staged.borrow_mut().retain(|p| p != &target);
                    ui.refresh();
                });
            }

            hbox.pack_start(&label, true, true, 0);
            hbox.pack_end(&remove, false, false, 0);
            row.add(&hbox);
            self.list.add(&row);
            row.show_all();
        }

        if !self.busy.get() {
            if staged.is_empty() {
                self.status.set_text("至少保留一个索引路径");
            } else {
                self.status
                    .set_text(&format!("共 {} 个索引路径", staged.len()));
            }
        }
        self.apply.set_sensitive(self.can_apply());
    }

    fn set_busy(self: &Rc<Self>, busy: bool) {
        self.busy.set(busy);
        self.add.set_sensitive(!busy);
        self.cancel.set_sensitive(!busy);
        self.list.set_sensitive(!busy);
        if busy {
            self.apply.set_sensitive(false);
            self.status.set_text("正在重建索引，请稍候…");
        } else {
            self.refresh();
        }
    }

    fn choose_directory(self: &Rc<Self>) {
        if self.busy.get() {
            return;
        }
        let dialog = gtk::FileChooserDialog::with_buttons(
            Some("选择要索引的目录"),
            Some(&self.window),
            gtk::FileChooserAction::SelectFolder,
            &[
                ("取消", gtk::ResponseType::Cancel),
                ("选择", gtk::ResponseType::Accept),
            ],
        );
        dialog.set_modal(true);
        dialog.set_default_response(gtk::ResponseType::Accept);
        let chosen = if dialog.run() == gtk::ResponseType::Accept {
            dialog.file().and_then(|file| file.path())
        } else {
            None
        };
        dialog.close();
        let Some(chosen) = chosen else {
            return;
        };

        let mut candidate = self.staged.borrow().clone();
        let before = candidate.len();
        candidate.push(chosen);
        match normalize_roots(&candidate) {
            Ok(normalized) => {
                if normalized.len() == before {
                    show_error(&self.window, "无法添加目录", "该目录已在列表中。");
                    return;
                }
                *self.staged.borrow_mut() = normalized;
                self.refresh();
            }
            Err(e) => show_error(&self.window, "无法添加目录", &e.to_string()),
        }
    }

    fn apply_roots(self: &Rc<Self>) {
        if !self.can_apply() {
            return;
        }
        let Some(engine) = self.local.get().cloned() else {
            show_error(&self.window, "无法应用设置", "索引仍在加载，请稍后再试。");
            return;
        };
        let roots = self.staged.borrow().clone();

        #[allow(deprecated)]
        let (tx, rx) = glib::MainContext::channel::<Result<(), String>>(glib::Priority::DEFAULT);
        let weak_rx = Rc::downgrade(self);
        rx.attach(None, move |result| {
            if let Some(ui_rx) = weak_rx.upgrade() {
                match result {
                    Ok(()) => {
                        ui_rx.busy.set(false);
                        ui_rx.window.close();
                    }
                    Err(e) => {
                        ui_rx.set_busy(false);
                        ui_rx.status.set_text(&format!("应用失败：{e}"));
                        show_error(&ui_rx.window, "无法应用设置", &e);
                    }
                }
            }
            glib::ControlFlow::Continue
        });

        self.set_busy(true);
        let spawned = std::thread::Builder::new()
            .name("settings-apply".into())
            .spawn(move || {
                let result = engine.replace_roots(roots).map_err(|e| e.to_string());
                let _ = tx.send(result);
            });
        if let Err(e) = spawned {
            self.set_busy(false);
            show_error(
                &self.window,
                "无法应用设置",
                &format!("后台线程启动失败：{e}"),
            );
        }
    }
}

pub fn open(
    app: &gtk::Application,
    parent: &gtk::ApplicationWindow,
    local: Arc<OnceLock<Arc<LocalEngine>>>,
) {
    if let Some(ui) = OPEN_WINDOW.with(|slot| slot.borrow().clone()) {
        ui.window.show_all();
        ui.window.present();
        return;
    }
    let Some(engine) = local.get().cloned() else {
        show_error(parent, "设置", "索引仍在加载，请稍后再试。");
        return;
    };
    let roots = engine.roots();
    let ui = SettingsUi::new(app, local, roots);
    ui.window.show_all();
    OPEN_WINDOW.with(|slot| {
        *slot.borrow_mut() = Some(ui.clone());
    });
    ui.window.present();
}
