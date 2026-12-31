use super::*;
use State::*;
use serde_json::json;

fn row<'a>(s: &'a Snapshot, name: &str) -> &'a Row {
    s.rows.iter().find(|r| r.name == name).unwrap()
}

#[test]
fn rechecks_coalesce_overlaps_and_stop_after_three_deadlines() {
    let now = Instant::now();
    let at = |n| now + Duration::from_secs(n);
    let report = json!({"launchId":"one"});
    let mut schedule = Rechecks::new(true, Some(&report), now).unwrap();
    let (tx, rx) = mpsc::channel();
    assert_eq!(schedule.delay(now), Some(Duration::from_secs(3)));
    schedule.poll(at(2), false, |_| panic!("too early"));
    schedule.poll(at(3), false, |_| rx);
    schedule.poll(at(4), true, |_| panic!("manual overlap"));
    tx.send(Ok(Some(report.clone()))).unwrap();
    assert!(matches!(
        schedule.poll(at(5), false, |_| unreachable!()),
        Some(ResultEvent::Updated(_))
    ));
    assert_eq!(schedule.delay(at(5)), Some(Duration::from_secs(5)));
    let (tx, rx) = mpsc::channel();
    schedule.poll(at(10), false, |_| rx);
    tx.send(Err("network".into())).unwrap();
    assert!(schedule.poll(at(11), false, |_| unreachable!()).is_none());
    assert_eq!(schedule.delay(at(11)), Some(Duration::from_secs(19)));
    let (tx, rx) = mpsc::channel();
    schedule.poll(at(29), true, |_| rx);
    schedule.poll(at(30), false, |_| panic!("timer overlap"));
    tx.send(Err("network".into())).unwrap();
    assert!(matches!(
        schedule.poll(at(31), false, |_| unreachable!()),
        Some(ResultEvent::Retry)
    ));
    assert_eq!(schedule.delay(at(31)), None);
    let (tx, rx) = mpsc::channel();
    schedule.poll(at(32), true, |_| rx);
    tx.send(Ok(None)).unwrap();
    assert!(matches!(
        schedule.poll(at(33), false, |_| unreachable!()),
        Some(ResultEvent::Disconnected)
    ));
}

#[test]
fn stale_or_unavailable_sessions_never_replace_a_record() {
    let now = Instant::now();
    let first = json!({"launchId":"old"});
    let second = json!({"launchId":"new"});
    assert!(Rechecks::new(false, Some(&first), now).is_none());
    assert!(Rechecks::new(true, None, now).is_none());
    assert!(Rechecks::new(true, Some(&json!({"launchId":" "})), now).is_none());
    let mut session = Rechecks::new(true, Some(&first), now).unwrap();
    let (tx_old, rx_old) = mpsc::channel();
    session.poll(now, true, |_| rx_old);
    session = Rechecks::new(true, Some(&second), now).unwrap();
    assert!(tx_old.send(Ok(Some(first.clone()))).is_err());
    let (tx, rx) = mpsc::channel();
    session.poll(now, true, |_| rx);
    tx.send(Ok(Some(first))).unwrap();
    assert!(matches!(
        session.poll(now, false, |_| unreachable!()),
        Some(ResultEvent::Retry)
    ));
}

#[test]
fn observed_sources_and_native_entries_preserve_launch_evidence() {
    let report = json!({
        "startupElapsedMs":3150, "availableModels":["private-model"], "launchId":"private-launch",
        "modelConfigSupported":true,"useHiddenModels":false,
        "modelControlsEnabled":true,
        "modelControlsSource":{"fastUi":true,"fastRequest":false,"fastRestore":false,"goal":false,"computerUi":false},
        "sourceObserved":{"fastRequest":true,"fastRestore":false,"inAppBrowser":true,"goal":false,
            "historyRetry":false,"computerUi":true},
        "nativeControls":{"computerUi":true},
        "remoteControlSupported":true, "remoteControlConfigured":false,
        "historyRecoveryInstalled":true,"historyResumeAdapted":true,"historyRetryAdapted":false,
        "inAppBrowserAdapted":true
    });
    let s = Snapshot::new(true, Some(&report), "09:00:00".into());
    assert_eq!(row(&s, "Fast 加速").state, Identified);
    assert_eq!(row(&s, "Goal 目标").state, Loading);
    assert_eq!(row(&s, "历史会话").state, Identified);
    assert!(row(&s, "历史会话").detail.contains("尚未确认：分页重试"));
    assert_eq!(row(&s, "内置浏览器").state, Identified);
    assert_eq!(row(&s, "远程控制").state, Loading);
    assert_eq!(row(&s, "电脑操控").value, "原生入口");
    let refreshed = s.refreshed(&json!({
        "modelCount":1, "modelConfigSupported":true,"useHiddenModels":false,
        "remoteControlSupported":true, "remoteControlConfigured":true,
        "startupElapsedMs":9000,"modelControlsEnabled":false,
        "nativeControls":{"goal":true},"sourceObserved":{"inAppBrowser":true},"inAppBrowserAdapted":false
    }), "09:00:10".into());
    assert_eq!(refreshed.timing, s.timing);
    assert_eq!(refreshed.outcome(), s.outcome());
    assert_eq!(row(&refreshed, "模型列表").value, "1 个模型");
    assert_eq!(row(&refreshed, "远程控制").state, Confirmed);
    assert_eq!(row(&refreshed, "Goal 目标").value, "原生入口");
    assert_eq!(row(&refreshed, "Fast 加速").state, Skipped);
    assert_eq!(row(&refreshed, "内置浏览器").state, Pending);
    assert!(refreshed.details().contains("已更新 09:00:10"));
    assert!(!s.details().contains("private-"));
}

