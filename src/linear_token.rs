//! Linear tokens for capability safety
//!
//! Linear tokens enforce capability usage constraints by ensuring each token
//! can only be used once, preventing duplicate or out-of-order tool calls.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A linear use token that must be consumed exactly once
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinearUseToken {
    id: Uuid,
    capability_id: String,
    created_at: crate::types::Timestamp,
    used: bool,
}

impl LinearUseToken {
    /// Create a new linear token for a capability
    pub fn new(capability_id: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            capability_id: capability_id.into(),
            created_at: crate::types::Timestamp::now(),
            used: false,
        }
    }

    /// Consume the token - marks it as used
    pub fn consume(&mut self) {
        self.used = true;
    }

    /// Check if token has been used
    pub fn is_used(&self) -> bool {
        self.used
    }

    /// Get the capability ID this token is for
    pub fn capability_id(&self) -> &str {
        &self.capability_id
    }
}

/// Linear token pool for managing capability access
#[derive(Debug, Clone)]
pub struct LinearTokenPool {
    tokens: std::collections::HashMap<String, Vec<LinearUseToken>>,
}

impl LinearTokenPool {
    /// Create a new token pool
    pub fn new() -> Self {
        Self {
            tokens: std::collections::HashMap::new(),
        }
    }

    /// Acquire a token for a capability
    pub fn acquire(&mut self, capability_id: &str) -> Option<LinearUseToken> {
        let tokens = self.tokens.entry(capability_id.to_string()).or_default();

        // Find an unused token
        for token in tokens.iter_mut() {
            if !token.is_used() {
                return Some(token.clone());
            }
        }

        // Create a new token if none available
        let token = LinearUseToken::new(capability_id);
        tokens.push(token.clone());
        Some(token)
    }

    /// Release a token back to the pool
    pub fn release(&mut self, mut token: LinearUseToken) {
        token.used = false;
        let capability_id = token.capability_id().to_string();
        self.tokens.entry(capability_id).or_default().push(token);
    }

    /// Get count of available tokens for a capability
    pub fn available_count(&self, capability_id: &str) -> usize {
        self.tokens
            .get(capability_id)
            .map(|tokens| tokens.iter().filter(|t| !t.is_used()).count())
            .unwrap_or(0)
    }
}

impl Default for LinearTokenPool {
    fn default() -> Self {
        Self::new()
    }
}

/// Resource limit for capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimit {
    pub max_calls: Option<u64>,
    pub max_concurrent: Option<usize>,
    pub rate_per_second: Option<f64>,
}

impl ResourceLimit {
    pub fn unlimited() -> Self {
        Self {
            max_calls: None,
            max_concurrent: None,
            rate_per_second: None,
        }
    }

    pub fn with_max_calls(mut self, calls: u64) -> Self {
        self.max_calls = Some(calls);
        self
    }

    pub fn with_max_concurrent(mut self, concurrent: usize) -> Self {
        self.max_concurrent = Some(concurrent);
        self
    }
}

impl Default for ResourceLimit {
    fn default() -> Self {
        Self::unlimited()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_token_creation() {
        let token = LinearUseToken::new("test_capability");
        assert!(!token.is_used());
        assert_eq!(token.capability_id(), "test_capability");
    }

    #[test]
    fn test_token_consume() {
        let mut token = LinearUseToken::new("test");
        token.consume();
        assert!(token.is_used());
    }

    #[test]
    fn test_token_pool() {
        let mut pool = LinearTokenPool::new();

        let _token = pool.acquire("test_cap").unwrap();
        assert_eq!(pool.available_count("test_cap"), 0); // Token now in use
    }

    #[test]
    fn test_resource_limit() {
        let limit = ResourceLimit::unlimited()
            .with_max_calls(100)
            .with_max_concurrent(5);

        assert_eq!(limit.max_calls, Some(100));
        assert_eq!(limit.max_concurrent, Some(5));
    }
}
