//! Unsaved edits to existing Harness / ZCode rows live only in this page.
//! Keep the revision and destination observed when editing started, not the
//! revision of whichever row was last selected or refreshed.
use super::{ClientId, ClientPage, Value, json};
use std::collections::BTreeMap;

struct Edit {
    row: Value,
    view: Value,
    values: Value,
    position: (bool, i32),
}

#[derive(Default)]
pub(super) struct ModelEdits {
    original: Value,
    rows: BTreeMap<String, Edit>,
    saved: Option<(Value, Value)>,
}

impl ClientPage {
    pub(super) fn keeps_edits(&self) -> bool {
        matches!(self.id, ClientId::DeepSeekHarness | ClientId::ZCode)
    }

    pub(super) fn model_label(&self, row: &Value) -> String {
        let label = row["label"].as_str().unwrap_or("模型");
        let status = if row["removed"] == true {
            " · 已移除"
        } else if row["using"] == false {
            " · 未使用"
        } else if row["using"].is_null() && row["draft"] != true {
            " · 待核对"
        } else {
            ""
        };
        let dirty = self.has_edit(row);
        format!("{label}{}{status}", if dirty { " · 未保存" } else { "" })
    }

    fn has_edit(&self, row: &Value) -> bool {
        row["id"]
            .as_str()
            .is_some_and(|id| self.edits.borrow().rows.contains_key(id))
    }

    pub(super) fn remember_edit(&self) {
        if !self.keeps_edits() {
            return;
        }
        let snapshot = self.editing_snapshot.borrow();
        let (Some((row, view)), Some(fields)) = (snapshot.as_ref(), &self.model_fields) else {
            return;
        };
        let Some(id) = row["id"].as_str().filter(|_| row["draft"] != true) else {
            return;
        };
        let values = fields.editor_values();
        let mut edits = self.edits.borrow_mut();
        let dirty = edits.original != values;
        let was_dirty = edits.rows.contains_key(id);
        if dirty {
            let edit = edits.rows.entry(id.to_string()).or_insert_with(|| Edit {
                row: row.clone(),
                view: json!({"revision": view["revision"], "targets": view["targets"]}),
                values: Value::Null,
                position: (false, 0),
            });
            edit.values = values;
            edit.position = fields.editor_position();
        } else {
            edits.rows.remove(id);
        }
        drop(edits);
        if dirty != was_dirty {
            // Selection has already moved when called from a row click.
            // Never rebuild the native form during a text input event.
            if let Some((index, item)) = self
                .rows
                .borrow()
                .iter()
                .enumerate()
                .find(|(_, r)| r["id"] == id)
            {
                self.model_list
                    .set_row_label(index, &self.model_label(item));
            }
            self.update_edit_status();
        }
    }

    pub(super) fn saved_snapshot(&self, row: &Value) -> (Value, Value) {
        if let Some(id) = row["id"].as_str()
            && let Some(edit) = self.edits.borrow().rows.get(id)
        {
            return (edit.row.clone(), edit.view.clone());
        }
        let view = self.models.borrow();
        (
            row.clone(),
            json!({"revision": view["revision"], "targets": view["targets"]}),
        )
    }

    pub(super) fn restore_edit(&self, row: &Value) {
        if !self.keeps_edits() {
            return;
        }
        let Some(fields) = &self.model_fields else {
            return;
        };
        let mut edits = self.edits.borrow_mut();
        edits.original = fields.editor_values();
        if let Some(id) = row["id"].as_str()
            && let Some(edit) = edits.rows.get(id)
        {
            fields.restore_edit(&edit.values, edit.position);
        } else {
            fields.content.scroll_coords(0, 0);
        }
    }

    pub(super) fn edit_conflicts(&self, row: &Value) -> bool {
        let Some(id) = row["id"].as_str() else {
            return true;
        };
        let edits = self.edits.borrow();
        let Some(edit) = edits.rows.get(id) else {
            return false;
        };
        let current = self.models.borrow();
        edit.row != *row
            || edit.view["revision"] != current["revision"]
            || edit.view["targets"] != current["targets"]
    }

    pub(super) fn stale_saved_model(&self) -> bool {
        self.keeps_edits()
            && self
                .editing_snapshot
                .borrow()
                .as_ref()
                .is_some_and(|(row, view)| {
                    row["draft"] != true
                        && (view["revision"] != self.models.borrow()["revision"]
                            || view["targets"] != self.models.borrow()["targets"]
                            || self.selected().as_ref() != Some(row))
                })
    }