#[test]
fn missing_and_partial_reports_never_inherit_the_last_result() {
    let empty = Snapshot::new(true, None, String::new());
    assert_eq!(empty.counts, [(Pending, "待确认 18 项".to_string())]);

    let failure = json!({
        "failureStage":"connection","startupElapsedMs":8100,
        "commandsMode":true,"modeChanged":false,"persistentConfigured":false,
        "recoverySnapshot":true,"apiBaseConfigured":true,
    });
    let partial = Snapshot::new(false, Some(&failure), String::new());
    assert_eq!(partial.outcome(), "未完成");
    assert_eq!(row(&partial, "客户端连接").state, Failed);
    assert_eq!(row(&partial, "本机配置").state, Pending);
    assert_eq!(row(&partial, "对话模式").state, Confirmed);
    assert_eq!(row(&partial, "持续模式").state, Skipped);
    assert_eq!(row(&partial, "内置浏览器").state, Unchecked);
    assert_eq!(
        partial.rows.iter().filter(|r| r.state == Unchecked).count(),
        14
    );

    let sync = json!({"failureStage":"sync","desktopConnected":true});
    let s = Snapshot::new(false, Some(&sync), String::new());
    assert_eq!(row(&s, "客户端连接").state, Confirmed);
    assert_eq!(row(&s, "本机配置").state, Failed);
    assert_eq!(row(&s, "内置浏览器").state, Pending);
}

#[test]
fn launch_success_and_browser_results_are_independent() {
    let mut report = json!({
        "modelControlsEnabled":false,
        "modelControlsSource":{"externalBrowserUi": true},
        "inAppBrowser":{
            "paneEnabled":true, "featureEnabled":true,
            "nativeGate":false,"adapted":true,"gateEnabled":true,
            "reason":"loading","available":false
        }
    });
    let check = |r: &Value, state, value| {
        let s = Snapshot::new(true, Some(r), String::new());
        assert_eq!(s.outcome(), "已完成");
        assert_eq!(row(&s, "Fast 加速").state, Skipped);
        assert_eq!(row(&s, "外部浏览器").state, Identified);
        let browser = row(&s, "内置浏览器");
        assert_eq!((browser.state, browser.value.as_str()), (state, value));
    };
    check(&report, Loading, "等待加载");
    report["inAppBrowser"]["reason"] = json!("statsig-disabled");
    check(&report, Attention, "暂不可用");
    report["inAppBrowser"]["reason"] = json!("available");
    check(&report, Pending, "待确认");
    report["inAppBrowser"]["available"] = json!(true);
    check(&report, Confirmed, "客户端允许");
    let hook_only = Snapshot::new(true, Some(&report), String::new());
    assert!(!row(&hook_only, "内置浏览器").detail.contains("Statsig"));
    report["runtimeEvidence"] =
        json!({"inAppBrowserAvailable":true,"inAppBrowserReason":"available","browserPane":true});
    let matched = hook_only.refreshed(&report, String::new());
    assert!(
        row(&matched, "内置浏览器")
            .detail
            .contains("Statsig 兼容：已生效")
    );
    report["inAppBrowser"]["paneEnabled"] = json!(false);
    let stale = matched.refreshed(&report, String::new());
    assert!(!row(&stale, "内置浏览器").detail.contains("Statsig"));
    report["inAppBrowser"]["nativeGate"] = json!(true);
    report["inAppBrowser"]["adapted"] = json!(false);
    check(&report, Confirmed, "客户端允许");
}

