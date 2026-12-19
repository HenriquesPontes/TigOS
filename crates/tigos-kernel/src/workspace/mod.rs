use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use tigos_abi::{CapId, ObjectKind, Rights};

use crate::arch::aarch64::timer;
use crate::cap::{CapError, CAPS};
use crate::sync::SpinLock;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum WorkspaceError {
    Cap(CapError),
    WrongObjectKind,
    NotFound,
}

#[derive(Clone, Debug)]
pub struct WorkspaceRevision {
    pub version: u64,
    pub timestamp_ms: u64,
    pub value: String,
}

struct WorkspaceInner {
    objects: BTreeMap<String, Vec<WorkspaceRevision>>,
}

impl WorkspaceInner {
    const fn new() -> Self {
        Self {
            objects: BTreeMap::new(),
        }
    }
}

pub struct WorkspaceStore {
    inner: SpinLock<WorkspaceInner>,
}

impl WorkspaceStore {
    pub const fn new() -> Self {
        Self {
            inner: SpinLock::new(WorkspaceInner::new()),
        }
    }

    fn verify_cap(&self, cap: CapId, required: Rights) -> Result<(), WorkspaceError> {
        let entry = CAPS.check(cap, required).map_err(WorkspaceError::Cap)?;
        if entry.kind != ObjectKind::Workspace {
            return Err(WorkspaceError::WrongObjectKind);
        }
        Ok(())
    }

    pub fn put(&self, cap: CapId, key: &str, value: &str) -> Result<u64, WorkspaceError> {
        self.verify_cap(cap, Rights::WORKSPACE_RW.union(Rights::WRITE))?;
        let mut guard = self.inner.lock();
        let history = guard.objects.entry(key.to_string()).or_default();
        let version = (history.len() as u64) + 1;
        history.push(WorkspaceRevision {
            version,
            timestamp_ms: timer::uptime_ms(),
            value: value.to_string(),
        });
        Ok(version)
    }

    pub fn get(&self, cap: CapId, key: &str) -> Result<WorkspaceRevision, WorkspaceError> {
        self.verify_cap(cap, Rights::READ)?;
        let guard = self.inner.lock();
        guard
            .objects
            .get(key)
            .and_then(|h| h.last().cloned())
            .ok_or(WorkspaceError::NotFound)
    }

    pub fn history(&self, cap: CapId, key: &str) -> Result<Vec<WorkspaceRevision>, WorkspaceError> {
        self.verify_cap(cap, Rights::READ)?;
        let guard = self.inner.lock();
        guard
            .objects
            .get(key)
            .cloned()
            .ok_or(WorkspaceError::NotFound)
    }

    pub fn list(&self, cap: CapId) -> Result<Vec<(String, u64)>, WorkspaceError> {
        self.verify_cap(cap, Rights::READ)?;
        let guard = self.inner.lock();
        Ok(guard
            .objects
            .iter()
            .map(|(k, v)| (k.clone(), v.len() as u64))
            .collect())
    }

    pub fn object_count(&self) -> usize {
        self.inner.lock().objects.len()
    }
}

pub static WORKSPACE: WorkspaceStore = WorkspaceStore::new();
