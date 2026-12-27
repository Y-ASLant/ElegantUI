// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! When a monitor's reading counts as high (amber) or critical (red): its
//! limits as set or built in, and how long it must stay past one before its
//! colour changes.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// How a reading's value shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    #[default]
    Normal,
    /// Amber.
    High,
    /// Red.
    Critical,
}

/// The built-in limit a percent or a temperature is high from.
pub const HIGH: f64 = 80.;
/// The built-in limit of a GPU's hottest spot and of its memory, °C: both
/// run well above the GPU's own temperature under an ordinary load.
pub const GPU_HOT: f64 = 95.;
/// The built-in limit of a disk that reports no warning temperature, °C.
pub const DISK_WARNING: f64 = 70.;
/// The built-in limit a battery on its own power is low (high) at, percent.
pub const LOW_BATTERY: f64 = 20.;
/// How far inside a limit a held level gives way: degrees or percentage
/// points, and a share of a rate's limit.
const MARGIN: f64 = 3.;
const RATE_MARGIN: f64 = 0.1;
/// A reading not seen for this long is forgotten (taken off a monitor).
const FORGET: Duration = Duration::from_secs(60);

/// A reading's limits as they apply: set, or built in.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[non_exhaustive]
pub struct Bounds {
    pub high: Option<f64>,
    pub critical: Option<f64>,
    /// Seconds a value stays past a limit before its level changes.
    pub hold: u8,
    /// The value is high going down (a battery's charge), not up.
    pub falling: bool,
    /// The limits are rates, whose margin is a share of the limit.
    pub rate: bool,
}

impl Bounds {
    /// Set rising high and critical limits without a hold period.
    pub fn rising(high: f64, critical: f64) -> Self {
        Self {
            high: Some(high),
            critical: Some(critical),
            ..Self::default()
        }
    }

    fn past(&self, value: f64, limit: Option<f64>) -> bool {
        limit.is_some_and(|limit| {
            if self.falling {
                value <= limit
            } else {
                value >= limit
            }
        })
    }

    /// Past `limit`, or no more than its margin back inside it.
    fn near(&self, value: f64, limit: Option<f64>) -> bool {
        limit.is_some_and(|limit| {
            let margin = if self.rate {
                limit * RATE_MARGIN
            } else {
                MARGIN
            };
            if self.falling {
                value <= limit + margin
            } else {
                value >= limit - margin
            }
        })
    }

    /// The level `value` reaches, at once.
    pub fn level(&self, value: f64) -> Level {
        if self.past(value, self.critical) {
            Level::Critical
        } else if self.past(value, self.high) {
            Level::High
        } else {
            Level::Normal
        }
    }

    /// The level `value` keeps while `shown` shows: one reached gives way
    /// only once the value is a margin inside its limit.
    fn kept(&self, value: f64, shown: Level) -> Level {
        let at_once = self.level(value);
        let kept = match shown {
            Level::Critical if self.near(value, self.critical) => Level::Critical,
            Level::Critical | Level::High if self.near(value, self.high) => Level::High,
            _ => Level::Normal,
        };
        at_once.max(kept)
    }
}

/// What a reading showed, and since when its value has been past each limit.
#[derive(Clone, Copy, Debug)]
struct Held {
    shown: Level,
    high_since: Option<Instant>,
    critical_since: Option<Instant>,
    seen: Instant,
}

/// The levels readings show over time, by reading (`Reading::text`): with a
/// hold, a reading changes colour only once its value has stayed past a
/// limit that long, and changes back only once a margin inside it again.
/// Without one it shows the level its value reaches, as it always did.
#[derive(Debug, Default)]
pub struct Heat {
    held: HashMap<String, Held>,
}

