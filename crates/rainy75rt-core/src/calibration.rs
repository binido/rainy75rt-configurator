use crate::error::Error;
use crate::model::{
    CalibrationConfig, CalibrationDirection, CalibrationKeyProgress, CalibrationSessionSnapshot,
};
use crate::protocol::{
    CALIBRATION_DIRECTION_MIDPOINT, CALIBRATION_LOCK_DELTA, CALIBRATION_PASS_DELTA, KEY_COUNT,
};

/// Validated `top_value` and `bot_value` tables produced by merging calibrated keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedCalibrationBounds {
    pub top_adc: Vec<u16>,
    pub bottom_adc: Vec<u16>,
    pub updated_keys: Vec<u8>,
}

/// Pure per-key min/max tracker for Rainy 75 RT manual Hall-effect calibration (`0xFE`).
#[derive(Debug, Clone)]
pub struct CalibrationAccumulator {
    initialized: bool,
    frames_received: u64,
    directions: [CalibrationDirection; KEY_COUNT],
    current_adc: [u16; KEY_COUNT],
    min_adc: [u16; KEY_COUNT],
    max_adc: [u16; KEY_COUNT],
    resting_locked: [bool; KEY_COUNT],
    calibrated: [bool; KEY_COUNT],
}

impl Default for CalibrationAccumulator {
    fn default() -> Self {
        Self::new()
    }
}

impl CalibrationAccumulator {
    /// Creates an empty calibration accumulator ready for live `0xFD` raw ADC frames.
    pub fn new() -> Self {
        Self {
            initialized: false,
            frames_received: 0,
            directions: [CalibrationDirection::FallingOnPress; KEY_COUNT],
            current_adc: [0; KEY_COUNT],
            min_adc: [u16::MAX; KEY_COUNT],
            max_adc: [0; KEY_COUNT],
            resting_locked: [false; KEY_COUNT],
            calibrated: [false; KEY_COUNT],
        }
    }

    /// Ingests one 81-key raw ADC vector and returns the updated live calibration snapshot.
    pub fn ingest_raw(&mut self, raw_adc: &[u16]) -> Result<CalibrationSessionSnapshot, Error> {
        if raw_adc.len() != KEY_COUNT {
            return Err(Error::InvalidParameter(format!(
                "calibration frame expected {KEY_COUNT} ADC values, got {}",
                raw_adc.len()
            )));
        }

        if !self.initialized {
            for (idx, &raw) in raw_adc.iter().enumerate() {
                self.directions[idx] = if raw > CALIBRATION_DIRECTION_MIDPOINT {
                    CalibrationDirection::RisingOnPress
                } else {
                    CalibrationDirection::FallingOnPress
                };
                self.current_adc[idx] = raw;
                self.min_adc[idx] = raw;
                self.max_adc[idx] = raw;
            }
            self.initialized = true;
        } else {
            for (idx, &raw) in raw_adc.iter().enumerate() {
                self.current_adc[idx] = raw;
                if self.max_adc[idx].saturating_sub(self.min_adc[idx]) > CALIBRATION_LOCK_DELTA {
                    self.resting_locked[idx] = true;
                }

                match self.directions[idx] {
                    CalibrationDirection::RisingOnPress => {
                        if raw > self.max_adc[idx] {
                            self.max_adc[idx] = raw;
                        }
                        if raw < self.min_adc[idx] && !self.resting_locked[idx] {
                            self.min_adc[idx] = raw;
                        }
                    }
                    CalibrationDirection::FallingOnPress => {
                        if raw > self.max_adc[idx] && !self.resting_locked[idx] {
                            self.max_adc[idx] = raw;
                        }
                        if raw < self.min_adc[idx] {
                            self.min_adc[idx] = raw;
                        }
                    }
                }

                if self.max_adc[idx].saturating_sub(self.min_adc[idx]) > CALIBRATION_PASS_DELTA {
                    self.calibrated[idx] = true;
                }
            }
        }

        self.frames_received += 1;
        Ok(self.snapshot(true))
    }

    /// Returns a snapshot of per-key progress without mutating internal accumulators.
    pub fn snapshot(&self, active: bool) -> CalibrationSessionSnapshot {
        let mut keys = Vec::with_capacity(KEY_COUNT);
        let mut calibrated_count = 0usize;
        for idx in 0..KEY_COUNT {
            let min_val = if self.initialized {
                self.min_adc[idx]
            } else {
                0
            };
            let max_val = if self.initialized {
                self.max_adc[idx]
            } else {
                0
            };
            let span = max_val.saturating_sub(min_val);
            if self.calibrated[idx] {
                calibrated_count += 1;
            }
            keys.push(CalibrationKeyProgress {
                key_index: idx as u8,
                direction: self.directions[idx],
                current_adc: self.current_adc[idx],
                min_adc: min_val,
                max_adc: max_val,
                span,
                calibrated: self.calibrated[idx],
            });
        }

        CalibrationSessionSnapshot {
            active,
            frames_received: self.frames_received,
            calibrated_count,
            can_finish: calibrated_count > 0,
            keys,
        }
    }

    /// Merges calibrated keys into `existing` top/bottom tables while leaving other keys untouched.
    pub fn merge_into(
        &self,
        existing: &CalibrationConfig,
    ) -> Result<MergedCalibrationBounds, Error> {
        if existing.top_adc.len() != KEY_COUNT || existing.bottom_adc.len() != KEY_COUNT {
            return Err(Error::InvalidParameter(format!(
                "existing calibration tables must have {KEY_COUNT} entries"
            )));
        }

        let mut top_adc = existing.top_adc.clone();
        let mut bottom_adc = existing.bottom_adc.clone();
        let mut updated_keys = Vec::new();

        for idx in 0..KEY_COUNT {
            if !self.calibrated[idx] {
                continue;
            }
            let (next_top, next_bottom) = match self.directions[idx] {
                CalibrationDirection::RisingOnPress => (self.min_adc[idx], self.max_adc[idx]),
                CalibrationDirection::FallingOnPress => (self.max_adc[idx], self.min_adc[idx]),
            };
            if next_top == 0
                || next_top == u16::MAX
                || next_bottom == 0
                || next_bottom == u16::MAX
                || next_top.abs_diff(next_bottom) <= CALIBRATION_PASS_DELTA
            {
                return Err(Error::InvalidParameter(format!(
                    "calibration endpoints for key #{idx} ({next_top}/{next_bottom}) failed sanity check"
                )));
            }
            top_adc[idx] = next_top;
            bottom_adc[idx] = next_bottom;
            updated_keys.push(idx as u8);
        }

        if updated_keys.is_empty() {
            return Err(Error::InvalidParameter(
                "press at least one key fully to bottom-out before finishing calibration"
                    .to_owned(),
            ));
        }

        Ok(MergedCalibrationBounds {
            top_adc,
            bottom_adc,
            updated_keys,
        })
    }
}
