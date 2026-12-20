//! Plate loading of the bars of a workout: which plates go on each bar so every superset can be
//! done without reloading, with as few plates as possible and, among those, moving as few as
//! possible from one superset to the next. Adjustable dumbbells are the exception: they are quick to
//! set, so the exercises of a superset share them whatever each one selects.
//!
//! Equipment weighs in hundredths of a kg, as there are plates of 1.25 kg, and exercises in tenths, as
//! they are stored. The same input always gives the same notes.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarKind {
    /// Both sides always carry the same plates
    Barbell,
    /// Sides may carry different plates and differ by up to [`DUMBBELL_IMBALANCE`]
    Dumbbell,
    /// Takes no plates: it weighs what is selected among [`Bar::weights`]
    AdjustableDumbbell,
    /// No bar: the plates are held as they are, weighing 0 and with as many as exercises need
    Plates,
}

#[derive(Debug, Clone)]
pub struct Bar {
    pub kind: BarKind,
    /// Without plates nor anything selected, in hundredths of a kg
    pub weight: u16,
    /// Those that can be selected, in hundredths of a kg. Only for adjustable dumbbells
    pub weights: Vec<u16>,
    pub count: u8,
}

#[derive(Debug, Clone)]
pub struct Plate {
    /// In hundredths of a kg
    pub weight: u16,
    /// Total units, not pairs
    pub count: u8,
}

#[derive(Debug, Clone)]
pub struct Inventory {
    pub bars: Vec<Bar>,
    pub plates: Vec<Plate>,
}

/// Load worn rather than put on the bar, such as a weight vest. It counts in the exercise weight.
#[derive(Debug, Clone)]
pub struct Ballast {
    pub name: String,
    /// In hundredths of a kg
    pub weight: u16,
}

/// How an exercise of a superset is loaded.
#[derive(Debug, Clone)]
pub struct Loading {
    /// Total of its bars and ballast, in tenths of a kg
    pub weight: u16,
    /// Index in [`Inventory::bars`]
    pub bar: usize,
    /// Bars held at once
    pub bars: u8,
    pub ballast: Option<Ballast>,
}

/// Why a superset can't be loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlateError {
    /// Some exercise can't be loaded at its weight, even on its own
    UnreachableWeight,
    /// The exercises need more bars at once than there are
    NotEnoughBars,
    /// No way was found to load all the exercises at once with the plates there are
    NotEnoughPlates,
}

/// Most the two sides of a dumbbell may differ, in hundredths of a kg.
const DUMBBELL_IMBALANCE: u16 = 100;

// Limits that keep the search short with large inventories, far above what a home gym needs. Past
// them the result may not be the best one
const MAX_SIDES: usize = 200;
const MAX_MOUNTS: usize = 2_000;
const MAX_TIES: usize = 200;
const MAX_SEARCH_STEPS: usize = 100_000;

/// Pieces of `pieces`, sorted by [`sorted_plates`], adding up to `weight` in hundredths of a kg
/// without a bar, such as bands: the fewest, as `25+15` in kg, the heaviest first. `None` if none do.
pub(super) fn stack_notes(weight: u16, pieces: &[Plate]) -> Option<String> {
    let side = stack_pieces(weight, pieces)?;
    let weights: Vec<String> = side
        .iter()
        .zip(pieces)
        .flat_map(|(&n, piece)| {
            std::iter::repeat_n((f32::from(piece.weight) / 100.0).to_string(), n.into())
        })
        .collect();
    (!weights.is_empty()).then(|| weights.join("+"))
}

/// Units of each of `pieces`, sorted by [`sorted_plates`], that [`stack_notes`] tells for `weight`.
pub(super) fn stack_pieces(weight: u16, pieces: &[Plate]) -> Option<Vec<u8>> {
    sides_for(weight, pieces).into_iter().next()
}

/// Every weight some of `pieces` add up to without a bar, in hundredths of a kg, the lightest
/// first.
pub(super) fn stack_weights(pieces: &[Plate]) -> Vec<u32> {
    let mut weights = std::collections::BTreeSet::from([0]);
    for piece in pieces {
        let previous: Vec<u32> = weights.iter().copied().collect();
        for n in 1..=u32::from(piece.count) {
            weights.extend(previous.iter().map(|w| w + n * u32::from(piece.weight)));
        }
    }
    weights.remove(&0);
    weights.into_iter().collect()
}

