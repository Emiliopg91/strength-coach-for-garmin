use std::sync::RwLock;

use rusqlite_orm::database::DatabasePool;
use serde_json::json;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::equipment::EquipmentKind,
    dto::{
        app::Settings,
        equipment::{EquipmentItem, EquipmentUpdate, ExerciseLoading},
    },
    logic::{equipment, exercises},
    tests::common,
};

const SQUAT: (u16, u16) = (28, 6);
const CURL: (u16, u16) = (7, 46);
/// The first zone added
const ZONE: u16 = 1;

struct Gym {
    pool: DatabasePool,
    settings: SettingsLock,
    connect: ConnectHandle,
    mtp: MtpLock,
    zone: u16,
}

impl Gym {
    async fn new() -> Self {
        let pool = common::test_db().await;
        let settings = SettingsLock::new(RwLock::new(Settings::load(&pool).await));
        let zone = common::add_zone(&pool, "Home").await;
        assert_eq!(zone, ZONE);
        Self {
            pool,
            settings,
            connect: common::offline_connect(),
            mtp: MtpLock::default(),
            zone,
        }
    }

    async fn save(&self, update: EquipmentUpdate) -> Result<(), String> {
        equipment::save_equipment(&self.pool, &self.settings, &self.connect, &self.mtp, update)
            .await
    }

    /// Adds the equipment and returns its id.
    async fn add(&self, kind: EquipmentKind, name: &str, weight: u16, count: u8) -> u16 {
        self.save(piece(kind, name, weight, count)).await.unwrap();
        self.list().await.iter().map(|e| e.id).max().unwrap()
    }

    async fn list(&self) -> Vec<EquipmentItem> {
        equipment::get_equipment(&self.pool, &self.settings)
            .await
            .unwrap()
    }

    async fn delete(&self, id: u16) {
        equipment::delete_equipment(&self.pool, &self.settings, &self.connect, &self.mtp, id)
            .await
            .unwrap();
    }

    async fn load(
        &self,
        exercise: (u16, u16),
        loading: Option<ExerciseLoading>,
    ) -> Result<(), String> {
        equipment::set_exercise_loading(
            &self.pool,
            &self.settings,
            &self.connect,
            &self.mtp,
            exercise,
            self.zone,
            loading,
        )
        .await
    }

    async fn loading(&self, exercise: (u16, u16)) -> Option<ExerciseLoading> {
        exercises::get_exercise_details(&self.pool, &self.settings, exercise.0, exercise.1)
            .await
            .unwrap()
            .loadings
            .into_iter()
            .find(|l| l.zone == self.zone)
            .map(|l| l.loading)
    }
}

fn piece(kind: EquipmentKind, name: &str, weight: u16, count: u8) -> EquipmentUpdate {
    EquipmentUpdate {
        id: None,
        zone: ZONE,
        kind,
        name: name.to_string(),
        weight,
        weights: Vec::new(),
        count,
    }
}

fn on(bar: u16) -> ExerciseLoading {
    ExerciseLoading {
        bar: Some(bar),
        ballast: None,
        dumbbells: None,
        bands: false,
        plates: false,
    }
}

fn wearing(ballast: u16) -> ExerciseLoading {
    ExerciseLoading {
        bar: None,
        ballast: Some(ballast),
        dumbbells: None,
        bands: false,
        plates: false,
    }
}

#[tokio::test]
async fn equipment_is_added_listed_by_weight_and_changed() {
    let gym = Gym::new().await;
    let plate = gym.add(EquipmentKind::Plate, "ignored", 125, 8).await;
    let bar = gym.add(EquipmentKind::Barbell, " EZ bar ", 600, 1).await;
    let item = |id, kind, name: &str, weight, count| EquipmentItem {
        id,
        zone: ZONE,
        kind,
        name: name.to_string(),
        weight,
        weights: Vec::new(),
        count,
        exercises: 0,
    };
    assert_eq!(
        gym.list().await,
        [
            item(bar, EquipmentKind::Barbell, "EZ bar", 600, 1),
            item(plate, EquipmentKind::Plate, "", 125, 8),
        ]
    );

    gym.save(EquipmentUpdate {
        id: Some(bar),
        ..piece(EquipmentKind::Barbell, "Olympic bar", 2000, 2)
    })
    .await
    .unwrap();
    assert_eq!(
        gym.list().await[0],
        item(bar, EquipmentKind::Barbell, "Olympic bar", 2000, 2)
    );
}

