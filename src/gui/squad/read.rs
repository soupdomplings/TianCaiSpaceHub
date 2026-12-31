//! Current-page reads only. Worker threads never retain native controls.
use super::{ApiClient, Duration, Value, endpoint, json};
use crate::gui::squad_view;
use std::sync::{Arc, Mutex, Weak, mpsc};

type Page = (Value, Value, String);
pub(super) enum Update {
    Preview(Value, Value, String),
    Complete(Result<Page, String>),
}

// Only the current receiver owns a strong reference. Navigating away drops
// queued results and prevents the old worker from starting the next request.
type Mailbox = Mutex<Option<Update>>;
#[derive(Clone, Default)]
pub(super) struct Slot(std::rc::Rc<std::cell::RefCell<Option<Arc<Mailbox>>>>);
impl Slot {
    pub fn begin(&self) -> Weak<Mailbox> {
        let next = Arc::new(Mutex::new(None));
        let slot = Arc::downgrade(&next);
        self.0.replace(Some(next));
        slot
    }
    pub fn cancel(&self) {
        self.0.borrow_mut().take();
    }
    pub fn take(&self) -> Option<Update> {
        let update = self.0.borrow().as_ref()?.lock().ok()?.take();
        if matches!(update, Some(Update::Complete(_))) {
            self.cancel();
        }
        update
    }
}

pub(super) fn identity(state: &Value) -> Value {
    json!({"userId":state["user"]["id"],"generation":state["accountGeneration"]})
}

#[derive(Clone)]
pub(super) struct PageRead {
    pub api: ApiClient,
    pub key: String,
    pub page: usize,
    pub start: String,
    pub end: String,
    pub previous: Value,
    pub slot: Weak<Mailbox>,
}
impl PageRead {
    fn post(&self, update: Update) {
        if let Some(mail) = self.slot.upgrade() {
            *mail.lock().unwrap_or_else(|e| e.into_inner()) = Some(update);
            #[cfg(not(test))]
            wxdragon::wake_up_idle();
        }
    }
    fn current(&self) -> Result<(), String> {
        if self.slot.strong_count() == 0 {
            return Err("页面已切换".into());
        }
        Ok(())
    }
    pub fn run(self, session: Option<Value>, force: bool) {
        self.post(Update::Complete(self.load(session, force)));
    }
    fn status(&self) -> Result<Value, String> {
        self.current()?;
        self.api
            .get_with_timeout("/api/desktop/squad/status", Duration::from_secs(70))
    }

    fn request(
        &self,
        state: &Value,
        path: &str,
        query: &[(String, String)],
        list_first: bool,
    ) -> Result<Value, String> {
        self.current()?;
        self.api.desktop_post("/api/desktop/squad/request",
            &json!({"method":"GET","path":path,"query":query,"expected_account":identity(state),"list_first":list_first}))
    }

    fn load(&self, session: Option<Value>, force: bool) -> Result<Page, String> {
        self.current()?;
        if force {
            self.api
                .desktop_post("/api/desktop/squad/refresh", &json!({}))?;
        }
        if let Some(session) = session {
            self.api
                .desktop_post("/api/desktop/squad/session", &session)?;
        }
        self.current()?;
        if self.key == "account" {
            // The badge already reads this on startup. Its cached response is
            // valid only for the current account and login generation.
            let mut profile: Value = self
                .api
                .get_with_timeout("/api/desktop/squad/profile", Duration::from_secs(70))?;
            if profile["signedIn"] != true {
                return Ok((profile, Value::Null, self.key.clone()));
            }
            profile["menus"] = if identity(&profile) == identity(&self.previous)
                && self.previous["user"]["run_mode"] == profile["user"]["run_mode"]
                && self.previous["menus"].is_array()
            {
                self.previous["menus"].clone()
            } else {
                crate::desktop::squad::menus(
                    &json!({"payment_enabled":false}),
                    &profile["user"],
                    &Value::Null,
                )
                .into()
            };
            self.current()?;
            return self.dashboard(profile, true);
        }
        let state = self.status()?;
        if state["signedIn"] != true {
            return Ok((state, Value::Null, self.key.clone()));
        }
        let key = self.key.clone();
        if !state["menus"]
            .as_array()
            .is_some_and(|m| m.iter().any(|m| m["id"] == key))
        {
            if matches!(key.as_str(), "organization-admin" | "organization-usage")
                && state["user"]["run_mode"] != "simple"
            {
                if state["organizationUnknown"] == true {
                    return Ok((state, json!({"loadError":"未能读取组织权限。"}), key));
                }
                if squad_view::organization_denied(&state) {
                    return Ok((state, Value::Null, key));
                }
            }
            return self.dashboard(state, false);
        }
        let data = self
            .body(&state)
            .unwrap_or_else(|error| json!({"loadError":error}));
        Ok((state, data, key))
    }
    fn body(&self, state: &Value) -> Result<Value, String> {
        if self.key == "organization" && !state["organization"].is_null() {
            return Ok(state["organization"].clone());
        }
        if self.key.starts_with("custom-") {
            return Ok(state["menus"]
                .as_array()
                .and_then(|menus| menus.iter().find(|m| m["id"] == self.key))
                .map(|m| m["tool"].clone())
                .unwrap_or(Value::Null));
        }
        let path = endpoint(&self.key);
        let query = squad_view::query(&self.key, self.page, self.start.clone(), self.end.clone());
        let list = self.request(state, path, &query, self.key == "keys")?;
        if self.key != "keys" || list["usagePending"] != true {
            return Ok(list);
        }
        self.post(Update::Preview(state.clone(), list, self.key.clone()));
        self.request(state, path, &query, false)
    }

