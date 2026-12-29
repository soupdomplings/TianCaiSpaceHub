use super::*;
use wxdragon::timer::Timer;

impl Management {
    pub(super) fn history(&self) {
        let v = &self.0;
        if v.pending.borrow().is_some() || v.job.borrow().is_some() {
            return;
        }
        if v.external
            .borrow()
            .as_ref()
            .is_some_and(|h| h.store.is_some())
        {
            v.activity.set_label("请等待 Microsoft Store 完成操作");
            return;
        }
        let current = v.rows[0].report.borrow().version.clone();
        if current.is_empty() {
            return;
        }
        if let Some(target) = choose(&v.page, &current) {
            if current != v.rows[0].report.borrow().version {
                v.activity.set_label("版本已变化，请重新选择");
                return;
            }
            self.begin(Job::rollback(current, target, v.host.arch));
        }
    }
}

#[derive(Clone, Copy)]
struct Picker {
    dialog: Dialog,
    status: StaticText,
    list: ListBox,
    rollback: Button,
}

impl Picker {
    fn build(parent: &ScrolledWindow, current: &str) -> Self {
        let dialog = Dialog::builder(parent, "回退 ChatGPT 桌面版")
            .with_size(parent.from_dip(452), parent.from_dip(456))
            .build();
        crate::gui::motion::install_dialog(dialog);
        let t = theme::theme();
        dialog.set_background_color(t.bg_app);
        dialog.set_font(&theme::font(theme::TextRole::Body));
        let content = BoxSizer::builder(Orientation::Vertical).build();
        let gap = dialog.from_dip(12);
        let title = label(
            &dialog,
            &format!("当前版本  {current}"),
            theme::TextRole::Title,
            t.ink_primary,
        );
        content.add(&title, 0, SizerFlag::Expand | SizerFlag::Bottom, gap);
        let status = label(
            &dialog,
            "正在获取历史版本…",
            theme::TextRole::Body,
            t.ink_secondary,
        );
        content.add(
            &status,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            dialog.from_dip(6),
        );
        let list = ListBox::builder(&dialog).build();
        list.set_name("可回退的 ChatGPT 版本");
        list.set_background_color(t.bg_card);
        list.set_foreground_color(t.ink_primary);
        list.set_font(&theme::font(theme::TextRole::Body));
        list.set_min_size(Size::new(0, dialog.from_dip(90)));
        content.add(&list, 1, SizerFlag::Expand | SizerFlag::Bottom, gap);
        let note = label(
            &dialog,
            "请先退出 ChatGPT。回退仅替换应用，不恢复历史数据。\nMicrosoft Store 后续可能自动更新。",
            theme::TextRole::Caption,
            t.ink_secondary,
        );
        content.add(&note, 0, SizerFlag::Expand | SizerFlag::Bottom, gap);
        let actions = BoxSizer::builder(Orientation::Horizontal).build();
        actions.add_stretch_spacer(1);
        let cancel = Button::builder(&dialog)
            .with_label("取消")
            .with_id(ID_CANCEL)
            .build();
        cancel.on_click(move |_| dialog.end_modal(ID_CANCEL));
        actions.add(&cancel, 0, SizerFlag::Right, dialog.from_dip(8));
        let rollback = Button::builder(&dialog)
            .with_label("下载并回退")
            .with_kind(ButtonKind::Primary)
            .build();
        rollback.enable(false);
        rollback.on_click(move |_| dialog.end_modal(ID_OK));
        actions.add(&rollback, 0, SizerFlag::default(), 0);
        content.add_sizer(&actions, 0, SizerFlag::Expand, 0);
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        outer.add_sizer(
            &content,
            1,
            SizerFlag::All | SizerFlag::Expand,
            dialog.from_dip(20),
        );
        dialog.set_sizer(outer, false);
        dialog.layout();
        dialog.centre();

        Self {
            dialog,
            status,
            list,
            rollback,
        }
    }

    fn fill(self, result: Result<Vec<String>, String>) {
        let Self {
            dialog,
            status,
            list,
            rollback,
        } = self;
        match result {
            Ok(versions) if !versions.is_empty() => {
                status.set_label("选择要回退的版本");
                for version in versions {
                    list.append(&version);
                }
                list.set_selection(0, true);
                rollback.enable(true);
                list.set_focus();
            }
            Ok(_) => status.set_label("暂时没有比当前版本更早的记录。"),
            Err(error) => status.set_label(&error),
        }
        dialog.layout();
    }
}

// The selection is also the confirmation. Cancel closes immediately, even
// while the public index is loading; only the selected build is downloaded.
fn choose(parent: &ScrolledWindow, current: &str) -> Option<String> {
    let picker = Picker::build(parent, current);
    let dialog = picker.dialog;
    let (tx, rx) = mpsc::channel();
    let current = current.to_owned();
    thread::spawn(move || {
        let _ = tx.send(super::super::desktop::history::versions(&current));
    });
    let timer = Rc::new(Timer::new(&dialog));
    let weak = Rc::downgrade(&timer);
    timer.on_tick(move |_| {
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err("未能读取历史版本。".into()),
        };
        if let Some(timer) = weak.upgrade() {
            timer.stop();
        }
        picker.fill(result);
    });
    timer.start(100, false);
    let chosen = (dialog.show_modal() == ID_OK)
        .then(|| picker.list.get_string_selection())
        .flatten();
    timer.stop();
    drop(timer);
    dialog.destroy();
    chosen
}

#[cfg(test)]
pub(super) fn review(parent: &ScrolledWindow) {
    let picker = Picker::build(parent, "26.1215.5372.0");
    assert!(!picker.rollback.is_enabled());
    picker.fill(Ok(Vec::new()));
    assert!(!picker.rollback.is_enabled());
    picker.fill(Ok([
        "26.1215.2850.0",
        "26.1212.5555.0",
        "26.1212.4238.0",
        "26.1212.2500.0",
        "26.1209.5187.0",
        "26.1209.4107.0",
        "26.1209.2770.0",
        "26.1209.2433.0",
        "26.1201.5006.0",
        "26.1123.13983.0",
    ]
    .map(String::from)
    .to_vec()));
    assert!(picker.rollback.is_enabled());
    assert_eq!(
        picker.list.get_string_selection().as_deref(),
        Some("26.1215.2850.0")
    );
    picker.list.set_selection(1, true);
    assert_eq!(
        picker.list.get_string_selection().as_deref(),
        Some("26.1212.5555.0")
    );
    assert!(
        picker.rollback.get_position().y + picker.rollback.get_size().height
            <= picker.dialog.get_client_size().height
    );
    crate::gui::native_model_review::capture(&picker.dialog, "clients-history");
    picker.dialog.destroy();
}