#[test]
fn rollup_counts_rows_once_and_only_copies_allowed_fields() {
    let report = json!({
        "availableModels":["private-model"],"modelConfigSupported":true,"useHiddenModels":false,
        "keyGatesEnabled":5,"keyGatesExpected":5,
        "modelControlsSource":{"fastUi":true,"fastRequest":true,"fastRestore":false,"pluginUi":true},
        "pluginCatalogBridgeInstalled":true,"pluginCatalogDispatchPatched":true,
        "pluginCatalogResponsesAdapted":0, "pluginCatalogCacheRefreshAttempted":true,
        "pluginCatalogCacheRefreshed":false,"pluginCatalogCacheRefreshError":"private-log",
        "inAppBrowser":{"reason":"private-cause"},"remoteControlSupported":false,
        "bootstrapSource":"private-source","localInitializeUrl":"private-url","targetId":"private-id"
    });
    let s = Snapshot::new(true, Some(&report), String::new());
    assert_eq!(
        s.counts,
        [
            (Confirmed, "已确认 2 项".into()),
            (Identified, "仅识别 1 项".into()),
            (Skipped, "未启用 1 项".into()),
            (Attention, "异常 1 项".into()),
            (Pending, "待确认 13 项".into()),
        ]
    );
    assert!(!s.details().contains("private-"));
    assert_eq!(row(&s, "模型列表").value, "1 个模型");
    assert_eq!(row(&s, "插件目录").state, Attention);
    assert_eq!(row(&s, "插件安装").state, Pending);
    assert_eq!(row(&s, "Fast 加速").state, Identified);
}

#[test]
fn prediction_read_failure_is_distinct_from_a_missing_sample_method() {
    let snapshot = |status: &str| {
        Snapshot::new(true, Some(&json!({
            "modelConfigSupported": true, "useHiddenModels": false, "modelCount": 1,
            "runtimeEvidence": {"predictionStatus":status}
        })), String::new())
    };
    let unavailable = snapshot("metadataUnavailable");
    let detail = &row(&unavailable, "模型列表").detail;
    assert!(detail.contains("未读到当前会话信息"));
    assert!(!detail.contains("未提供原生预测采样接口"));
    assert!(snapshot("unsupported").details().contains("客户端未提供原生预测采样接口"));
    assert!(!snapshot("arbitrary-error-text").details().contains("arbitrary-error-text"));
}

#[test]
fn current_restrictions_override_success_and_official_results_override_stale_hooks() {
    let mut report = json!({
        "inAppBrowser":{"available":false,"paneEnabled":false,"reason":"statsig-disabled"},
        "runtimeEvidence":{
            "inAppBrowserAllowed":true,"inAppBrowserAvailable":null,
            "externalBrowserAvailable":true,"computerAvailable":true
        }
    });
    let allowed = Snapshot::new(true, Some(&report), String::new());
    for name in ["内置浏览器", "外部浏览器", "电脑操控"] {
        let item = row(&allowed, name);
        assert_eq!(item.value, "客户端允许");
        assert!(!item.detail.contains("待确认"));
        assert!(!item.detail.contains("statsig-disabled"));
    }
    report["runtimeEvidence"]["agentPageLoaded"] = json!(true);
    let loaded = allowed.refreshed(&report, String::new());
    assert_eq!(row(&loaded, "内置浏览器").value, "页面已加载");
    for key in ["inAppBrowserUsed", "externalBrowserUsed", "computerUsed"] {
        report["runtimeEvidence"][key] = json!(true);
    }
    let used = loaded.refreshed(&report, String::new());
    for name in ["内置浏览器", "外部浏览器", "电脑操控"] {
        assert_eq!(row(&used, name).value, "调用成功");
    }
    assert!(row(&used, "外部浏览器").detail.contains("未检查扩展"));
    report["runtimeEvidence"]["inAppBrowserAllowed"] = json!(false);
    report["runtimeEvidence"]["externalBrowserAllowed"] = json!(false);
    report["runtimeEvidence"]["externalBrowserReason"] = json!("private-reason");
    report["runtimeEvidence"]["computerAvailable"] = json!(false);
    report["runtimeEvidence"]["computerReason"] = json!("unsupported-platform");
    let blocked = used.refreshed(&report, String::new());
    for name in ["内置浏览器", "外部浏览器", "电脑操控"] {
        let item = row(&blocked, name);
        assert_eq!(item.state, Attention);
        assert!(item.detail.contains("曾调用成功"));
        assert!(item.detail.contains("当前限制"));
    }
    assert!(!blocked.details().contains("private-"));
    assert!(row(&blocked, "电脑操控").detail.contains("当前平台"));
}

