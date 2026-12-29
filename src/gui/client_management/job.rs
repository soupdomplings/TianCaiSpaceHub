//! A click on an online action authorizes that action and version. Imports and
//! dependency-only repairs have their own review of the selected changes.
use super::{Action, Plan, Progress, Report};
use std::{
    path::PathBuf,
    sync::{Arc, mpsc},
    thread,
};

pub(super) enum Completion {
    Applied {
        report: Report,
        dependencies: Option<Report>,
        message: String,
    },
    #[cfg(target_os = "macos")]
    Finder { version: String },
    #[cfg(target_os = "linux")]
    Repaired(String),
}

pub(super) enum Event {
    Review {
        title: String,
        detail: String,
        accept: &'static str,
        decision: mpsc::Sender<bool>,
    },
    Finished(Result<Completion, String>),
    Cancelled,
}

pub(super) struct Job {
    pub row: usize,
    pub progress: Arc<Progress>,
    pub events: mpsc::Receiver<Event>,
    pub reviewing: bool,
}

enum Intent {
    Direct(Action, Option<String>),
    Review,
}

impl Intent {
    fn from_click(row: usize, action: Action, target: Option<String>, imported: bool) -> Self {
        if imported || row == 2 {
            Self::Review
        } else {
            Self::Direct(action, target)
        }
    }

    fn accept(self, plan: &Plan, tx: &mpsc::Sender<Event>) -> Result<bool, String> {
        if let Self::Direct(action, target) = self {
            if plan.action != action || target.is_some_and(|v| v != plan.version) {
                return Err("安装状态或目标版本已变化，请重新检查更新。".into());
            }
            return Ok(true);
        }
        let (decision, reply) = mpsc::channel();
        if tx
            .send(Event::Review {
                title: plan.summary.clone(),
                detail: plan.detail.clone(),
                accept: plan.action.label(),
                decision,
            })
            .is_err()
        {
            return Ok(false);
        }
        Ok(reply.recv() == Ok(true))
    }
}

impl Job {
    #[cfg(windows)]
    pub(super) fn rollback(current: String, target: String, arch: &'static str) -> Self {
        let intent = Intent::Direct(Action::Rollback, Some(target.clone()));
        Self::start(0, arch, intent, move |progress| {
            super::desktop::prepare_rollback(&current, &target, progress)
        })
    }

    pub(super) fn prepare(
        row: usize,
        action: Action,
        local: Option<PathBuf>,
        arch: &'static str,
        report: &Report,
    ) -> Self {
        let intent = Intent::from_click(row, action, report.target.clone(), local.is_some());
        #[cfg(target_os = "linux")]
        let version = report.version.clone();
        Self::start(row, arch, intent, move |progress| {
            let path = local.as_deref();
            if row == 1 {
                return super::cli::prepare(action, path, progress);
            }
            #[cfg(target_os = "linux")]
            {
                super::linux::prepare(action, path, arch, &version, progress)
            }
            #[cfg(any(windows, target_os = "macos"))]
            {
                super::desktop::prepare(action, path, progress)
            }
            #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
            Err("当前系统暂无对应安装包".into())
        })
    }

