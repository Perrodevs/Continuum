# Model recommendations in Setup Wizard

Setup offers models observed on the selected local server. Provider-reported weights, quantization, supported context, loaded context and any advertised tools are shown when available. A connected provider with no known model must first acquire one through its own model manager. Choose a model explicitly and keep its existing configuration when revisiting a completed session.

The hardware summary reports architecture, Apple Silicon, logical CPU count, installed RAM, current pressure and swap. The deterministic fit estimate prefers provider-reported resident bytes. With only weight bytes, it uses 1.35 times that size plus 512 MiB. Under normal pressure and known context, at or below 55% of physical memory is Comfortable. Estimates above 75% or high pressure are Not recommended. A known compatible context is capped at 4,096 tokens for new selections. Compute-unit detail and available model-memory claims require provider evidence. A size estimate does not establish inference speed, quality, exact remaining memory or runtime compatibility. Unknown data stays unknown. Recommendations describe compatibility with the observed machine and can change as memory pressure or model configuration changes.

| Outcome | Interpretation |
| --- | --- |
| Comfortable | Observed model footprint fits the conservative hardware envelope under normal pressure. |
| Possible but constrained | Memory or context leaves limited room. A smaller already installed variant may be preferable. |
| Not recommended | Observed pressure or estimated requirements make this a poor time or machine for that model. |
| Unknown | Continuum lacks enough evidence to classify it. |

No model inference, benchmark, download or automatic hardware selection is triggered when inventory is refreshed.
