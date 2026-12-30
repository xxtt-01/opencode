//! Per-project Sessions to show windows: which root sessions are older than their project's
//! window, which projects keep their group through a summary row, and whether a session is
//! hidden by the rule right now (rather than revealed in place via `show_older`).

use opencode_feature_settings::new_navigation::{NavigationSettings, project_show_key};
use rustc_hash::{FxHashMap, FxHashSet};

use super::{FamilyRequest, NavSession, Status, ViewInput, nav_key_in};

pub(super) struct Older {
    /// Root sessions matching their project's window and not protected by state or attention.
    old: Vec<bool>,
    /// Project key (`<server>\0<project id>`) -> (session count, a sample session index).
    pub(super) counts: FxHashMap<String, (usize, usize)>,
}

impl Older {
    pub(super) fn compute(
        input: &ViewInput,
        settings: &NavigationSettings,
        requests: &FxHashMap<usize, FamilyRequest>,
        status_of: &dyn Fn(usize, &NavSession) -> Status,
        by_key: &FxHashMap<&str, usize>,
        is_hidden: &dyn Fn(&NavSession) -> bool,
        pin_set: &FxHashSet<&str>,
    ) -> Self {
        let n = input.sessions.len();
        let mut old = vec![false; n];
        let mut counts: FxHashMap<String, (usize, usize)> = FxHashMap::default();
        if settings.project_show.is_empty() {
            return Self { old, counts };
        }
        let selected_key = input.selected.as_deref();
        let needs_you = |idx: usize| requests.contains_key(&idx);
        for (idx, s) in input.sessions.iter().enumerate() {
            if s.parent_id.is_some() || s.archived || is_hidden(s) {
                continue;
            }
            let Some(pid) = s.project_id.as_deref() else { continue };
            let Some(window) = settings.project_show.get(&project_show_key(s.server.as_str(), pid)) else { continue };
            if s.activity >= input.now.saturating_sub(window.millis()) {
                continue;
            }
            let protected = needs_you(idx)
                || status_of(idx, s) != Status::Idle
                || s.running_children > 0
                || selected_key == Some(s.key.as_ref())
                || pin_set.contains(s.key.as_ref());
            if !protected {
                old[idx] = true;
                let entry = counts.entry(project_show_key(s.server.as_str(), pid)).or_insert((0, idx));
                entry.0 += 1;
            }
        }
        if settings.subagents && old.iter().any(|&x| x) {
            let mut buf = String::new();
            for idx in 0..n {
                let s = &input.sessions[idx];
                if s.parent_id.is_none() || needs_you(idx) || selected_key == Some(s.key.as_ref()) || s.archived {
                    continue;
                }
                let mut root = idx;
                let mut hops = 0usize;
                while let Some(pid) = input.sessions[root].parent_id.as_deref() {
                    let Some(&pidx) = by_key.get(nav_key_in(&mut buf, &input.sessions[root].server, pid)) else { break };
                    if pidx == root || hops >= n {
                        break;
                    }
                    root = pidx;
                    hops += 1;
                }
                if old[root] {
                    old[idx] = true;
                }
            }
        }
        Self { old, counts }
    }

    /// Whether session `idx` is hidden by its project's window right now (not revealed in place).
    pub(super) fn hidden(&self, idx: usize, input: &ViewInput) -> bool {
        if !self.old[idx] {
            return false;
        }
        let s = &input.sessions[idx];
        let Some(pid) = s.project_id.as_deref() else { return false };
        let mut section = String::with_capacity(s.server.as_str().len() + 9 + pid.len());
        section.push_str("project:");
        section.push_str(s.server.as_str());
        section.push('\0');
        section.push_str(pid);
        !input.show_older.contains(&section)
    }
}