#[test]
fn optional_data_distinguishes_observation_from_real_use() {
    let report = json!({
        "sourceObserved":{"inAppBrowser":true, "pluginSidebarUi":true, "historyRetry":true},
        "inAppBrowserAdapted":false,"historyRecoveryInstalled":true,"historyRetryAdapted":false,
        "modelControlsSource":{"pluginSidebarUi":false,"pluginInstallUi":false},
        "nativeControls":{"historyRetry":true},
        "pluginCatalogBridgeInstalled":true, "pluginCatalogDispatchPatched":true,
        "runtimeEvidence":{
            "inAppBrowserAvailable":null, "inAppBrowserReason":"statsig-disabled",
            "externalBrowserReason":"disabled",
            "computerAvailable":"true", "computerReason":"disabled",
            "pluginSidebarVisible":true,"powerVisible":true,"catalogReceived":true,"goalUpdated":true
        }
    });
    let s = Snapshot::new(true, Some(&report), String::new());
    for name in ["内置浏览器", "外部浏览器", "电脑操控"] {
        let item = row(&s, name);
        assert_eq!(item.state, Pending);
        assert!(item.detail.contains("实测"));
        assert!(!item.detail.contains("待确认"));
    }
    assert!(!s.details().contains("未适配"));
    assert_eq!(row(&s, "历史会话").state, Identified);
    assert!(
        row(&s, "历史会话")
            .detail
            .contains("分页重试：已识别原生逻辑")
    );
    assert_eq!(row(&s, "插件安装").value, "侧栏可见");
    assert_eq!(row(&s, "Power 滑杆").value, "滑杆可见");
    assert_eq!(row(&s, "插件目录").value, "已收到目录");
    assert!(row(&s, "插件目录").detail.contains("目录连接：已连接"));
    assert_eq!(row(&s, "Goal 目标").value, "目标已更新");
    let mut updated = report;
    updated["runtimeEvidence"]["pluginInstallSucceeded"] = json!(true);
    updated["runtimeEvidence"]["historyConfigRecovered"] = json!(true);
    let installed = s.refreshed(&updated, String::new());
    assert_eq!(row(&installed, "插件安装").value, "安装请求成功");
    assert!(row(&installed, "插件安装").detail.contains("共用入口"));
    assert_eq!(row(&installed, "历史会话").value, "准备已恢复");
    updated["runtimeEvidence"]["historyRetryReturned"] = json!(true);
    let retried = installed.refreshed(&updated, String::new());
    assert_eq!(row(&retried, "历史会话").value, "重试已返回");
    assert!(
        row(&retried, "历史会话")
            .detail
            .contains("是否加载出更多消息")
    );
}

#[test]
fn narrow_and_scaled_layouts_keep_all_hits_inside_the_card() {
    let report = json!({
        "runtimeEvidence":{"pluginInstallSucceeded":true,"agentPageLoaded":true,"computerAvailable":true},
        "remoteControlSupported":true,"remoteControlConfigured":false,
        "modelControlsEnabled":false,
        "nativeControls":{"power":true},
        "i18nEnabled":false
    });
    let s = Snapshot::new(true, Some(&report), "12 月 30 日  09:00:00".into());
    for (width, font, stacked, cols) in [
        (1480, 14, false, 1),
        (806, 14, false, 1),
        (806, 24, true, 2),
        (618, 14, true, 2),
        (320, 14, true, 1),
    ] {
        let layout = Layout::measure(
            width,
            Some(&s),
            [true; 3],
            "已断开，保留原结果",
            |text| text.chars().count() as i32 * font,
            font + 4,
        );
        assert_eq!(layout.stacked, stacked);
        let first_y = layout.items.iter().map(|r| r.y).min().unwrap();
        assert_eq!(
            layout.items[..PER_GROUP]
                .iter()
                .filter(|r| r.y == first_y)
                .count(),
            cols
        );
        let card = layout.card;
        let mut header = vec![
            layout.timing,
            layout.recheck,
            layout.all,
            layout.notice.as_ref().unwrap().0,
        ];
        header.extend(layout.counts.iter().copied());
        for (i, r) in header.iter().enumerate() {
            assert!(r.x >= card.x && r.x + r.width <= card.x + card.width);
            assert!(r.y + r.height <= card.y);
            for other in &header[i + 1..] {
                assert!(
                    other.x >= r.x + r.width
                        || r.x >= other.x + other.width
                        || other.y >= r.y + r.height
                        || r.y >= other.y + other.height
                );
            }
        }
        for (i, r) in layout.items.iter().enumerate() {
            assert!(r.x >= card.x && r.x + r.width <= card.x + card.width);
            assert!(r.y >= card.y && r.y + r.height <= card.y + card.height);
            for other in &layout.items[i + 1..] {
                assert!(
                    other.x >= r.x + r.width
                        || r.x >= other.x + other.width
                        || other.y >= r.y + r.height
                        || r.y >= other.y + other.height
                );
            }
        }
    }
}

