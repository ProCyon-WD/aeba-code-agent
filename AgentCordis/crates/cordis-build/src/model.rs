use super::PlanError;
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::Path};
use toml::Spanned;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    pub version: u32,
    pub contracts: BTreeMap<String, Spanned<String>>,
    #[serde(default)]
    pub conditions: BTreeMap<String, bool>,
    #[serde(default)]
    pub external: Vec<Service>,
    #[serde(default)]
    pub plugins: Vec<Plugin>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Service {
    pub service: Spanned<String>,
    #[serde(default = "root")]
    pub realm: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Dependency {
    pub service: Spanned<String>,
    #[serde(default = "root")]
    pub realm: String,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plugin {
    pub id: Spanned<String>,
    #[serde(default = "enabled")]
    pub enabled: bool,
    pub when: Option<Spanned<String>>,
    #[serde(default)]
    pub provides: Vec<Service>,
    #[serde(default)]
    pub requires: Vec<Dependency>,
}

fn root() -> String {
    "root".into()
}
fn enabled() -> bool {
    true
}

pub(super) struct Source {
    pub path: String,
    pub plan: Plan,
    line_starts: Vec<usize>,
    utf8_adjustments: Vec<(usize, usize)>,
}

impl Source {
    pub fn read(path: &Path) -> Result<Self, PlanError> {
        let text = fs::read_to_string(path)
            .map_err(|error| PlanError::new(format!("{}: {error}", display_path(path))))?;
        let plan = toml::from_str::<Plan>(&text).map_err(|error| {
            let mut location = display_path(path);
            let mut message = escape_controls(error.message());
            if let Some(span) = error.span() {
                let prefix = &text[..span.start];
                let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
                let start = prefix.rfind('\n').map_or(0, |offset| offset + 1);
                let column = text[start..span.start].chars().count() + 1;
                let end = text[span.start..]
                    .find('\n')
                    .map_or(text.len(), |offset| span.start + offset);
                location = format!("{location}:{line}:{column}");
                message = format!("{message}\n  | {}", escape_controls(&text[start..end]));
            }
            PlanError::new(format!("{location}: {message}"))
        })?;
        let mut line_starts = vec![0];
        let mut utf8_adjustments = vec![(0, 0)];
        let mut extra_bytes = 0;
        for (offset, ch) in text.char_indices() {
            if ch == '\n' {
                line_starts.push(offset + 1);
            }
            if ch.len_utf8() > 1 {
                extra_bytes += ch.len_utf8() - 1;
                utf8_adjustments.push((offset + ch.len_utf8(), extra_bytes));
            }
        }
        Ok(Self {
            path: display_path(path),
            plan,
            line_starts,
            utf8_adjustments,
        })
    }

    pub fn location(&self, offset: usize) -> String {
        let line = self.line_starts.partition_point(|start| *start <= offset) - 1;
        let start = self.line_starts[line];
        let extra_bytes = self.utf8_excess(offset) - self.utf8_excess(start);
        let column = offset - start - extra_bytes + 1;
        format!("{}:{}:{}", self.path, line + 1, column)
    }

    fn utf8_excess(&self, offset: usize) -> usize {
        // Sparse cumulative byte excess avoids rescanning long Unicode lines.
        let index = self
            .utf8_adjustments
            .partition_point(|(end, _)| *end <= offset)
            - 1;
        self.utf8_adjustments[index].1
    }

    pub fn active(&self, plugin: &Plugin) -> bool {
        plugin.enabled
            && plugin.when.as_ref().is_none_or(|name| {
                self.plan
                    .conditions
                    .get(name.get_ref())
                    .copied()
                    .unwrap_or(false)
            })
    }
}

pub(super) fn display_path(path: &Path) -> String {
    escape_controls(&path.to_string_lossy())
}

fn escape_controls(text: &str) -> String {
    let mut display = String::new();
    for ch in text.chars() {
        if ch.is_control() {
            display.extend(ch.escape_debug());
        } else {
            display.push(ch);
        }
    }
    display
}

pub(super) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/".contains(&byte))
}
