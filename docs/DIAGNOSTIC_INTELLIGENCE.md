# Diagnostic intelligence

The verification report derives up to eight records from failed mandatory commands. Each record carries a stable execution-and-line digest, the execution ID, the recorded command and a bounded observation. A recognized TypeScript file(line,column) diagnostic additionally carries its TS code, source coordinates and the SHA-256 from the approved input manifest. An unrecognized location remains absent. Runtime errors can carry their literal message without inferred source coordinates.

The Agent can retrieve a small excerpt from the affected source after rechecking its hash and current read permission. A changed file cannot be cited as the original input. The planner keeps diagnostics and targeted source lines in separate bounded allocations. The execution journal retains the underlying evidence. The native verification inspector shows locations and evidence bindings.

Diagnostics and excerpts are untrusted text. The engine does not infer causal chains between compiler messages, assume every format is understood, or claim general signature analysis. It also does not synthesize missing exports. Strict checking and isolated execution remain the final machine checks.
