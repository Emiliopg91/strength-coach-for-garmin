//! What the user is asked to confirm before a tool changes their data, in Markdown: a sentence
//! saying what is done, then a table with each value that changes, as it is and as it will be.

use crate::{
    dao::workout_step::{StepType, WorkoutStep},
    dto::activities::ActivityStepDto,
    mcp::output::Units,
    utils::{translations::translate, weight::to_kg},
};

/// Shown for a value there is none of.
pub(crate) const NONE: &str = "-";

/// One value that changes.
pub(crate) struct Change {
    label: String,
    /// `None` for something new, which has no current value
    before: Option<String>,
    after: String,
}

impl Change {
    pub(crate) fn new(
        label: impl Into<String>,
        before: impl Into<String>,
        after: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            before: Some(before.into()),
            after: after.into(),
        }
    }

    pub(crate) fn added(label: impl Into<String>, after: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            before: None,
            after: after.into(),
        }
    }
}

/// `text` shown as it is, in a sentence or a cell of a table, in bold.
pub(crate) fn bold(text: &str) -> String {
    format!("**{}**", escape(text))
}

/// `text` shown as it is, in a sentence or a cell of a table: what Markdown would read as
/// formatting is escaped, and line breaks, which would end the cell, become " / ".
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (idx, line) in text.lines().map(str::trim).enumerate() {
        if idx > 0 {
            out.push_str(" / ");
        }
        for c in line.chars() {
            if matches!(
                c,
                '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '~' | '!'
            ) {
                out.push('\\');
            }
            out.push(c);
        }
    }
    out
}

/// The text to confirm: `header`, then the table of `changes`, which has a column for the
/// current values unless all of them are new.
pub(crate) fn detail(units: &Units, header: String, changes: &[Change]) -> String {
    if changes.is_empty() {
        return header;
    }
    let text = |key: &str| escape(&translate(key, units.lang));
    let with_before = changes.iter().any(|c| c.before.is_some());
    let mut out = header;
    out.push_str("\n\n");
    if with_before {
        out.push_str(&format!(
            "| {} | {} | {} |\n|---|---|---|\n",
            text("confirm_field"),
            text("confirm_current"),
            text("confirm_new")
        ));
    } else {
        out.push_str(&format!(
            "| {} | {} |\n|---|---|\n",
            text("confirm_field"),
            text("confirm_value")
        ));
    }
    for change in changes {
        let label = escape(&change.label);
        let after = bold(&change.after);
        if with_before {
            let before = escape(change.before.as_deref().unwrap_or(NONE));
            out.push_str(&format!("| {label} | {before} | {after} |\n"));
        } else {
            out.push_str(&format!("| {label} | {after} |\n"));
        }
    }
    out
}

/// A load and reps as the user knows them, e.g. "80 kg x 8".
pub(crate) fn load(units: &Units, kg: Option<f32>, reps: Option<u16>) -> String {
    let reps = reps.map_or(NONE.to_string(), |r| r.to_string());
    match kg {
        Some(kg) if kg > 0.0 => {
            format!("{} {} x {reps}", units.weight(kg), units.weight_unit())
        }
        _ => format!("x {reps}"),
    }
}

/// A set of an activity: its exercise, load and reps.
pub(crate) fn activity_set(units: &Units, set: &ActivityStepDto) -> String {
    let exercise = set
        .ex_cat
        .zip(set.ex_id)
        .map_or_else(|| "?".to_string(), |(c, i)| units.exercise(c, i));
    format!("{exercise} {}", load(units, set.weight, set.reps))
}

/// The sets each exercise of a workout gets, in the order they first come, as
/// "3 x 8 · 80 kg, 1 x 6 · 85 kg": repeats are unrolled and equal sets in a row grouped.
pub(crate) fn workout_sets(units: &Units, steps: &[WorkoutStep]) -> Vec<((u16, u16), String)> {
    // Times each step is done: those in the block of a repeat, as many as it says
    let mut times = vec![1u32; steps.len()];
    for step in steps.iter().filter(|s| s.kind == StepType::Repeat) {
        let (Some(from), Some(n)) = (step.begin_idx, step.reps.flatten()) else {
            continue;
        };
        let range = usize::from(from)..usize::from(step.idx).min(steps.len());
        for t in &mut times[range] {
            *t *= u32::from(n);
        }
    }

    let mut order: Vec<(u16, u16)> = Vec::new();
    let mut groups: Vec<Vec<(u32, String)>> = Vec::new();
    for (step, &n) in steps.iter().zip(&times) {
        let Some(key) = step.ex_cat.zip(step.ex_id) else {
            continue;
        };
        if step.kind != StepType::Exercise {
            continue;
        }
        let amount = match (step.reps.flatten(), step.time.flatten()) {
            (Some(reps), _) => reps.to_string(),
            (None, Some(seconds)) => format!("{seconds} s"),
            (None, None) => "?".to_string(),
        };
        let set = match (step.one_rm_pct, step.weight) {
            (Some(pct), _) => format!("{amount} · {pct}% 1RM"),
            (None, Some(w)) if w > 0 => format!(
                "{amount} · {} {}",
                units.weight(to_kg(w)),
                units.weight_unit()
            ),
            _ => amount,
        };
        let pos = order.iter().position(|k| *k == key).unwrap_or_else(|| {
            order.push(key);
            groups.push(Vec::new());
            order.len() - 1
        });
        match groups[pos].last_mut() {
            Some((count, last)) if *last == set => *count += n,
            _ => groups[pos].push((n, set)),
        }
    }
    order
        .into_iter()
        .zip(groups)
        .map(|(key, sets)| {
            let text = sets
                .iter()
                .map(|(count, set)| format!("{count} x {set}"))
                .collect::<Vec<_>>()
                .join(", ");
            (key, text)
        })
        .collect()
}
