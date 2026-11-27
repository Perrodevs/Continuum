use super::{github, reference, registry::Descriptor};
use serde::Serialize;
use std::time::{Duration, Instant};

const TTL: Duration = Duration::from_secs(10 * 60);

#[derive(Default)]
pub struct Grants(Vec<Grant>);

struct Grant {
    scope: PublicGrant,
    digest: String,
    expires: Instant,
}

#[derive(Clone, Serialize)]
pub struct PublicGrant {
    session: i64,
    provider: String,
    tool: String,
    remaining_seconds: u64,
}

pub fn eligible(tool: &Descriptor) -> bool {
    tool.effect == "read only"
        && ((tool.provider == reference::ID && tool.name == "counter_read")
            || (tool.provider == github::ID
                && github::TOOLS.iter().any(|item| item.0 == tool.name)))
}

impl Grants {
    pub fn allows(&self, session: i64, digest: &str) -> bool {
        self.0
            .iter()
            .any(|g| g.scope.session == session && g.digest == digest && Instant::now() < g.expires)
    }

    pub fn grant(&mut self, session: i64, tool: &Descriptor, digest: String) {
        let now = Instant::now();
        self.0
            .retain(|g| g.expires > now && !(g.scope.session == session && g.digest == digest));
        if self.0.len() >= 64 {
            self.0.remove(0);
        }
        self.0.push(Grant {
            scope: PublicGrant {
                session,
                provider: tool.provider.clone(),
                tool: tool.id.clone(),
                remaining_seconds: 0,
            },
            digest,
            expires: now + TTL,
        });
    }

    pub fn list(&self, session: i64) -> Vec<PublicGrant> {
        let now = Instant::now();
        self.0
            .iter()
            .filter(|g| g.scope.session == session && g.expires > now)
            .map(|g| PublicGrant {
                remaining_seconds: g.expires.duration_since(now).as_secs(),
                ..g.scope.clone()
            })
            .collect()
    }

    pub fn revoke_provider(&mut self, id: &str) {
        self.0.retain(|g| g.scope.provider != id);
    }
    pub fn revoke_session(&mut self, id: i64) {
        self.0.retain(|g| g.scope.session != id);
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grant_is_exact_revocable_and_expires() {
        let catalog = github::catalog();
        let tool = &catalog[0];
        let mut grants = Grants::default();
        grants.grant(1, tool, "binding".into());
        assert!(grants.allows(1, "binding"));
        assert!(!grants.allows(2, "binding"));
        assert!(!grants.allows(1, "different"));
        grants.0[0].expires = Instant::now();
        assert!(!grants.allows(1, "binding"));
        assert!(grants.list(1).is_empty());
        grants.grant(1, tool, "binding".into());
        grants.revoke_provider(github::ID);
        assert!(!grants.allows(1, "binding"));
    }
}