#[test]
fn collapsed_overview_keeps_attention_and_copy_targets_across_rechecks() {
    let mut s = Snapshot::new(true, None, "09:30".into());
    for row in &mut s.rows {
        row.state = Confirmed;
    }
    s.rows[1].state = Identified;
    s.rows[2].state = Skipped;
    s.rows[3].state = Pending;
    s.rows[4].state = Attention;
    let measure = |s: &Snapshot, flags| {
        Layout::measure(
            925,
            Some(s),
            flags,
            "",
            |t| t.chars().count() as i32 * 13,
            18,
        )
    };
    let before = s.details();
    let layout = measure(&s, [false; 3]);
    assert_eq!(layout.items.iter().filter(|r| r.width > 0).count(), 3);
    assert!(layout.items[4].y < layout.items[3].y && layout.items[3].y < layout.items[2].y);
    let expanded = measure(&s, [true, false, false]);
    assert!(expanded.items[..6].iter().all(|r| r.width > 0));
    assert!(expanded.items[6..].iter().all(|r| r.width == 0));
    assert_eq!(s.details(), before);
    s.rows[3].state = Confirmed;
    let checked = measure(&s, [false; 3]);
    assert_eq!(checked.items[3].width, 0);
    assert!(checked.items[2].width > 0 && checked.items[4].width > 0);
}

#[cfg(windows)]
#[test]
fn grouped_overview_expands_one_section_and_keeps_native_targets_after_refresh() {
    use crate::gui::{
        native_model_review::{capture, click},
        text::{GuiLocale, GuiText},
    };
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let frame=Frame::builder().with_title("hidden overview").build();
        let page=ScrolledWindow::builder(&frame).build();
        let column = BoxSizer::builder(Orientation::Vertical).build();
        let api=ApiClient::new(String::new(),GuiText::new(GuiLocale::ZhCn));
        let view=Overview::new(page, &column, frame, api);
        page.set_sizer(column,false);
        let report=json!({
            "launched":true,"desktopConnected":true,"routesMounted":true,"apiBaseConfigured":true,
            "localInitializeInstalled":true,"recoverySnapshot":true,"commandsMode":true,
            "i18nLayerSupported":true,"i18nEnabled":true,"keyGatesEnabled":5,"keyGatesExpected":5,
            "remoteControlSupported":true,"remoteControlConfigured":false,"modelCount":3,
            "modelConfigSupported":true,"modelControlsEnabled":true,
            "historyRecoveryInstalled":true,"historyResumeAdapted":true,
            "pluginCatalogBridgeInstalled":true,"pluginCatalogDispatchPatched":true,
            "runtimeEvidence":{"externalBrowserAllowed":true,"inAppBrowserUsed":true,"agentPageLoaded":true}
        });
        page.set_client_size(visual::dip_size(&frame, 1030, 550));
        page.layout();
        view.display(Snapshot::new(true,Some(&report),"12 月 30 日  09:30".into()));
        assert!(view.toggles[0].is_shown());
        capture(&view.panel,"enhanced-summary");
        click(&view.toggles[0]);
        let updated=view.snapshot.borrow().as_ref().unwrap().refreshed(&report,"09:31".into());
        view.display(updated);
        assert!(view.items[..6].iter().all(|b|b.is_shown()));
        capture(&view.panel,"enhanced-expanded");
        page.set_client_size(visual::dip_size(&frame, 548, 640));
        page.layout();
        view.reflow();
        click(&view.toggles[0]);
        assert!(view.items[..6].iter().any(|b|!b.is_shown()));
        capture(&view.panel,"enhanced-compact");
        frame.destroy();
    }).unwrap();
}