#[tokio::test]
async fn invalid_equipment_is_rejected() {
    let gym = Gym::new().await;
    let plate = gym.add(EquipmentKind::Plate, "", 500, 4).await;
    let before = gym.list().await;

    for invalid in [
        piece(EquipmentKind::Plate, "", 0, 2),
        piece(EquipmentKind::Plate, "", 500, 0),
        piece(EquipmentKind::Ballast, " ", 2000, 1),
        EquipmentUpdate {
            id: Some(99),
            ..piece(EquipmentKind::Plate, "", 500, 2)
        },
        // The kind can't change
        EquipmentUpdate {
            id: Some(plate),
            ..piece(EquipmentKind::Barbell, "Bar", 500, 2)
        },
    ] {
        assert!(gym.save(invalid.clone()).await.is_err(), "{invalid:?}");
    }
    assert_eq!(gym.list().await, before);
}

#[tokio::test]
async fn exercise_loading_is_stored_replaced_and_removed() {
    let gym = Gym::new().await;
    let bar = gym.add(EquipmentKind::Barbell, "Bar", 600, 1).await;
    let dumbbell = gym.add(EquipmentKind::Dumbbell, "Dumbbell", 200, 3).await;
    let vest = gym.add(EquipmentKind::Ballast, "Vest", 125, 16).await;
    assert_eq!(gym.loading(SQUAT).await, None);

    let with_vest = ExerciseLoading {
        ballast: Some(vest),
        ..on(bar)
    };
    gym.load(SQUAT, Some(with_vest.clone())).await.unwrap();
    gym.load(CURL, Some(on(bar))).await.unwrap();
    gym.load(CURL, Some(on(dumbbell))).await.unwrap();

    assert_eq!(gym.loading(SQUAT).await, Some(with_vest));
    assert_eq!(gym.loading(CURL).await, Some(on(dumbbell)));
    let uses: Vec<(u16, u16)> = gym
        .list()
        .await
        .iter()
        .map(|e| (e.id, e.exercises))
        .collect();
    assert_eq!(uses, [(bar, 1), (dumbbell, 1), (vest, 1)]);

    let single = ExerciseLoading {
        dumbbells: Some(1),
        ..on(dumbbell)
    };
    gym.load(CURL, Some(single.clone())).await.unwrap();
    assert_eq!(gym.loading(CURL).await, Some(single));

    gym.load(CURL, Some(wearing(vest))).await.unwrap();
    assert_eq!(gym.loading(CURL).await, Some(wearing(vest)));

    gym.load(CURL, None).await.unwrap();
    assert_eq!(gym.loading(CURL).await, None);
}

#[tokio::test]
async fn exercises_are_only_loaded_on_bars_and_with_ballast() {
    let gym = Gym::new().await;
    let bar = gym.add(EquipmentKind::Barbell, "Bar", 600, 1).await;
    let dumbbell = gym.add(EquipmentKind::Dumbbell, "Dumbbell", 200, 3).await;
    let plate = gym.add(EquipmentKind::Plate, "", 500, 4).await;
    let vest = gym.add(EquipmentKind::Ballast, "Vest", 125, 16).await;

    for invalid in [
        on(plate),
        on(vest),
        on(99),
        wearing(bar),
        wearing(99),
        ExerciseLoading {
            bar: None,
            ballast: None,
            dumbbells: None,
            bands: false,
            plates: false,
        },
        // Only dumbbells are held one or two at once
        ExerciseLoading {
            dumbbells: Some(1),
            ..on(bar)
        },
        ExerciseLoading {
            dumbbells: Some(1),
            ..wearing(vest)
        },
        ExerciseLoading {
            dumbbells: Some(0),
            ..on(dumbbell)
        },
        ExerciseLoading {
            dumbbells: Some(3),
            ..on(dumbbell)
        },
        ExerciseLoading {
            ballast: Some(plate),
            ..on(bar)
        },
    ] {
        assert!(
            gym.load(SQUAT, Some(invalid.clone())).await.is_err(),
            "{invalid:?}"
        );
    }
    assert_eq!(gym.loading(SQUAT).await, None);
}

