//! Mathéo's settings, in `settings.json` in his folder (changed from his menu).

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub(crate) struct Settings {
    /// His advice in a bubble every half hour.
    pub tips: bool,
    pub lang: Lang,
    /// Started with the computer.
    pub autostart: bool,
    /// His time reminders (the breaks, lunch, the end of the day), as set in his menu.
    pub hours: Hours,
    /// What he calls you (asked once, changed from his menu).
    pub name: Option<String>,
    /// His skin (chosen from his menu): the green plant, Paloma the cactus, Hélio the sunflower. He's
    /// still Mathéo: their names are only the skins'.
    pub skin: Skin,
    /// The version he last started as: another one, he tells what's new in it.
    pub seen: Option<String>,
    /// His Christmas gift (see `pet.rs`).
    pub gift: Gift,
    /// The pet's little accident, some days.
    pub mess: Mess,
    /// Never started yet (no file): he then starts with the computer.
    #[serde(skip)]
    pub first: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { tips: true, lang: Lang::from_system(), autostart: false, hours: Hours::default(), name: None, skin: Skin::default(), seen: None, gift: Gift::default(), mess: Mess::default(), first: false }
    }
}

/// His skin: each has its name (only the skin's: he's still Mathéo).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Skin {
    /// Mathéo, the green plant with his big leaves.
    #[default]
    Classic,
    /// Paloma, a cactus with two arms, a pink flower on top on a day well watered.
    Cactus,
    /// Hélio, a sunflower turning his head to the pointer.
    Sunflower,
}

impl Skin {
    pub const ALL: [Skin; 3] = [Skin::Classic, Skin::Cactus, Skin::Sunflower];

    /// The skin's name, in his menu.
    pub fn name(self) -> &'static str {
        match self {
            Skin::Classic => "Mathéo",
            Skin::Cactus => "Paloma",
            Skin::Sunflower => "Hélio",
        }
    }

    /// What he is, in his menu.
    pub fn label(self, lang: Lang) -> String {
        let what = match (self, lang) {
            (Skin::Classic, Lang::Fr) => "la plante verte",
            (Skin::Classic, Lang::En) => "the green plant",
            (Skin::Cactus, Lang::Fr) => "le cactus",
            (Skin::Cactus, Lang::En) => "the cactus",
            (Skin::Sunflower, Lang::Fr) => "le tournesol",
            (Skin::Sunflower, Lang::En) => "the sunflower",
        };
        format!("{}, {what}", self.name())
    }
}

/// His Christmas gift: what you'd rather have (he asks first), whether you opened it, the pet in it
/// out and about (his menu puts it away and back), and its name (asked once it's out; empty: not
/// given, his menu asks).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub(crate) struct Gift {
    pub wish: Option<Pet>,
    pub opened: bool,
    pub out: bool,
    pub name: Option<String>,
    /// Before the dragon: the name of the other one (the kitten's while it's a puppy); now in `kept`.
    pub other: Option<String>,
    /// The names of the others, kept for when they're back.
    pub kept: Vec<(Pet, String)>,
    /// The puppy's breed and the kitten's, as last chosen (none yet: the gift's own).
    pub dog: Option<Breed>,
    pub cat: Option<Breed>,
    /// Its toy put away (see `toy.rs`).
    pub no_toy: bool,
}

impl Gift {
    /// The pet wished for: the puppy, the kitten and the dragon each keep their own name, whatever
    /// the breed.
    pub fn wish(&mut self, breed: Breed) {
        let kind = breed.kind();
        if let Some(was) = self.wish.filter(|&w| w != kind) {
            // From before the dragon: the puppy's or the kitten's, whichever it wasn't.
            if let Some(other) = self.other.take() {
                self.keep(if was == Pet::Dog { Pet::Cat } else { Pet::Dog }, Some(other));
            }
            let back = self.kept.iter().position(|(k, _)| *k == kind).map(|i| self.kept.remove(i).1);
            let going = std::mem::replace(&mut self.name, back);
            self.keep(was, going);
        }
        self.wish = Some(kind);
        match kind {
            Pet::Dog => self.dog = Some(breed),
            Pet::Cat => self.cat = Some(breed),
            Pet::Dragon => {}
        }
    }

    /// `name` kept for `kind`, for when it's back.
    fn keep(&mut self, kind: Pet, name: Option<String>) {
        self.kept.retain(|(k, _)| *k != kind);
        if let Some(name) = name {
            self.kept.push((kind, name));
        }
    }

    /// `breed` out and about, chosen from his menu (the gift had or not).
    pub fn choose(&mut self, breed: Breed) {
        self.wish(breed);
        (self.opened, self.out) = (true, true);
    }

