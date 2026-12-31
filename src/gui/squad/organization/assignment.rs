//! Add a member or department administrator without discarding the search.
use super::*;
use crate::gui::{
    controls::Choice,
    squad_dialog::{field_label, note},
};

fn text<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
    row[key].as_str().map(str::trim).filter(|s| !s.is_empty())
}

pub(super) fn member_label(row: &Value) -> String {
    let name = text(row, "username").or_else(|| text(row, "name"));
    let email = text(row, "user_email").or_else(|| text(row, "email"));
    match (name, email) {
        (Some(name), Some(email)) if name != email => format!("{name} · {email}"),
        (_, Some(email)) => email.to_string(),
        (name, _) => {
            let label = name.unwrap_or("成员");
            row["user_id"]
                .as_u64()
                .map(|id| format!("{label} · #{id}"))
                .unwrap_or_else(|| label.to_owned())
        }
    }
}

pub(super) fn removal(path: &str, row: &Value) -> Option<(String, String, &'static str, String)> {
    let (id, department_id) = row_identity(path, row)?;
    let who = member_label(row);
    let department = text(row, "department_name").map(String::from).or_else(|| {
        row["department_id"]
            .as_u64()
            .map(|id| format!("部门 #{id}"))
    });
    let scope = department.as_deref().unwrap_or("当前组织");
    match path {
        "memberships" => Some((
            format!("移除「{who}」？"),
            format!("移除后，该成员将无法再使用「{scope}」的这项成员身份。"),
            "移除成员",
            id.to_string(),
        )),
        "department-admins" => Some((
            format!("撤销「{who}」的管理员权限？"),
            format!("撤销后，该成员将不再是「{scope}」的管理员。"),
            "撤销管理员",
            format!("{department_id}/{id}"),
        )),
        _ => None,
    }
}

type Options = Vec<(u64, String)>;

fn choices(value: &Value, members: bool) -> Options {
    value
        .as_array()
        .or_else(|| value["items"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let id = row[if members { "user_id" } else { "id" }]
                .as_u64()
                .filter(|id| *id > 0)?;
            let label = if members {
                member_label(row)
            } else {
                let name = text(row, "name")?;
                if let Some(code) = text(row, "code") {
                    format!("{name} · {code}")
                } else {
                    format!("{name} · #{id}")
                }
            };
            Some((id, label))
        })
        .collect()
}

#[derive(Clone)]
struct Picker {
    control: Choice,
    rows: Rc<RefCell<Options>>,
}

impl Picker {
    fn new(card: &Panel, fields: &BoxSizer, label: &str) -> Self {
        let caption = field_label(card, label);
        fields.add(&caption, 0, SizerFlag::Bottom, card.from_dip(6));
        let control = Choice::builder(card).build();
        control.enable(false);
        fields.add(
            &control,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            card.from_dip(12),
        );
        Self {
            control,
            rows: Default::default(),
        }
    }
    fn selected(&self) -> Option<(u64, String)> {
        self.rows
            .borrow()
            .get(self.control.get_selection()? as usize)
            .cloned()
    }
    fn replace(&self, rows: Options) {
        let selected = self.selected();
        self.control.clear();
        for (_, label) in &rows {
            self.control.append(label);
        }
        self.control.clear_selection();
        if let Some(index) = selected.and_then(|(id, _)| rows.iter().position(|r| r.0 == id)) {
            self.control.set_selection(index as u32);
        }
        self.control.enable(!rows.is_empty());
        self.rows.replace(rows);
    }
}

struct Form {
    chrome: SquadDialog,
    query: TextCtrl,
    search: Button,
    member: Picker,
    department: Picker,
    selection: StaticText,
    submit: Button,
    cancel: Button,
    admin: bool,
    loading: LoadingIndicator,
    busy: Cell<bool>,
}

