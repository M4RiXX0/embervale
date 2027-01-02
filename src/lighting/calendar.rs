//! One authoritative clock drives dates, the sky, sleep and plant growth.
use bevy::{light::light_consts::lux, prelude::*};
use std::f64::consts::TAU;
use std::sync::LazyLock;

/// One second of play advances the sky by one in-game minute.
const DAY_SECONDS: f64 = 24. * 60.;
const WAKE_MINUTE: u16 = 7 * 60;
const MONTH_DAYS: u32 = 7;
const MONTHS: [&str; 12] = [
    "month.january",
    "month.february",
    "month.march",
    "month.april",
    "month.may",
    "month.june",
    "month.july",
    "month.august",
    "month.september",
    "month.october",
    "month.november",
    "month.december",
];
const SEASONS: [&str; 4] = [
    "season.spring",
    "season.summer",
    "season.autumn",
    "season.winter",
];
const YEAR_DAYS: u32 = MONTH_DAYS * MONTHS.len() as u32;
const SEASON_DAYS: u32 = YEAR_DAYS / SEASONS.len() as u32;
const MARCH: u32 = 2;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Season {
    sunrise: u16,
    growth: f32,
    foliage: [f32; 4],
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Seasons {
    spring: Season,
    summer: Season,
    autumn: Season,
    winter: Season,
}

struct Conditions {
    sunrise: u16,
    growth: f32,
    foliage: Vec4,
}

// Compute this table once. The day number alone is stored and replicated.
static YEAR: LazyLock<[Conditions; YEAR_DAYS as usize]> = LazyLock::new(|| {
    let seasons: Seasons = crate::data::load_ron("seasons.ron").expect("seasons.ron");
    let data = [
        seasons.spring,
        seasons.summer,
        seasons.autumn,
        seasons.winter,
    ];
    for s in &data {
        assert!(
            (240..=WAKE_MINUTE).contains(&s.sunrise)
                && (0.25..=3.).contains(&s.growth)
                && s.foliage.iter().all(|v| (0.0..=1.).contains(v)),
            "Invalid seasons.ron"
        );
    }
    std::array::from_fn(|day| {
        let i = day / SEASON_DAYS as usize;
        let t = (day % SEASON_DAYS as usize) as f32 / SEASON_DAYS as f32;
        let first = &data[i];
        let next = &data[(i + 1) % data.len()];
        let blend = |x: f32| x * x * (3. - 2. * x);
        let sunrise = (first.sunrise as f32)
            .lerp(next.sunrise as f32, blend(t))
            .round() as u16;
        // The strongest foliage colour is reached after the first week.
        let tint = |i: usize| Vec4::from_array(data[i % data.len()].foliage);
        let phase = (day + (SEASON_DAYS - MONTH_DAYS) as usize) as f32 / SEASON_DAYS as f32;
        let j = phase.floor() as usize + data.len() - 1;
        Conditions {
            sunrise,
            growth: first.growth,
            foliage: tint(j).lerp(tint(j + 1), blend(phase.fract())),
        }
    })
});

#[derive(Resource, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SolarTime {
    // Measured from midnight. Day one starts on the first of March.
    day: u32,
    seconds: f64,
    moving: bool,
}
impl SolarTime {
    pub fn valid(&self) -> bool {
        self.day > 0 && (0.0..DAY_SECONDS).contains(&self.seconds)
    }

    pub fn running() -> Self {
        Self {
            moving: true,
            ..default()
        }
    }

    pub(crate) fn at(hour: f64) -> Self {
        Self {
            day: 1,
            seconds: (hour * 60.).rem_euclid(DAY_SECONDS),
            moving: false,
        }
    }

