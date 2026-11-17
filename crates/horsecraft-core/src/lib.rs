//! HorseCraft demo: eight breeds, a hay figure, and one stable diary.
//!
//! Hay is 17 g per kg of body weight per day (1.7 percent). That is a demo
//! rule for a horse at maintenance, not a feeding plan.

#![forbid(unsafe_code)]

use serde::Serialize;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HorseError {
    #[error("unknown breed id: {0}")]
    UnknownBreed(String),
    #[error("weight_kg must be from 1 to 1500")]
    Weight,
    #[error("could not encode JSON: {0}")]
    Encode(String),
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct Breed {
    pub id: &'static str,
    pub name: &'static str,
    pub origin: &'static str,
    pub hands: &'static str,
    pub temperament: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct HayPlan {
    pub weight_kg: u32,
    pub hay_g_per_day: u32,
    pub rule: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DiaryEntry {
    pub day: String,
    pub note: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct Reminder {
    pub id: &'static str,
    pub every_days: u32,
    pub note: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Demo {
    pub horse: String,
    pub breed: Breed,
    pub weight_kg: u32,
    pub hay: HayPlan,
    pub diary: Vec<DiaryEntry>,
    pub reminders: Vec<Reminder>,
    pub deworm: &'static str,
}

pub enum Command {
    Demo,
    Breeds,
    Breed { id: String },
    Hay { weight_kg: u32 },
}

const HAY_RULE: &str =
    "17 g hay per kg body weight per day (1.7 percent). Demo rule for maintenance.";

pub fn breeds() -> &'static [Breed] {
    &BREEDS
}

pub fn breed(id: &str) -> Result<Breed, HorseError> {
    BREEDS
        .iter()
        .copied()
        .find(|item| item.id == id)
        .ok_or_else(|| HorseError::UnknownBreed(id.to_string()))
}

pub fn hay_plan(weight_kg: u32) -> Result<HayPlan, HorseError> {
    if !(1..=1500).contains(&weight_kg) {
        return Err(HorseError::Weight);
    }
    Ok(HayPlan {
        weight_kg,
        hay_g_per_day: weight_kg.saturating_mul(17),
        rule: HAY_RULE,
    })
}

pub fn reminders() -> &'static [Reminder] {
    &REMINDERS
}

pub fn demo() -> Result<Demo, HorseError> {
    let weight_kg = 520;
    Ok(Demo {
        horse: "Mira".to_string(),
        breed: breed("lipizzan")?,
        weight_kg,
        hay: hay_plan(weight_kg)?,
        diary: vec![DiaryEntry {
            day: "2026-11-16".to_string(),
            note: "Turned out. Hooves due in three weeks.".to_string(),
        }],
        reminders: REMINDERS.to_vec(),
        deworm: "Use a fecal test, not a fixed calendar.",
    })
}

pub fn dispatch(command: &Command) -> Result<Value, HorseError> {
    match command {
        Command::Demo => to_json(demo()?),
        Command::Breeds => to_json(BREEDS),
        Command::Breed { id } => to_json(breed(id)?),
        Command::Hay { weight_kg } => to_json(hay_plan(*weight_kg)?),
    }
}

fn to_json<T: Serialize>(value: T) -> Result<Value, HorseError> {
    serde_json::to_value(value).map_err(|err| HorseError::Encode(err.to_string()))
}

const BREEDS: [Breed; 8] = [
    Breed {
        id: "lipizzan",
        name: "Lipizzan",
        origin: "Habsburg studs, today Austria, Slovenia, and neighbors",
        hands: "14.2-16.1",
        temperament: "baroque, willing, needs patient work",
        note: "The Spanish Riding School horse. Grey is the usual adult coat.",
    },
    Breed {
        id: "haflinger",
        name: "Haflinger",
        origin: "Tyrol and South Tyrol",
        hands: "13.2-15.0",
        temperament: "steady, people-oriented",
        note: "Chestnut with a flaxen mane. A mountain horse that also drives.",
    },
    Breed {
        id: "noriker",
        name: "Noriker",
        origin: "Alpine Austria",
        hands: "15.1-16.2",
        temperament: "calm draft",
        note: "Cold-blooded Alpine draft. Often spotted or chestnut.",
    },
    Breed {
        id: "shagya",
        name: "Shagya Arabian",
        origin: "Babolna and the Austro-Hungarian studs",
        hands: "15.0-16.0",
        temperament: "enduring, forward",
        note: "An Arabian of carriage size, bred for the military remount.",
    },
    Breed {
        id: "friesian",
        name: "Friesian",
        origin: "Friesland",
        hands: "15.0-16.2",
        temperament: "showy, willing",
        note: "Black harness horse. Heavy feather, and a high knee.",
    },
    Breed {
        id: "icelandic",
        name: "Icelandic",
        origin: "Iceland",
        hands: "12.3-14.2",
        temperament: "independent, sure-footed",
        note: "Five gaits are possible, including the tolt. Easy keeper.",
    },
    Breed {
        id: "quarter",
        name: "Quarter Horse",
        origin: "North America",
        hands: "14.0-16.0",
        temperament: "quiet, quick over a short distance",
        note: "Ranch and arena horse. The name is the quarter-mile sprint.",
    },
    Breed {
        id: "exmoor",
        name: "Exmoor",
        origin: "Exmoor, England",
        hands: "11.3-13.0",
        temperament: "hardy, reserved",
        note: "A moorland pony with a mealy muzzle. Thick winter coat.",
    },
];

const REMINDERS: [Reminder; 2] = [
    Reminder {
        id: "farrier",
        every_days: 42,
        note: "Typical trim interval. A farrier sets the real date.",
    },
    Reminder {
        id: "dentist",
        every_days: 365,
        note: "Teeth check about once a year.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_breeds_and_mira() {
        assert_eq!(breeds().len(), 8);
        assert_eq!(
            breed("haflinger").ok().map(|item| item.name),
            Some("Haflinger")
        );
        assert!(breed("unicorn").is_err());
        let stable = demo().ok();
        assert_eq!(
            stable.as_ref().map(|item| item.horse.as_str()),
            Some("Mira")
        );
        assert_eq!(
            stable.as_ref().map(|item| item.hay.hay_g_per_day),
            Some(8840)
        );
        assert_eq!(stable.as_ref().map(|item| item.diary.len()), Some(1));
    }

    #[test]
    fn hay_bounds() {
        assert_eq!(
            hay_plan(520).ok().map(|plan| plan.hay_g_per_day),
            Some(8840)
        );
        assert!(hay_plan(0).is_err());
        assert!(hay_plan(1501).is_err());
    }
}
