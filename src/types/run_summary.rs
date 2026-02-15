//! Per-run summary: node run count, success/fail counts, start/end timestamps.

use serde::Serialize;

use super::OutcomeStatus;
use super::execution_log::ExecutionLog;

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

/// JSON-serializable run summary for CLI --json output.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct RunSummaryOutput {
  pub outcome: String,
  pub nodes_run: usize,
  pub success_count: usize,
  pub failed_count: usize,
  pub started_at: String,
  pub finished_at: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub duration_secs: Option<i64>,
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

impl From<RunSummary> for RunSummaryOutput {
  fn from(s: RunSummary) -> Self {
    let duration_secs = chrono::DateTime::parse_from_rfc3339(&s.started_at)
      .ok()
      .and_then(|t0| {
        chrono::DateTime::parse_from_rfc3339(&s.finished_at)
          .ok()
          .map(|t1| t1.signed_duration_since(t0).num_seconds())
      });
    let outcome = if s.failed_count == 0 {
      "success"
    } else {
      "fail"
    };
    Self {
      outcome: outcome.to_string(),
      nodes_run: s.nodes_run,
      success_count: s.success_count,
      failed_count: s.failed_count,
      started_at: s.started_at,
      finished_at: s.finished_at,
      duration_secs,
    }
  }
}

impl From<&RunSummary> for RunSummaryOutput {
  fn from(s: &RunSummary) -> Self {
    let outcome = if s.failed_count == 0 {
      "success"
    } else {
      "fail"
    };
    Self {
      outcome: outcome.to_string(),
      nodes_run: s.nodes_run,
      success_count: s.success_count,
      failed_count: s.failed_count,
      started_at: s.started_at.clone(),
      finished_at: s.finished_at.clone(),
      duration_secs: s.duration_secs(),
    }
  }
}

/// Build JSON output from an execution log (e.g. for --summary --json).
pub fn run_summary_output_from_log(log: &ExecutionLog) -> RunSummaryOutput {
  let outcome = match log.final_status.as_str() {
    "success" => "success",
    _ => "fail",
  };
  let (success_count, failed_count) =
    log
      .steps
      .iter()
      .fold((0_usize, 0_usize), |(ok, err), step| {
        if matches!(
          step.outcome.status,
          OutcomeStatus::Success | OutcomeStatus::PartialSuccess | OutcomeStatus::Retry
        ) {
          (ok + 1, err)
        } else if step.outcome.status == OutcomeStatus::Error {
          (ok, err + 1)
        } else {
          (ok, err)
        }
      });
  let nodes_run = log.steps.len();
  let finished_at = log.finished_at.as_deref().unwrap_or("").to_string();
  let duration_secs = log
    .started_at
    .chars()
    .next()
    .and_then(|_| chrono::DateTime::parse_from_rfc3339(&log.started_at).ok())
    .and_then(|t0| {
      log.finished_at.as_deref().and_then(|f| {
        chrono::DateTime::parse_from_rfc3339(f)
          .ok()
          .map(|t1| t1.signed_duration_since(t0).num_seconds())
      })
    });
  RunSummaryOutput {
    outcome: outcome.to_string(),
    nodes_run,
    success_count,
    failed_count,
    started_at: log.started_at.clone(),
    finished_at,
    duration_secs,
  }
}