    fn dashboard(&self, profile: Value, need_status: bool) -> Result<Page, String> {
        let mut state = profile.clone();
        let mut data = json!({});
        let key = "account".to_owned();
        self.post(Update::Preview(state.clone(), data.clone(), key.clone()));
        {
            let (tx, rx) = mpsc::channel();

            for part in ["status", "stats", "trend"] {
                if part == "status" && !need_status {
                    continue;
                }
                let sender = tx.clone();
                let worker = self.clone();
                let profile = profile.clone();
                std::thread::spawn(move || {
                    let value = match part {
                        "status" => worker.status(),
                        "stats" => worker.request(&profile, "/usage/dashboard/stats", &[], false),
                        _ => squad_view::recent_week().and_then(|q| {
                            worker.request(&profile, "/usage/dashboard/trend", &q, false)
                        }),
                    };
                    let _ = sender.send((part, value));
                });
            }
            drop(tx);
            for (part, result) in rx {
                self.current()?;
                if part == "status" {
                    let full = result?;
                    if full["signedIn"] != true || identity(&full) != identity(&profile) {
                        state = full;
                        data = Value::Null;
                        break;
                    }
                    state = full;
                } else {
                    match result {
                        Ok(value) => data[part] = value,
                        Err(reason) => {
                            let name = if part == "stats" {
                                "今日统计"
                            } else {
                                "七天趋势"
                            };
                            data["dashboardError"] = format!(
                                "{name}未刷新：{}",
                                crate::gui::squad_browser::friendly_error(&reason)
                            )
                            .into();
                        }
                    }
                }
                self.post(Update::Preview(state.clone(), data.clone(), key.clone()));
            }
        }
        if state["signedIn"] == true && identity(&state) != identity(&profile) {
            return Ok((state, json!({"loadError":"账户已切换，请刷新。"}), key));
        }
        Ok((state, data, key))
    }
}

#[cfg(test)]
#[test]
fn old_page_cannot_overwrite_new_preview_or_completion() {
    let slot = Slot::default();
    let first = slot.begin();
    let late = first.upgrade().unwrap();
    let second = slot.begin();
    *late.lock().unwrap() = Some(Update::Complete(Err("stale".into())));
    assert!(slot.take().is_none());
    drop(late);
    assert!(first.upgrade().is_none());
    *second.upgrade().unwrap().lock().unwrap() =
        Some(Update::Preview(Value::Null, json!({}), "keys".into()));
    assert!(matches!(slot.take(),Some(Update::Preview(_,_,key)) if key=="keys"));
    *second.upgrade().unwrap().lock().unwrap() = Some(Update::Complete(Err("current".into())));
    assert!(matches!(slot.take(),Some(Update::Complete(Err(e))) if e=="current"));
    assert!(second.upgrade().is_none());
    let third = slot.begin();
    slot.cancel();
    assert!(third.upgrade().is_none());
}

// Exercise the real desktop reader and mailbox over a loopback API, without a
// window or a native event loop. Timings describe data readiness, not painting.
#[cfg(test)]
pub(crate) fn test_reader(origin: String) -> impl Fn(&str, usize, bool) -> (u128, u128) {
    use crate::gui::text::{GuiLocale, GuiText};
    use std::time::Instant;
    let api = ApiClient::new(origin, GuiText::new(GuiLocale::ZhCn));
    move |key, page, force| {
        let start = Instant::now();
        let slot = Slot::default();
        let read = PageRead {
            api: api.clone(),
            key: key.into(),
            page,
            start: "2026-12-30".into(),
            end: "2026-12-30".into(),
            previous: Value::Null,
            slot: slot.begin(),
        };
        let worker = std::thread::spawn(move || read.run(None, force));
        let mut first = None;
        loop {
            match slot.take() {
                Some(Update::Preview(state, data, selected)) => {
                    assert_eq!(selected, key);
                    assert_eq!(state["user"]["id"], 7);
                    if key == "keys" {
                        assert_eq!(data["usagePending"], true);
                        assert!(data["items"][0]["total_actual_cost"].is_null());
                    }
                    first.get_or_insert(start.elapsed().as_millis());
                }
                Some(Update::Complete(result)) => {
                    let elapsed = start.elapsed().as_millis();
                    let (state, data, selected) = result.unwrap();
                    assert_eq!(selected, key);
                    assert_eq!(state["signedIn"], true);
                    assert!(data["loadError"].is_null() && data["dashboardError"].is_null());
                    if key == "keys" {
                        assert_eq!(data["items"][0]["total_actual_cost"], 3.75);
                    }
                    worker.join().unwrap();
                    return (first.unwrap_or(elapsed), elapsed);
                }
                None => {
                    assert!(
                        start.elapsed() < Duration::from_secs(5),
                        "waiting for {key}"
                    );
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
        }
    }
}
