//! Context Fabrics - Temporally aware memory substrates
//!
//! Context fabrics provide multi-layered temporal memory with four access patterns:
//! - recall(query, t₁, t₂): Retrieve events within temporal window
//! - project(query, t_future): Hypothesize future state based on trends
//! - diff(state₁, state₂): Compute semantic delta between contexts
//! - consolidate(events): Distill episodic memories into semantic knowledge

use crate::error::Result;
use crate::thought_stream::ThoughtEvent;
use crate::types::{StructuredContent, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Access pattern for context operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessPattern {
    /// Retrieve events within temporal window
    #[default]
    Recall,

    /// Hypothesize future state
    Project,

    /// Compute semantic delta
    Diff,

    /// Distill episodic memories
    Consolidate,
}

/// Layer of context fabric
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextLayer {
    /// Current interaction tokens (sub-second latency)
    Immediate,

    /// Active task context (minutes-hours)
    Working,

    /// Past interactions with semantic indexing (days-months)
    Episodic,

    /// Abstracted knowledge from experience (persistent)
    Semantic,
}

impl ContextLayer {
    /// Get the retention duration for this layer
    pub fn retention(&self) -> chrono::Duration {
        match self {
            Self::Immediate => chrono::Duration::seconds(30),
            Self::Working => chrono::Duration::hours(24),
            Self::Episodic => chrono::Duration::days(365),
            Self::Semantic => chrono::Duration::max_value(),
        }
    }
}

/// Time window for queries
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeWindow {
    /// Start time (inclusive)
    pub start: Timestamp,

    /// End time (inclusive)
    pub end: Timestamp,

    /// Whether the window is anchored to current time
    anchored: bool,
}

impl TimeWindow {
    /// Create a time window from start to end
    pub fn new(start: Timestamp, end: Timestamp) -> Self {
        Self {
            start,
            end,
            anchored: false,
        }
    }

    /// Create a time window anchored to now
    pub fn from_now(duration: chrono::Duration) -> Self {
        let now = Timestamp::now();
        let start = Timestamp::from_datetime(now.as_datetime() - duration);
        Self {
            start,
            end: now,
            anchored: true,
        }
    }

    /// Check if a timestamp falls within this window
    pub fn contains(&self, timestamp: Timestamp) -> bool {
        timestamp >= self.start && timestamp <= self.end
    }
}

/// Query specification for context fabric
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextQuery {
    /// Semantic query string
    pub query: String,

    /// Temporal window
    pub window: TimeWindow,

    /// Target layer
    pub layer: ContextLayer,

    /// Access pattern for this query
    pub pattern: AccessPattern,

    /// Maximum results to return
    pub limit: Option<usize>,

    /// Confidence threshold
    pub min_confidence: f64,
}

impl ContextQuery {
    /// Create a new query
    pub fn new(query: impl Into<String>, window: TimeWindow, layer: ContextLayer, pattern: AccessPattern) -> Self {
        Self {
            query: query.into(),
            window,
            layer,
            pattern,
            limit: None,
            min_confidence: 0.0,
        }
    }

    /// Set the result limit
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set the minimum confidence
    pub fn with_min_confidence(mut self, confidence: f64) -> Self {
        self.min_confidence = confidence.clamp(0.0, 1.0);
        self
    }

    /// Create a recall query
    pub fn recall(query: impl Into<String>, window: TimeWindow) -> Self {
        Self::new(query, window, ContextLayer::Episodic, AccessPattern::Recall)
    }

    /// Create a projection query
    pub fn project(query: impl Into<String>, window: TimeWindow) -> Self {
        Self::new(query, window, ContextLayer::Semantic, AccessPattern::Project)
    }
}

/// Event stored in context fabric
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextEvent {
    /// Event data
    pub content: StructuredContent,

    /// Timestamp
    pub timestamp: Timestamp,

    /// Causal chain index
    pub causal_chain: Vec<usize>,

    /// Confidence score
    pub confidence: f64,

    /// Source layer
    pub layer: ContextLayer,
}

/// Result of context query
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextResult {
    /// Retrieved events
    pub events: Vec<ContextEvent>,

    /// Query metadata
    pub metadata: QueryMetadata,
}

impl ContextResult {
    /// Create a new result
    pub fn new(events: Vec<ContextEvent>, metadata: QueryMetadata) -> Self {
        Self { events, metadata }
    }

    /// Get the number of events
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Check if result is empty
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Get events with confidence above threshold
    pub fn high_confidence(&self, threshold: f64) -> Vec<&ContextEvent> {
        self.events.iter().filter(|e| e.confidence > threshold).collect()
    }

    /// Get the most recent event
    pub fn most_recent(&self) -> Option<&ContextEvent> {
        self.events.iter().max_by_key(|e| e.timestamp)
    }

    /// Get the oldest event
    pub fn oldest(&self) -> Option<&ContextEvent> {
        self.events.iter().min_by_key(|e| e.timestamp)
    }
}

/// Metadata about a query
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct QueryMetadata {
    /// Number of events retrieved
    pub count: usize,

    /// Query execution time in ms
    pub execution_time_ms: u64,

    /// Whether query hit cache
    pub cached: bool,

    /// Query pattern used
    pub pattern: AccessPattern,
}

/// Context fabric providing temporal memory
#[derive(Clone)]
pub struct ContextFabric {
    /// Event storage by layer
    layers: Arc<RwLock<HashMap<ContextLayer, Vec<ContextEvent>>>>,

    /// Consolidated knowledge
    knowledge: Arc<RwLock<HashMap<String, StructuredContent>>>,

    /// Query cache
    cache: Arc<RwLock<HashMap<String, ContextResult>>>,
}

impl ContextFabric {
    /// Create a new context fabric
    pub fn new() -> Self {
        let mut layers = HashMap::new();
        layers.insert(ContextLayer::Immediate, Vec::new());
        layers.insert(ContextLayer::Working, Vec::new());
        layers.insert(ContextLayer::Episodic, Vec::new());
        layers.insert(ContextLayer::Semantic, Vec::new());

        Self {
            layers: Arc::new(RwLock::new(layers)),
            knowledge: Arc::new(RwLock::new(HashMap::new())),
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Store an event in the fabric
    pub async fn store(&self, mut event: ContextEvent, layer: ContextLayer) -> Result<()> {
        event.layer = layer;

        let mut layers = self.layers.write().await;
        if let Some(layer_events) = layers.get_mut(&layer) {
            layer_events.push(event);

            // Sort by timestamp for efficient querying
            layer_events.sort_by_key(|e| e.timestamp);

            // Apply retention policy
            self.apply_retention(layer_events, layer).await;
        }

        // Clear relevant cache entries
        self.clear_cache().await;

        Ok(())
    }

    /// Apply retention policy to a layer
    async fn apply_retention(&self, events: &mut Vec<ContextEvent>, layer: ContextLayer) {
        let now = Timestamp::now();
        let cutoff = now.as_datetime() - layer.retention();

        events.retain(|e| e.timestamp.as_datetime() >= cutoff);
    }

    /// Clear the query cache
    async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }

    /// Query the context fabric
    pub async fn query(&self, query: ContextQuery) -> Result<ContextResult> {
        let start_time = std::time::Instant::now();

        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(cached) = cache.get(&query.query) {
                return Ok(ContextResult {
                    events: cached.events.clone(),
                    metadata: QueryMetadata {
                        count: cached.events.len(),
                        execution_time_ms: 0,
                        cached: true,
                        pattern: query.pattern,
                    },
                });
            }
        }

        // Execute query
        let mut events = Vec::new();
        let layers = self.layers.read().await;

        if let Some(layer_events) = layers.get(&query.layer) {
            events = layer_events
                .iter()
                .filter(|e| query.window.contains(e.timestamp) && e.confidence >= query.min_confidence)
                .cloned()
                .collect::<Vec<_>>();
        }

        // Apply limit
        if let Some(limit) = query.limit {
            events.truncate(limit);
        }
    let event_count = events.len();
    let execution_time_ms = start_time.elapsed().as_millis() as u64;
    let result = ContextResult::new(
        events,
        QueryMetadata {
            count: event_count,
            execution_time_ms,
            cached: false,
            pattern: query.pattern,
    },
        );
        {
            let mut cache = self.cache.write().await;
            cache.insert(query.query.clone(), result.clone());
        }

        Ok(result)
    }

    /// Recall events within a temporal window
    pub async fn recall(&self, query: impl Into<String>, window: TimeWindow) -> Result<ContextResult> {
        let query = ContextQuery::recall(query, window);
        self.query(query).await
    }

    /// Project future state based on trends
    pub async fn project(&self, query: impl Into<String>, window: TimeWindow) -> Result<ContextResult> {
        let query = ContextQuery::project(query, window);
        self.query(query).await
    }

    /// Compute diff between two states
    pub async fn diff(&self, state1: &str, state2: &str) -> Result<StructuredContent> {
        // In a real implementation, this would compute semantic differences
        // For now, return a placeholder
        Ok(StructuredContent::json(serde_json::json!({
            "operation": "diff",
            "state1": state1,
            "state2": state2,
            "delta": "Not implemented in skeleton"
        })))
    }

    /// Consolidate episodic memories into semantic knowledge
    pub async fn consolidate(&self, events: &[ThoughtEvent]) -> Result<StructuredContent> {
        // In a real implementation, this would distill patterns
        // For now, return a summary
        let summary = serde_json::json!({
            "consolidated_events": events.len(),
            "patterns_detected": events.len() / 5, // Placeholder
            "knowledge_updated": true,
        });

        // Store consolidated knowledge
        let mut knowledge = self.knowledge.write().await;
        knowledge.insert(
            format!("consolidation_{}", Timestamp::now().as_datetime().timestamp()),
            StructuredContent::json(summary.clone()),
        );

        Ok(StructuredContent::json(summary))
    }

    /// Get stored knowledge
    pub async fn knowledge(&self) -> HashMap<String, StructuredContent> {
        let knowledge = self.knowledge.read().await;
        knowledge.clone()
    }

    /// Clear all layers
    pub async fn clear(&self) {
        let mut layers = self.layers.write().await;
        for layer_events in layers.values_mut() {
            layer_events.clear();
        }

        self.clear_cache().await;
    }
}

impl Default for ContextFabric {
    fn default() -> Self {
        Self::new()
    }
}

/// Specification for trend analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendSpec {
    pub metric: String,
    pub window_start: Timestamp,
    pub window_end: Timestamp,
    pub projection_horizon: Timestamp,
}

