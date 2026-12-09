//! Board mutation execution. Callers hold the Board's exclusive access scope.
//! Publication is atomic per file; a multi-file mutation does not promise rollback.
use crate::{
    board::Board,
    comment::{self, Comment},
    error::{OrbitError, Result},
    git::CommitOutcome,
    graph::{Graph, LoadMode},
    task::{self, Task},
};
use chrono::{DateTime, Utc};

#[derive(Clone, Copy)]
pub enum TerminalKind {
    Done,
    Cancelled,
}
impl TerminalKind {
    pub fn past(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Cancelled => "cancelled",
        }
    }
    fn verb(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Cancelled => "cancel",
        }
    }
}

pub struct MutationResult {
    pub graph: Graph,
    pub task: Task,
    pub changed: bool,
    pub comments: Option<Vec<Comment>>,
    pub warnings: Vec<String>,
    pub comment_failed: bool,
}

pub fn write_task(board: &Board, task: &Task) -> Result<()> {
    let rendered = task::render_task(task)?;
    crate::atomic::write_atomic(&board.task_path(&task.id), rendered.as_bytes(), true)
}

pub fn persist_task(board: &Board, task: &Task, message: &str) -> Result<CommitOutcome> {
    write_task(board, task)?;
    board.commit(message, false)
}

/// [`persist_task`] that records `actor` in an `Orbit-Actor` commit trailer
/// for the change feed (`orbit changes`, `orbit history`).
pub fn persist_task_as(
    board: &Board,
    task: &Task,
    message: &str,
    actor: Option<&str>,
) -> Result<CommitOutcome> {
    write_task(board, task)?;
    board.commit_as(message, false, actor)
}

/// Writes a Task and commits it, returning the commit warning if any.
pub fn save(board: &Board, task: &Task, message: &str) -> Result<Option<String>> {
    Ok(commit_warning(persist_task(board, task, message)?))
}

/// [`save`] that records `actor` in an `Orbit-Actor` commit trailer.
pub fn save_as(
    board: &Board,
    task: &Task,
    message: &str,
    actor: Option<&str>,
) -> Result<Option<String>> {
    Ok(commit_warning(persist_task_as(
        board, task, message, actor,
    )?))
}

/// Writes a new Task file (never replacing an existing one) without committing.
pub fn create_task(board: &Board, task: &Task) -> Result<()> {
    let rendered = task::render_task(task)?;
    crate::atomic::write_atomic(&board.task_path(&task.id), rendered.as_bytes(), false)
}

/// Commits already-published files, returning the commit warning if any.
pub fn commit(board: &Board, message: &str) -> Result<Option<String>> {
    Ok(commit_warning(board.commit(message, false)?))
}

/// [`commit`] that records `actor` in an `Orbit-Actor` commit trailer.
pub fn commit_as(board: &Board, message: &str, actor: Option<&str>) -> Result<Option<String>> {
    Ok(commit_warning(board.commit_as(message, false, actor)?))
}

/// Removes a Task file and its comment sidecar; absent files are fine.
pub fn remove_task(board: &Board, id: &str) -> Result<()> {
    for path in [board.task_path(id), board.comment_path(id)] {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(OrbitError::io(format!("delete {}", path.display()), error));
            }
        }
    }
    Ok(())
}

/// Validates and appends a Comment to a Task's sidecar, returning all comments.
pub fn append_comment(
    board: &Board,
    id: &str,
    author: &str,
    body: &str,
    created_at: DateTime<Utc>,
) -> Result<Vec<Comment>> {
    comment::validate_body(body)?;
    let mut comments = board.read_comments(id)?;
    comments.push(Comment {
        author: author.into(),
        body: body.trim_end_matches(['\r', '\n']).into(),
        created_at,
    });
    board.write_comments(id, &comments)?;
    Ok(comments)
}

