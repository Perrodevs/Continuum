# Source intelligence

The Rust planner parses explicitly named TypeScript source during bounded workspace retrieval. It uses Tree-sitter's TypeScript and TSX grammars in process, without executing project code or loading a language server. Each observation identifies the source path, inclusive lines, file SHA-256, syntax kind and verbatim declaration. Function observations stop before the body. Lexical declarations can expose the actual literal values of state arrays. Import statements, named types, interfaces and enums can also be observed.

The planner prioritizes named declarations mentioned in the objective, then lexical declarations. It takes at most eight candidates per file and shares a 420-estimated-token prompt budget across admitted declarations. It skips syntactically damaged declarations and observations over 500 bytes. Existing source excerpts and native read tools still provide implementation and test details.

These observations describe syntax. They do not resolve transitive module aliases, infer runtime behavior or prove an assertion meaningful. Strict TypeScript, isolated runtime tests and independent review remain necessary.
