use alloc::vec::Vec;

use tigos_abi::{CapId, ObjectKind, Rights};

use crate::sync::SpinLock;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum CapError {
    NotFound,
    Revoked,
    InsufficientRights,
    RightsEscalation,
}

#[derive(Copy, Clone, Debug)]
pub struct CapEntry {
    pub id: CapId,
    pub parent: Option<CapId>,
    pub kind: ObjectKind,
    pub object_id: u64,
    pub rights: Rights,
    pub revoked: bool,
}

struct CapTableInner {
    next_id: u64,
    entries: Vec<CapEntry>,
}

impl CapTableInner {
    const fn new() -> Self {
        Self {
            next_id: 1,
            entries: Vec::new(),
        }
    }

    fn find_idx(&self, cap_id: CapId) -> Option<usize> {
        self.entries.iter().position(|e| e.id == cap_id)
    }

    fn mint(&mut self, kind: ObjectKind, object_id: u64, rights: Rights) -> CapId {
        let id = CapId(self.next_id);
        self.next_id += 1;
        self.entries.push(CapEntry {
            id,
            parent: None,
            kind,
            object_id,
            rights,
            revoked: false,
        });
        id
    }

    fn check(&self, cap_id: CapId, required: Rights) -> Result<CapEntry, CapError> {
        let idx = self.find_idx(cap_id).ok_or(CapError::NotFound)?;
        let entry = self.entries[idx];
        if entry.revoked {
            return Err(CapError::Revoked);
        }
        if !entry.rights.contains(required) {
            return Err(CapError::InsufficientRights);
        }
        Ok(entry)
    }

    fn derive(&mut self, parent_id: CapId, subset_rights: Rights) -> Result<CapId, CapError> {
        let parent = self.check(parent_id, Rights::GRANT)?;
        if !parent.rights.contains(subset_rights) {
            return Err(CapError::RightsEscalation);
        }
        let id = CapId(self.next_id);
        self.next_id += 1;
        self.entries.push(CapEntry {
            id,
            parent: Some(parent_id),
            kind: parent.kind,
            object_id: parent.object_id,
            rights: subset_rights,
            revoked: false,
        });
        Ok(id)
    }

    fn revoke(&mut self, cap_id: CapId) -> Result<usize, CapError> {
        let _ = self.check(cap_id, Rights::REVOKE)?;
        let mut stack = Vec::new();
        stack.push(cap_id);
        let mut count = 0usize;

        while let Some(target) = stack.pop() {
            for entry in &mut self.entries {
                if entry.id == target && !entry.revoked {
                    entry.revoked = true;
                    count += 1;
                } else if entry.parent == Some(target) && !entry.revoked {
                    stack.push(entry.id);
                }
            }
        }
        Ok(count)
    }
}

pub struct CapTable {
    inner: SpinLock<CapTableInner>,
}

impl CapTable {
    pub const fn new() -> Self {
        Self {
            inner: SpinLock::new(CapTableInner::new()),
        }
    }

    pub fn mint(&self, kind: ObjectKind, object_id: u64, rights: Rights) -> CapId {
        self.inner.lock().mint(kind, object_id, rights)
    }

    pub fn check(&self, cap_id: CapId, required: Rights) -> Result<CapEntry, CapError> {
        self.inner.lock().check(cap_id, required)
    }

    pub fn derive(&self, parent_id: CapId, subset_rights: Rights) -> Result<CapId, CapError> {
        self.inner.lock().derive(parent_id, subset_rights)
    }

    pub fn revoke(&self, cap_id: CapId) -> Result<usize, CapError> {
        self.inner.lock().revoke(cap_id)
    }

    pub fn snapshot(&self) -> Vec<CapEntry> {
        self.inner.lock().entries.clone()
    }

    pub fn counts(&self) -> (usize, usize) {
        let guard = self.inner.lock();
        let total = guard.entries.len();
        let active = guard.entries.iter().filter(|e| !e.revoked).count();
        (active, total)
    }
}

pub static CAPS: CapTable = CapTable::new();