impl TrendSpec {
    pub fn new(metric: impl Into<String>, window: TimeWindow, horizon: Timestamp) -> Self {
        Self {
            metric: metric.into(),
            window_start: window.start,
            window_end: window.end,
            projection_horizon: horizon,
        }
    }
}

/// Result of projection operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectionResult {
    pub projected_value: f64,
    pub confidence: f64,
    pub methodology: String,
    pub data_points: usize,
}

impl ProjectionResult {
    pub fn new(projected_value: f64, confidence: f64) -> Self {
        Self {
            projected_value,
            confidence: confidence.clamp(0.0, 1.0),
            methodology: "linear_extrapolation".to_string(),
            data_points: 0,
        }
    }

    pub fn with_data_points(mut self, count: usize) -> Self {
        self.data_points = count;
        self
    }
}

/// Semantic delta between two context states
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticDelta {
    pub added_concepts: Vec<String>,
    pub removed_concepts: Vec<String>,
    pub modified_concepts: Vec<String>,
    pub similarity_score: f64,
}

impl SemanticDelta {
    pub fn new() -> Self {
        Self {
            added_concepts: Vec::new(),
            removed_concepts: Vec::new(),
            modified_concepts: Vec::new(),
            similarity_score: 1.0,
        }
    }

    pub fn compute(from_events: &[ContextEvent], to_events: &[ContextEvent]) -> Self {
        // Simplified: in real impl would do semantic analysis
        let from_content: std::collections::HashSet<_> = from_events.iter()
            .filter_map(|e| e.content.as_text().map(|s| s.to_string()))
            .collect();
        let to_content: std::collections::HashSet<_> = to_events.iter()
            .filter_map(|e| e.content.as_text().map(|s| s.to_string()))
            .collect();

        let added: Vec<_> = to_content.difference(&from_content).cloned().collect();
        let removed: Vec<_> = from_content.difference(&to_content).cloned().collect();

        let overlap = from_content.intersection(&to_content).count();
        let score = if from_content.is_empty() && to_content.is_empty() {
            1.0
        } else {
            overlap as f64 / (from_content.len().max(to_content.len())).max(1) as f64
        };

        Self {
            added_concepts: added,
            removed_concepts: removed,
            modified_concepts: Vec::new(),
            similarity_score: score,
        }
    }
}