#[tokio::test]
async fn deleting_equipment_updates_the_exercises_using_it() {
    let gym = Gym::new().await;
    let bar = gym.add(EquipmentKind::Barbell, "Bar", 600, 1).await;
    let vest = gym.add(EquipmentKind::Ballast, "Vest", 125, 16).await;
    let with_vest = ExerciseLoading {
        ballast: Some(vest),
        ..on(bar)
    };
    gym.load(SQUAT, Some(with_vest)).await.unwrap();
    gym.load(CURL, Some(on(bar))).await.unwrap();

    gym.delete(vest).await;
    assert_eq!(gym.loading(SQUAT).await, None);
    assert_eq!(gym.loading(CURL).await, Some(on(bar)));

    gym.delete(bar).await;
    assert_eq!(gym.loading(CURL).await, None);
    assert!(gym.list().await.is_empty());
}

#[test]
fn equipment_weight_travels_in_kg() {
    let update: EquipmentUpdate = serde_json::from_value(
        json!({ "id": null, "zone": 1, "kind": "Plate", "name": "", "weight": 1.25, "weights": [2.5, 1.25], "count": 4 }),
    )
    .unwrap();
    assert_eq!(update.weight, 125);
    assert_eq!(update.weights, [250, 125]);

    let item = EquipmentItem {
        id: 1,
        zone: ZONE,
        kind: EquipmentKind::Plate,
        name: String::new(),
        weight: 125,
        weights: vec![125, 250],
        count: 4,
        exercises: 0,
    };
    let item = serde_json::to_value(item).unwrap();
    assert_eq!(item["weight"], 1.25);
    assert_eq!(item["weights"], json!([1.25, 2.5]));
}

fn with_bands() -> ExerciseLoading {
    ExerciseLoading {
        bar: None,
        ballast: None,
        dumbbells: None,
        bands: true,
        plates: false,
    }
}

#[tokio::test]
async fn bands_have_no_name_and_load_exercises_alone() {
    let gym = Gym::new().await;
    let band = gym.add(EquipmentKind::Band, "Red", 1500, 2).await;
    let bar = gym.add(EquipmentKind::Barbell, "Bar", 600, 1).await;
    let vest = gym.add(EquipmentKind::Ballast, "Vest", 125, 16).await;
    assert_eq!(
        gym.list().await[0],
        EquipmentItem {
            id: band,
            zone: ZONE,
            kind: EquipmentKind::Band,
            name: String::new(),
            weight: 1500,
            weights: Vec::new(),
            count: 2,
            exercises: 0,
        }
    );

    for invalid in [
        ExerciseLoading {
            bands: true,
            ..on(bar)
        },
        ExerciseLoading {
            bands: true,
            ..wearing(vest)
        },
        ExerciseLoading {
            dumbbells: Some(1),
            ..with_bands()
        },
        on(band),
        wearing(band),
    ] {
        assert!(
            gym.load(SQUAT, Some(invalid.clone())).await.is_err(),
            "{invalid:?}"
        );
    }
    gym.load(SQUAT, Some(with_bands())).await.unwrap();
    assert_eq!(gym.loading(SQUAT).await, Some(with_bands()));
}

fn with_plates() -> ExerciseLoading {
    ExerciseLoading {
        plates: true,
        ..with_bands()
    }
}