    pub(super) fn should_refresh_saved_model(&self) -> bool {
        self.stale_saved_model()
            && self
                .editing_snapshot
                .borrow()
                .as_ref()
                .is_some_and(|(row, _)| !self.has_edit(row))
    }

    pub(super) fn update_edit_status(&self) {
        let Some(fields) = &self.model_fields else {
            return;
        };
        let stale = self.stale_saved_model();
        let snapshot = self.editing_snapshot.borrow();
        if self.keeps_edits() {
            let dirty = snapshot.as_ref().is_some_and(|(row, _)| self.has_edit(row));
            fields.show_edit_status(dirty, stale);
        }
        let reload = stale
            || snapshot
                .as_ref()
                .is_some_and(|(_, view)| view["revision"] != self.models.borrow()["revision"]);
        fields.show_reload(reload);
    }

    pub(super) fn forget_edit(&self, row: &Value) {
        if let Some(id) = row["id"].as_str() {
            self.edits.borrow_mut().rows.remove(id);
        }
        if self.editing_id.borrow().as_deref() == row["id"].as_str() {
            self.editing_snapshot.borrow_mut().take();
            self.editing_id.borrow_mut().take();
        }
    }

    pub(super) fn model_saved_locally(&self, row: &Value, view: &Value, result: &Value) {
        if row["draft"] == true {
            self.draft.borrow_mut().take();
        }
        self.forget_edit(row);
        self.refresh_pending.set(true);
        if self.keeps_edits() && view["revision"].is_string() && result["revision"].is_string() {
            self.edits.borrow_mut().saved =
                Some((view["revision"].clone(), result["revision"].clone()));
        }
    }

    pub(super) fn reconcile_edits(&self, rows: &mut Vec<Value>) {
        if !self.keeps_edits() {
            return;
        }
        let view = self.models.borrow();
        let mut edits = self.edits.borrow_mut();
        // Only our own successful mutation can advance other unmodified
        // destinations. A refresh racing that write still has the old revision.
        let saved = edits.saved.clone();
        if saved
            .as_ref()
            .is_some_and(|(before, _)| *before != view["revision"])
        {
            edits.saved = None;
        }
        if let Some((before, after)) = &saved
            && view["revision"] == *after
            && let Some((_, base)) = self.draft.borrow_mut().as_mut()
            && base["revision"] == *before
            && base["targets"] == view["targets"]
            && base["sources"] == view["sources"]
        {
            *base = view.clone();
            if let Some((row, snapshot)) = self.editing_snapshot.borrow_mut().as_mut()
                && row["draft"] == true
            {
                *snapshot = view.clone();
            }
        }
        for (id, edit) in &mut edits.rows {
            let Some(current) = rows.iter().find(|r| r["id"] == id.as_str()) else {
                // Preserve a deleted model's work for inspection and explicit
                // discard; never send it to another row in the same position.
                let mut removed = edit.row.clone();
                removed["removed"] = true.into();
                rows.push(removed);
                continue;
            };
            if let Some((before, after)) = &saved
                && edit.view["revision"] == *before
                && view["revision"] == *after
                && edit.view["targets"] == view["targets"]
                && *current == edit.row
            {
                edit.view["revision"] = after.clone();
                // Removing another row keeps this editor mounted. Its submit
                // snapshot must advance alongside the cached edit.
                if let Some((active, base)) = self.editing_snapshot.borrow_mut().as_mut()
                    && active == current
                    && base["revision"] == *before
                {
                    base["revision"] = after.clone();
                }
            }
        }
    }