    /// The breed of the pet wished for.
    pub fn breed(&self) -> Option<Breed> {
        self.wish.map(|kind| match kind {
            Pet::Dog => self.dog.filter(|b| b.kind() == Pet::Dog).unwrap_or(Breed::Husky),
            Pet::Cat => self.cat.filter(|b| b.kind() == Pet::Cat).unwrap_or(Breed::Ginger),
            Pet::Dragon => Breed::Dragon,
        })
    }

    /// Its name, if given.
    pub fn named(&self) -> Option<&str> {
        self.name.as_deref().map(str::trim).filter(|n| !n.is_empty())
    }
}

/// The pet's little accidents: once a day at most, not every day; there until swept, adding up.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub(crate) struct Mess {
    /// The day last drawn by lot, and whether one is still to come that day.
    pub day: String,
    pub due: bool,
    /// Where each lies (screen points), the last one last.
    pub lying: Vec<(f32, f32)>,
}

impl Mess {
    /// Two days in five.
    const DAYS: u64 = 2;
    const OUT_OF: u64 = 5;
    /// Not more than that left lying.
    const MOST: usize = 10;

    /// A new day (`today`): one to come or not, by lot (`roll`).
    /// Whether anything changed.
    pub fn draw(&mut self, today: &str, roll: u64) -> bool {
        if self.day == today {
            return false;
        }
        self.day = today.to_owned();
        self.due = self.lying.len() < Self::MOST && roll % Self::OUT_OF < Self::DAYS;
        true
    }

    /// Left there: no other that day.
    pub fn left(&mut self, at: (f32, f32)) {
        self.due = false;
        self.lying.push(at);
    }
}

/// The pet in his gift: a puppy or a kitten; from his menu, a baby dragon too.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Pet {
    Dog,
    Cat,
    Dragon,
}

/// The pet's breed, chosen from his menu (in the gift: a husky, a ginger kitten).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Breed {
    Husky,
    Golden,
    Dalmatian,
    Beauceron,
    Dachshund,
    SharPei,
    Ginger,
    Siamese,
    Chartreux,
    Bengal,
    Dragon,
}

impl Breed {
    pub const ALL: [Breed; 11] = [Breed::Husky, Breed::Golden, Breed::Dalmatian, Breed::Beauceron, Breed::Dachshund, Breed::SharPei, Breed::Ginger, Breed::Siamese, Breed::Chartreux, Breed::Bengal, Breed::Dragon];

    pub fn kind(self) -> Pet {
        match self {
            Breed::Husky | Breed::Golden | Breed::Dalmatian | Breed::Beauceron | Breed::Dachshund | Breed::SharPei => Pet::Dog,
            Breed::Ginger | Breed::Siamese | Breed::Chartreux | Breed::Bengal => Pet::Cat,
            Breed::Dragon => Pet::Dragon,
        }
    }

    /// What it is, in his menu.
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Breed::Husky, Lang::Fr) => "Chiot husky",
            (Breed::Husky, Lang::En) => "Husky puppy",
            (Breed::Golden, Lang::Fr) => "Chiot golden retriever",
            (Breed::Golden, Lang::En) => "Golden retriever puppy",
            (Breed::Dalmatian, Lang::Fr) => "Chiot dalmatien",
            (Breed::Dalmatian, Lang::En) => "Dalmatian puppy",
            (Breed::Beauceron, Lang::Fr) => "Chiot beauceron",
            (Breed::Beauceron, Lang::En) => "Beauceron puppy",
            (Breed::Dachshund, Lang::Fr) => "Chiot teckel",
            (Breed::Dachshund, Lang::En) => "Dachshund puppy",
            (Breed::SharPei, Lang::Fr) => "Chiot shar-pei",
            (Breed::SharPei, Lang::En) => "Shar-Pei puppy",
            (Breed::Ginger, Lang::Fr) => "Chaton roux",
            (Breed::Ginger, Lang::En) => "Ginger kitten",
            (Breed::Siamese, Lang::Fr) => "Chaton siamois",
            (Breed::Siamese, Lang::En) => "Siamese kitten",
            (Breed::Chartreux, Lang::Fr) => "Chaton chartreux",
            (Breed::Chartreux, Lang::En) => "Chartreux kitten",
            (Breed::Bengal, Lang::Fr) => "Chaton bengal",
            (Breed::Bengal, Lang::En) => "Bengal kitten",
            (Breed::Dragon, Lang::Fr) => "Bébé dragon",
            (Breed::Dragon, Lang::En) => "Baby dragon",
        }
    }
}

/// His time reminders: on or off, and when (minutes from midnight): the morning break, lunch, the
/// afternoon break, the end of the day.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub(crate) struct Hours {
    pub on: bool,
    pub at: [u32; 4],
}