#[tokio::test]
async fn plates_without_a_bar_go_with_ballast_but_no_bar_nor_bands() {
    let gym = Gym::new().await;
    let bar = gym.add(EquipmentKind::Barbell, "Bar", 600, 1).await;
    let dumbbell = gym.add(EquipmentKind::Dumbbell, "Dumbbell", 200, 3).await;
    let vest = gym.add(EquipmentKind::Ballast, "Vest", 125, 16).await;
    let plates = ExerciseLoading {
        bands: false,
        ..with_plates()
    };

    for invalid in [
        with_plates(),
        ExerciseLoading {
            plates: true,
            ..on(bar)
        },
        ExerciseLoading {
            plates: true,
            dumbbells: Some(1),
            ..on(dumbbell)
        },
        ExerciseLoading {
            dumbbells: Some(1),
            ..plates.clone()
        },
    ] {
        assert!(
            gym.load(SQUAT, Some(invalid.clone())).await.is_err(),
            "{invalid:?}"
        );
    }

    gym.load(SQUAT, Some(plates.clone())).await.unwrap();
    assert_eq!(gym.loading(SQUAT).await, Some(plates.clone()));
    let with_vest = ExerciseLoading {
        ballast: Some(vest),
        ..plates
    };
    gym.load(SQUAT, Some(with_vest.clone())).await.unwrap();
    assert_eq!(gym.loading(SQUAT).await, Some(with_vest));
}

fn adjustable(weights: &[u16], count: u8) -> EquipmentUpdate {
    EquipmentUpdate {
        weights: weights.to_vec(),
        ..piece(EquipmentKind::AdjustableDumbbell, "Adjustable", 0, count)
    }
}

#[tokio::test]
async fn adjustable_dumbbells_keep_their_selectable_weights() {
    let gym = Gym::new().await;
    gym.save(adjustable(&[1000, 250, 500, 250], 2))
        .await
        .unwrap();
    let item = gym.list().await.remove(0);
    assert_eq!(item.weights, [250, 500, 1000]);
    assert_eq!((item.weight, item.count), (1000, 2));

    gym.save(EquipmentUpdate {
        id: Some(item.id),
        ..adjustable(&[500, 750], 1)
    })
    .await
    .unwrap();
    let item = gym.list().await.remove(0);
    assert_eq!(item.weights, [500, 750]);
    assert_eq!((item.weight, item.count), (750, 1));

    assert!(gym.save(adjustable(&[], 2)).await.is_err());
    assert!(gym.save(adjustable(&[0, 500], 2)).await.is_err());

    gym.delete(item.id).await;
    assert!(gym.list().await.is_empty());
}

#[tokio::test]
async fn exercises_hold_one_or_two_adjustable_dumbbells() {
    let gym = Gym::new().await;
    gym.save(adjustable(&[500, 1000], 2)).await.unwrap();
    let id = gym.list().await[0].id;

    let single = ExerciseLoading {
        dumbbells: Some(1),
        ..on(id)
    };
    gym.load(CURL, Some(single.clone())).await.unwrap();
    assert_eq!(gym.loading(CURL).await, Some(single));
    let three = ExerciseLoading {
        dumbbells: Some(3),
        ..on(id)
    };
    assert!(gym.load(CURL, Some(three)).await.is_err());
}