    #[cfg(all(test, windows))]
    pub(super) fn review_model_edits(&self) {
        use crate::gui::{
            native_model_review::{capture, click},
            theme,
        };
        use wxdragon::prelude::*;
        let original = self.models.borrow().clone();
        let fields = self.model_fields.as_ref().unwrap();
        let select = |i| {
            let name = format!("client-model-{i}");
            click(&self.model_list.find_window_by_name(&name).unwrap());
        };
        self.select(1);
        self.frame.layout();
        let mut second = original["copies"][0].clone();
        second["id"] = "second".into();
        second["label"] = "模型 B".into();
        second["model"] = "gpt-5.6".into();
        self.models.borrow_mut()["copies"]
            .as_array_mut()
            .unwrap()
            .push(second);
        self.render();
        let mut a = fields.editor_values();
        a["context"] = "64000".into();
        a["output"] = "8000".into();
        a["image"] = 1.into();
        a["protocol"] = 2.into();
        a["efforts"] = "low, high".into();
        a["defaultEffort"] = "high".into();
        a["sync"] = true.into();
        fields.restore_edit(&a, (true, 0));
        fields.review_label_input("模型 A 修改中");
        a["label"] = "模型 A 修改中".into();
        assert!(fields.discard.is_shown());
        assert!(self.model_label(&self.rows.borrow()[0]).contains("未保存"));
        fields.content.scroll_coords(0, 3);
        let position = fields.editor_position();
        select(1);
        assert_eq!(fields.editor_values()["label"], "模型 B");
        assert!(!fields.discard.is_shown());
        fields.review_label_input("模型 B 修改中");
        select(0);
        assert_eq!(fields.editor_values(), a);
        assert_eq!(fields.editor_position(), position);
        assert!(fields.discard.is_shown());
        let suffix = if theme::theme().is_dark {
            "dark"
        } else {
            "light"
        };
        let close = self.model_list.review_remove(1);
        assert!(close.is_enabled() && close.get_label().contains("模型 B"));
        let name = self
            .model_list
            .find_window_by_name("client-model-1")
            .unwrap();
        assert_eq!(name.get_position().y, close.get_position().y);
        assert!(close.get_position().x >= name.get_size().width);
        fields.content.scroll_coords(0, 0);
        capture(
            &self.page,
            &format!("{}-edit-preserved-{suffix}", self.id.key()),
        );
        click(&fields.discard);
        assert_eq!(fields.editor_values()["label"], "已有模型");
        assert!(!fields.discard.is_shown());
        select(1);
        assert_eq!(fields.editor_values()["label"], "模型 B 修改中");

        click(&self.model_view.add);
        fields.restore_draft(&json!({"label":"独立新增草稿"}));
        select(0);
        fields.review_label_input("保存 A");
        let (row, view) = self.editing_snapshot.borrow().clone().unwrap();
        self.model_saved_locally(&row, &view, &json!({"revision":"local-save"}));
        self.models.borrow_mut()["revision"] = "local-save".into();
        self.models.borrow_mut()["copies"][0]["label"] = "保存 A".into();
        self.render();
        assert!(!fields.discard.is_shown());
        assert_eq!(
            self.draft.borrow().as_ref().unwrap().0["draftFields"]["label"],
            "独立新增草稿"
        );
        select(1);
        assert_eq!(fields.editor_values()["label"], "模型 B 修改中");
        assert!(fields.save.is_enabled());
        // The confirmation uses A's id while B remains live. Simulate the
        // successful local response, then reintroduce A for the conflict case.
        let other = self.rows.borrow()[0].clone();
        let (_, prior) = self.saved_snapshot(&other);
        self.model_saved_locally(&other, &prior, &json!({"revision":"local-remove"}));
        self.models.borrow_mut()["revision"] = "local-remove".into();
        let removed = self.models.borrow_mut()["copies"]
            .as_array_mut()
            .unwrap()
            .remove(0);
        self.render();
        assert_eq!(self.selected().unwrap()["id"], "second");
        assert_eq!(fields.editor_values()["label"], "模型 B 修改中");
        assert!(fields.save.is_enabled() && !fields.reload.is_shown());
        let (_, base) = self.editing_snapshot.borrow().clone().unwrap();
        assert_eq!(base["revision"], "local-remove");
        self.models.borrow_mut()["copies"]
            .as_array_mut()
            .unwrap()
            .insert(0, removed);
        self.models.borrow_mut()["revision"] = "external-change".into();
        self.models.borrow_mut()["copies"][1]["label"] = "外部改动 B".into();
        self.render();
        select(0);
        select(1);
        assert_eq!(fields.editor_values()["label"], "模型 B 修改中");
        let (row, view) = self.editing_snapshot.borrow().clone().unwrap();
        assert_eq!(
            fields.body(&row, &view, self.id).unwrap()["revision"],
            "local-remove"
        );
        assert!(!self.model_list.review_remove(1).is_enabled());
        assert!(fields.reload.is_shown() && !fields.save.is_enabled());
        self.models.borrow_mut()["copies"]
            .as_array_mut()
            .unwrap()
            .pop();
        self.render();
        assert_eq!(self.selected().unwrap()["removed"], true);
        assert_eq!(fields.editor_values()["label"], "模型 B 修改中");
        click(&fields.discard);
        assert_eq!(self.rows.borrow().len(), 2);
        select(0);
        fields.review_label_input("保留正在编辑的 A");
        click(&self.model_list.review_remove(1));
        assert!(self.draft.borrow().is_none());
        assert_eq!(fields.editor_values()["label"], "保留正在编辑的 A");
        click(&fields.discard);
        *self.models.borrow_mut() = original;
        self.refresh_pending.set(false);
        self.render();
    }
}
