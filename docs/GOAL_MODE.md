# Goal Mode

Open an approved Agent workspace and expand **Goal Mode**. Enter an objective, one to six acceptance criteria and up to four visible workspace-relative text files. The initial release uses a fixed sequence of four roles and supports up to four Architect plan items. Configure local role assignments and the budget before creating the goal.

Defaults are six orchestration attempts, six model requests, two retries, a ten-minute wall-clock deadline and an 18,000-token cumulative input estimate plus output reservation. The UI exposes lower or higher bounds where supported. A model request has a 65-second ceiling, further reduced by the remaining goal deadline. Failed or interrupted requests remain charged. A budget or resource stop leaves a checkpoint and a reason.

- **Run next role** advances one stage and preserves the intermediate handoff.
- **Pause**, **Resume from checkpoint** and **Cancel goal** control queued and running work. Resume rechecks the sources and does not start another request by itself.
- **Attach review evidence** links a run from Agent Core before Tester. A required or linked run must be fully verified to complete the goal. Use Agent Core's exact approvals and offline guest for any command or change.
- **Submit verification** requires the four accepted handoffs, unchanged reviewed sources, no unresolved Reviewer findings and explicit independent confirmation that the criteria were met.

The stage chain is fixed. Automatic decomposition into executable tasks, automatic Agent proposal creation, parallel roles and autonomous correction are outside this slice.