/// Persists a [`crate::ops::CloseSweep`] from policy-driven closing:
/// writes each auto-closed Parent Issue, appends the audit Comment on it,
/// and appends the Close Candidate Comment on each `suggest`ed Parent.
/// Comment failures degrade to warnings; Task writes propagate. Returns
/// the human-readable lines the command output should show.
pub fn persist_close_sweep(
    board: &Board,
    graph: &Graph,
    sweep: &crate::ops::CloseSweep,
    actor: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    let author = actor.unwrap_or("orbit");
    for (parent, trigger) in &sweep.closed {
        write_task(board, graph.get(parent)?)?;
        let task_type = graph.get(parent)?.front.task_type.clone();
        let body = format!(
            "Closed by the Board's `[policy.close]` policy (`{task_type}` = `auto`) after {} reached a closed status.",
            graph.display_id(trigger)
        );
        if let Err(error) = append_comment(board, parent, author, &body, now) {
            lines.push(format!(
                "COMMENT_FAILED on {}: {}",
                graph.display_id(parent),
                error.message
            ));
        }
        lines.push(format!(
            "closed {} (close policy `{task_type}` = `auto`)",
            graph.display_id(parent)
        ));
    }
    for (parent, trigger) in &sweep.suggested {
        let display = graph.display_id(parent);
        let body = format!(
            "All sub-issues are resolved after {}; this Issue is a Close Candidate. Close it with `orbit done {display}` or set `[policy.close]` for its type.",
            graph.display_id(trigger)
        );
        if let Err(error) = append_comment(board, parent, author, &body, now) {
            lines.push(format!("COMMENT_FAILED on {display}: {}", error.message));
        }
        lines.push(format!(
            "{display} is a close candidate; all sub-issues resolved — run `orbit done {display}`"
        ));
    }
    lines.extend(sweep.warnings.iter().cloned());
    Ok(lines)
}

/// The [`TerminalKind`] matching the Task's current Status Category, when
/// it is closed — decides which closing transition policy-driven closing
/// applies to its Parents.
pub(crate) fn terminal_kind_of(graph: &Graph, id: &str) -> Option<TerminalKind> {
    let task = graph.get(id).ok()?;
    match graph.workflow.category_of(&task.front.status) {
        Some(crate::workflow::StatusCategory::Done) => Some(TerminalKind::Done),
        Some(crate::workflow::StatusCategory::Canceled) => Some(TerminalKind::Cancelled),
        _ => None,
    }
}

/// Runs [`crate::ops::sweep_close_candidates`] for `id` when the operation
/// just landed it in a closed Status, persists the result, and returns the
/// output lines plus whether anything was persisted (the caller commits
/// then even if the triggering Task itself did not change). No-op for open
/// Tasks.
fn sweep_if_terminal(
    board: &Board,
    graph: &mut Graph,
    id: &str,
    actor: Option<&str>,
    now: DateTime<Utc>,
) -> Result<(Vec<String>, bool)> {
    let Some(kind) = terminal_kind_of(graph, id) else {
        return Ok((Vec::new(), false));
    };
    let sweep = crate::ops::sweep_close_candidates(graph, id, kind, actor, now)?;
    let persisted = !sweep.closed.is_empty() || !sweep.suggested.is_empty();
    if sweep.closed.is_empty() && sweep.suggested.is_empty() && sweep.warnings.is_empty() {
        return Ok((Vec::new(), false));
    }
    let lines = persist_close_sweep(board, graph, &sweep, actor, now)?;
    Ok((lines, persisted))
}

pub fn commit_warning(outcome: CommitOutcome) -> Option<String> {
    match outcome {
        CommitOutcome::Failed(message) => Some(format!("COMMIT_FAILED: {message}")),
        _ => None,
    }
}

