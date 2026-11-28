# Backup and restore

Open **Settings** to create a local SQLite backup, review backup history, validate a copy, or restore it. The application uses SQLite's online backup mechanism so committed WAL data is included. Backups are written to a temporary file, integrity checked, flushed and published under a generated filename. Automatic backups are disabled by default and run while the app is open. Configurable retention applies only to automatic backups.

Restore requires a second confirmation and waits for the user to stop active generation. The selected file must be a recognized, regular local backup. Continuum copies it into an isolated connection, migrates and checks its schema, foreign keys, FTS and integrity. A safety copy of the live database is created before the staged database is copied back via SQLite. Files in registered workspaces are unaffected. Workspace read grants, automatic backup settings and memory sharing settings require fresh opt-in after restore.

Validation and restoration require a standalone copy. Continuum rejects symbolic links, shared hard links, and any adjacent SQLite WAL, shared-memory or journal entry with the backup name. Create a new backup from the original profile when such an entry is present. [SQLite file-open options](https://www.sqlite.org/c3ref/open.html)

Memory Core imports or exports project notes as JSON. Exports exclude personal records, app settings, source references and related record links. The app scans common credential patterns and blocks matches. This filter cannot identify every secret in arbitrary free text. Review an export before sharing it. Imports are scoped, atomic, duplicate-checked, unverified and unpinned.

The app's backups and exports are under its data directory. They contain readable local records. These files should be kept private.

## Manifest and automatic retention in 0.2.1

Managed copies include standalone JSON manifests with schema version, UTC creation epoch, byte count and SHA-256. Verification checks manifests before opening backup database contents. Legacy files without a manifest can still pass SQLite and schema checks. Automatic retention runs after validating a newly created copy and always retains that copy. Pre-migration and pre-restoration safety copies are outside automatic retention.
