# Orbit triage labels

Triage roles are labels on Issues. They do not require custom Statuses or transitions.

| Label in mattpocock/skills | Label in our tracker | Meaning |
| --- | --- | --- |
| `needs-triage` | `needs-triage` | Needs evaluation; holds work out of the agent queue |
| `needs-info` | `needs-info` | Needs more information; holds work out of the agent queue |
| `ready-for-agent` | `ready-for-agent` | Specified for an agent; other readiness conditions still apply |
| `ready-for-human` | `ready-for-human` | Intended for a person; holds work out of the agent queue |
| `wontfix` | `wontfix` | Records a triage decision; adding the label does not close the Issue |

By default, `board.non_ready_labels` contains `needs-triage`, `needs-info`, and `ready-for-human`. Any of these hold labels prevents `orbit ready` from listing the Issue. Boards can configure a different hold-label set. `ready-for-agent` does not override another hold, an Assignee, an open Dependency, an unanswered Ask, or open descendants, and the Issue must be in the workflow's Ready Status.

Use `orbit add "<title>" --label <role>` when creating an Issue. For an existing Issue, use `orbit label add <ID> <role>` and `orbit label remove <ID> <previous-role>` when replacing a role. Labels coexist until explicitly removed.

A `wontfix` label is metadata. If the calling tool intends to abandon the work, `orbit cancel <ID> --by <agent> --comment "..."` closes it. `orbit assign <ID> --to <name>` records human ownership independently of labels.

`bug` and `enhancement` can also be labels. The Board's Issue types and type hierarchy are configured separately; use `--type` only when the calling tool supplies an Issue type.

See the [Orbit command reference](https://github.com/rcmendes/orbit/blob/main/docs/commands.md) for label commands, readiness, assignments, and closing behavior.
