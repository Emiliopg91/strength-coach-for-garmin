use crate::{
    dao::{
        activities::data::ActivityData,
        body::{composition::BodyComposition, measurement::BodyMeasurement},
        devices::Device,
    },
    dto::{
        activities::{ActivityDetails, ActivityListItem, ActivityStepDto},
        body::{BodyCompositionItem, BodyMeasurementsItem},
    },
    tests::common,
    utils::time::local_midnight,
};

#[test]
fn activity_list_item_active_calories() {
    let item = ActivityListItem::from(&common::activity(1_700_000_000));

    assert_eq!(item.timestamp, 1_700_000_000);
    assert_eq!(item.active_calories, 100);
    assert_eq!(item.training_load, 80.0);
    assert!(!item.has_record);
}

#[test]
fn activity_list_item_body_battery() {
    let mut activity = common::activity(1_700_000_000);
    assert_eq!(ActivityListItem::from(&activity).body_battery, None);

    activity.body_battery_start = Some(69);
    activity.body_battery_end = Some(55);
    let item = ActivityListItem::from(&activity);
    assert_eq!(item.body_battery, Some((69, 55)));
    // The views don't get it
    assert!(
        serde_json::to_value(&item)
            .unwrap()
            .get("bodyBattery")
            .is_none()
    );
}

#[test]
fn activity_set_from_set() {
    let mut set = common::set(1, 3, (5, 7), 8, 62.5);
    set.pr = true;

    let dto = ActivityStepDto::from(&set);
    assert_eq!((dto.ex_cat, dto.ex_id, dto.idx), (Some(5), Some(7), 3));
    assert_eq!((dto.reps, dto.weight, dto.pr), (Some(8), Some(62.5), true));
    assert!(!dto.was_pr);

    set.pr = false;
    set.was_pr = true;
    let dto = ActivityStepDto::from(&set);
    assert_eq!((dto.pr, dto.was_pr), (false, true));
}

#[test]
fn body_composition_roundtrip() {
    let metric = BodyComposition {
        date: 1_700_000_000,
        weight: 805,
        fat_ratio: 18.2,
        muscle_mass: 621,
        water_ratio: 55.0,
    };

    let item = BodyCompositionItem::from(&metric);
    let back = BodyComposition::try_from(&item).unwrap();

    assert_eq!(back.date, local_midnight(metric.date as i64).unwrap());
    assert_eq!(back.weight, metric.weight);
    assert_eq!(back.fat_ratio, metric.fat_ratio);
    assert_eq!(back.muscle_mass, metric.muscle_mass);
    assert_eq!(back.water_ratio, metric.water_ratio);
}

#[test]
fn body_measurements_are_rounded_to_millimeters() {
    let item = BodyMeasurementsItem {
        date: 1_700_000_000,
        neck: Some(39.5),
        chest: Some(104.0),
        arm: Some(38.26),
        ..Default::default()
    };
    let measurement = BodyMeasurement::try_from(&item).unwrap();

    assert_eq!(measurement.date, local_midnight(1_700_000_000).unwrap());
    assert_eq!(
        (measurement.neck, measurement.chest, measurement.arm),
        (Some(395), Some(1040), Some(383))
    );
    assert_eq!(measurement.waist, None);
    assert_eq!(BodyMeasurementsItem::from(&measurement).arm, Some(38.3));
}

#[test]
fn body_measurements_need_one_and_all_in_range() {
    let waist = |waist| BodyMeasurementsItem {
        date: 1_700_000_000,
        waist,
        ..Default::default()
    };
    assert!(BodyMeasurement::try_from(&waist(Some(82.5))).is_ok());
    for wrong in [None, Some(0.0), Some(-3.0), Some(301.0), Some(f32::NAN)] {
        assert!(
            BodyMeasurement::try_from(&waist(wrong)).is_err(),
            "{wrong:?}"
        );
    }
}

#[test]
fn activity_details_without_additional_data() {
    let activity = common::activity(1);
    let sets = [common::set(1, 0, (0, 0), 10, 50.0)];

    let details = ActivityDetails::from((&activity, &[][..], &sets[..], &[][..]));

    assert_eq!(details.timestamp, 1);
    assert_eq!(details.steps.len(), 1);
    assert_eq!(details.heart_rates, []);
    assert_eq!(details.coordinates, []);
    assert!(details.distance.is_none());
    assert_eq!(details.notes, "");
    assert!(details.device.is_none());
}

#[test]
fn activity_details_with_additional_data() {
    let mut activity = common::activity(1);
    activity.device_obj = Some(Device {
        serial: "123".to_string(),
        model: "Forerunner 265".to_string(),
        name: "Forerunner 265".to_string(),
        last_activity_sync: None,
        last_body_composition_sync: None,
        usb: true,
        connect: false,
        strength_workout: true,
    });

    let mut data = common::additional_data(1);
    data.heart_rates = Some(vec![100, ActivityData::INVALID_HEAR_RATE]);
    data.coordinates = Some(ActivityData::build_coordinates_blob(&[(1, 2)]));
    activity.data = Some(data);
    activity.distance = Some(5_250.0);
    activity.notes = Some("Easy run".to_string());

    let details = ActivityDetails::from((&activity, &[][..], &[][..], &[][..]));

    assert_eq!(details.heart_rates, vec![Some(100), None]);
    assert_eq!(details.coordinates, vec![Some((1, 2))]);
    assert_eq!(details.distance, Some(5.25));
    assert_eq!(details.notes, "Easy run");
    assert_eq!(details.device.as_deref(), Some("Forerunner 265"));
}

#[test]
fn activity_details_show_the_device_by_its_name() {
    let mut activity = common::activity(1);
    activity.device_obj = Some(Device {
        serial: "123".to_string(),
        model: "Forerunner 265".to_string(),
        name: "Gym watch".to_string(),
        last_activity_sync: None,
        last_body_composition_sync: None,
        usb: true,
        connect: false,
        strength_workout: true,
    });

    let details = ActivityDetails::from((&activity, &[][..], &[][..], &[][..]));

    assert_eq!(details.device.as_deref(), Some("Gym watch"));
}
