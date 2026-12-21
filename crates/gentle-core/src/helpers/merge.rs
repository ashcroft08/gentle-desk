//! Keeping tasks that gentle-agents stops reporting.
//!
//! gentle-agents holds a task in its in-memory store only while it runs; once
//! it finishes the record moves to disk and the next frame omits it, although
//! `summary.finished` still counts it. Without this merge the finished count
//! would go up while the task vanished from the list.

use super::types::{HelperStatus, HelperTask};

/// Merges a new frame's tasks with the previous ones.
///
/// - A task in `next` replaces its previous record outright: the frame is
///   authoritative for whatever it still reports.
/// - A previous task missing from `next` is retained. If it was still
///   running, waiting or queued it is promoted to done, with `ended_at_ms`
///   filled from `now_ms` unless it already had one; a terminal status is
///   never re-derived.
///
/// The result is ordered by creation time, newest first, with the task id as
/// a deterministic tie-breaker (ui-polish S1). Order depends only on stable
/// creation data so status changes and counter updates never move a row.
pub fn merge_tasks(
    previous: &[HelperTask],
    next: Vec<HelperTask>,
    now_ms: Option<u64>,
) -> Vec<HelperTask> {
    let mut merged = next;
    let retained: Vec<HelperTask> = previous
        .iter()
        .filter(|old| !merged.iter().any(|task| task.id == old.id))
        .map(|old| retain(old, now_ms))
        .collect();
    merged.extend(retained);
    order(merged)
}

fn retain(task: &HelperTask, now_ms: Option<u64>) -> HelperTask {
    match task.status {
        HelperStatus::Running | HelperStatus::Waiting | HelperStatus::Queued => HelperTask {
            status: HelperStatus::Done,
            ended_at_ms: task.ended_at_ms.or(now_ms),
            ..task.clone()
        },
        HelperStatus::Done | HelperStatus::Failed | HelperStatus::Cancelled => task.clone(),
    }
}

fn order(mut tasks: Vec<HelperTask>) -> Vec<HelperTask> {
    // ui-polish S1: creation time is stable across status/count updates;
    // ties break by id so equal timestamps still have one deterministic order.
    tasks.sort_by(|a, b| {
        b.created_at_ms
            .cmp(&a.created_at_ms)
            .then_with(|| a.id.cmp(&b.id))
    });
    tasks
}