impl Heat {
    /// The level `value` of the reading `key` shows at `now`.
    pub fn settle(
        &mut self,
        key: &str,
        value: Option<f64>,
        bounds: &Bounds,
        now: Instant,
    ) -> Level {
        let Some(value) = value.filter(|value| value.is_finite()) else {
            self.held.remove(key);
            return Level::Normal;
        };
        if bounds.hold == 0 {
            self.held.remove(key);
            return bounds.level(value);
        }
        let hold = Duration::from_secs(u64::from(bounds.hold));
        let held = self.held.entry(key.to_owned()).or_insert(Held {
            shown: Level::Normal,
            high_since: None,
            critical_since: None,
            seen: now,
        });
        held.seen = now;
        let reached = bounds.kept(value, held.shown);
        let since = |was: Option<Instant>, past: bool| past.then(|| was.unwrap_or(now));
        held.high_since = since(held.high_since, reached >= Level::High);
        held.critical_since = since(held.critical_since, reached == Level::Critical);
        let long = |since: Option<Instant>| {
            since.is_some_and(|since| now.saturating_duration_since(since) >= hold)
        };
        let risen = if long(held.critical_since) {
            Level::Critical
        } else if long(held.high_since) {
            Level::High
        } else {
            Level::Normal
        };
        held.shown = if reached < held.shown {
            reached
        } else {
            held.shown.max(risen).min(reached)
        };
        held.shown
    }

    /// Forgets the readings not settled for a while: those taken off the
    /// monitors.
    pub fn sweep(&mut self, now: Instant) {
        self.held
            .retain(|_, held| now.saturating_duration_since(held.seen) < FORGET);
    }
}

/// Heat opacity for a resource field. Pass explicitly to Column::heat_by.
pub fn heat_alpha(field: &str, value: f64) -> f32 {
    static RULES: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    let heat = RULES.get_or_init(|| {
        serde_json::from_str(include_str!("heat.json")).expect("bundled heat rules")
    });
    if !value.is_finite() {
        return 0.;
    }
    if matches!(field, "power" | "powerTrend") {
        // By the level shown, none for the lowest.
        let top = 4;
        let level = [0.1, 0.3, 0.8, 2.0].partition_point(|&v| v <= value) as f64 / top as f64;
        return (level * heat["opacity"].as_f64().unwrap()) as f32;
    }
    let kind = match field {
        "cpu" | "cpuKernel" | "cpuUser" | "gpu" => "percent",
        "mem" | "workingSet" | "commit" | "gpuDedicated" | "gpuShared" => "memory",
        "io" | "ioRead" | "ioWrite" | "ioOther" | "diskRead" | "diskWrite" | "net"
        | "netReceived" | "netSent" | "netLoopback" => "rate",
        _ => return 0.,
    };
    let rule = &heat[kind];
    let minimum = rule["minimum"].as_f64().expect("heat threshold");
    if value < minimum {
        return 0.;
    }
    let level = if kind == "rate" {
        (value / minimum + 1.).log10() / rule["logScale"].as_f64().unwrap()
    } else {
        value / rule["full"].as_f64().unwrap()
    };
    (level.clamp(0., 1.) * heat["opacity"].as_f64().unwrap()) as f32
}
#[cfg(test)]
mod tests {
    use super::{Bounds, Heat, Level};
    use std::time::{Duration, Instant};

    #[test]
    fn a_spike_does_not_immediately_change_warning_colour() {
        let limits = Bounds {
            high: Some(80.),
            critical: Some(95.),
            hold: 2,
            falling: false,
            rate: false,
        };
        let mut heat = Heat::default();
        let start = Instant::now();
        let mut sample = |seconds, value| {
            heat.settle("cpu", value, &limits, start + Duration::from_secs(seconds))
        };
        assert_eq!(sample(0, Some(90.)), Level::Normal);
        assert_eq!(sample(2, Some(90.)), Level::High);
        assert_eq!(sample(3, Some(79.)), Level::High);
        assert_eq!(sample(4, None), Level::Normal);
        assert_eq!(sample(5, Some(99.)), Level::Normal);
    }
}

#[cfg(test)]
mod opacity_tests {

    #[test]
    fn heat_is_limited_to_live_resource_usage() {
        for field in [
            "virtualSize",
            "peakWorkingSet",
            "pageFaults",
            "cpuTime",
            "ioReadTotal",
            "ioWriteTotal",
            "ioOtherTotal",
        ] {
            assert_eq!(super::heat_alpha(field, 2_199_023_255_552.), 0.);
        }
        for field in [
            "cpu",
            "gpu",
            "workingSet",
            "commit",
            "gpuDedicated",
            "gpuShared",
            "net",
            "io",
            "power",
            "powerTrend",
        ] {
            assert!(super::heat_alpha(field, 1_000_000_000.) > 0.);
        }
        // An idle process's power level has no heat.
        assert_eq!(super::heat_alpha("power", 0.), 0.);
        assert_eq!(
            elegant_ui::theme::bytes(2_199_023_255_552., false),
            "2.0 TB"
        );
    }
}