#[test]
fn checks_how_an_exercise_is_loaded() {
    let loading =
        |bar: Option<u16>, ballast: Option<u16>, dumbbells, bands, plates| ExerciseLoading {
            bar,
            ballast,
            dumbbells,
            bands,
            plates,
        };
    let check = equipment::check_loading;
    let barbell = Some(EquipmentKind::Barbell);
    let dumbbell = Some(EquipmentKind::Dumbbell);
    let ballast = Some(EquipmentKind::Ballast);

    assert!(check(&loading(Some(1), None, None, false, false), barbell, None).is_ok());
    assert!(
        check(
            &loading(Some(1), Some(2), None, false, false),
            barbell,
            ballast
        )
        .is_ok()
    );
    assert!(
        check(
            &loading(Some(1), None, Some(1), false, false),
            dumbbell,
            None
        )
        .is_ok()
    );
    assert!(check(&loading(None, Some(2), None, false, true), None, ballast).is_ok());
    assert!(check(&loading(None, None, None, true, false), None, None).is_ok());

    // Nothing to load it with
    assert!(check(&loading(None, None, None, false, false), None, None).is_err());
    // Bands go alone
    assert!(check(&loading(Some(1), None, None, true, false), barbell, None).is_err());
    // Plates without a bar
    assert!(check(&loading(Some(1), None, None, false, true), barbell, None).is_err());
    // A missing bar, or a plate as the bar
    assert!(check(&loading(Some(1), None, None, false, false), None, None).is_err());
    assert!(
        check(
            &loading(Some(1), None, None, false, false),
            Some(EquipmentKind::Plate),
            None
        )
        .is_err()
    );
    // Dumbbells only with a dumbbell, 1 or 2
    assert!(
        check(
            &loading(Some(1), None, Some(1), false, false),
            barbell,
            None
        )
        .is_err()
    );
    assert!(
        check(
            &loading(Some(1), None, Some(3), false, false),
            dumbbell,
            None
        )
        .is_err()
    );
    // Ballast must be ballast
    assert!(
        check(
            &loading(Some(1), Some(2), None, false, false),
            barbell,
            barbell
        )
        .is_err()
    );
}

#[tokio::test]
async fn zones_are_added_renamed_and_have_unique_names() {
    let gym = Gym::new().await;
    let save =
        async |id, name| equipment::save_equipment_zone(&gym.pool, &gym.settings, id, name).await;
    let other = save(None, " Gym ").await.unwrap();
    for (id, name) in [
        (None, "gym"),
        (None, " "),
        (Some(other), "HOME"),
        (Some(99), "Park"),
    ] {
        assert!(save(id, name).await.is_err(), "{name}");
    }
    save(Some(other), "At work").await.unwrap();

    let zones = equipment::get_equipment_zones(&gym.pool, &gym.settings)
        .await
        .unwrap();
    let zones: Vec<(u16, &str)> = zones.iter().map(|z| (z.id, z.name.as_str())).collect();
    assert_eq!(zones, [(other, "At work"), (ZONE, "Home")]);
}

#[tokio::test]
async fn each_zone_loads_the_exercises_with_its_own_equipment() {
    let mut gym = Gym::new().await;
    let bar = gym.add(EquipmentKind::Barbell, "Bar", 600, 1).await;
    gym.load(SQUAT, Some(on(bar))).await.unwrap();
    let other = common::add_zone(&gym.pool, "Gym").await;
    let olympic = EquipmentUpdate {
        zone: other,
        ..piece(EquipmentKind::Barbell, "Olympic", 2000, 1)
    };
    gym.save(olympic.clone()).await.unwrap();
    let olympic_id = gym.list().await[0].id;
    // It can't be taken to another zone
    let moved = EquipmentUpdate {
        id: Some(olympic_id),
        zone: ZONE,
        ..olympic
    };
    assert!(gym.save(moved).await.is_err());

    gym.zone = other;
    assert!(gym.load(SQUAT, Some(on(bar))).await.is_err());
    gym.load(SQUAT, Some(on(olympic_id))).await.unwrap();
    assert_eq!(gym.loading(SQUAT).await, Some(on(olympic_id)));
    gym.zone = ZONE;
    assert_eq!(gym.loading(SQUAT).await, Some(on(bar)));

    // Its equipment and loadings go with it, and the rest stay
    equipment::delete_equipment_zone(&gym.pool, &gym.settings, &gym.connect, &gym.mtp, other)
        .await
        .unwrap();
    let left: Vec<u16> = gym.list().await.iter().map(|e| e.id).collect();
    assert_eq!(left, [bar]);
    assert_eq!(gym.loading(SQUAT).await, Some(on(bar)));
    gym.zone = other;
    assert_eq!(gym.loading(SQUAT).await, None);
}
