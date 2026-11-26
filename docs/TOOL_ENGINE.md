# Tool Engine

The backend registry declares inputs, permission, risk and result fields for `list_directory`, `read_file`, `search_files`, `search_code`, `get_file_metadata`, `get_git_status`, `get_git_diff` and `retrieve_project_memory`. Each read is scoped to the Agent session, bounded and journaled.

Model proposals accept `create_file`, `edit_file`, `apply_patch`, `create_directory` and `propose_command` with strictly parsed arguments. Journal, checkpoint, progress and evidence-memory updates are backend workflow actions. Arbitrary command execution and direct model task mutation are unavailable.

Git can also report staged content comparisons for a readable loose HEAD tree and supported index. Unsupported histories are displayed as unavailable. The execution backend remains disabled, so command proposals cannot advance to execution.