impl Default for SemanticDelta {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thought_stream::ThoughtEventType;
    use crate::types::ProvenanceChain;

    #[tokio::test]
    async fn test_context_fabric_storage() {
        let fabric = ContextFabric::new();

        let event = ContextEvent {
            content: StructuredContent::text("test"),
            timestamp: Timestamp::now(),
            causal_chain: vec![],
            confidence: 1.0,
            layer: ContextLayer::Working,
        };

        fabric.store(event, ContextLayer::Working).await.unwrap();

        let query = ContextQuery::new("test", TimeWindow::from_now(chrono::Duration::minutes(5)), ContextLayer::Working, AccessPattern::Recall);
        let result = fabric.query(query).await.unwrap();

        assert_eq!(result.len(), 1);
    }

    #[tokio::test]
    async fn test_recall_query() {
        let fabric = ContextFabric::new();
        let window = TimeWindow::from_now(chrono::Duration::hours(1));

        let result = fabric.recall("test", window).await.unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_time_window() {
        let now = Timestamp::now();
        let past = Timestamp::from_datetime(now.as_datetime() - chrono::Duration::hours(1));
        let window = TimeWindow::new(past, now);

        assert!(window.contains(now));
        assert!(!window.contains(Timestamp::from_datetime(now.as_datetime() + chrono::Duration::hours(1))));
    }

    #[test]
    fn test_context_layers() {
        assert!(ContextLayer::Immediate.retention() < ContextLayer::Episodic.retention());
        assert!(ContextLayer::Semantic.retention() > ContextLayer::Working.retention());
    }
}