    fn conditions(&self) -> &'static Conditions {
        &YEAR[self.cycle_day() as usize]
    }

    fn daylight(&self) -> (u16, u16) {
        let sunrise = self.conditions().sunrise;
        (sunrise, DAY_SECONDS as u16 - sunrise)
    }

    pub(super) fn angle(&self) -> f32 {
        let (rise, set) = self.daylight();
        let (rise, set) = (f64::from(rise), f64::from(set));
        // The sun crosses the horizon at each seasonal boundary. Midnight
        // and noon remain fixed so consecutive days meet without a jump.
        let phase = if self.seconds < rise {
            0.75 + 0.25 * self.seconds / rise
        } else if self.seconds < set {
            0.5 * (self.seconds - rise) / (set - rise)
        } else {
            0.5 + 0.25 * (self.seconds - set) / rise
        };
        (phase * TAU) as f32
    }

    fn advance(&mut self, dt: f64, manual: f64) {
        let rate = if self.moving { 1. } else { 0. } + manual * 0.4 * DAY_SECONDS / TAU;
        let time = self.seconds + rate * dt;
        let day = f64::from(self.day) + (time / DAY_SECONDS).floor();
        self.day = day.clamp(1., f64::from(u32::MAX)) as u32;
        self.seconds = if day < 1. {
            0.
        } else {
            time.rem_euclid(DAY_SECONDS)
        };
        if self.seconds >= DAY_SECONDS {
            self.seconds = 0.;
        }
    }

    pub fn minutes(&self) -> u16 {
        self.seconds.floor() as u16
    }
    pub fn day(&self) -> u32 {
        self.day
    }
    pub fn moving(&self) -> bool {
        self.moving
    }
    pub fn night(&self) -> bool {
        let (rise, set) = self.daylight();
        !(rise..set).contains(&self.minutes())
    }

    pub fn phase_key(&self) -> &'static str {
        let (rise, set) = self.daylight();
        let m = self.minutes();
        if (rise - 30..rise + 60).contains(&m) {
            "time.dawn"
        } else if (set - 60..set + 30).contains(&m) {
            "time.dusk"
        } else if (rise..set).contains(&m) {
            "time.day"
        } else {
            "time.night"
        }
    }

    pub fn until_morning(&self) -> Option<f32> {
        self.night()
            .then(|| (f64::from(WAKE_MINUTE) - self.seconds).rem_euclid(DAY_SECONDS) as f32)
    }

    pub fn wake(&mut self) {
        if self.seconds >= f64::from(WAKE_MINUTE) {
            self.day = self.day.saturating_add(1);
        }
        self.seconds = f64::from(WAKE_MINUTE);
    }

    fn cycle_day(&self) -> u32 {
        (self.day - 1) % YEAR_DAYS
    }

    pub fn date(&self, locale: &crate::i18n::Locale) -> String {
        let d = self.cycle_day();
        let month = (self.day - 1) / MONTH_DAYS + MARCH;
        let year = 1 + month / MONTHS.len() as u32;
        locale.format(
            "time.date",
            &[
                ("day", &self.day),
                ("year", &year),
                ("date", &(d % MONTH_DAYS + 1)),
                ("month", &locale.text(MONTHS[month as usize % MONTHS.len()])),
                ("season", &locale.text(SEASONS[(d / SEASON_DAYS) as usize])),
            ],
        )
    }

    pub(crate) fn plant_growth(&self) -> f32 {
        self.conditions().growth
    }

    pub(crate) fn mid_season(index: usize) -> Self {
        Self {
            day: 1 + index as u32 * SEASON_DAYS + MONTH_DAYS,
            ..default()
        }
    }

    pub fn foliage_tint(&self) -> Vec4 {
        self.conditions().foliage
    }

    /// The primary light is always above the horizon. Only the sign and
    /// reference illuminance are static material data, never the moving angle.
    pub fn orbit(&self) -> Vec2 {
        Vec2::new(if self.night() { -1. } else { 1. }, lux::RAW_SUNLIGHT)
    }
}

impl Default for SolarTime {
    fn default() -> Self {
        Self::at(8.5)
    }
}

