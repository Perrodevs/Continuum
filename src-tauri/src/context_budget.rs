use crate::{db::Result, tokenizer::Counter};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub fn output_reserve(limit: usize, configured: Option<usize>) -> usize {
    configured
        .unwrap_or_else(|| (limit / 4).min(2048))
        .min(limit / 2)
}

pub fn input_capacity(limit: usize, output: usize, safety: usize) -> usize {
    limit.saturating_sub(output).saturating_sub(safety)
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Budget {
    pub window: usize,
    pub output_reserved: usize,
    pub safety_margin: usize,
    pub estimated_input: usize,
    pub count_kind: String,
    pub categories: BTreeMap<String, usize>,
}

impl Budget {
    pub fn new(window: usize, output: Option<usize>) -> Self {
        Self {
            window,
            output_reserved: output_reserve(window, output),
            safety_margin: (window / 32).clamp(64, 256),
            ..Self::default()
        }
    }

    /// Grow an automatic correction reserve only after measuring the assembled input.
    pub fn reserve_for_correction(&mut self) {
        let room = self
            .window
            .saturating_sub(self.safety_margin)
            .saturating_sub(self.estimated_input);
        let desired = (self.window * 3 / 8).min(3072);
        self.output_reserved = self.output_reserved.max(desired.min(room));
    }

    pub fn capacity(&self) -> usize {
        input_capacity(self.window, self.output_reserved, self.safety_margin)
    }

    pub fn admits(&self, category: &str, cost: usize, cap: usize) -> bool {
        self.categories.get(category).copied().unwrap_or(0) + cost <= cap
            && self.estimated_input + cost <= self.capacity()
    }

    pub fn charge(&mut self, category: &str, cost: usize) {
        *self.categories.entry(category.into()).or_default() += cost;
        self.estimated_input += cost;
    }

    pub fn verify(&mut self, counter: &Counter, wire: &str, out_of_band: usize) -> Result<()> {
        self.count_kind = counter.kind().into();
        let wire_cost = counter.count(wire) + out_of_band;
        if wire_cost > self.estimated_input {
            self.charge("request_format", wire_cost - self.estimated_input);
        }
        if self.estimated_input > self.capacity() {
            return Err("Planning input exceeds the available context. Shorten the objective or select fewer files.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrections_grow_only_into_measured_spare_capacity() {
        for (input, expected) in [(4500, 3072), (5500, 2436), (5888, 2048)] {
            let mut budget = Budget::new(8192, None);
            budget.charge("wire", input);
            budget.reserve_for_correction();
            assert_eq!(budget.output_reserved, expected);
            assert!(input <= budget.capacity());
        }
    }
    #[test]
    fn planning_keeps_room_for_tools_and_output_across_windows() {
        for window in [4096, 8192, 16384, 32768] {
            let mut budget = Budget::new(window, Some(1800));
            let tool_cap = budget.capacity() / 4;
            budget.charge("initial prompt", budget.capacity() - tool_cap);
            assert!(budget.admits("tool results", tool_cap, tool_cap));
            budget.charge("tool results", tool_cap);
            assert!(!budget.admits("tool results", 1, tool_cap));
            assert_eq!(
                budget.estimated_input + budget.output_reserved + budget.safety_margin,
                window
            );
        }
        assert_ne!(
            Budget::new(4096, None).capacity(),
            Budget::new(8192, None).capacity()
        );
    }
}
