use super::input::Captured;
use crate::{
    db::{sql, Database, Result},
    integrity::digest,
    journal,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const LIMITS_KEY: &str = "sandbox_limits_v1";

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub memory_mib: u16,
    pub cpus: u8,
    pub disk_mib: u16,
    pub timeout_seconds: u16,
    pub output_kib: u16,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            memory_mib: 1024,
            cpus: 1,
            disk_mib: 1024,
            timeout_seconds: 30,
            output_kib: 64,
        }
    }
}

impl Limits {
    fn validate(self) -> Result<Self> {
        if !(512..=4096).contains(&self.memory_mib)
            || !(1..=4).contains(&self.cpus)
            || !(256..=8192).contains(&self.disk_mib)
            || !(5..=180).contains(&self.timeout_seconds)
            || !(4..=256).contains(&self.output_kib)
        {
            return Err("Sandbox limits exceed the supported settings.".into());
        }
        Ok(self)
    }
}

pub(super) fn read_limits(connection: &Connection) -> Result<Limits> {
    let json: Option<String> = connection
        .query_row(
            "SELECT value FROM settings WHERE key=?1",
            [LIMITS_KEY],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    if let Some(json) = json {
        let limits: Limits =
            serde_json::from_str(&json).map_err(|_| "Invalid stored sandbox limits.")?;
        limits.validate()
    } else {
        Ok(Limits::default())
    }
}

#[derive(Clone)]
pub(super) struct Snapshot {
    pub(super) id: String,
    pub(super) workspace: i64,
    pub(super) session: i64,
    pub(super) proposal: i64,
    pub(super) policy_digest: String,
    pub(super) captured: Captured,
    pub(super) proposal_digest: String,
}

#[derive(Serialize)]
pub struct SnapshotStatus {
    pub id: String,
    pub command_proposal: i64,
    pub file_count: usize,
    pub total_bytes: usize,
    pub input_fingerprint: String,
    pub policy_digest: String,
}

impl Snapshot {
    fn status(&self) -> SnapshotStatus {
        SnapshotStatus {
            id: self.id.clone(),
            command_proposal: self.proposal,
            file_count: self.captured.manifest.files.len(),
            total_bytes: self.captured.manifest.total_bytes,
            input_fingerprint: self.captured.manifest.fingerprint.clone(),
            policy_digest: self.policy_digest.clone(),
        }
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub(super) fn host_has_hypervisor() -> bool {
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of_val(&value);
    // The kernel writes a single integer into value. This is a read-only capability probe.
    let status = unsafe {
        libc::sysctlbyname(
            c"kern.hv_support".as_ptr(),
            (&mut value as *mut libc::c_int).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    status == 0 && size == std::mem::size_of_val(&value) && value == 1
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub(super) fn host_has_hypervisor() -> bool {
    false
}

#[derive(Default)]
pub struct Manager {
    prepared: Mutex<Option<Snapshot>>,
}

#[derive(Serialize)]
pub struct Status {
    pub lifecycle: &'static str,
    pub backend: Option<&'static str>,
    pub verification: &'static str,
    pub network_policy: &'static str,
    pub concurrency_limit: u8,
    pub limits: Limits,
    pub snapshot: Option<SnapshotStatus>,
}

impl Manager {
    pub(super) fn snapshot(&self, id: &str) -> Result<Snapshot> {
        self.prepared
            .lock()
            .map_err(|_| "Sandbox state unavailable.")?
            .as_ref()
            .filter(|item| item.id == id)
            .cloned()
            .ok_or_else(|| "Workspace snapshot is no longer available.".into())
    }

    pub fn status(&self, db: &Database) -> Result<Status> {
        let db = db.lock()?;
        let mut slot = self
            .prepared
            .lock()
            .map_err(|_| "Sandbox state unavailable.")?;
        if slot.as_ref().is_some_and(|snapshot| {
            crate::agent::command_input_source(&db, snapshot.proposal, &snapshot.proposal_digest)
                .is_err()
        }) {
            slot.take();
        }
        let macos_arm64 = host_has_hypervisor();
        Ok(Status {
            lifecycle: if macos_arm64 {
                "setup_required"
            } else {
                "unavailable"
            },
            backend: macos_arm64.then_some("Apple Virtualization.framework"),
            verification: "guest_unverified",
            network_policy: "disabled_required",
            concurrency_limit: 1,
            limits: read_limits(&db)?,
            snapshot: slot.as_ref().map(Snapshot::status),
        })
    }

    pub fn configure(&self, db: &Database, limits: Limits) -> Result<()> {
        let limits = limits.validate()?;
        let mut db = db.lock()?;
        let tx = db.transaction().map_err(sql)?;
        let mut slot = self
            .prepared
            .lock()
            .map_err(|_| "Sandbox state unavailable.")?;
        let previous = read_limits(&tx)?;
        let json = serde_json::to_string(&limits).map_err(|_| "Cannot save sandbox limits.")?;
        tx.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![LIMITS_KEY,json]).map_err(sql)?;
        tx.commit().map_err(sql)?;
        if limits != previous {
            slot.take();
        }
        Ok(())
    }

    pub fn prepare(&self, db: &Database, request: Request) -> Result<SnapshotStatus> {
        let mut connection = db.lock()?;
        let tx = connection.transaction().map_err(sql)?;
        let mut slot = self
            .prepared
            .lock()
            .map_err(|_| "Sandbox state unavailable.")?;
        if slot.is_some() {
            return Err("Discard the existing workspace snapshot before preparing another.".into());
        }
        let source =
            crate::agent::command_input_source(&tx, request.proposal, &request.proposal_digest)?;
        let captured = super::input::capture(
            &source.root,
            &source.command,
            &request.proposal_digest,
            request.paths,
        )?;
        if captured.manifest.fingerprint != request.reviewed_fingerprint || !captured.verify() {
            return Err("Inputs changed since review. Review the files again.".into());
        }
        let limits = read_limits(&tx)?;
        let policy = serde_json::to_vec(&(
            "apple-virtualization-offline-v1",
            limits,
            &request.reviewed_fingerprint,
        ))
        .map_err(|_| "Cannot bind snapshot policy.")?;
        let snapshot = Snapshot {
            id: uuid::Uuid::new_v4().to_string(),
            workspace: source.workspace,
            session: source.session,
            proposal: request.proposal,
            captured,
            policy_digest: digest(policy),
            proposal_digest: request.proposal_digest,
        };
        let op = journal::pending(
            &tx,
            Some(source.workspace),
            Some(source.session),
            "sandbox.snapshot_prepared",
            "user_selected_inputs",
        )?;
        journal::start(&tx, &op)?;
        journal::finish(&tx, &op, "completed", true, None)?;
        tx.commit().map_err(sql)?;
        let result = snapshot.status();
        *slot = Some(snapshot);
        Ok(result)
    }

    pub fn discard(&self, db: &Database, id: &str) -> Result<()> {
        let mut connection = db.lock()?;
        let tx = connection.transaction().map_err(sql)?;
        let mut slot = self
            .prepared
            .lock()
            .map_err(|_| "Sandbox state unavailable.")?;
        let snapshot = slot
            .as_ref()
            .filter(|snapshot| snapshot.id == id)
            .ok_or("Workspace snapshot is no longer available.")?;
        let op = journal::pending(
            &tx,
            Some(snapshot.workspace),
            Some(snapshot.session),
            "sandbox.snapshot_discarded",
            "user_confirmed",
        )?;
        journal::start(&tx, &op)?;
        journal::finish(&tx, &op, "completed", true, None)?;
        tx.commit().map_err(sql)?;
        slot.take();
        Ok(())
    }

    pub fn invalidate_session(&self, session: i64) -> Result<()> {
        let mut slot = self
            .prepared
            .lock()
            .map_err(|_| "Sandbox state unavailable.")?;
        if slot.as_ref().is_some_and(|item| item.session == session) {
            slot.take();
        }
        Ok(())
    }

    pub fn revoke(&self, workspace: Option<i64>) -> Result<()> {
        let mut slot = self
            .prepared
            .lock()
            .map_err(|_| "Sandbox state unavailable.")?;
        if workspace.is_none()
            || slot
                .as_ref()
                .is_some_and(|item| Some(item.workspace) == workspace)
        {
            slot.take();
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub proposal: i64,
    pub proposal_digest: String,
    pub reviewed_fingerprint: String,
    pub paths: Vec<String>,
}
