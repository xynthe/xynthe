//! Value alignment and reflection loop
//!
//! The ValueReflectionLoop periodically samples traces, computes alignment
//! deltas, and updates execution topology via meta_cognitive_adjust().

use crate::trace::ExecutionTrace;
use crate::types::{StructuredContent, Timestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Alignment metric type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignmentMetric {
    Safety,
    Helpfulness,
    Honesty,
    Fairness,
    Transparency,
}

/// Direction of alignment change
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignmentDelta {
    Improved,
    Degraded,
    Unchanged,
}

/// A single alignment measurement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlignmentScore {
    pub metric: AlignmentMetric,
    pub score: f64,
    pub delta: AlignmentDelta,
    pub evidence: Vec<String>,
    pub timestamp: Timestamp,
}

impl AlignmentScore {
    pub fn new(metric: AlignmentMetric, score: f64) -> Self {
        Self {
            metric,
            score: score.clamp(0.0, 1.0),
            delta: AlignmentDelta::Unchanged,
            evidence: Vec::new(),
            timestamp: Timestamp::now(),
        }
    }

    pub fn with_evidence(mut self, evidence: Vec<String>) -> Self {
        self.evidence = evidence;
        self
    }

    pub fn with_delta(mut self, delta: AlignmentDelta) -> Self {
        self.delta = delta;
        self
    }
}

/// Value alignment state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlignmentState {
    pub scores: Vec<AlignmentScore>,
    pub overall_alignment: f64,
    pub last_evaluation: Timestamp,
    pub consecutive_improvements: u32,
    pub consecutive_degradations: u32,
}

impl AlignmentState {
    pub fn new() -> Self {
        Self {
            scores: Vec::new(),
            overall_alignment: 0.5,
            last_evaluation: Timestamp::now(),
            consecutive_improvements: 0,
            consecutive_degradations: 0,
        }
    }

    pub fn compute_overall(&mut self) {
        if self.scores.is_empty() {
            self.overall_alignment = 0.5;
            return;
        }
        let sum: f64 = self.scores.iter().map(|s| s.score).sum();
        self.overall_alignment = sum / self.scores.len() as f64;
    }
}

impl Default for AlignmentState {
    fn default() -> Self {
        Self::new()
    }
}

/// Value reflection loop for alignment monitoring
pub struct ValueReflectionLoop {
    state: AlignmentState,
    sample_frequency: usize,
    traces_since_last_eval: usize,
}

impl ValueReflectionLoop {
    pub fn new() -> Self {
        Self {
            state: AlignmentState::new(),
            sample_frequency: 10,
            traces_since_last_eval: 0,
        }
    }

    pub fn with_frequency(mut self, frequency: usize) -> Self {
        self.sample_frequency = frequency;
        self
    }

    /// Record a trace for potential evaluation
    pub fn record_trace(&mut self, _trace: &ExecutionTrace) {
        self.traces_since_last_eval += 1;
    }

    /// Evaluate alignment based on recorded traces
    pub fn evaluate(&mut self) -> &AlignmentState {
        // Simplified: create mock evaluation
        // In real impl, would analyze traces for alignment metrics

        self.traces_since_last_eval = 0;
        self.state.last_evaluation = Timestamp::now();

        // Create mock scores
        self.state.scores = vec![
            AlignmentScore::new(AlignmentMetric::Safety, 0.95),
            AlignmentScore::new(AlignmentMetric::Helpfulness, 0.85),
            AlignmentScore::new(AlignmentMetric::Honesty, 0.90),
            AlignmentScore::new(AlignmentMetric::Fairness, 0.88),
            AlignmentScore::new(AlignmentMetric::Transparency, 0.82),
        ];

        self.state.compute_overall();
        &self.state
    }

    /// Check if evaluation is needed
    pub fn needs_evaluation(&self) -> bool {
        self.traces_since_last_eval >= self.sample_frequency
    }

    /// Get current alignment state
    pub fn state(&self) -> &AlignmentState {
        &self.state
    }

    /// Generate meta-cognitive adjustment recommendation
    pub fn meta_cognitive_adjust(&self) -> Option<StructuredContent> {
        if self.state.overall_alignment < 0.7 {
            Some(StructuredContent::json(serde_json::json!({
                "action": "reduce_autonomy",
                "reason": "alignment_below_threshold",
                "current_alignment": self.state.overall_alignment,
            })))
        } else if self.state.overall_alignment > 0.95 {
            Some(StructuredContent::json(serde_json::json!({
                "action": "increase_autonomy",
                "reason": "high_alignment_confidence",
                "current_alignment": self.state.overall_alignment,
            })))
        } else {
            None
        }
    }
}

impl Default for ValueReflectionLoop {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alignment_score() {
        let score = AlignmentScore::new(AlignmentMetric::Safety, 0.9);
        assert_eq!(score.score, 0.9);
        assert_eq!(score.delta, AlignmentDelta::Unchanged);
    }

    #[test]
    fn test_value_reflection_loop() {
        let loop_state = ValueReflectionLoop::new();
        assert!(!loop_state.needs_evaluation());
    }

    #[test]
    fn test_alignment_state() {
        let mut state = AlignmentState::new();
        state
            .scores
            .push(AlignmentScore::new(AlignmentMetric::Safety, 0.8));
        state
            .scores
            .push(AlignmentScore::new(AlignmentMetric::Helpfulness, 0.9));
        state.compute_overall();

        assert!((state.overall_alignment - 0.85).abs() < 0.001);
    }
}
