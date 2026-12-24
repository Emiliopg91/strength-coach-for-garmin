//! What the user is asked to confirm before a tool changes their data, in Markdown: a sentence
//! saying what is done, then a table with each value that changes, as it is and as it will be.

use crate::{
    dao::workouts::step::{StepType, WorkoutStep},
    dto::activities::{ActivityStepDto, NewActivitySet},
    mcp::output::{Units, step_kind},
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

    let sets = steps.iter().zip(&times).filter_map(|(step, &n)| {
        let key = step.ex_cat.zip(step.ex_id)?;
        if step.kind != StepType::Exercise {
            return None;
        }
        let amount = amount(step.reps.flatten(), step.time.flatten());
        let set = match step.one_rm_pct {
            Some(pct) => format!("{amount} · {pct}% 1RM"),
            None => with_weight(units, amount, step.weight.map(to_kg)),
        };
        Some((key, n, set))
    });
    group_sets(sets)
}

/// The sets of an activity to create, as [`workout_sets`] does, by the name of their exercise. The
/// kinds other than exercise, like the warm-ups, go apart with theirs. Without the rests.
pub(crate) fn new_activity_sets(units: &Units, sets: &[NewActivitySet]) -> Vec<(String, String)> {
    let sets = sets.iter().filter(|s| s.kind != StepType::Rest).map(|set| {
        let kind = || units.text(&format!("step_type_{}", step_kind(&set.kind)));
        let exercise = set.ex_cat.zip(set.ex_id).map(|(c, i)| units.exercise(c, i));
        let label = match exercise {
            Some(exercise) if set.kind == StepType::Exercise => exercise,
            Some(exercise) => format!("{exercise} ({})", kind()),
            None => kind(),
        };
        let amount = amount(Some(set.reps).filter(|r| *r > 0), set.duration);
        (label, 1, with_weight(units, amount, Some(set.weight)))
    });
    group_sets(sets)
}

/// The reps of a set or, without them, its time.
fn amount(reps: Option<u16>, seconds: Option<u32>) -> String {
    match (reps, seconds) {
        (Some(reps), _) => reps.to_string(),
        (None, Some(seconds)) => format!("{seconds} s"),
        (None, None) => "?".to_string(),
    }
}

/// `amount` with the load of the set, if it has any.
fn with_weight(units: &Units, amount: String, kg: Option<f32>) -> String {
    match kg {
        Some(kg) if kg > 0.0 => {
            format!("{amount} · {} {}", units.weight(kg), units.weight_unit())
        }
        _ => amount,
    }
}

/// The text of the `sets` of each key, in the order the keys first come. Each set has the times it
/// is done, and the equal ones in a row are grouped.
fn group_sets<K: PartialEq>(sets: impl Iterator<Item = (K, u32, String)>) -> Vec<(K, String)> {
    let mut groups: Vec<(K, Vec<(u32, String)>)> = Vec::new();
    for (key, n, set) in sets {
        let pos = groups
            .iter()
            .position(|(k, _)| *k == key)
            .unwrap_or_else(|| {
                groups.push((key, Vec::new()));
                groups.len() - 1
            });
        let group = &mut groups[pos].1;
        match group.last_mut() {
            Some((count, last)) if *last == set => *count += n,
            _ => group.push((n, set)),
        }
    }
    groups
        .into_iter()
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