/// Units of each plate on one side of a bar, in the order of the sorted plates.
type Side = Vec<u8>;

/// Plates on a bar, the lighter side first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mount {
    sides: [Side; 2],
    plates: u32,
}

/// What one bar has to carry: the index of the bar in the inventory and the weight in plates, or
/// the one to select on an adjustable dumbbell, in hundredths of a kg.
type Load = (usize, u16);

/// Mount of each load of a superset, in the order of its loads.
type Setup = Vec<Mount>;

/// Loads a superset needs mounted at once, or selected by turns on adjustable dumbbells, and for each exercise the positions of those it uses.
struct Superset {
    loads: Vec<Load>,
    uses: Vec<Vec<usize>>,
}

impl Superset {
    /// For each load, the earlier one it should be mounted the same as: the bars an exercise holds
    /// at once, such as a pair of dumbbells, are loaded alike when the plates allow it.
    fn twins(&self) -> Vec<Option<usize>> {
        let mut twins = vec![None; self.loads.len()];
        for used in &self.uses {
            if let Some((&first, rest)) = used.split_first() {
                for &load in rest {
                    if twins[load].is_none() && load != first {
                        twins[load] = Some(first);
                    }
                }
            }
        }
        twins
    }

    /// Units in use at once of the bar `idx` of the inventory, which is `bar`. Adjustable dumbbells
    /// are set again for each exercise, so they are as many as the one using the most holds.
    fn units_in_use(&self, idx: usize, bar: &Bar) -> usize {
        let units = |loads: &[usize]| {
            loads
                .iter()
                .filter(|&&load| self.loads[load].0 == idx)
                .count()
        };
        match bar.kind {
            BarKind::AdjustableDumbbell => {
                self.uses.iter().map(|used| units(used)).max().unwrap_or(0)
            }
            _ => self.loads.iter().filter(|load| load.0 == idx).count(),
        }
    }
}

/// Equipment a superset has in use at once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gear {
    /// Bars of each one of [`Inventory::bars`], by its index
    pub bars: Vec<u8>,
    /// Units of each plate weight, in hundredths of a kg, the heaviest first
    pub plates: Vec<(u16, u32)>,
}

/// Plate notes of the exercises of each superset, in order, or why that superset can't be loaded,
/// which doesn't affect the others. Supersets come in the order they are done.
pub fn plate_notes(
    inventory: &Inventory,
    supersets: &[Vec<Loading>],
) -> Vec<Result<Vec<String>, PlateError>> {
    plate_plan(inventory, supersets)
        .into_iter()
        .map(|solved| solved.map(|(notes, _)| notes))
        .collect()
}

