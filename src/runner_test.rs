//! Tests for `runner`.

use std::fs;

use crate::agent_run::{parse_agent_json_response, read_outcome_file};

fn context_updates_from_file(
  stage_dir: &std::path::Path,
) -> Option<std::collections::HashMap<String, String>> {
  read_outcome_file(Some(stage_dir)).map(|(_, updates)| updates)
}

#[test]
fn read_outcome_file_returns_context_updates() {
  let dir = tempfile::tempdir().unwrap();
  let stage_dir = dir.path();
  let outcome_path = stage_dir.join("outcome.json");
  fs::write(
    &outcome_path,
    r#"{"context_updates":{"has_tasks":"true","ready_task_id":"streamweave-attractor-d32"}}"#,
  )
  .unwrap();

  let updates = context_updates_from_file(stage_dir);
  assert!(updates.is_some());
  let updates = updates.unwrap();
  assert_eq!(updates.get("has_tasks").map(String::as_str), Some("true"));
  assert_eq!(
    updates.get("ready_task_id").map(String::as_str),
    Some("streamweave-attractor-d32")
  );
}

#[test]
fn read_outcome_file_returns_none_when_file_missing() {
  let dir = tempfile::tempdir().unwrap();
  let stage_dir = dir.path();
  assert!(!stage_dir.join("outcome.json").exists());

  let updates = context_updates_from_file(stage_dir);
  assert!(updates.is_none());
}

#[test]
fn read_outcome_file_returns_none_when_invalid_json() {
  let dir = tempfile::tempdir().unwrap();
  let outcome_path = dir.path().join("outcome.json");
  std::fs::write(&outcome_path, "not json").unwrap();
  let updates = context_updates_from_file(dir.path());
  assert!(updates.is_none());
}

#[test]
fn read_outcome_file_returns_empty_map_when_no_context_updates_key() {
  let dir = tempfile::tempdir().unwrap();
  let outcome_path = dir.path().join("outcome.json");
  std::fs::write(&outcome_path, r#"{"other":{}}"#).unwrap();
  let updates = context_updates_from_file(dir.path());
  assert!(updates.is_some());
  assert!(updates.unwrap().is_empty());
}

#[test]
fn parse_agent_json_response_success() {
  let out = parse_agent_json_response(r#"{"outcome":"success","context_updates":{"k":"v"}}"#).unwrap();
  assert!(matches!(out.status, crate::types::OutcomeStatus::Success));
  assert_eq!(out.context_updates.get("k").map(String::as_str), Some("v"));
}

#[test]
fn parse_agent_json_response_fail() {
  let out = parse_agent_json_response(r#"{"outcome":"fail","context_updates":{}}"#).unwrap();
  assert!(matches!(out.status, crate::types::OutcomeStatus::Error));
}

#[test]
fn parse_agent_json_response_invalid_json() {
  assert!(parse_agent_json_response("not json").is_err());
}

#[test]
fn parse_agent_json_response_empty() {
  assert!(parse_agent_json_response("").is_err());
  assert!(parse_agent_json_response("   ").is_err());
}

