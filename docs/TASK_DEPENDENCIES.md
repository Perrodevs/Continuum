# Task dependencies

A run can hold prioritized tasks with completion criteria, parent tasks and prerequisite edges. Prerequisites and child completion both gate linked file application and task verification. A recursive SQLite query rejects cycles. Rows expose the blockers and their states in the Agent panel.

A linked file task requires a previously verified write and a matching current hash. A parent without its own file evidence requires completed child evidence. Completion is evidence for the linked operation, not proof that the entire application or an arbitrary textual criterion works. The UI adds graph nodes; changing existing edges and command-backed verification remain pending.