/// Like [`plate_notes`], along with the equipment each superset has in use at once.
pub fn plate_plan(
    inventory: &Inventory,
    supersets: &[Vec<Loading>],
) -> Vec<Result<(Vec<String>, Gear), PlateError>> {
    let plates = sorted_plates(&inventory.plates);
    let mut mounts: HashMap<Load, Vec<Mount>> = HashMap::new();

    let solved: Vec<Result<(Superset, Vec<Setup>), PlateError>> = supersets
        .iter()
        .map(|exercises| {
            let superset = superset_loads(inventory, exercises)?;
            for &load in &superset.loads {
                mounts
                    .entry(load)
                    .or_insert_with(|| mounts_for(&inventory.bars[load.0], load.1, &plates));
            }
            let options: Vec<&[Mount]> = superset
                .loads
                .iter()
                .map(|load| mounts[load].as_slice())
                .collect();
            if options.iter().any(|mounts| mounts.is_empty()) {
                return Err(PlateError::UnreachableWeight);
            }
            // Alike if the plates allow it, even with more of them; otherwise as they fit
            let twins = superset.twins();
            let order = mounting_order(inventory, &superset.loads);
            let mut setups = lightest_setups_in(&order, &superset.loads, &options, &plates, &twins);
            if setups.is_empty() && twins.iter().any(Option::is_some) {
                let free = vec![None; superset.loads.len()];
                setups = lightest_setups_in(&order, &superset.loads, &options, &plates, &free);
            }
            if setups.is_empty() {
                return Err(PlateError::NotEnoughPlates);
            }
            Ok((superset, setups))
        })
        .collect();

    // Those that can't be loaded, or use no bar, leave the bars as they were
    let loaded: Vec<(&[Load], &[Setup])> = solved
        .iter()
        .flatten()
        .filter(|(superset, _)| !superset.loads.is_empty())
        .map(|(superset, setups)| (superset.loads.as_slice(), setups.as_slice()))
        .collect();
    let mut chosen = fewest_changes(&loaded).into_iter();

    supersets
        .iter()
        .zip(&solved)
        .map(|(exercises, solved)| {
            let (superset, _) = solved.as_ref().map_err(|e| *e)?;
            if superset.loads.is_empty() {
                return Ok((Vec::new(), Gear::default()));
            }
            let setup = chosen.next().expect("a setup per loaded superset");
            let gear = superset_gear(inventory, superset, &setup, &plates);
            let notes = exercises
                .iter()
                .zip(&superset.uses)
                .map(|(exercise, uses)| {
                    let mounts = if inventory.bars[exercise.bar].kind == BarKind::AdjustableDumbbell
                    {
                        format_selected(&superset.loads, uses)
                    } else {
                        let mounts: Vec<String> = uses
                            .iter()
                            .map(|&load| {
                                let kind = inventory.bars[superset.loads[load].0].kind;
                                format_mount(kind, &setup[load], &plates)
                            })
                            .collect();
                        mounts.join(" ")
                    };
                    match &exercise.ballast {
                        Some(ballast) => format!("{} + {mounts}", ballast.name),
                        None => mounts,
                    }
                })
                .collect();
            Ok((notes, gear))
        })
        .collect()
}

/// Bars and plates in use with `setup` mounted on the loads of `superset`.
fn superset_gear(
    inventory: &Inventory,
    superset: &Superset,
    setup: &Setup,
    plates: &[Plate],
) -> Gear {
    let bars = inventory
        .bars
        .iter()
        .enumerate()
        .map(|(idx, bar)| match bar.kind {
            // No bar is taken to hold plates on their own
            BarKind::Plates => 0,
            _ => u8::try_from(superset.units_in_use(idx, bar)).unwrap_or(u8::MAX),
        })
        .collect();
    let plates = plates
        .iter()
        .enumerate()
        .map(|(idx, plate)| {
            let units = setup
                .iter()
                .flat_map(|mount| &mount.sides)
                .map(|side| u32::from(side.get(idx).copied().unwrap_or_default()))
                .sum();
            (plate.weight, units)
        })
        .filter(|&(_, units)| units > 0)
        .collect();
    Gear { bars, plates }
}

/// Plates from heaviest to lightest, one entry per weight.
pub(super) fn sorted_plates(plates: &[Plate]) -> Vec<Plate> {
    let mut sorted: Vec<Plate> = Vec::new();
    for plate in plates.iter().filter(|p| p.weight > 0 && p.count > 0) {
        match sorted.iter_mut().find(|p| p.weight == plate.weight) {
            Some(same) => same.count = same.count.saturating_add(plate.count),
            None => sorted.push(plate.clone()),
        }
    }
    sorted.sort_by_key(|p| std::cmp::Reverse(p.weight));
    sorted
}

/// Loads `exercises` need mounted at once. Those with the same load share the bars, as they are
/// done one after the other.
fn superset_loads(inventory: &Inventory, exercises: &[Loading]) -> Result<Superset, PlateError> {
    let mut loads: Vec<Load> = Vec::new();
    let mut uses = Vec::with_capacity(exercises.len());
    for exercise in exercises {
        let bar = inventory
            .bars
            .get(exercise.bar)
            .ok_or(PlateError::NotEnoughBars)?;
        let plates = plates_per_bar(exercise, bar).ok_or(PlateError::UnreachableWeight)?;
        let load = (exercise.bar, plates);

        let mut used: Vec<usize> = (0..loads.len()).filter(|&i| loads[i] == load).collect();
        used.truncate(exercise.bars.into());
        while used.len() < exercise.bars.into() {
            used.push(loads.len());
            loads.push(load);
        }
        uses.push(used);
    }

    let superset = Superset { loads, uses };
    let enough_bars = inventory
        .bars
        .iter()
        .enumerate()
        .all(|(idx, bar)| superset.units_in_use(idx, bar) <= bar.count.into());
    if !enough_bars {
        return Err(PlateError::NotEnoughBars);
    }
    Ok(superset)
}

