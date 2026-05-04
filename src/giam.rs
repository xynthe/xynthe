//! GIAM Integration - Routing and level management
//!
//! Provides GIAM-aligned routing for the Xynthe orchestration framework.

use crate::types::StructuredContent;
use crate::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// GIAM level enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GiamLevel {
    /// Entry threshold - general cognition
    Agi,
    /// Level 1 - Reliable task execution
    Si,
    /// Level 2 - Persistent goal autonomy
    Ui,
    /// Level 3 - Recursive self-evolution
    Hi,
    /// Level 4 - Multi-agent orchestration
    Spi,
    /// Level 5 - Global optimization
    Uli,
    /// Level 6 - Substrate independence
    Ti,
}

impl GiamLevel {
    /// Get the tier number
    pub fn tier(&self) -> u8 {
        match self {
            GiamLevel::Agi => 0,
            GiamLevel::Si => 1,
            GiamLevel::Ui => 2,
            GiamLevel::Hi => 3,
            GiamLevel::Spi => 4,
            GiamLevel::Uli => 5,
            GiamLevel::Ti => 6,
        }
    }

    /// Get the level name
    pub fn name(&self) -> &'static str {
        match self {
            GiamLevel::Agi => "AGI",
            GiamLevel::Si => "SI",
            GiamLevel::Ui => "UI",
            GiamLevel::Hi => "HI",
            GiamLevel::Spi => "SPI",
            GiamLevel::Uli => "ULI",
            GiamLevel::Ti => "TI",
        }
    }

    /// Get the next level
    pub fn successor(&self) -> Option<GiamLevel> {
        match self {
            GiamLevel::Agi => Some(GiamLevel::Si),
            GiamLevel::Si => Some(GiamLevel::Ui),
            GiamLevel::Ui => Some(GiamLevel::Hi),
            GiamLevel::Hi => Some(GiamLevel::Spi),
            GiamLevel::Spi => Some(GiamLevel::Uli),
            GiamLevel::Uli => Some(GiamLevel::Ti),
            GiamLevel::Ti => None,
        }
    }
}

impl std::fmt::Display for GiamLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Autonomy boundary levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutonomyBoundary {
    /// No autonomy - all actions require approval
    Unbounded,
    /// Review required before execution
    PreExecutionReview,
    /// Actions within bounds allowed, approval required for others
    BoundedWithApproval,
    /// Read-only mode
    ReadOnly,
}

impl AutonomyBoundary {
    /// Get the default boundary for a GIAM level
    pub fn for_level(level: GiamLevel) -> Self {
        match level {
            GiamLevel::Agi => Self::ReadOnly,
            GiamLevel::Si => Self::BoundedWithApproval,
            GiamLevel::Ui => Self::PreExecutionReview,
            _ => Self::Unbounded,
        }
    }

    /// Check if actions can be taken without approval
    pub fn can_act(&self) -> bool {
        matches!(self, Self::Unbounded)
    }
}

impl Default for AutonomyBoundary {
    fn default() -> Self {
        Self::BoundedWithApproval
    }
}

/// Routing decision from the GIAM router
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingDecision {
    /// The target GIAM level
    pub level: GiamLevel,
    /// Confidence in the routing decision
    pub confidence: f64,
    /// Rationale for the decision
    pub rationale: String,
}

impl RoutingDecision {
    /// Create a new routing decision
    pub fn new(level: GiamLevel, confidence: f64, rationale: impl Into<String>) -> Self {
        Self {
            level,
            confidence: confidence.clamp(0.0, 1.0),
            rationale: rationale.into(),
        }
    }
}

/// Intent to be routed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intent {
    /// Unique identifier
    pub id: uuid::Uuid,
    /// The intent description
    pub description: String,
    /// Priority level
    pub priority: u32,
    /// Required capabilities
    pub required_capabilities: Vec<String>,
}

impl Intent {
    /// Create a new intent
    pub fn new(description: String, priority: u32) -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            description,
            priority,
            required_capabilities: Vec::new(),
        }
    }

    /// Add a required capability
    pub fn with_capability(mut self, capability: impl Into<String>) -> Self {
        self.required_capabilities.push(capability.into());
        self
    }
}

/// Trait for level-specific execution kernels
#[async_trait]
pub trait GiamKernel: Send + Sync {
    /// Get the GIAM level for this kernel
    fn level(&self) -> GiamLevel;

    /// Execute an intent
    async fn execute(&self, intent: &Intent) -> Result<StructuredContent>;
}

/// GIAM router for routing intents to appropriate levels
pub struct GiamRouter {
    kernels: std::collections::HashMap<GiamLevel, Box<dyn GiamKernel>>,
    default_level: GiamLevel,
}

impl GiamRouter {
    /// Create a new GIAM router
    pub fn new() -> Self {
        Self {
            kernels: std::collections::HashMap::new(),
            default_level: GiamLevel::Agi,
        }
    }

    /// Register a kernel for a level
    pub fn register_level(mut self, level: GiamLevel, kernel: Box<dyn GiamKernel>) -> Self {
        self.kernels.insert(level, kernel);
        self
    }

    /// Set the default level
    pub fn with_default_level(mut self, level: GiamLevel) -> Self {
        self.default_level = level;
        self
    }

    /// Route an intent to the appropriate level
    pub fn route(&self, intent: &Intent) -> RoutingDecision {
        // Simple heuristic routing based on intent complexity
        let complexity = intent.description.len() + intent.required_capabilities.len() * 10;
        
        let target_level = if complexity > 100 {
            GiamLevel::Ui
        } else if complexity > 50 {
            GiamLevel::Si
        } else {
            GiamLevel::Agi
        };

        let confidence = if self.kernels.contains_key(&target_level) {
            0.8
        } else {
            0.3
        };

        RoutingDecision::new(
            target_level,
            confidence,
            format!("Routed based on intent complexity: {}", complexity),
        )
    }

    /// Dispatch an intent to the appropriate kernel
    pub async fn dispatch(&self, intent: &Intent) -> Result<StructuredContent> {
        let decision = self.route(intent);
        
        if let Some(kernel) = self.kernels.get(&decision.level) {
            kernel.execute(intent).await
        } else {
            Ok(StructuredContent::text(format!(
                "No kernel registered for level {}",
                decision.level
            )))
        }
    }
}

impl Default for GiamRouter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_giam_level_tier() {
        assert_eq!(GiamLevel::Agi.tier(), 0);
        assert_eq!(GiamLevel::Si.tier(), 1);
        assert_eq!(GiamLevel::Ti.tier(), 6);
    }

    #[test]
    fn test_autonomy_boundary() {
        assert_eq!(AutonomyBoundary::for_level(GiamLevel::Agi), AutonomyBoundary::ReadOnly);
        assert_eq!(AutonomyBoundary::for_level(GiamLevel::Si), AutonomyBoundary::BoundedWithApproval);
        assert!(AutonomyBoundary::for_level(GiamLevel::Hi).can_act());
    }

    #[test]
    fn test_routing_decision() {
        let decision = RoutingDecision::new(GiamLevel::Si, 0.9, "Test rationale");
        assert_eq!(decision.level, GiamLevel::Si);
        assert!((decision.confidence - 0.9).abs() < 0.001);
    }

    #[test]
    fn test_intent_creation() {
        let intent = Intent::new("Test intent".to_string(), 5)
            .with_capability("search");
        
        assert_eq!(intent.description, "Test intent");
        assert_eq!(intent.priority, 5);
        assert_eq!(intent.required_capabilities.len(), 1);
    }
}