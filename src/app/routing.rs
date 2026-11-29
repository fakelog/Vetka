//! Window routing protocol and the pending object choices for a session.

use std::collections::{HashMap, HashSet};

use super::contracts::{AppEffect, ObjectId, RequestId, SearchScope, SessionId, WindowId};

pub enum WindowCommand {
    RegisterOrigin(WindowId),
    Request(WindowRequest),
    CloseOrigin(WindowId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowRequest {
    pub origin: WindowId,
    pub target: WindowTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowTarget {
    Properties { id: ObjectId },
    BulkProperties { ids: Vec<ObjectId> },
    ObjectAction { id: ObjectId, action: ObjectAction },
    ConfirmBulkDelete { request: RequestId },
    Search { scope: SearchScope },
    ChooseObjects,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectAction {
    Rename,
    Move,
    ResetPassword,
    Delete,
    Enable,
    Disable,
    Cut,
    Copy,
    Paste,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowResult {
    ObjectsSelected {
        origin: WindowId,
        ids: Vec<ObjectId>,
    },
    Cancelled {
        origin: WindowId,
    },
}

impl WindowResult {
    fn origin(&self) -> WindowId {
        match self {
            Self::ObjectsSelected { origin, .. } | Self::Cancelled { origin } => *origin,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowRouteId {
    pub session_id: SessionId,
    pub request_id: RequestId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowRoute {
    pub id: WindowRouteId,
    pub request: WindowRequest,
}

#[derive(Default)]
pub(super) struct WindowRoutes {
    origins: HashSet<WindowId>,
    pending_choices: HashMap<WindowRouteId, WindowId>,
}

impl WindowRoutes {
    pub(super) fn register(&mut self, origin: WindowId) {
        self.origins.insert(origin);
    }

    pub(super) fn open(&mut self, route: WindowRoute) -> Vec<AppEffect> {
        if !self.origins.contains(&route.request.origin) {
            return Vec::new();
        }
        if route.request.target == WindowTarget::ChooseObjects {
            self.pending_choices.insert(route.id, route.request.origin);
        }
        vec![AppEffect::OpenWindow(route)]
    }

    pub(super) fn close_origin(&mut self, origin: WindowId) -> Vec<AppEffect> {
        self.origins.remove(&origin);
        let mut closed = Vec::new();
        self.pending_choices.retain(|route, requester| {
            if *requester == origin {
                closed.push(*route);
                return false;
            }
            true
        });
        closed.sort_unstable_by_key(|route| route.request_id.0);
        closed
            .into_iter()
            .map(AppEffect::CloseWindowRoute)
            .collect()
    }

    pub(super) fn complete(
        &mut self,
        route: WindowRouteId,
        result: WindowResult,
    ) -> Vec<AppEffect> {
        if self.pending_choices.get(&route) != Some(&result.origin()) {
            return Vec::new();
        }
        self.pending_choices.remove(&route);
        vec![
            AppEffect::CloseWindowRoute(route),
            AppEffect::WindowResult { route, result },
        ]
    }
}
