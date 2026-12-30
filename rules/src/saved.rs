//! How a few values look in the saved JSON, where serde has no way of its own.
//!
//! `#[serde(with = "...")]` on a field uses the `serialize` and `deserialize`
//! functions of one of these modules.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Free days, with the weekday as a number from 1 (Monday) to 7 (Sunday).
pub(crate) mod weekdays {
    use super::*;
    use jiff::civil::{Date, Weekday};
    use serde::de::Error;
    use std::collections::BTreeMap;

    pub(crate) fn serialize<S: Serializer>(
        days: &BTreeMap<Date, Weekday>,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        to.collect_map(
            days.iter()
                .map(|(week, day)| (week, day.to_monday_one_offset())),
        )
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        from: D,
    ) -> Result<BTreeMap<Date, Weekday>, D::Error> {
        BTreeMap::<Date, i8>::deserialize(from)?
            .into_iter()
            .map(|(week, day)| {
                let day = Weekday::from_monday_one_offset(day).map_err(D::Error::custom)?;
                Ok((week, day))
            })
            .collect()
    }
}

/// Time in unsure apps, as a list. A set of apps cannot be a key in JSON.
pub(crate) mod unsure {
    use super::*;
    use crate::AppId;
    use std::{
        collections::{BTreeMap, BTreeSet},
        time::Duration,
    };

    #[derive(Serialize, Deserialize)]
    struct Stretch<Apps> {
        apps: Apps,
        time: Duration,
    }

    pub(crate) fn serialize<S: Serializer>(
        unsure: &BTreeMap<BTreeSet<AppId>, Duration>,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        to.collect_seq(
            unsure
                .iter()
                .map(|(apps, time)| Stretch { apps, time: *time }),
        )
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        from: D,
    ) -> Result<BTreeMap<BTreeSet<AppId>, Duration>, D::Error> {
        let list = Vec::<Stretch<BTreeSet<AppId>>>::deserialize(from)?;
        Ok(list
            .into_iter()
            .map(|stretch| (stretch.apps, stretch.time))
            .collect())
    }
}

/// A waiting time zone, saved by its name, such as `Africa/Cairo`.
pub(crate) mod zone_change {
    use super::*;
    use crate::Wait;
    use jiff::tz::TimeZone;

    #[derive(Serialize, Deserialize)]
    struct Zone(#[serde(with = "jiff::fmt::serde::tz::required")] TimeZone);

    pub(crate) fn serialize<S: Serializer>(
        wait: &Option<Wait<TimeZone>>,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        wait.clone().map(|wait| wait.map(Zone)).serialize(to)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        from: D,
    ) -> Result<Option<Wait<TimeZone>>, D::Error> {
        let wait = Option::<Wait<Zone>>::deserialize(from)?;
        Ok(wait.map(|wait| wait.map(|Zone(zone)| zone)))
    }
}
