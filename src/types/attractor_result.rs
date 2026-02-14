//! Result type returned when running an Attractor pipeline (compiled StreamWeave graph).

use std::collections::HashMap;

use super::{NodeOutcome, RunSummary};

/// Final result of running an Attractor pipeline.
#[derive(Clone)]
pub struct AttractorResult {
  /// Outcome of the last executed node.
  pub last_outcome: NodeOutcome,
  /// Ids of all completed nodes in order.
  pub completed_nodes: Vec<String>,
  /// Final run context after the pipeline completes.
  pub context: HashMap<String, String>,
  /// True when --resume was used and the execution log indicated already at exit (no work done).
  pub already_completed: bool,
  /// Per-run summary (nodes run, success/fail counts, duration). None when already_completed or when not running.
  pub run_summary: Option<RunSummary>,
}
