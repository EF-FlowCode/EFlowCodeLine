use super::{Segment, SegmentData};
use crate::config::{InputData, SegmentId, TranscriptEntry};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Default)]
pub struct ModelSegment;

impl ModelSegment {
    pub fn new() -> Self {
        Self
    }
}

impl Segment for ModelSegment {
    fn collect(&self, input: &InputData) -> Option<SegmentData> {
        let mut metadata = HashMap::new();
        metadata.insert("model_id".to_string(), input.model.id.clone());
        metadata.insert("display_name".to_string(), input.model.display_name.clone());

        // Prefer the model recorded in the transcript over Claude Code's reported
        // display_name. With a relay that maps model names, Claude Code only knows
        // the configured (often Claude) name, while each assistant message in the
        // transcript records the model that actually answered (gpt-*, deepseek-*,
        // glm-*, ...). Fall back to display_name/id when the transcript has no real
        // assistant message yet (e.g. first render of a fresh session).
        let (transcript_model, transcript_effort) =
            model_and_effort_from_transcript(&input.transcript_path);
        let display_name = transcript_model.unwrap_or_else(|| {
            if input.model.display_name.is_empty() {
                input.model.id.clone()
            } else {
                input.model.display_name.clone()
            }
        });

        // The transcript records the effort actually used for the last reply,
        // including session-only `/effort` changes. Settings are only a fallback
        // for sessions without any assistant reply yet.
        let effort = transcript_effort.or_else(|| effort_level_for_model(&input.model.id));
        if let Some(level) = &effort {
            metadata.insert("effort_level".to_string(), level.clone());
        }

        Some(SegmentData {
            primary: display_name,
            secondary: effort.map(|l| format!("· {}", l)).unwrap_or_default(),
            metadata,
        })
    }

    fn id(&self) -> SegmentId {
        SegmentId::Model
    }
}

/// Read the model name and effort level from the last assistant messages in the
/// transcript. Each value comes from the latest assistant entry that carries it;
/// entries without a usable model (e.g. `<synthetic>` placeholders) are skipped
/// for the model. Either value is `None` when the transcript is missing/empty or
/// no assistant entry provides it.
fn model_and_effort_from_transcript<P: AsRef<Path>>(
    transcript_path: P,
) -> (Option<String>, Option<String>) {
    let Ok(file) = fs::File::open(transcript_path.as_ref()) else {
        return (None, None);
    };
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .unwrap_or_default();

    let mut model = None;
    let mut effort = None;

    for line in lines.iter().rev() {
        if model.is_some() && effort.is_some() {
            break;
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if let Ok(entry) = serde_json::from_str::<TranscriptEntry>(line) {
            if entry.r#type.as_deref() != Some("assistant") {
                continue;
            }

            if model.is_none() {
                model = entry
                    .message
                    .as_ref()
                    .and_then(|m| m.model.clone())
                    .filter(|m| !m.is_empty() && m != "<synthetic>");
            }
            if effort.is_none() {
                effort = entry.effort.filter(|e| !e.is_empty());
            }
        }
    }

    (model, effort)
}

/// Read the thinking effort level from Claude Code settings.
/// Checks `modelSettings.<model_id>.effortLevel` first (with and without a
/// `[1m]`-style suffix), then the top-level `effortLevel`.
/// settings.local.json takes priority over settings.json.
fn effort_level_for_model(model_id: &str) -> Option<String> {
    let claude_dir = dirs::home_dir()?.join(".claude");
    let base_id = model_id.split('[').next().unwrap_or(model_id);

    for filename in &["settings.local.json", "settings.json"] {
        let Ok(content) = fs::read_to_string(claude_dir.join(filename)) else {
            continue;
        };
        let Ok(settings) = serde_json::from_str::<serde_json::Value>(&content) else {
            continue;
        };

        let per_model = [model_id, base_id].into_iter().find_map(|id| {
            settings
                .get("modelSettings")?
                .get(id)?
                .get("effortLevel")?
                .as_str()
        });
        let level = per_model.or_else(|| settings.get("effortLevel")?.as_str());

        if let Some(level) = level.filter(|l| !l.is_empty()) {
            return Some(level.to_string());
        }
    }

    None
}