pub fn finish(
    board: &Board,
    id: &str,
    caller: Option<&str>,
    force: bool,
    comment: Option<(String, String)>,
    kind: TerminalKind,
    now: DateTime<Utc>,
) -> Result<MutationResult> {
    if let Some((_, body)) = &comment {
        comment::validate_body(body)?;
    }
    let (mut graph, _) = Graph::load(board, LoadMode::Strict)?;
    // Comment sidecars and file writes key off the immutable internal ID.
    let id = graph.resolve(id)?;
    let id = id.as_str();
    // Policy-driven closing runs only when this operation newly closed the
    // Task: re-running `done` on an already-terminal Task must not repeat
    // the Close Candidate Comments the first run left.
    let was_terminal = graph
        .get(id)
        .is_ok_and(|task| graph.workflow.is_terminal(&task.front.status));
    let outcome = crate::ops::finish(&mut graph, id, caller, force, kind, now)?;
    let (sweep_lines, sweep_persisted) = if was_terminal {
        (Vec::new(), false)
    } else {
        sweep_if_terminal(board, &mut graph, id, caller, now)?
    };
    let open = outcome.cancelled_subtasks;
    for child in &open {
        write_task(board, graph.get(child)?)?;
    }
    let task = graph.get_mut(id)?;
    let changed = outcome.changed;
    let mut warnings = Vec::new();
    let mut comments = None;
    let mut comment_failed = false;
    let mut comment_warning = None;
    if changed {
        write_task(board, task)?;
    }
    if let Some((author, body)) = comment {
        let append = append_comment(board, id, &author, &body, now);
        match append {
            Ok(value) => {
                comments = Some(value);
                if !changed {
                    task.touch(now);
                    write_task(board, task)?;
                }
            }
            Err(error) if changed => {
                comment_warning = Some(format!("COMMENT_FAILED: {}", error.message));
                comment_failed = true;
            }
            Err(error) => return Err(error),
        }
    }
    if (changed || comments.is_some() || !open.is_empty() || sweep_persisted)
        && let Some(warning) = commit_warning(board.commit_as(
            &format!("orbit: {} {id}", kind.verb()),
            false,
            caller,
        )?)
    {
        warnings.push(warning);
    }
    // Commit failures precede comment failures, matching the pre-module order.
    warnings.extend(comment_warning);
    warnings.extend(sweep_lines);
    if !open.is_empty() {
        warnings.push(format!("cancelled open sub-issues: {}", open.join(", ")));
    }
    let task = graph.get(id)?.clone();
    Ok(MutationResult {
        graph,
        task,
        changed,
        comments,
        warnings,
        comment_failed,
    })
}

pub enum Lifecycle<'a> {
    Claim {
        agent: &'a str,
        kind: crate::task::IdentityKind,
        steal: bool,
    },
    /// Assigns the Task without a lease (`orbit assign`).
    Assign {
        name: &'a str,
        kind: crate::task::IdentityKind,
        force: bool,
    },
    Release {
        caller: Option<&'a str>,
        force: bool,
    },
    Heartbeat {
        agent: &'a str,
    },
    Checkpoint {
        agent: &'a str,
        update: crate::transition::CheckpointUpdate,
    },
    /// Runs a named workflow transition (`orbit transition <id> <name>`).
    Transition {
        name: &'a str,
        caller: Option<&'a str>,
        force: bool,
    },
}

/// Executes a lifecycle operation on a freshly loaded snapshot.
pub fn execute(
    board: &Board,
    id: &str,
    operation: Lifecycle<'_>,
    now: DateTime<Utc>,
) -> Result<MutationResult> {
    let (graph, _) = Graph::load(board, LoadMode::Strict)?;
    execute_in(board, graph, id, operation, now)
}

