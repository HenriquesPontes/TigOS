use alloc::collections::VecDeque;
use alloc::vec::Vec;

use tigos_abi::{CapId, EndpointId, IpcMessage, ObjectKind, Rights};

use crate::cap::{CapError, CAPS};
use crate::sync::SpinLock;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum IpcError {
    Cap(CapError),
    WrongObjectKind,
    EndpointNotFound,
    QueueEmpty,
    QueueFull,
    InvalidDelegatedCap(CapError),
}

const MAX_QUEUE_LEN: usize = 32;

struct EndpointQueue {
    id: EndpointId,
    messages: VecDeque<IpcMessage>,
}

struct IpcRouterInner {
    next_ep: u32,
    endpoints: Vec<EndpointQueue>,
}

impl IpcRouterInner {
    const fn new() -> Self {
        Self {
            next_ep: 1,
            endpoints: Vec::new(),
        }
    }
}

pub struct IpcRouter {
    inner: SpinLock<IpcRouterInner>,
}

impl IpcRouter {
    pub const fn new() -> Self {
        Self {
            inner: SpinLock::new(IpcRouterInner::new()),
        }
    }

    /// Creates a new IPC endpoint and mints a full-rights capability for it.
    pub fn create_endpoint(&self) -> (EndpointId, CapId) {
        let mut guard = self.inner.lock();
        let id = EndpointId(guard.next_ep);
        guard.next_ep += 1;
        guard.endpoints.push(EndpointQueue {
            id,
            messages: VecDeque::new(),
        });
        drop(guard);

        let cap = CAPS.mint(
            ObjectKind::Endpoint,
            id.0 as u64,
            Rights::IPC_SEND
                .union(Rights::IPC_RECV)
                .union(Rights::GRANT)
                .union(Rights::REVOKE),
        );
        (id, cap)
    }

    pub fn send(&self, cap_id: CapId, dst: EndpointId, msg: IpcMessage) -> Result<(), IpcError> {
        let entry = CAPS.check(cap_id, Rights::IPC_SEND).map_err(IpcError::Cap)?;
        if entry.kind != ObjectKind::Endpoint || entry.object_id != dst.0 as u64 {
            return Err(IpcError::WrongObjectKind);
        }

        if let Some(dcap) = msg.delegated_cap {
            CAPS.check(dcap, Rights::GRANT)
                .map_err(IpcError::InvalidDelegatedCap)?;
        }

        let mut guard = self.inner.lock();
        let ep = guard
            .endpoints
            .iter_mut()
            .find(|e| e.id == dst)
            .ok_or(IpcError::EndpointNotFound)?;
        if ep.messages.len() >= MAX_QUEUE_LEN {
            return Err(IpcError::QueueFull);
        }
        ep.messages.push_back(msg);
        Ok(())
    }

    pub fn recv(&self, cap_id: CapId, ep: EndpointId) -> Result<IpcMessage, IpcError> {
        let entry = CAPS.check(cap_id, Rights::IPC_RECV).map_err(IpcError::Cap)?;
        if entry.kind != ObjectKind::Endpoint || entry.object_id != ep.0 as u64 {
            return Err(IpcError::WrongObjectKind);
        }

        let mut guard = self.inner.lock();
        let queue = guard
            .endpoints
            .iter_mut()
            .find(|e| e.id == ep)
            .ok_or(IpcError::EndpointNotFound)?;
        queue.messages.pop_front().ok_or(IpcError::QueueEmpty)
    }

    /// Destroys an IPC endpoint queue and revokes its capability.
    pub fn destroy_endpoint(&self, cap_id: CapId, ep: EndpointId) -> Result<(), IpcError> {
        let entry = CAPS.check(cap_id, Rights::REVOKE).map_err(IpcError::Cap)?;
        if entry.kind != ObjectKind::Endpoint || entry.object_id != ep.0 as u64 {
            return Err(IpcError::WrongObjectKind);
        }

        let mut guard = self.inner.lock();
        let idx = guard
            .endpoints
            .iter()
            .position(|e| e.id == ep)
            .ok_or(IpcError::EndpointNotFound)?;
        guard.endpoints.remove(idx);
        drop(guard);

        CAPS.revoke(cap_id).map_err(IpcError::Cap)?;
        Ok(())
    }

    pub fn endpoint_count(&self) -> usize {
        self.inner.lock().endpoints.len()
    }
}

pub static IPC: IpcRouter = IpcRouter::new();
