# Comments: orbit-6ck90g

<!-- orbit:comment {"author":"claude","created_at":"2026-11-26T20:08:12.589335Z"} -->
Delivered in PR #42 (efb7ee7): ready_tasks and close_candidates now build one parent->children index per call and use descendants_in/has_open_descendant/is_ready_in instead of rescanning children(). Reviewed for equivalence (same pre-order DFS, same sorted child order). graph lib tests, cli and subtasks suites pass. Out of scope and still per-task: Graph::counts() (is_ready, open_descendants) and task_summary() (descendants, open_descendants, eligible_for_close).
<!-- /orbit:comment -->