impl Form {
    fn new(parent: &impl WxWidget, admin: bool) -> Self {
        let title = if admin {
            "添加部门管理员"
        } else {
            "添加成员"
        };
        let chrome = SquadDialog::new(parent, title, "", Size::new(600, 520));
        let (card, fields) = chrome.section("");
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let query = TextCtrl::builder(&card)
            .with_style(TextCtrlStyle::ProcessEnter)
            .build();
        query.set_hint("输入邮箱或用户名");
        query.set_tooltip("搜索邮箱或用户名");
        query.set_min_size(Size::new(0, card.from_dip(36)));
        let search = Button::builder(&card).with_label("搜索").build();
        row.add(
            &query,
            1,
            SizerFlag::Right | SizerFlag::AlignCenterVertical,
            card.from_dip(8),
        );
        row.add(&search, 0, SizerFlag::AlignCenterVertical, 0);
        fields.add_sizer(
            &row,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            card.from_dip(16),
        );
        let member = Picker::new(&card, &fields, "成员");
        let department = Picker::new(&card, &fields, "部门");
        let selection = note(&card, "");
        selection.set_min_size(Size::new(0, -1));
        fields.add(&selection, 0, SizerFlag::Expand, 0);
        let cancel = Button::builder(&chrome.dialog)
            .with_label("取消")
            .with_id(ID_CANCEL)
            .build();
        let submit = Button::builder(&chrome.dialog)
            .with_label(if admin {
                "添加管理员"
            } else {
                "添加成员"
            })
            .with_kind(ButtonKind::Primary)
            .build();
        submit.enable(false);
        chrome
            .actions
            .add(&cancel, 0, SizerFlag::Right, card.from_dip(8));
        chrome.actions.add(&submit, 0, SizerFlag::default(), 0);
        chrome.finish();
        Self {
            loading: LoadingIndicator::new(&chrome.dialog, chrome.status),
            chrome,
            query,
            search,
            member,
            department,
            selection,
            submit,
            cancel,
            admin,
            busy: Cell::new(false),
        }
    }
    fn update(&self) -> Option<Value> {
        let pair = self.member.selected().zip(self.department.selected());
        self.submit.enable(!self.busy.get() && pair.is_some());
        let Some(((user, name), (department, label))) = pair else {
            self.selection.set_label("");
            self.selection.set_tooltip("");
            return None;
        };
        let summary = if self.admin {
            format!("将「{name}」设为「{label}」的管理员。")
        } else {
            format!("将「{name}」加入「{label}」。")
        };
        self.selection.set_label(&summary);
        self.selection.set_tooltip(&summary);
        self.selection.wrap(
            self.selection
                .get_size()
                .width
                .max(self.selection.from_dip(160)),
        );
        self.chrome.body.layout();
        self.chrome.body.fit_inside();
        Some(json!({"user_id":user,"department_id":department}))
    }
    fn status(&self, text: &str, error: bool) {
        self.chrome.status.set_label(text);
        self.chrome.status.set_foreground_color(if error {
            theme::theme().error
        } else {
            theme::theme().ink_secondary
        });
        self.chrome.status.wrap(
            (self.chrome.dialog.get_client_size().width - self.chrome.dialog.from_dip(64)).max(100),
        );
        self.chrome.dialog.layout();
    }
    fn busy(&self, busy: bool, writing: bool) {
        self.busy.set(busy);
        self.chrome.body.enable(!busy);
        self.cancel
            .set_label(if busy && writing { "关闭" } else { "取消" });
        self.update();
    }
    fn request(
        self: &Rc<Self>,
        ui: &Workspace,
        title: &str,
        request: Value,
        done: impl FnOnce(&Rc<Self>, Value) + 'static,
    ) {
        if self.busy.get() {
            return;
        }
        let writing = request["method"] == "POST";
        self.busy(true, writing);
        self.status("", false);
        let form = self.clone();
        if !dialog_job::run_scoped(
            &ui.frame,
            ui.api.clone(),
            title,
            "/api/desktop/squad/request",
            request,
            Some((self.chrome.dialog, self.loading.clone())),
            move |result| {
                form.busy(false, writing);
                if let Some(result) = result {
                    done(&form, result);
                }
            },
        ) {
            self.busy(false, writing);
            self.status("暂时无法提交，请稍后重试。", true);
        }
    }
    fn search(self: &Rc<Self>, ui: &Workspace) {
        let query = self.query.get_value();
        let request = json!({
            "method":"GET","path":format!("{}/member-candidates",ui.prefix()),
            "query":[["query",query.trim()],["limit","500"]]
        });
        let parent = ui.clone();
        self.request(ui, "查找成员", request, move |form, data| {
            let members = choices(&data, true);
            let count = members.len();
            form.member.replace(members);
            form.update();
            if count == 0 {
                form.status("没有匹配的成员，请更换邮箱或用户名。", false);
                form.query.set_focus();
                return;
            }
            if form.department.control.get_count() > 0 {
                form.member.control.set_focus();
                return;
            }
            let request = json!({"method":"GET","path":format!("{}/departments",parent.prefix())});
            form.request(&parent, "读取部门", request, |form, data| {
                form.department.replace(choices(&data, false));
                form.update();
                if form.department.control.get_count() == 0 {
                    form.status("当前没有可选部门，请先核对部门或管理权限。", false);
                }
                form.member.control.set_focus();
            });
        });
    }
}

