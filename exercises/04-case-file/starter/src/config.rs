//! Known-good `config` module from exercise 03.


use std::collections::BTreeMap;

use crate::detect::{Detector, FanOut, Hoarder, LargeTrade, Velocity};

pub const DEFAULT_SPECS: [&str; 4] = [
    "large_trade:threshold=2000",
    "fan_out:recipients=5,window=60",
    "velocity:max_gain=3000,window=500",
    "hoarder:min_received=5000",
];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("malformed detector spec `{0}` (expected `name:key=value,...`)")]
    Malformed(String),
    #[error("unknown detector `{0}`")]
    UnknownDetector(String),
    #[error("detector `{detector}` needs parameter `{param}`")]
    MissingParam { detector: String, param: String },
    #[error("detector `{detector}` has no parameter `{param}`")]
    UnknownParam { detector: String, param: String },
    #[error("invalid value `{value}` for `{param}` (expected an unsigned integer)")]
    InvalidValue { param: String, value: String },
}

struct Params<'a> {
    detector: &'a str,
    values: BTreeMap<&'a str, &'a str>,
}

impl Params<'_> {
    fn take(&mut self, param: &str) -> Result<u64, ConfigError> {
        let raw = self.values.remove(param).ok_or_else(|| ConfigError::MissingParam {
            detector: self.detector.to_string(),
            param: param.to_string(),
        })?;
        raw.parse()
            .map_err(|_| ConfigError::InvalidValue { param: param.to_string(), value: raw.to_string() })
    }
    fn done(self) -> Result<(), ConfigError> {
        match self.values.keys().next() {
            Some(extra) => Err(ConfigError::UnknownParam {
                detector: self.detector.to_string(),
                param: extra.to_string(),
            }),
            None => Ok(()),
        }
    }
}

pub fn parse_detector(spec: &str) -> Result<Box<dyn Detector>, ConfigError> {
    let spec = spec.trim();
    let (name, rest) = spec.split_once(':').unwrap_or((spec, ""));
    let name = name.trim();
    if name.is_empty() {
        return Err(ConfigError::Malformed(spec.to_string()));
    }
    let mut values = BTreeMap::new();
    for pair in rest.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').ok_or_else(|| ConfigError::Malformed(spec.to_string()))?;
        values.insert(k.trim(), v.trim());
    }
    let mut p = Params { detector: name, values };
    let detector: Box<dyn Detector> = match name {
        "large_trade" => Box::new(LargeTrade { threshold: p.take("threshold")? }),
        "fan_out" => {
            let recipients = p.take("recipients")?;
            let window = p.take("window")?;
            Box::new(FanOut::new(recipients as usize, window))
        }
        "velocity" => {
            let max_gain = p.take("max_gain")?;
            let window = p.take("window")?;
            Box::new(Velocity::new(max_gain, window))
        }
        "hoarder" => Box::new(Hoarder::new(p.take("min_received")?)),
        other => return Err(ConfigError::UnknownDetector(other.to_string())),
    };
    p.done()?;
    Ok(detector)
}

pub fn default_detectors() -> Vec<Box<dyn Detector>> {
    DEFAULT_SPECS
        .iter()
        .map(|s| parse_detector(s).expect("default specs are valid"))
        .collect()
}