impl Hours {
    pub const DEFAULT: [u32; 4] = [10 * 60, 12 * 60, 16 * 60, 18 * 60];
    /// Set from his menu a quarter of an hour at a time.
    pub const STEP: i32 = 15;

    /// Reminder `k` moved by `minutes`, within the day.
    pub fn shift(&mut self, k: usize, minutes: i32) {
        if let Some(at) = self.at.get_mut(k) {
            *at = (*at as i32 + minutes).clamp(0, 24 * 60 - Self::STEP) as u32;
        }
    }
}

impl Default for Hours {
    fn default() -> Self {
        Self { on: true, at: Self::DEFAULT }
    }
}

fn file() -> Option<std::path::PathBuf> {
    crate::config_dir().map(|d| d.join("settings.json"))
}

impl Settings {
    pub(crate) fn load() -> Self {
        match file().and_then(|f| std::fs::read_to_string(f).ok()) {
            Some(text) => serde_json::from_str(&text).unwrap_or_default(),
            None => Self { first: true, ..Self::default() },
        }
    }

    pub(crate) fn save(&self) {
        if let Some(f) = file() {
            let _ = std::fs::write(f, serde_json::to_string_pretty(self).unwrap_or_default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Breed, Gift, Mess, Pet};

    #[test]
    fn a_mess_once_a_day_at_most_not_every_day() {
        let mut mess = Mess::default();
        assert!(mess.draw("2026-12-22", 0) && mess.due);
        mess.left((10.0, 20.0));
        // The same day: no other, swept or not.
        assert!(!mess.draw("2026-12-22", 0) && !mess.due);
        // Not swept: another day's adds up.
        assert!(mess.draw("2026-12-23", 0) && mess.due);
        mess.left((30.0, 20.0));
        assert_eq!(mess.lying.len(), 2);
        let due = |roll| {
            let mut mess = Mess::default();
            mess.draw("2026-12-22", roll);
            mess.due
        };
        assert_eq!((0..5).filter(|&roll| due(roll)).count(), 2, "two days in five");
        // Ten lying at most.
        let mut full = Mess { lying: vec![(0.0, 0.0); 10], ..Default::default() };
        assert!(full.draw("2026-12-22", 0) && !full.due);
        full.lying.pop();
        assert!(full.draw("2026-12-23", 0) && full.due);
    }

    #[test]
    fn each_pet_keeps_its_name() {
        // Never had the gift: the pet all the same, nameless.
        let mut gift = Gift::default();
        gift.choose(Breed::Husky);
        assert!(gift.opened && gift.out && gift.name.is_none());
        gift.name = Some("Rex".to_owned());
        gift.choose(Breed::Siamese);
        assert_eq!((gift.wish, gift.named()), (Some(Pet::Cat), None));
        gift.name = Some("Neige".to_owned());
        // Put away, then the other one chosen: out again, its name back.
        gift.out = false;
        gift.choose(Breed::Husky);
        assert_eq!((gift.out, gift.named()), (true, Some("Rex")));
        // Another breed: the same puppy, its name kept.
        gift.choose(Breed::Golden);
        assert_eq!((gift.breed(), gift.named()), (Some(Breed::Golden), Some("Rex")));
        gift.choose(Breed::Chartreux);
        assert_eq!((gift.breed(), gift.named()), (Some(Breed::Chartreux), Some("Neige")));
        // The dragon: its own name, and each of the others' kept.
        gift.choose(Breed::Dragon);
        assert_eq!((gift.wish, gift.named()), (Some(Pet::Dragon), None));
        gift.name = Some("Flammèche".to_owned());
        gift.choose(Breed::Husky);
        assert_eq!(gift.named(), Some("Rex"));
        gift.choose(Breed::Dragon);
        assert_eq!(gift.named(), Some("Flammèche"));
        gift.choose(Breed::Siamese);
        assert_eq!(gift.named(), Some("Neige"));
    }

    #[test]
    fn the_other_name_from_before_the_dragon_kept() {
        let mut gift: Gift = serde_json::from_str(r#"{"wish":"dog","opened":true,"out":true,"name":"Rex","other":"Neige"}"#).unwrap();
        gift.choose(Breed::Dragon);
        assert_eq!((gift.named(), gift.other.as_deref()), (None, None));
        gift.choose(Breed::Ginger);
        assert_eq!(gift.named(), Some("Neige"));
        gift.choose(Breed::Husky);
        assert_eq!(gift.named(), Some("Rex"));
    }

    #[test]
    fn reads_a_gift_from_before() {
        let gift: Gift = serde_json::from_str(r#"{"wish":"dog","opened":true,"out":true,"name":"Rex"}"#).unwrap();
        assert_eq!((gift.named(), gift.other.as_deref()), (Some("Rex"), None));
        assert_eq!(gift.breed(), Some(Breed::Husky));
    }
}
