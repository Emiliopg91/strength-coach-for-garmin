use crate::{
    dao::{activity_data::ActivityData, body_metric::BodyMetric, device::Device},
    dto::{
        activities::{ActivityDetails, ActivityListItem, ActivityStepDto},
        body_metrics::BodyMetricListItem,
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
fn body_metric_roundtrip() {
    let metric = BodyMetric {
        date: 1_700_000_000,
        weight: 805,
        fat_ratio: 18.2,
        muscle_mass: 621,
        water_ratio: 55.0,
    };

    let item = BodyMetricListItem::from(&metric);
    let back = BodyMetric::try_from(&item).unwrap();

    assert_eq!(back.date, local_midnight(metric.date as i64).unwrap());
    assert_eq!(back.weight, metric.weight);
    assert_eq!(back.fat_ratio, metric.fat_ratio);
    assert_eq!(back.muscle_mass, metric.muscle_mass);
    assert_eq!(back.water_ratio, metric.water_ratio);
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
        last_body_metric_sync: None,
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
        last_body_metric_sync: None,
        usb: true,
        connect: false,
        strength_workout: true,
    });

    let details = ActivityDetails::from((&activity, &[][..], &[][..], &[][..]));

    assert_eq!(details.device.as_deref(), Some("Gym watch"));
}
