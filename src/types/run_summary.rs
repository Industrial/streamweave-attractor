//! Per-run summary: node run count, success/fail counts, start/end timestamps.

/// Summary of a single pipeline run for display after completion.
#[derive(Debug, Clone)]
pub struct RunSummary {
  /// Number of nodes that ran (completed).
  pub nodes_run: usize,
  /// Number of node runs that completed with success or partial_success.
  pub success_count: usize,
  /// Number of node runs that completed with error (or that led to error path).
  pub failed_count: usize,
  /// ISO 8601 timestamp when the run started.
  pub started_at: String,
  /// ISO 8601 timestamp when the run finished.
  pub finished_at: String,
}

impl RunSummary {
  /// Duration in seconds (from started_at to finished_at). Returns None if parsing fails.
  pub fn duration_secs(&self) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(&self.started_at)
      .ok()
      .and_then(|t0| {
        chrono::DateTime::parse_from_rfc3339(&self.finished_at)
          .ok()
          .map(|t1| t1.signed_duration_since(t0).num_seconds())
      })
  }
}