/// Weight in plates each bar of the exercise carries, in hundredths of a kg, `None` if it weighs less than what is
/// already there without plates or can't be split evenly among the bars.
pub(super) fn plates_per_bar(exercise: &Loading, bar: &Bar) -> Option<u16> {
    let ballast = exercise.ballast.as_ref().map_or(0, |b| b.weight);
    let weight = exercise.weight.checked_mul(10)?.checked_sub(ballast)?;
    let bars = u16::from(exercise.bars);
    if bars == 0 || !weight.is_multiple_of(bars) {
        return None;
    }
    (weight / bars).checked_sub(bar.weight)
}

/// Ways to put `weight` in plates on a bar, those with the fewest plates first. An adjustable
/// dumbbell just has the one without plates, if `weight` can be selected on it.
fn mounts_for(bar: &Bar, weight: u16, plates: &[Plate]) -> Vec<Mount> {
    let mut mounts = match bar.kind {
        BarKind::AdjustableDumbbell => {
            if !bar.weights.contains(&weight) {
                return Vec::new();
            }
            vec![mount(vec![0; plates.len()], vec![0; plates.len()])]
        }
        // A single side, the other left empty
        BarKind::Plates => sides_for(weight, plates)
            .into_iter()
            .map(|side| mount(vec![0; plates.len()], side))
            .collect(),
        BarKind::Barbell => {
            if !weight.is_multiple_of(2) {
                return Vec::new();
            }
            let pairs: Vec<Plate> = plates
                .iter()
                .map(|p| Plate {
                    weight: p.weight,
                    count: p.count / 2,
                })
                .collect();
            sides_for(weight / 2, &pairs)
                .into_iter()
                .map(|side| mount(side.clone(), side))
                .collect()
        }
        // The most balanced split there are plates for
        BarKind::Dumbbell => (0..=DUMBBELL_IMBALANCE.min(weight))
            .filter(|difference| (weight - difference).is_multiple_of(2))
            .map(|difference| dumbbell_mounts(weight, difference, plates))
            .find(|mounts| !mounts.is_empty())
            .unwrap_or_default(),
    };
    // Stable, so ties keep the heaviest plates first
    mounts.sort_by_key(|mount| mount.plates);
    mounts.truncate(MAX_MOUNTS);
    mounts
}

/// Ways to load a dumbbell with one side `difference` heavier than the other.
fn dumbbell_mounts(weight: u16, difference: u16, plates: &[Plate]) -> Vec<Mount> {
    let light = sides_for((weight - difference) / 2, plates);
    let heavy = if difference == 0 {
        light.clone()
    } else {
        sides_for((weight + difference) / 2, plates)
    };

    let mut mounts = Vec::new();
    for (idx, a) in light.iter().enumerate() {
        // Evenly split, swapping the sides gives the same mount
        let first = if difference == 0 { idx } else { 0 };
        for b in &heavy[first..] {
            let available = a
                .iter()
                .zip(b)
                .zip(plates)
                .all(|((&a, &b), plate)| u16::from(a) + u16::from(b) <= plate.count.into());
            if available {
                mounts.push(mount(a.clone(), b.clone()));
            }
        }
    }
    mounts
}

fn mount(light: Side, heavy: Side) -> Mount {
    let plates = light.iter().chain(&heavy).map(|&n| u32::from(n)).sum();
    Mount {
        sides: [light, heavy],
        plates,
    }
}

