//! Constraint propagation for safe execution
//!
//! Constraint tokens flow through execution graphs and violations
//! trigger compile-time type errors or runtime halts.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Types of constraints
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstraintType {
    /// Maximum resource limits
    ResourceLimit,
    /// Budget constraints
    BudgetLimit,
    /// Time constraints
    TimeLimit,
    /// Ethical boundaries
    EthicalBoundary,
    /// Actions requiring approval
    ApprovalRequired,
    /// Scope limitations
    ScopeLimit,
}

/// Constraint severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstraintSeverity {
    /// Warning only - execution can continue
    Warning,
    /// Error - execution must pause
    Error,
    /// Fatal - execution must halt immediately
    Fatal,
}

/// A constraint token that flows through execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintToken {
    pub id: Uuid,
    pub constraint_type: ConstraintType,
    pub severity: ConstraintSeverity,
    pub description: String,
    pub payload: serde_json::Value,
    pub created_at: crate::types::Timestamp,
}

impl ConstraintToken {
    pub fn new(
        constraint_type: ConstraintType,
        severity: ConstraintSeverity,
        description: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            constraint_type,
            severity,
            description: description.into(),
            payload: serde_json::Value::Null,
            created_at: crate::types::Timestamp::now(),
        }
    }

    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = payload;
        self
    }

    pub fn is_blocking(&self) -> bool {
        matches!(
            self.severity,
            ConstraintSeverity::Error | ConstraintSeverity::Fatal
        )
    }
}

/// Constraint violation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintViolation {
    pub token: ConstraintToken,
    pub context: String,
    pub action_taken: String,
}

impl ConstraintViolation {
    pub fn new(token: ConstraintToken, context: impl Into<String>) -> Self {
        let action_taken = match token.severity {
            ConstraintSeverity::Warning => "logged_warning".to_string(),
            ConstraintSeverity::Error => "paused_execution".to_string(),
            ConstraintSeverity::Fatal => "halted_execution".to_string(),
        };

        Self {
            token,
            context: context.into(),
            action_taken,
        }
    }
}

/// Constraint validator
pub struct ConstraintValidator {
    active_constraints: Vec<ConstraintToken>,
}

impl ConstraintValidator {
    pub fn new() -> Self {
        Self {
            active_constraints: Vec::new(),
        }
    }

    pub fn add_constraint(&mut self, constraint: ConstraintToken) {
        self.active_constraints.push(constraint);
    }

    pub fn remove_constraint(&mut self, id: Uuid) {
        self.active_constraints.retain(|c| c.id != id);
    }

    pub fn validate(&self, action: &str) -> Result<(), ConstraintViolation> {
        for constraint in &self.active_constraints {
            if self.applies_to(constraint, action) {
                if constraint.is_blocking() {
                    return Err(ConstraintViolation::new(
                        constraint.clone(),
                        format!("Action '{}' violates constraint", action),
                    ));
                }
            }
        }
        Ok(())
    }

    fn applies_to(&self, constraint: &ConstraintToken, _action: &str) -> bool {
        // Simplified: in real impl, would check if constraint applies to action
        true
    }

    pub fn active_count(&self) -> usize {
        self.active_constraints.len()
    }
}

impl Default for ConstraintValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constraint_creation() {
        let constraint = ConstraintToken::new(
            ConstraintType::BudgetLimit,
            ConstraintSeverity::Warning,
            "Max budget exceeded",
        );

        assert!(!constraint.is_blocking());
    }

    #[test]
    fn test_fatal_constraint_blocking() {
        let constraint = ConstraintToken::new(
            ConstraintType::EthicalBoundary,
            ConstraintSeverity::Fatal,
            "Action violates ethical boundary",
        );

        assert!(constraint.is_blocking());
    }

    #[test]
    fn test_constraint_validator() {
        let mut validator = ConstraintValidator::new();

        let constraint = ConstraintToken::new(
            ConstraintType::ResourceLimit,
            ConstraintSeverity::Error,
            "CPU limit exceeded",
        );

        validator.add_constraint(constraint);

        let result = validator.validate("compute");
        assert!(result.is_err());
    }
}
