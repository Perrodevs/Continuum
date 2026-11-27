# Local inference resource management

Goal Mode has a bounded FIFO queue with one inference slot shared with the existing Chat and Agent generation guard. An individual goal may have one active ticket, and the queue admits up to eight tickets. Waiting for an occupied slot is cancellable and capped at 45 seconds. The SQLite state prevents Goal inference and an active offline guest from entering concurrently.

On macOS, admission reads total physical memory, swap in use and the OS memory pressure level. Warning or critical pressure stops the next role before dispatch. Unknown pressure is disclosed and admission remains restricted to an already-loaded local model. Live provider catalog values determine whether a model is loaded and what context is available. The registry shows model weight size and measured/resident provider fields distinctly. It does not estimate total available memory or terminate other processes.

Initial measured host: Apple M5 Pro, 24 GiB physical memory. Target one request and one existing offline guest allocation, each at its safe boundary. Model downloading, automatic loading/unloading, and higher inference concurrency are deferred until separate fit and lifecycle tests.