/// Sets of `plates` weighing exactly `weight`, those with the fewest plates first, up to
/// [`MAX_SIDES`].
fn sides_for(weight: u16, plates: &[Plate]) -> Vec<Side> {
    // In units of the largest weight that divides every plate, which keeps the tables small
    let unit = plates.iter().fold(0, |unit, p| gcd(unit, p.weight)).max(1);
    if !weight.is_multiple_of(unit) {
        return Vec::new();
    }
    let weight = weight / unit;
    let plates: Vec<Plate> = plates
        .iter()
        .map(|p| Plate {
            weight: p.weight / unit,
            count: p.count,
        })
        .collect();

    let ranges = plate_count_ranges(weight, &plates);
    let Some((fewest, most)) = ranges[0][usize::from(weight)] else {
        return Vec::new();
    };
    let mut sides = Vec::new();
    let mut side = Side::with_capacity(plates.len());
    for count in fewest..=most {
        collect_sides(weight, count, &plates, &ranges, &mut side, &mut sides);
        if sides.len() >= MAX_SIDES {
            break;
        }
    }
    sides
}

/// Greatest common divisor, 0 being a multiple of everything.
pub(super) fn gcd(a: u16, b: u16) -> u16 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// For the plates from each index on and each weight up to `weight`, the fewest and the most plates
/// adding up to it, `None` if they can't.
fn plate_count_ranges(weight: u16, plates: &[Plate]) -> Vec<Vec<Option<(u16, u16)>>> {
    let mut ranges = vec![vec![None; usize::from(weight) + 1]; plates.len() + 1];
    ranges[plates.len()][0] = Some((0, 0));
    for (idx, plate) in plates.iter().enumerate().rev() {
        for total in 0..=weight {
            let range = (0..=u16::from(plate.count).min(total / plate.weight))
                .filter_map(|n| {
                    ranges[idx + 1][usize::from(total - n * plate.weight)]
                        .map(|(fewest, most): (u16, u16)| (fewest + n, most + n))
                })
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
            ranges[idx][usize::from(total)] = range;
        }
    }
    ranges
}

/// Adds to `sides` the ways to complete `side` with exactly `count` plates weighing `weight`.
fn collect_sides(
    weight: u16,
    count: u16,
    plates: &[Plate],
    ranges: &[Vec<Option<(u16, u16)>>],
    side: &mut Side,
    sides: &mut Vec<Side>,
) {
    let reachable = ranges[side.len()][usize::from(weight)]
        .is_some_and(|(fewest, most)| (fewest..=most).contains(&count));
    if !reachable || sides.len() >= MAX_SIDES {
        return;
    }
    let Some(plate) = plates.get(side.len()) else {
        sides.push(side.clone());
        return;
    };
    let most = u16::from(plate.count).min(count).min(weight / plate.weight) as u8;
    for n in (0..=most).rev() {
        side.push(n);
        let n = u16::from(n);
        collect_sides(
            weight - n * plate.weight,
            count - n,
            plates,
            ranges,
            side,
            sides,
        );
        side.pop();
    }
}

/// Positions of `loads` in the order their plates are picked, so the first ones get their choice
/// among setups with as many plates: plates without a bar, then dumbbells, then barbells, each
/// kind in the order of its loads.
fn mounting_order(inventory: &Inventory, loads: &[Load]) -> Vec<usize> {
    let priority = |load: &Load| match inventory.bars[load.0].kind {
        BarKind::Plates => 0,
        BarKind::Dumbbell | BarKind::AdjustableDumbbell => 1,
        BarKind::Barbell => 2,
    };
    let mut order: Vec<usize> = (0..loads.len()).collect();
    order.sort_by_key(|&idx| priority(&loads[idx]));
    order
}

/// Like [`lightest_setups`], picking the plates of the loads in `order`, a permutation of their
/// positions, while the setups keep them in their order.
fn lightest_setups_in(
    order: &[usize],
    loads: &[Load],
    options: &[&[Mount]],
    plates: &[Plate],
    twins: &[Option<usize>],
) -> Vec<Setup> {
    let mut position = vec![0; order.len()];
    for (at, &idx) in order.iter().enumerate() {
        position[idx] = at;
    }
    let loads: Vec<Load> = order.iter().map(|&idx| loads[idx]).collect();
    let options: Vec<&[Mount]> = order.iter().map(|&idx| options[idx]).collect();
    // A twin is on the same bar as its load, so it stays after it
    let twins: Vec<Option<usize>> = order
        .iter()
        .map(|&idx| twins[idx].map(|twin| position[twin]))
        .collect();

    lightest_setups(&loads, &options, plates, &twins)
        .into_iter()
        .map(|setup| position.iter().map(|&at| setup[at].clone()).collect())
        .collect()
}