pub(super) fn show(ui: &Workspace) -> bool {
    let admin = ui.section().path == "department-admins";
    let form = Rc::new(Form::new(&ui.dialog, admin));
    let dialog = form.chrome.dialog;
    let (f, owner) = (form.clone(), ui.clone());
    form.search.on_click(move |_| f.search(&owner));
    let (f, owner) = (form.clone(), ui.clone());
    form.query.on_text_enter(move |_| f.search(&owner));
    for picker in [&form.member, &form.department] {
        let f = form.clone();
        picker.control.on_selection_changed(move |_| {
            f.status("", false);
            f.update();
        });
    }
    let (f, owner) = (form.clone(), ui.clone());
    form.submit.on_click(move |_| {
        let Some(body) = f.update() else { return };
        let request = json!({"method":"POST","path":owner.path(),"body":body});
        let title = if admin {
            "添加部门管理员"
        } else {
            "添加成员"
        };
        f.request(&owner, title, request, |form, _| {
            form.chrome.dialog.end_modal(ID_OK)
        });
    });
    form.cancel.on_click(move |_| dialog.end_modal(ID_CANCEL));
    form.query.set_focus();
    let saved = form.chrome.show_modal() == ID_OK;
    dialog.destroy();
    saved
}

#[test]
fn organization_removal_identifies_member_and_exact_department_grant() {
    let member = json!({"id":8,"user_id":21,"department_id":4,"username":"小林","email":"a@example.invalid","department_name":"设计"});
    let (title, message, _, path) = removal("memberships", &member).unwrap();
    assert!(title.contains("a@example.invalid") && message.contains("设计"));
    assert_eq!(path, "8");
    let (_, message, _, path) = removal("department-admins", &member).unwrap();
    assert!(message.contains("管理员"));
    assert_eq!(path, "4/21");
    assert!(
        removal(
            "department-admins",
            &json!({"user_id":21,"department_id":0})
        )
        .is_none()
    );
    assert!(removal("memberships", &json!({"user_id":21})).is_none());
}

#[cfg(all(test, windows))]
pub(super) fn review_form(parent: &Frame) {
    use crate::gui::native_model_review::capture;
    let a = json!({"user_id":1,"username":"小林","email":"a@example.invalid"});
    let b = json!({"user_id":2,"username":"小林","email":"b@example.invalid"});
    for admin in [false, true] {
        let form = Form::new(parent, admin);
        form.query.change_value("小林");
        form.member
            .replace(choices(&json!({"items":[a,b,{"user_id":0}]}), true));
        assert_eq!(form.member.control.get_count(), 2);
        form.department.replace(choices(
            &json!([{"id":8,"name":"设计"},{"id":9,"name":"产品"}]),
            false,
        ));
        form.member.control.set_selection(1);
        assert!(form.update().is_none() && !form.submit.is_enabled());
        form.department.control.set_selection(0);
        assert_eq!(
            form.update().unwrap(),
            json!({"user_id":2,"department_id":8})
        );
        form.member.replace(choices(&json!([b, a]), true));
        form.department.control.set_selection(1);
        assert_eq!(
            form.update().unwrap(),
            json!({"user_id":2,"department_id":9})
        );
        form.busy(true, true);
        assert!(!form.submit.is_enabled());
        form.busy(false, true);
        assert!(
            form.submit.is_enabled() && form.selection.get_label().contains("b@example.invalid")
        );
        assert_eq!(form.query.get_value(), "小林");
        capture(
            &form.chrome.dialog,
            if admin {
                "org-add-admin"
            } else {
                "org-add-member"
            },
        );
        form.member.replace(choices(&json!([a]), true));
        assert!(form.update().is_none() && !form.submit.is_enabled());
        dialog_job::finish_dialog(form.chrome.dialog);
        form.chrome.dialog.destroy();
    }
}
