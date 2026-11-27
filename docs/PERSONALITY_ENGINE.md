# Personality Engine · 0.7.0 Alpha

Personality controls how Continuum explains, teaches and communicates. The five versioned built-ins are Engineer, Friendly, Minimal, Futuristic and Mentor. Engineer is the fallback. Each preset has eight defaults, an icon and a static writing example. Futuristic asks for restrained language and accurate disclosures about capabilities.

## Settings and precedence

A conversation override wins over its project preference. The global default applies when neither is set. Clearing a scope restores inheritance. Chats can be associated with a registered project when created. This can select project memory under the existing memory controls. The choice grants no workspace access. Changing styles affects future responses and leaves past turns intact.

The eight traits accept integers from 0 to 100. Three deterministic bands result in low, neutral and high instructions, so adjacent slider values can produce identical prompts. Language and formatting are preferences. Explicit user requests can override language on a given turn. The preset's focused wording and custom style guidance are brief.

## Persistent storage and authority

Migration 013 adds revisioned custom definitions and foreign-key-bound scope selections. JSON format version 1 transports only the profile definition. IDs, current scope, model settings, permissions, credentials and unsaved drafts stay out of exports. The import limit is 8 KiB. Rust validates enum values, limits, nesting, unknown fields and control characters. There are at most 64 custom profiles per database. Editing an existing custom definition requires its current revision. Removing it clears its scope assignments. The managed backup and restore path includes both personality tables.

Chat resolves one style block before selecting history and memory. Application limits and Agent and Goal structured contracts retain the same machinery and authorization checks. Agent and Goal render short wording variations for progress, failure and recovery from backend states, without modifying those states or deciding acceptance. Model-generated conversational prose remains fallible, including compliance with a style request. [Prompt composition](PROMPT_COMPOSITION.md)

A future Voice adapter can map stable profile identity and language to a separately selected voice and speaking rate. Vocal expression, visual presence and conversation presentation can reuse bounded traits as preferences. Microphone consent, Voice provider capabilities, the Lexicon and animations belong to their own interfaces and policies. [Roadmap](../ROADMAP.md)
