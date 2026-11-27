# Context lifecycle

1. Resolve the active model's effective capacity, reserve output, and estimate the next request independently for Chat or Agent.
2. Warn near the configured threshold. At the automatic threshold, reuse or persist a snapshot when there is a new safe boundary. Defer snapshot creation during guest execution or a filesystem apply operation.
3. Reconstruct bounded input from original objective and requirements, fresh source evidence, selected transcript extracts, and recent messages. Verify snapshot integrity and reference current workspace state before acting.
4. Record the estimate and separately retain provider-reported token usage when available. The history total is an estimate of retained material across turns. The active input estimate describes one request.
5. At the review threshold, enforce the output reserve and validate the remaining budget. Requests whose required inputs cannot fit return a diagnostic. Durable history remains intact.

The Context Inspector exposes active usage, before-and-after estimates, snapshots, and manual compaction. A historical approval or permission flag has evidentiary value only. Restart and reconstruction never replay an operation.

## Planning consistency

The Requirement Registry preserves a supported exact command supplied by the user. Its structured checks cover operation scope, command, and runtime. Planning also checks recognized competing runtime names in descriptions. For a Node requirement, an affirmative Deno or Bun description triggers bounded correction. Limited explicit exclusions can be recognized. Arbitrary prose, implied intent, and complex negation still require review. Model prose cannot override an exact registered requirement.
