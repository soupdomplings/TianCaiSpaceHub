//! The client list is global. Only selected remote candidates extend their source.
use crate::ai_gateway::config::{AiGatewayConfig, ProviderConfig};
use std::collections::BTreeMap;

pub(super) type Discoveries = BTreeMap<String, Discovery>;

#[derive(Clone)]
pub(super) struct Discovery {
    pub(super) models: Vec<String>,
    source: String,
}

fn source_key(provider: &ProviderConfig) -> Result<String, String> {
    crate::desktop::models::fingerprint(provider)
        .map_err(|_| "无法确认模型来源，请重新获取远端模型列表".to_owned())
}

impl Discovery {
    pub(super) fn new(provider: &ProviderConfig, models: Vec<String>) -> Result<Self, String> {
        Ok(Self {
            models,
            source: source_key(provider)?,
        })
    }

    fn find(&self, id: &str) -> Option<&String> {
        self.models
            .iter()
            .find(|remote| remote.eq_ignore_ascii_case(id))
    }
}

pub(super) fn source_index(config: &AiGatewayConfig, name: &str) -> Result<usize, String> {
    let mut matches = config
        .providers
        .iter()
        .enumerate()
        .filter(|(_, p)| p.name == name);
    if let Some((index, provider)) = matches.next()
        && matches.next().is_none()
        && provider.enabled
        && provider.is_client_model_source()
    {
        return Ok(index);
    }
    Err(format!(
        "渠道「{name}」已变化或不可用，请核对渠道并重新获取远端模型列表"
    ))
}

/// Validate all sources before extending any of them. The caller commits the
/// additions and the visible list together using the existing config revision.
pub(super) fn merge_selected(
    config: &mut AiGatewayConfig,
    discoveries: &Discoveries,
    origins: &BTreeMap<String, String>,
) -> Result<usize, String> {
    let mut additions: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for id in &config.codex_visible_models {
        let name = if let Some(name) = origins.get(&id.to_ascii_lowercase()) {
            name
        } else {
            // A pre-fix save could leave a visible but unroutable ID. Repair it
            // only when the fetched source is unambiguous.
            if config.select_provider(id).is_some() {
                continue;
            }
            let mut candidates = discoveries.iter().filter(|(_, d)| d.find(id).is_some());
            let Some((name, _)) = candidates.next() else {
                continue;
            };
            if candidates.next().is_some() {
                return Err(format!(
                    "多个渠道提供「{id}」，请在目标渠道取消勾选后重新勾选，再保存"
                ));
            }
            name
        };
        let index = source_index(config, name)?;
        let source = &config.providers[index];
        if source.matches_model(id) {
            continue;
        }
        let stale =
            || format!("渠道「{name}」或模型「{id}」已变化，请重新获取远端模型列表后再保存");
        let discovery = discoveries.get(name).ok_or_else(stale)?;
        let remote = discovery.find(id).ok_or_else(stale)?;
        if !additions.contains_key(&index) && source_key(source)? != discovery.source {
            return Err(stale());
        }
        additions.entry(index).or_default().push(remote.clone());
    }
    let count = additions.values().map(Vec::len).sum();
    for (index, models) in additions {
        config.providers[index].models.extend(models);
    }
    Ok(count)
}

