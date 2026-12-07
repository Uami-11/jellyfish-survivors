use godot::global::randi_range;
use godot::prelude::StringName;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub enum StubUpgrade {
    #[default]
    Damage,
    Cooldown,
    Area,
    Magnet,
    Xp,
}

impl StubUpgrade {
    pub fn id(self) -> StringName {
        StringName::from(match self {
            Self::Damage => "damage",
            Self::Cooldown => "cooldown",
            Self::Area => "area",
            Self::Magnet => "magnet",
            Self::Xp => "xp",
        })
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Damage => "Damage +15%",
            Self::Cooldown => "Cooldown -10%",
            Self::Area => "Area +15%",
            Self::Magnet => "Magnet +25%",
            Self::Xp => "XP +10%",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Damage => "Your attacks deal more damage.",
            Self::Cooldown => "Your attacks recharge faster.",
            Self::Area => "Your attacks cover more area.",
            Self::Magnet => "Honey is attracted from farther away.",
            Self::Xp => "Collected honey grants more XP.",
        }
    }
}

pub fn roll_stub_choices() -> [StubUpgrade; 3] {
    let mut pool = [
        StubUpgrade::Damage,
        StubUpgrade::Cooldown,
        StubUpgrade::Area,
        StubUpgrade::Magnet,
        StubUpgrade::Xp,
    ];
    for i in 0..3 {
        let j = randi_range(i as i64, 4) as usize;
        pool.swap(i, j);
    }
    [pool[0], pool[1], pool[2]]
}
