use std::{cell::Cell, rc::Rc, thread};

use tokio::sync::mpsc::UnboundedSender;
use wxdragon::prelude::*;

use super::{
    AiGwActionResult, ApiClient, GuiMessage,
    controls::Choice,
    text::{GuiLocale, GuiText},
};

const LIMITS_MB: &[u32] = &[0, 256, 512, 1024, 2048, 5120, 10240];

fn choices(current: u32) -> Vec<u32> {
    let mut limits = LIMITS_MB.to_vec();
    if let Err(index) = limits.binary_search(&current) {
        limits.insert(index, current);
    }
    limits
}

#[derive(Clone)]
pub(super) struct Picker {
    pub(super) choice: Choice,
    text: GuiText,
    saved: Rc<Cell<Option<u32>>>,
    saving: Rc<Cell<bool>>,
}

impl Picker {
    pub(super) fn new(
        parent: &Panel,
        text: GuiText,
        api: ApiClient,
        tx: UnboundedSender<GuiMessage>,
    ) -> Self {
        let choice = Choice::builder(parent)
            .with_size(Size::new(222, 34))
            .with_choices(vec![text.request_log_limit(None)])
            .with_selection(0)
            .build();
        choice.enable(false);
        choice.set_tooltip(text.request_log_limit_help());
        let picker = Self {
            choice,
            text,
            saved: Default::default(),
            saving: Default::default(),
        };
        let view = picker.clone();
        choice.on_selection_changed(move |_| {
            if !choice.is_enabled() || view.saving.get() {
                return;
            }
            let (Some(previous), Some(index)) = (view.saved.get(), choice.get_selection()) else {
                return;
            };
            let Some(&next) = choices(previous).get(index as usize) else {
                return;
            };
            if next == previous {
                return;
            }
            view.saving.set(true);
            choice.enable(false);
            let (api, tx) = (api.clone(), tx.clone());
            thread::spawn(move || {
                let result = save(&api, text, previous, next);
                let _ = tx.send(GuiMessage::AiGwAction(AiGwActionResult::RequestLogLimit(
                    result,
                )));
                wxdragon::wake_up_idle();
            });
        });
        picker
    }

    pub(super) fn sync(&self, current: Option<u32>) {
        if self.saving.get() {
            return;
        }
        let Some(mb) = current else {
            self.choice.enable(false);
            return;
        };
        if self.saved.replace(current) != current {
            self.choice.enable(false);
            self.choice.clear();
            let limits = choices(mb);
            for &limit in &limits {
                self.choice
                    .append(&self.text.request_log_limit(Some(limit)));
            }
            self.choice
                .set_selection(limits.binary_search(&mb).unwrap() as u32);
        }
        self.choice.enable(true);
    }

    pub(super) fn finish(&self, saved: Option<u32>) {
        self.saving.set(false);
        // Rebuild even after a failed save: the control still shows the attempted selection.
        let previous = self.saved.take();
        self.sync(saved.or(previous));
        if saved.is_none() {
            self.choice.enable(false);
        }
    }
}

fn save(api: &ApiClient, text: GuiText, previous: u32, next: u32) -> Result<u32, String> {
    let mut config = api.get_app_config()?;
    let current = config.ai_gateway.request_log_max_mb;
    if current == next {
        return Ok(next);
    }
    if current != previous {
        return Err(match text.locale {
            GuiLocale::ZhCn => "容量上限已更改，请刷新后重试。",
            GuiLocale::EnUs => "The limit has changed. Refresh and try again.",
        }
        .into());
    }
    config.ai_gateway.request_log_max_mb = next;
    api.save_app_config(&config)?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_log_limit_preserves_custom_capacity_and_distinguishes_off_from_loading() {
        let zh = GuiText {
            locale: GuiLocale::ZhCn,
        };
        let en = GuiText {
            locale: GuiLocale::EnUs,
        };
        assert_ne!(zh.request_log_limit(None), zh.request_log_limit(Some(0)));
        assert_eq!(en.request_log_limit(Some(1024)), "Auto-clean: over 1 GB");
        assert_eq!(zh.request_log_limit(Some(1536)), "自动清理：超过 1536 MB");
        assert_eq!(choices(1536), [0, 256, 512, 1024, 1536, 2048, 5120, 10240]);
        assert_eq!(choices(1024), LIMITS_MB);
        assert_eq!(choices(u32::MAX).last(), Some(&u32::MAX));
    }
}