    fn start(
        row: usize,
        arch: &'static str,
        intent: Intent,
        prepare: impl FnOnce(&Progress) -> Result<Plan, String> + Send + 'static,
    ) -> Self {
        let (tx, events) = mpsc::channel();
        let progress = Arc::new(Progress::new());
        progress.stage("正在核对安装信息…");
        let worker = progress.clone();
        thread::spawn(move || {
            let ready = prepare(&worker).and_then(|plan| {
                if worker.cancelled() || !intent.accept(&plan, &tx)? || !worker.begin_apply() {
                    return Ok(None);
                }
                Ok(Some(plan))
            });
            let event = match ready {
                Ok(Some(plan)) => Event::Finished(apply(row, arch, plan, &worker)),
                Err(error) if !worker.cancelled() => Event::Finished(Err(error)),
                _ => Event::Cancelled,
            };
            let _ = tx.send(event);
        });
        Self {
            row,
            progress,
            events,
            reviewing: false,
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.progress.cancel()
    }
}

fn apply(row: usize, _arch: &str, plan: Plan, progress: &Progress) -> Result<Completion, String> {
    let version = plan.version.clone();
    let action = plan.action;
    let stage = match &plan.kind {
        super::PlanKind::Archive(_) => "正在解压并切换 Codex CLI…".to_string(),
        super::PlanKind::Command { .. } => "正在通过原渠道更新 Codex CLI…".to_string(),
        #[cfg(target_os = "linux")]
        super::PlanKind::Apt(_) => plan.detail.clone(),
        #[cfg(target_os = "macos")]
        super::PlanKind::Desktop(_) => "正在安装已验证的应用…".to_string(),
        #[cfg(windows)]
        super::PlanKind::Desktop(_) if action == Action::Rollback => {
            format!("正在回退到 {version}…")
        }
        #[cfg(windows)]
        super::PlanKind::Desktop(_) => "正在安装本地包…".to_string(),
    };
    progress.stage(&stage);
    let message = match plan.apply()? {
        super::Execution::CheckLocal(message) => message,
        #[cfg(target_os = "macos")]
        super::Execution::Finder => return Ok(Completion::Finder { version }),
    };
    #[cfg(target_os = "linux")]
    if row == 2 {
        return Ok(Completion::Repaired(message));
    }

    progress.stage("正在核对本机版本…");
    let (report, dependencies) = if row == 1 {
        (super::cli::inspect(false), None)
    } else {
        #[cfg(target_os = "linux")]
        {
            let (report, deps) = super::linux::inspect(false, _arch);
            (report, Some(deps))
        }
        #[cfg(any(windows, target_os = "macos"))]
        {
            (super::desktop::inspect(false), None)
        }
        #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
        return Err("当前系统无法确认版本。".into());
    };
    let report = report.completed(action, &version)?;
    let message = if action == Action::Update {
        String::new()
    } else {
        message
    };
    Ok(Completion::Applied {
        report,
        dependencies,
        message,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::client_management::PlanKind;
    use std::time::Duration;

    fn update_plan() -> Plan {
        Plan::new(
            Action::Update,
            "2.0.0",
            "测试",
            "不执行系统操作",
            PlanKind::Command {
                program: "no-such-command".into(),
                args: Vec::new(),
            },
        )
    }

    #[test]
    fn online_click_is_the_decision_but_cannot_switch_action_or_target() {
        for row in [0, 1] {
            let job = Job::start(
                row,
                "x64",
                Intent::from_click(row, Action::Update, Some("2.0.0".into()), false),
                |_| Ok(update_plan()),
            );
            // A non-absolute command fails inside apply, without starting a
            // process. A second confirmation would send Review here instead.
            assert!(
                matches!(job.events.recv_timeout(Duration::from_secs(2)).unwrap(),
                Event::Finished(Err(msg)) if msg.contains("软件包管理器的位置"))
            );
            assert!(job.progress.applying());
            job.progress.cancel();
            assert!(!job.progress.cancelled());
        }
        let (tx, _rx) = mpsc::channel();
        assert!(
            Intent::Direct(Action::Update, Some("1.9.0".into()))
                .accept(&update_plan(), &tx)
                .is_err()
        );
        assert!(
            Intent::Direct(Action::Install, None)
                .accept(&update_plan(), &tx)
                .is_err()
        );
        assert!(matches!(
            Intent::from_click(0, Action::Update, None, true),
            Intent::Review
        ));
        assert!(matches!(
            Intent::from_click(2, Action::Repair, None, false),
            Intent::Review
        ));
    }

    #[test]
    fn cancel_before_direct_apply_never_hands_off() {
        let job = Job::start(1, "x64", Intent::Direct(Action::Update, None), |worker| {
            worker.cancel();
            Ok(update_plan())
        });
        assert!(matches!(
            job.events.recv_timeout(Duration::from_secs(2)),
            Ok(Event::Cancelled)
        ));
        assert!(!job.progress.applying());
    }

    #[test]
    fn a_discarded_or_declined_review_never_starts_the_installer() {
        for cancel in [true, false] {
            let job = Job::start(1, "x64", Intent::Review, |_| {
                Ok(Plan::new(
                    Action::Install,
                    "0.1.0",
                    "安装",
                    "仅供测试",
                    PlanKind::Command {
                        program: "no-such-command".into(),
                        args: Vec::new(),
                    },
                ))
            });
            let Event::Review { decision, .. } =
                job.events.recv_timeout(Duration::from_secs(2)).unwrap()
            else {
                panic!("review required")
            };
            if cancel {
                job.progress.cancel()
            }
            let _ = decision.send(cancel);
            assert!(matches!(
                job.events.recv_timeout(Duration::from_secs(2)),
                Ok(Event::Cancelled)
            ));
        }
    }
}