pub fn update(
    controls: Res<crate::controls::Controls>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut solar: ResMut<SolarTime>,
    mut session: ResMut<crate::game::Session>,
) {
    use crate::controls::CommandKey::*;
    if controls.tap(&keys, Sun) {
        solar.moving = !solar.moving;
        session.notify(if solar.moving {
            "time.running"
        } else {
            "time.stopped"
        });
    }
    let manual = f64::from(controls.down(&keys, Later)) - f64::from(controls.down(&keys, Earlier));
    if solar.moving || manual != 0. {
        solar.advance(time.delta_secs_f64(), manual);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solar_clock_wraps_both_ways_and_does_not_move_when_paused() {
        for (h, m) in [
            (0., 0),
            (5.5, 330),
            (6., 360),
            (12., 720),
            (18., 1080),
            (23.75, 1425),
        ] {
            let solar = SolarTime::at(h);
            assert!(solar.valid());
            assert_eq!(solar.minutes(), m);
            assert_eq!(solar.night(), !(6. ..18.).contains(&h));
            assert_eq!(solar.until_morning().is_some(), solar.night());
            let mut paused = solar.clone();
            paused.advance(98., 0.);
            assert_eq!(paused, solar);
            let mut live = solar.clone();
            live.moving = true;
            live.advance(DAY_SECONDS, 0.);
            assert_eq!(live.minutes(), m);
            live.advance(1., 0.);
            assert_eq!(live.minutes(), m + 1);
        }
        let mut time = SolarTime::at(6.);
        time.advance(0.01, -1.);
        assert!(time.night());
        time.advance(0.02, 1.);
        assert!(!time.night());
        for seconds in [f64::NAN, f64::INFINITY, DAY_SECONDS, -1.] {
            assert!(
                !SolarTime {
                    day: 1,
                    seconds,
                    moving: false
                }
                .valid()
            );
        }
    }

    #[test]
    fn calendar_counts_midnights_including_sleep_and_manual_reversal() {
        let mut clock = SolarTime::at(23.5);
        clock.wake();
        assert_eq!((clock.day(), clock.minutes()), (2, 420));
        clock.seconds = 60.;
        clock.wake();
        assert_eq!((clock.day(), clock.minutes()), (2, 420));
        clock.advance(10., -1.);
        assert_eq!(clock.day(), 1);
        clock.moving = true;
        clock.seconds = DAY_SECONDS - 1.;
        clock.advance(1., 0.);
        assert_eq!((clock.day(), clock.minutes()), (2, 0));
        clock.advance(DAY_SECONDS * 83., 0.);
        assert_eq!(clock.day(), 85);
        assert_eq!(clock.foliage_tint(), SolarTime::default().foliage_tint());
        let locale = crate::i18n::Locale::read(default());
        for day in 1..=YEAR_DAYS {
            clock.day = day;
            let date = clock.date(&locale);
            let month = ((day - 1) / MONTH_DAYS) as usize;
            assert!(date.contains(locale.text(MONTHS[(month + 2) % 12])));
            assert!(date.contains(locale.text(SEASONS[month / 3])));
        }
        clock.day = 0;
        assert!(!clock.valid());
    }

    #[test]
    fn annual_light_cycle_matches_the_clock_and_rest_window() {
        let mut clock = SolarTime::default();
        for day in 1..=YEAR_DAYS {
            clock.day = day;
            let (rise, set) = clock.daylight();
            assert!(rise <= WAKE_MINUTE);
            for (at, dark, key) in [
                (0, true, "time.night"),
                (rise - 1, true, "time.dawn"),
                (rise, false, "time.dawn"),
                (720, false, "time.day"),
                (set - 1, false, "time.dusk"),
                (set, true, "time.dusk"),
                (1439, true, "time.night"),
            ] {
                clock.seconds = at as f64;
                assert_eq!(clock.night(), dark);
                assert_eq!(clock.phase_key(), key);
                assert_eq!(clock.until_morning().is_some(), dark);
                let angle = clock.angle();
                if at == rise || at == set {
                    assert!(angle.sin().abs() < 1e-5);
                } else {
                    assert_eq!(angle.sin() < 0., dark);
                }
            }
        }
        let summer = SolarTime::mid_season(1);
        let winter = SolarTime::mid_season(3);
        assert!(summer.daylight().0 < winter.daylight().0);
        assert!(summer.plant_growth() > winter.plant_growth());
        assert!(winter.foliage_tint().w > summer.foliage_tint().w);
    }

    #[test]
    fn the_year_rolls_over_in_january_and_rewinds_to_day_one() {
        let mut time = SolarTime::at(23.99);
        time.day = 10 * MONTH_DAYS;
        let en = crate::i18n::Locale::read(crate::i18n::Language::En);
        assert!(time.date(&en).contains("December 7 · Year 1"));
        time.wake();
        assert!(time.date(&en).contains("January 1 · Year 2"));
        assert_eq!(time.minutes(), WAKE_MINUTE);
        time.advance(3000., -1.);
        assert_eq!((time.day(), time.minutes()), (1, 0));
        assert!(time.date(&en).contains("March 1 · Year 1"));
    }
}