/// Executes a lifecycle operation against an already loaded snapshot. Used by
/// claim-next so selection and claim remain inside the same exclusive scope.
pub fn execute_in(
    board: &Board,
    mut graph: Graph,
    id: &str,
    operation: Lifecycle<'_>,
    now: DateTime<Utc>,
) -> Result<MutationResult> {
    let mut transitioned_to_closed = false;
    let (verb, changed, heartbeat, actor) = match operation {
        Lifecycle::Claim { agent, kind, steal } => (
            "claim",
            crate::ops::claim(&mut graph, board, id, agent, kind, steal, now)?,
            false,
            Some(agent),
        ),
        Lifecycle::Assign { name, kind, force } => (
            "assign",
            crate::ops::assign(&mut graph, id, name, kind, force, now)?,
            false,
            Some(name),
        ),
        Lifecycle::Release { caller, force } => (
            "release",
            crate::ops::release(&mut graph, id, caller, force, now)?,
            false,
            caller,
        ),
        Lifecycle::Heartbeat { agent } => (
            "heartbeat",
            crate::ops::heartbeat(&mut graph, board, id, agent, now)?,
            true,
            Some(agent),
        ),
        Lifecycle::Checkpoint { agent, update } => {
            let workflow = graph.workflow.clone();
            graph
                .get_mut(id)?
                .record_checkpoint(agent, update, now, &workflow)?;
            ("checkpoint", true, false, Some(agent))
        }
        Lifecycle::Transition {
            name,
            caller,
            force,
        } => {
            let changed = crate::ops::transition(&mut graph, id, name, caller, force, now)?
                == crate::transition::Outcome::Changed;
            transitioned_to_closed = changed && terminal_kind_of(&graph, id).is_some();
            (name, changed, false, caller)
        }
    };
    // A named transition can land the Task in a closed Status; sweep its
    // ancestors for `[policy.close]` candidates then.
    let mut sweep_lines = Vec::new();
    if transitioned_to_closed {
        let (lines, _) = sweep_if_terminal(board, &mut graph, id, actor, now)?;
        sweep_lines = lines;
    }
    let task = graph.get(id)?.clone();
    let mut warnings = Vec::new();
    warnings.extend(sweep_lines);
    if changed {
        write_task(board, &task)?;
        if !heartbeat
            && let Some(warning) =
                commit_warning(board.commit_as(&format!("orbit: {verb} {id}"), false, actor)?)
        {
            warnings.push(warning);
        }
    }
    Ok(MutationResult {
        graph,
        task,
        changed,
        comments: None,
        warnings,
        comment_failed: false,
    })
}

/// The result of a custom Board op (`orbit submit`, `review`, `ask`,
/// `answer`): the op's own outcome value plus the usual write/commit
/// plumbing.
pub struct OpResult<T> {
    pub graph: Graph,
    pub task: Task,
    pub outcome: T,
    pub changed: bool,
    pub warnings: Vec<String>,
}

/// Executes a Board op against a freshly loaded snapshot, then writes the
/// Task and commits `orbit: <verb> <id>` when the op reports a change.
/// Ops that need richer outcomes than [`Lifecycle`] — review verdicts,
/// escalations, Ask answers — go through here so CLI and MCP share one
/// persistence path.
pub fn run_op<T>(
    board: &Board,
    id: &str,
    verb: &str,
    op: impl FnOnce(&mut Graph) -> Result<(T, bool)>,
) -> Result<OpResult<T>> {
    let (mut graph, _) = Graph::load(board, LoadMode::Strict)?;
    let (outcome, changed) = op(&mut graph)?;
    let resolved = graph.resolve(id)?;
    // Ops like `review approve` can land the Task in a closed Status;
    // sweep its ancestors for `[policy.close]` candidates then.
    let mut sweep_lines = Vec::new();
    if changed {
        let (lines, _) = sweep_if_terminal(board, &mut graph, &resolved, None, Utc::now())?;
        sweep_lines = lines;
    }
    let task = graph.get(&resolved)?.clone();
    let mut warnings = Vec::new();
    warnings.extend(sweep_lines);
    if changed {
        write_task(board, &task)?;
        if let Some(warning) =
            commit_warning(board.commit(&format!("orbit: {verb} {resolved}"), false)?)
        {
            warnings.push(warning);
        }
    }
    Ok(OpResult {
        graph,
        task,
        outcome,
        changed,
        warnings,
    })
}

/// Reopens a Task and, when needed, its completed ancestor Tasks in one scope.
pub fn reopen(board: &Board, id: &str, force: bool, now: DateTime<Utc>) -> Result<MutationResult> {
    let (mut graph, _) = Graph::load(board, LoadMode::Strict)?;

    let reopened = crate::ops::reopen(&mut graph, id, force, now)?;
    for ancestor_id in &reopened {
        write_task(board, graph.get(ancestor_id)?)?;
    }
    let task = graph.get(id)?.clone();
    write_task(board, &task)?;

    let mut warnings = Vec::new();
    if let Some(warning) = commit_warning(board.commit(&format!("orbit: reopen {id}"), false)?) {
        warnings.push(warning);
    }
    for ancestor in reopened {
        warnings.push(format!("reopened parent {ancestor}"));
    }
    Ok(MutationResult {
        graph,
        task,
        changed: true,
        comments: None,
        warnings,
        comment_failed: false,
    })
}