/// Setups that mount every load at once with the fewest plates, up to [`MAX_TIES`], each load with a
/// twin in `twins` mounted the same as it. Empty if none fits in `plates`.
fn lightest_setups(
    loads: &[Load],
    options: &[&[Mount]],
    plates: &[Plate],
    twins: &[Option<usize>],
) -> Vec<Setup> {
    // Fewest plates the loads from each position on may take
    let mut remaining = vec![0; options.len() + 1];
    for (idx, mounts) in options.iter().enumerate().rev() {
        remaining[idx] = remaining[idx + 1] + mounts[0].plates;
    }

    let mut search = SetupSearch {
        loads,
        options,
        twins,
        remaining,
        free: plates.iter().map(|p| p.count).collect(),
        picked: Vec::with_capacity(loads.len()),
        fewest: u32::MAX,
        best: Vec::new(),
        steps: 0,
    };
    search.run(0);

    search
        .best
        .into_iter()
        .map(|picked| {
            picked
                .iter()
                .zip(options)
                .map(|(&mount, mounts)| mounts[mount].clone())
                .collect()
        })
        .collect()
}

struct SetupSearch<'a> {
    loads: &'a [Load],
    options: &'a [&'a [Mount]],
    /// Earlier load each one must be mounted the same as, if any
    twins: &'a [Option<usize>],
    remaining: Vec<u32>,
    free: Vec<u8>,
    /// Option picked for each load so far
    picked: Vec<usize>,
    fewest: u32,
    best: Vec<Vec<usize>>,
    steps: usize,
}

impl SetupSearch<'_> {
    fn run(&mut self, used: u32) {
        let idx = self.picked.len();
        if idx == self.options.len() {
            if used < self.fewest {
                self.fewest = used;
                self.best.clear();
            }
            if self.best.len() < MAX_TIES {
                self.best.push(self.picked.clone());
            }
            return;
        }

        // Equal bars are interchangeable, so their options only go forward
        let first = match idx.checked_sub(1) {
            Some(previous) if self.loads[previous] == self.loads[idx] => self.picked[previous],
            _ => 0,
        };
        let mounts = self.options[idx];
        // A twin takes the very option of its load, which has the same options as it is the same
        let only = self.twins[idx].map(|twin| self.picked[twin]);
        for (option, mount) in mounts.iter().enumerate().skip(first) {
            if only.is_some_and(|only| only != option) {
                continue;
            }
            // Options go from fewer to more plates, so the next ones are no better
            if used + mount.plates + self.remaining[idx + 1] > self.fewest
                || self.steps >= MAX_SEARCH_STEPS
            {
                return;
            }
            self.steps += 1;
            if !self.take(mount) {
                continue;
            }
            self.picked.push(option);
            self.run(used + mount.plates);
            self.picked.pop();
            self.put_back(mount);
        }
    }

    /// Takes the plates of `mount` off the free ones, or none if some is missing.
    fn take(&mut self, mount: &Mount) -> bool {
        let [a, b] = &mount.sides;
        // Each mount fits in the inventory, so the sum of both sides does in a `u8`
        if (0..self.free.len()).any(|i| a[i] + b[i] > self.free[i]) {
            return false;
        }
        for (i, free) in self.free.iter_mut().enumerate() {
            *free -= a[i] + b[i];
        }
        true
    }

    fn put_back(&mut self, mount: &Mount) {
        let [a, b] = &mount.sides;
        for (i, free) in self.free.iter_mut().enumerate() {
            *free += a[i] + b[i];
        }
    }
}

/// Picks a setup for each superset so the fewest plates are moved along them.
fn fewest_changes(supersets: &[(&[Load], &[Setup])]) -> Vec<Setup> {
    let Some((_, first)) = supersets.first() else {
        return Vec::new();
    };

    // Fewest plates moved up to each setup of the current superset, and for each superset the
    // setup of the previous one that gets there. The first bars are loaded whatever the choice
    let mut moved: Vec<u32> = vec![0; first.len()];
    let mut previous: Vec<Vec<usize>> = Vec::new();
    for pair in supersets.windows(2) {
        let [(from_loads, from), (to_loads, to)] = pair else {
            continue;
        };
        let (costs, origins) = to
            .iter()
            .map(|to| {
                from.iter()
                    .enumerate()
                    .map(|(idx, from)| (moved[idx] + changes(from_loads, from, to_loads, to), idx))
                    .min()
                    .expect("loaded supersets have some setup")
            })
            .unzip();
        moved = costs;
        previous.push(origins);
    }

    let mut setup = (0..moved.len())
        .min_by_key(|&idx| moved[idx])
        .expect("loaded supersets have some setup");
    let mut path = vec![setup];
    for origins in previous.iter().rev() {
        setup = origins[setup];
        path.push(setup);
    }
    path.iter()
        .rev()
        .zip(supersets)
        .map(|(&setup, (_, setups))| setups[setup].clone())
        .collect()
}

