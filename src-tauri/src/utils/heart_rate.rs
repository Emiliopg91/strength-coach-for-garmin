use std::collections::HashMap;

/// Heart rate while a set lasted, in bpm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetHeartRate {
    pub avg: u8,
    pub max: u8,
    pub min: u8,
    /// Of the first sample of the set
    pub first: u8,
    /// Of the last sample of the set
    pub last: u8,
}

/// Heart rate of each of the `steps` of an activity, given as `(idx, start, duration)` in seconds
/// since its start, from its samples `hrs` recorded at `times`. A set lasts its duration, but no
/// further than the start of the next one, as durations may have been edited; without duration, up
/// to the next start. Sets without start or without valid samples are left out, and all of them
/// without a time for each sample: spreading the samples evenly would misplace them.
///
/// `steps` has to hold every step of the activity, for the start of the next one.
pub fn sets_heart_rate(
    hrs: &[Option<u8>],
    times: &[u32],
    steps: &[(u8, Option<u32>, Option<u32>)],
) -> HashMap<u8, SetHeartRate> {
    if hrs.is_empty() || hrs.len() != times.len() {
        return HashMap::new();
    }
    let mut starts: Vec<(u32, u8, Option<u32>)> = steps
        .iter()
        .filter_map(|&(idx, start, duration)| Some((start?, idx, duration)))
        .collect();
    starts.sort_unstable();

    starts
        .iter()
        .enumerate()
        .filter_map(|(pos, &(start, idx, duration))| {
            let next = starts.get(pos + 1).map(|s| s.0);
            let end = match (duration, next) {
                (Some(duration), Some(next)) => (start + duration).min(next),
                (Some(duration), None) => start + duration,
                (None, Some(next)) => next,
                (None, None) => u32::MAX,
            };
            let from = times.partition_point(|&t| t < start);
            let to = times.partition_point(|&t| t < end);
            let valid: Vec<u8> = hrs[from..to.max(from)].iter().flatten().copied().collect();
            let (&first, &last) = (valid.first()?, valid.last()?);
            let sum: u32 = valid.iter().map(|&hr| u32::from(hr)).sum();
            Some((
                idx,
                SetHeartRate {
                    avg: (sum as f32 / valid.len() as f32).round() as u8,
                    max: *valid.iter().max()?,
                    min: *valid.iter().min()?,
                    first,
                    last,
                },
            ))
        })
        .collect()
}