pub(super) fn channel_groups(config: &AiGatewayConfig) -> (Vec<String>, Vec<Vec<String>>) {
    config
        .providers
        .iter()
        .filter(|p| p.enabled && p.is_client_model_source())
        .map(|p| {
            let mut by_id = BTreeMap::new();
            for id in p.models.iter().chain(p.model_aliases.keys()) {
                by_id.entry(id.to_ascii_lowercase()).or_insert(id);
            }
            let models = by_id.into_values().cloned().collect();
            (p.name.clone(), models)
        })
        .unzip()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (AiGatewayConfig, Discoveries) {
        let config = AiGatewayConfig {
            providers: ["one", "two"]
                .map(|name| ProviderConfig {
                    name: name.into(),
                    models: vec!["existing".into()],
                    model_aliases: [("alias".into(), "existing".into())].into(),
                    ..Default::default()
                })
                .into(),
            ..Default::default()
        };
        let discoveries = config
            .providers
            .iter()
            .map(|provider| {
                let models = vec![
                    "shared".into(),
                    "ALIAS".into(),
                    format!("{}-only", provider.name),
                ];
                (
                    provider.name.clone(),
                    Discovery::new(provider, models).unwrap(),
                )
            })
            .collect();
        (config, discoveries)
    }

    #[test]
    fn only_checked_sources_extend_their_models_across_channel_switches() {
        let (mut cfg, discoveries) = fixture();
        cfg.codex_visible_models = vec!["shared".into(), "alias".into(), "one-only".into()];
        let origins = [
            ("shared".into(), "two".into()),
            ("alias".into(), "one".into()),
            ("one-only".into(), "one".into()),
        ]
        .into();
        assert_eq!(merge_selected(&mut cfg, &discoveries, &origins).unwrap(), 2);
        assert_eq!(cfg.providers[0].models, ["existing", "one-only"]);
        assert_eq!(cfg.providers[1].models, ["existing", "shared"]);
        assert_eq!(
            cfg.providers[0].resolve_upstream_model("ALIAS"),
            Some("existing")
        );
        assert_eq!(merge_selected(&mut cfg, &discoveries, &origins).unwrap(), 0);
        cfg.codex_visible_models.clear();
        assert_eq!(
            merge_selected(&mut cfg, &discoveries, &BTreeMap::new()).unwrap(),
            0
        );
        assert!(cfg.select_provider("shared").is_some());
    }

    #[test]
    fn repair_only_unroutable_visible_ids_from_a_unique_fetched_channel() {
        let (mut cfg, discoveries) = fixture();
        cfg.codex_visible_models = vec!["ONE-ONLY".into(), "shared".into(), "legacy".into()];
        assert!(merge_selected(&mut cfg, &discoveries, &BTreeMap::new()).is_err());
        assert!(!cfg.providers[0].matches_model("ONE-ONLY"));
        cfg.providers[1].models.push("shared".into());
        assert_eq!(
            merge_selected(&mut cfg, &discoveries, &BTreeMap::new()).unwrap(),
            1
        );
        assert_eq!(cfg.providers[0].models, ["existing", "one-only"]);
        assert!(cfg.select_provider("legacy").is_none());
    }

    #[test]
    fn changing_a_fetched_source_rejects_the_whole_batch() {
        for edit in 0..5 {
            let (mut cfg, discoveries) = fixture();
            cfg.codex_visible_models = vec!["one-only".into(), "two-only".into()];
            let origins = [
                ("one-only".into(), "one".into()),
                ("two-only".into(), "two".into()),
            ]
            .into();
            match edit {
                0 => cfg.providers[1].api_key = "rotated".into(),
                1 => cfg.providers[1].enabled = false,
                2 => cfg.providers[1].base_url = "https://changed.invalid".into(),
                3 => cfg.providers.push(cfg.providers[1].clone()),
                _ => cfg.providers.truncate(1),
            }
            assert!(merge_selected(&mut cfg, &discoveries, &origins).is_err());
            assert_eq!(cfg.providers[0].models, ["existing"]);
        }
    }

    #[test]
    fn candidates_only_come_from_enabled_source_channels_and_include_aliases() {
        let mut config = AiGatewayConfig::default();
        let mut p = ProviderConfig::default();
        p.name = "Codex · synthetic · abc123".into(); // A user-chosen name, not a copy.
        p.enabled = true;
        p.models = vec!["a".into(), "b".into(), "A".into()];
        p.model_aliases.insert("alias".into(), "a".into());
        config.providers.push(p);
        let mut reserved = ProviderConfig::default();
        reserved.name = format!("{}fixture", crate::desktop::models::PREFIX);
        reserved.models = vec!["client-only".into()];
        reserved.enabled = true;
        config.providers.push(reserved);
        let mut disabled = ProviderConfig::default();
        disabled.name = "disabled".into();
        disabled.enabled = false;
        disabled.models = vec!["disabled-only".into()];
        config.providers.push(disabled);
        config.providers.push(ProviderConfig {
            enabled: true,
            name: "Codex · old-model · abc123".into(),
            models: vec!["old-model".into()],
            model_aliases: [("old-model-abc123".into(), "old-model".into())].into(),
            ..Default::default()
        });
        config.codex_visible_models = vec!["custom-old".into()];
        let (names, groups) = channel_groups(&config);
        assert_eq!(names, ["Codex · synthetic · abc123"]);
        assert_eq!(groups, [vec!["a", "alias", "b"]]);
    }
}