/// Plates put on and taken off to go from one setup to the next. Bars the next one doesn't use keep
/// their plates for free, and those the previous one didn't use start empty.
fn changes(from_loads: &[Load], from: &Setup, to_loads: &[Load], to: &Setup) -> u32 {
    let mut bars: Vec<usize> = to_loads.iter().map(|load| load.0).collect();
    bars.sort_unstable();
    bars.dedup();

    bars.into_iter()
        .map(|bar| {
            let on_bar = |loads: &[Load], setup: &Setup| -> Vec<Mount> {
                loads
                    .iter()
                    .zip(setup)
                    .filter(|(load, _)| load.0 == bar)
                    .map(|(_, mount)| mount.clone())
                    .collect()
            };
            let to = on_bar(to_loads, to);
            let mut from: Vec<Option<Mount>> =
                on_bar(from_loads, from).into_iter().map(Some).collect();
            from.resize(from.len().max(to.len()), None);
            cheapest_match(&mut from, &to)
        })
        .sum()
}

/// Fewest plates moved to get the mounts in `to` out of the bars in `from`, `None` being an empty
/// one, picking which bar becomes which.
fn cheapest_match(from: &mut Vec<Option<Mount>>, to: &[Mount]) -> u32 {
    let Some((target, rest)) = to.split_first() else {
        return 0;
    };
    (0..from.len())
        .map(|idx| {
            let bar = from.swap_remove(idx);
            let cost = match &bar {
                Some(bar) => mount_changes(bar, target),
                None => target.plates,
            };
            let total = cost + cheapest_match(from, rest);
            // Undoes the `swap_remove`
            from.push(bar);
            let last = from.len() - 1;
            from.swap(idx, last);
            total
        })
        .min()
        .unwrap_or_default()
}

/// Plates moved to turn one mount into the other, whichever way the bar is held.
fn mount_changes(from: &Mount, to: &Mount) -> u32 {
    let side = |a: &Side, b: &Side| -> u32 {
        a.iter()
            .zip(b)
            .map(|(&a, &b)| u32::from(a.abs_diff(b)))
            .sum()
    };
    let [a, b] = &from.sides;
    let [c, d] = &to.sides;
    (side(a, c) + side(b, d)).min(side(a, d) + side(b, c))
}

/// Weight to select on the adjustable dumbbells an exercise uses, the same on all, as `2×20`, or as
/// `20` on a single one.
fn format_selected(loads: &[Load], uses: &[usize]) -> String {
    let weight = uses.first().map_or(0, |&load| loads[load].1);
    let weight = f32::from(weight) / 100.0;
    match uses.len() {
        1 => weight.to_string(),
        count => format!("{count}×{weight}"),
    }
}

/// The mount as `(1+10+20)---(20+10+1)`, with the plates as seen along the bar, or as `20+10+1`
/// without one.
fn format_mount(kind: BarKind, mount: &Mount, plates: &[Plate]) -> String {
    let side = |side: &Side| -> Vec<String> {
        let weights: Vec<String> = side
            .iter()
            .zip(plates)
            .flat_map(|(&n, plate)| {
                std::iter::repeat_n((f32::from(plate.weight) / 100.0).to_string(), n.into())
            })
            .collect();
        if weights.is_empty() {
            vec!["0".to_string()]
        } else {
            weights
        }
    };
    let [left, right] = &mount.sides;
    if kind == BarKind::Plates {
        return side(right).join("+");
    }
    let mut left = side(left);
    left.reverse();
    format!("({})---({})", left.join("+"), side(right).join("+"))
}
