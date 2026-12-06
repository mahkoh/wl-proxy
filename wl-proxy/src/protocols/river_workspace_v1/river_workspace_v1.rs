//! a window management workspace
//!
//! A workspace is a group of windows with a user-facing name and exposed to
//! ext-workspace-v1 clients. The window manager may also convey further information
//! to ext-workspace-v1 clients such as active/urgent/hidden states and
//! workspace coordinates.
//!
//! See also ext_workspace_handle_v1.

use crate::protocol_helpers::prelude::*;
use super::super::all_types::*;

/// A river_workspace_v1 object.
///
/// See the documentation of [the module][self] for the interface description.
pub struct RiverWorkspaceV1 {
    core: ObjectCore,
    handler: HandlerHolder<dyn RiverWorkspaceV1Handler>,
}

struct DefaultHandler;

impl RiverWorkspaceV1Handler for DefaultHandler { }

impl ConcreteObject for RiverWorkspaceV1 {
    const XML_VERSION: u32 = 1;
    const INTERFACE: ObjectInterface = ObjectInterface::RiverWorkspaceV1;
    const INTERFACE_NAME: &str = "river_workspace_v1";
}

impl RiverWorkspaceV1 {
    /// Sets a new handler.
    pub fn set_handler(&self, handler: impl RiverWorkspaceV1Handler) {
        self.set_boxed_handler(Box::new(handler));
    }

    /// Sets a new, already boxed handler.
    pub fn set_boxed_handler(&self, handler: Box<dyn RiverWorkspaceV1Handler>) {
        if self.core.state.destroyed.get() {
            return;
        }
        self.handler.set(Some(handler));
    }
}

impl Debug for RiverWorkspaceV1 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RiverWorkspaceV1")
            .field("server_obj_id", &self.core.server_obj_id.get())
            .field("client_id", &self.core.client_id.get())
            .field("client_obj_id", &self.core.client_obj_id.get())
            .finish()
    }
}

impl RiverWorkspaceV1 {
    /// Since when the destroy message is available.
    pub const MSG__DESTROY__SINCE: u32 = 1;

    /// destroy the river_workspace_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_v1 object, that the workspace no longer exists, and that
    /// the corresponding ext_workspace_handle_v1 should be removed by the
    /// compositor.
    ///
    /// After this request is made, the river_workspace_v1 object is inert and
    /// all further requests are ignored except destroy.
    ///
    /// The resulting ext-workspace-v1 changes are applied with the next manage
    /// sequence.
    #[inline]
    pub fn try_send_destroy(
        &self,
    ) -> Result<(), ObjectError> {
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_v1#{}.destroy()\n", id);
                state.log(args);
            }
            log(&self.core.state, id);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            0,
        ]);
        self.core.handle_server_destroy();
        Ok(())
    }

    /// destroy the river_workspace_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_v1 object, that the workspace no longer exists, and that
    /// the corresponding ext_workspace_handle_v1 should be removed by the
    /// compositor.
    ///
    /// After this request is made, the river_workspace_v1 object is inert and
    /// all further requests are ignored except destroy.
    ///
    /// The resulting ext-workspace-v1 changes are applied with the next manage
    /// sequence.
    #[inline]
    pub fn send_destroy(
        &self,
    ) {
        let res = self.try_send_destroy(
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.destroy", &e);
        }
    }

    /// Since when the assign message is available.
    pub const MSG__ASSIGN__SINCE: u32 = 1;

    /// update workspace group assignment
    ///
    /// Assign the workspace to a different workspace group. Workspaces are only
    /// part of a single group at a time and this request removes the workspaces
    /// from its previous group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `group`:
    #[inline]
    pub fn try_send_assign(
        &self,
        group: &Rc<RiverWorkspaceGroupV1>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            group,
        );
        let arg0 = arg0.core();
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        let arg0_id = match arg0.server_obj_id.get() {
            None => return Err(ObjectError(ObjectErrorKind::ArgNoServerId("group"))),
            Some(id) => id,
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_v1#{}.assign(group: river_workspace_group_v1#{})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0_id);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            1,
            arg0_id,
        ]);
        Ok(())
    }

    /// update workspace group assignment
    ///
    /// Assign the workspace to a different workspace group. Workspaces are only
    /// part of a single group at a time and this request removes the workspaces
    /// from its previous group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `group`:
    #[inline]
    pub fn send_assign(
        &self,
        group: &Rc<RiverWorkspaceGroupV1>,
    ) {
        let res = self.try_send_assign(
            group,
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.assign", &e);
        }
    }

    /// Since when the set_name message is available.
    pub const MSG__SET_NAME__SINCE: u32 = 1;

    /// set the user-facing workspace name
    ///
    /// The name must be human-readable and is user-facing but is not required
    /// to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `name`:
    #[inline]
    pub fn try_send_set_name(
        &self,
        name: &str,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            name,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: &str) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_v1#{}.set_name(name: {:?})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            2,
        ]);
        fmt.string(arg0);
        Ok(())
    }

    /// set the user-facing workspace name
    ///
    /// The name must be human-readable and is user-facing but is not required
    /// to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `name`:
    #[inline]
    pub fn send_set_name(
        &self,
        name: &str,
    ) {
        let res = self.try_send_set_name(
            name,
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.set_name", &e);
        }
    }

    /// Since when the set_coordinates message is available.
    pub const MSG__SET_COORDINATES__SINCE: u32 = 1;

    /// set workspace coordinates
    ///
    /// This event is used to organize workspaces into an N-dimensional grid
    /// within a workspace group. If supported, this request should be made as
    /// part of the manage sequence in which the workspace is created and made
    /// again whenever the coordinates of the workspace change.
    ///
    /// If the window manager arranges workspaces sequentially but not
    /// spatially, this request should be made with 1D coordinates corresponding
    /// to the workspace numbers/order.
    ///
    /// Window managers should not send this event if they arrange
    /// workspaces neither spatially nor sequentially.
    ///
    /// An empty coordinates array indicates that the window manager no longer
    /// arranges workspaces spatially or sequentially.
    ///
    /// The coordinates array is an ordered array of unsigned 32-bit integers.
    /// By convention, the first integer in the array is the X coordinate,
    /// the second integer the Y coordinate, etc. The window manager may use
    /// an arbitrary number of dimensions indicated by the length of the array.
    ///
    /// Within a workspace group, workspaces must have unique coordinates of the
    /// same dimension.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `coordinates`:
    #[inline]
    pub fn try_send_set_coordinates(
        &self,
        coordinates: &[u8],
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            coordinates,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: &[u8]) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_v1#{}.set_coordinates(coordinates: {})\n", id, debug_array(arg0));
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            3,
        ]);
        fmt.array(arg0);
        Ok(())
    }

    /// set workspace coordinates
    ///
    /// This event is used to organize workspaces into an N-dimensional grid
    /// within a workspace group. If supported, this request should be made as
    /// part of the manage sequence in which the workspace is created and made
    /// again whenever the coordinates of the workspace change.
    ///
    /// If the window manager arranges workspaces sequentially but not
    /// spatially, this request should be made with 1D coordinates corresponding
    /// to the workspace numbers/order.
    ///
    /// Window managers should not send this event if they arrange
    /// workspaces neither spatially nor sequentially.
    ///
    /// An empty coordinates array indicates that the window manager no longer
    /// arranges workspaces spatially or sequentially.
    ///
    /// The coordinates array is an ordered array of unsigned 32-bit integers.
    /// By convention, the first integer in the array is the X coordinate,
    /// the second integer the Y coordinate, etc. The window manager may use
    /// an arbitrary number of dimensions indicated by the length of the array.
    ///
    /// Within a workspace group, workspaces must have unique coordinates of the
    /// same dimension.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `coordinates`:
    #[inline]
    pub fn send_set_coordinates(
        &self,
        coordinates: &[u8],
    ) {
        let res = self.try_send_set_coordinates(
            coordinates,
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.set_coordinates", &e);
        }
    }

    /// Since when the set_state message is available.
    pub const MSG__SET_STATE__SINCE: u32 = 1;

    /// set new workspace state
    ///
    /// Set the new workspace state. If this request is never made, the state is
    /// river_workspace_v1.state.default.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `state`: new state
    #[inline]
    pub fn try_send_set_state(
        &self,
        state: RiverWorkspaceV1State,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            state,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: RiverWorkspaceV1State) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_v1#{}.set_state(state: {:?})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            4,
            arg0.0,
        ]);
        Ok(())
    }

    /// set new workspace state
    ///
    /// Set the new workspace state. If this request is never made, the state is
    /// river_workspace_v1.state.default.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `state`: new state
    #[inline]
    pub fn send_set_state(
        &self,
        state: RiverWorkspaceV1State,
    ) {
        let res = self.try_send_set_state(
            state,
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.set_state", &e);
        }
    }

    /// Since when the set_capabilities message is available.
    pub const MSG__SET_CAPABILITIES__SINCE: u32 = 1;

    /// set capabilities of the workspace
    ///
    /// Set the new capabilities of the workspace.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `capabilities`: new capabilities
    #[inline]
    pub fn try_send_set_capabilities(
        &self,
        capabilities: RiverWorkspaceV1Capabilities,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            capabilities,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: RiverWorkspaceV1Capabilities) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_v1#{}.set_capabilities(capabilities: {:?})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            5,
            arg0.0,
        ]);
        Ok(())
    }

    /// set capabilities of the workspace
    ///
    /// Set the new capabilities of the workspace.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `capabilities`: new capabilities
    #[inline]
    pub fn send_set_capabilities(
        &self,
        capabilities: RiverWorkspaceV1Capabilities,
    ) {
        let res = self.try_send_set_capabilities(
            capabilities,
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.set_capabilities", &e);
        }
    }

    /// Since when the activate_requested message is available.
    pub const MSG__ACTIVATE_REQUESTED__SINCE: u32 = 1;

    /// workspace activation requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be activated.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    pub fn try_send_activate_requested(
        &self,
    ) -> Result<(), ObjectError> {
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= river_workspace_v1#{}.activate_requested()\n", client_id, id);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id);
        }
        let endpoint = &client.endpoint;
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, Some(client));
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            0,
        ]);
        Ok(())
    }

    /// workspace activation requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be activated.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    pub fn send_activate_requested(
        &self,
    ) {
        let res = self.try_send_activate_requested(
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.activate_requested", &e);
        }
    }

    /// Since when the deactivate_requested message is available.
    pub const MSG__DEACTIVATE_REQUESTED__SINCE: u32 = 1;

    /// workspace deactivation requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be deactivated.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    pub fn try_send_deactivate_requested(
        &self,
    ) -> Result<(), ObjectError> {
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= river_workspace_v1#{}.deactivate_requested()\n", client_id, id);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id);
        }
        let endpoint = &client.endpoint;
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, Some(client));
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            1,
        ]);
        Ok(())
    }

    /// workspace deactivation requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be deactivated.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    pub fn send_deactivate_requested(
        &self,
    ) {
        let res = self.try_send_deactivate_requested(
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.deactivate_requested", &e);
        }
    }

    /// Since when the assign_requested message is available.
    pub const MSG__ASSIGN_REQUESTED__SINCE: u32 = 1;

    /// workspace assignment requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be assigned to a
    /// given workspace group.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    ///
    /// # Arguments
    ///
    /// - `group`: the requested workspace group
    #[inline]
    pub fn try_send_assign_requested(
        &self,
        group: &Rc<RiverWorkspaceGroupV1>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            group,
        );
        let arg0 = arg0.core();
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        if arg0.client_id.get() != Some(client.endpoint.id) {
            return Err(ObjectError(ObjectErrorKind::ArgNoClientId("group", client.endpoint.id)));
        }
        let arg0_id = arg0.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= river_workspace_v1#{}.assign_requested(group: river_workspace_group_v1#{})\n", client_id, id, arg0);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id, arg0_id);
        }
        let endpoint = &client.endpoint;
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, Some(client));
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            2,
            arg0_id,
        ]);
        Ok(())
    }

    /// workspace assignment requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be assigned to a
    /// given workspace group.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    ///
    /// # Arguments
    ///
    /// - `group`: the requested workspace group
    #[inline]
    pub fn send_assign_requested(
        &self,
        group: &Rc<RiverWorkspaceGroupV1>,
    ) {
        let res = self.try_send_assign_requested(
            group,
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.assign_requested", &e);
        }
    }

    /// Since when the remove_requested message is available.
    pub const MSG__REMOVE_REQUESTED__SINCE: u32 = 1;

    /// workspace removal requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be removed.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    pub fn try_send_remove_requested(
        &self,
    ) -> Result<(), ObjectError> {
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= river_workspace_v1#{}.remove_requested()\n", client_id, id);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id);
        }
        let endpoint = &client.endpoint;
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, Some(client));
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            3,
        ]);
        Ok(())
    }

    /// workspace removal requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be removed.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    pub fn send_remove_requested(
        &self,
    ) {
        let res = self.try_send_remove_requested(
        );
        if let Err(e) = res {
            log_send("river_workspace_v1.remove_requested", &e);
        }
    }
}

/// A message handler for [`RiverWorkspaceV1`] proxies.
pub trait RiverWorkspaceV1Handler: Any {
    /// Event handler for wl_display.delete_id messages deleting the ID of this object.
    ///
    /// The default handler forwards the event to the client, if any.
    #[inline]
    fn delete_id(&mut self, slf: &Rc<RiverWorkspaceV1>) {
        slf.core.delete_id();
    }

    /// destroy the river_workspace_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_v1 object, that the workspace no longer exists, and that
    /// the corresponding ext_workspace_handle_v1 should be removed by the
    /// compositor.
    ///
    /// After this request is made, the river_workspace_v1 object is inert and
    /// all further requests are ignored except destroy.
    ///
    /// The resulting ext-workspace-v1 changes are applied with the next manage
    /// sequence.
    #[inline]
    fn handle_destroy(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_destroy(
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.destroy", &e);
        }
    }

    /// update workspace group assignment
    ///
    /// Assign the workspace to a different workspace group. Workspaces are only
    /// part of a single group at a time and this request removes the workspaces
    /// from its previous group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `group`:
    ///
    /// All borrowed proxies passed to this function are guaranteed to be
    /// immutable and non-null.
    #[inline]
    fn handle_assign(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
        group: &Rc<RiverWorkspaceGroupV1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_assign(
            group,
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.assign", &e);
        }
    }

    /// set the user-facing workspace name
    ///
    /// The name must be human-readable and is user-facing but is not required
    /// to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `name`:
    #[inline]
    fn handle_set_name(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
        name: &str,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_name(
            name,
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.set_name", &e);
        }
    }

    /// set workspace coordinates
    ///
    /// This event is used to organize workspaces into an N-dimensional grid
    /// within a workspace group. If supported, this request should be made as
    /// part of the manage sequence in which the workspace is created and made
    /// again whenever the coordinates of the workspace change.
    ///
    /// If the window manager arranges workspaces sequentially but not
    /// spatially, this request should be made with 1D coordinates corresponding
    /// to the workspace numbers/order.
    ///
    /// Window managers should not send this event if they arrange
    /// workspaces neither spatially nor sequentially.
    ///
    /// An empty coordinates array indicates that the window manager no longer
    /// arranges workspaces spatially or sequentially.
    ///
    /// The coordinates array is an ordered array of unsigned 32-bit integers.
    /// By convention, the first integer in the array is the X coordinate,
    /// the second integer the Y coordinate, etc. The window manager may use
    /// an arbitrary number of dimensions indicated by the length of the array.
    ///
    /// Within a workspace group, workspaces must have unique coordinates of the
    /// same dimension.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `coordinates`:
    #[inline]
    fn handle_set_coordinates(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
        coordinates: &[u8],
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_coordinates(
            coordinates,
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.set_coordinates", &e);
        }
    }

    /// set new workspace state
    ///
    /// Set the new workspace state. If this request is never made, the state is
    /// river_workspace_v1.state.default.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `state`: new state
    #[inline]
    fn handle_set_state(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
        state: RiverWorkspaceV1State,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_state(
            state,
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.set_state", &e);
        }
    }

    /// set capabilities of the workspace
    ///
    /// Set the new capabilities of the workspace.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `capabilities`: new capabilities
    #[inline]
    fn handle_set_capabilities(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
        capabilities: RiverWorkspaceV1Capabilities,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_capabilities(
            capabilities,
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.set_capabilities", &e);
        }
    }

    /// workspace activation requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be activated.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    fn handle_activate_requested(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_activate_requested(
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.activate_requested", &e);
        }
    }

    /// workspace deactivation requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be deactivated.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    fn handle_deactivate_requested(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_deactivate_requested(
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.deactivate_requested", &e);
        }
    }

    /// workspace assignment requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be assigned to a
    /// given workspace group.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    ///
    /// # Arguments
    ///
    /// - `group`: the requested workspace group
    ///
    /// All borrowed proxies passed to this function are guaranteed to be
    /// immutable and non-null.
    #[inline]
    fn handle_assign_requested(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
        group: &Rc<RiverWorkspaceGroupV1>,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        if let Some(client_id) = slf.core.client_id.get() {
            if let Some(client_id_2) = group.core().client_id.get() {
                if client_id != client_id_2 {
                    return;
                }
            }
        }
        let res = slf.try_send_assign_requested(
            group,
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.assign_requested", &e);
        }
    }

    /// workspace removal requested
    ///
    /// An ext-workspace-v1 client requested that the workspace be removed.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    #[inline]
    fn handle_remove_requested(
        &mut self,
        slf: &Rc<RiverWorkspaceV1>,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_remove_requested(
        );
        if let Err(e) = res {
            log_forward("river_workspace_v1.remove_requested", &e);
        }
    }
}

impl ObjectPrivate for RiverWorkspaceV1 {
    fn new(state: &Rc<State>, version: u32) -> Rc<Self> {
        Rc::<Self>::new_cyclic(|slf| Self {
            core: ObjectCore::new(state, slf.clone(), ObjectInterface::RiverWorkspaceV1, version),
            handler: Default::default(),
        })
    }

    fn delete_id(self: Rc<Self>) -> Result<(), (ObjectError, Rc<dyn Object>)> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err((ObjectError(ObjectErrorKind::HandlerBorrowed), self));
        };
        if let Some(handler) = &mut *handler {
            handler.delete_id(&self);
        } else {
            self.core.delete_id();
        }
        Ok(())
    }

    fn handle_request(self: Rc<Self>, client: &Rc<Client>, msg: &[u32], fds: &mut VecDeque<Rc<OwnedFd>>) -> Result<(), ObjectError> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err(ObjectError(ObjectErrorKind::HandlerBorrowed));
        };
        let handler = &mut *handler;
        match msg[1] & 0xffff {
            0 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_v1#{}.destroy()\n", client_id, id);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0]);
                }
                self.core.handle_client_destroy();
                if let Some(handler) = handler {
                    (**handler).handle_destroy(&self);
                } else {
                    DefaultHandler.handle_destroy(&self);
                }
            }
            1 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_v1#{}.assign(group: river_workspace_group_v1#{})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                let arg0_id = arg0;
                let Some(arg0) = client.endpoint.lookup(arg0_id) else {
                    return Err(ObjectError(ObjectErrorKind::NoClientObject(client.endpoint.id, arg0_id)));
                };
                let Ok(arg0) = (arg0 as Rc<dyn Any>).downcast::<RiverWorkspaceGroupV1>() else {
                    let o = client.endpoint.lookup(arg0_id).unwrap();
                    return Err(ObjectError(ObjectErrorKind::WrongObjectType("group", o.core().interface, ObjectInterface::RiverWorkspaceGroupV1)));
                };
                let arg0 = &arg0;
                if let Some(handler) = handler {
                    (**handler).handle_assign(&self, arg0);
                } else {
                    DefaultHandler.handle_assign(&self, arg0);
                }
            }
            2 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_string::<NonNullString>(msg, offset, "name")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: &str) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_v1#{}.set_name(name: {:?})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_set_name(&self, arg0);
                } else {
                    DefaultHandler.handle_set_name(&self, arg0);
                }
            }
            3 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_array(msg, offset, "coordinates")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: &[u8]) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_v1#{}.set_coordinates(coordinates: {})\n", client_id, id, debug_array(arg0));
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_set_coordinates(&self, arg0);
                } else {
                    DefaultHandler.handle_set_coordinates(&self, arg0);
                }
            }
            4 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                let arg0 = RiverWorkspaceV1State(arg0);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: RiverWorkspaceV1State) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_v1#{}.set_state(state: {:?})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_set_state(&self, arg0);
                } else {
                    DefaultHandler.handle_set_state(&self, arg0);
                }
            }
            5 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                let arg0 = RiverWorkspaceV1Capabilities(arg0);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: RiverWorkspaceV1Capabilities) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_v1#{}.set_capabilities(capabilities: {:?})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_set_capabilities(&self, arg0);
                } else {
                    DefaultHandler.handle_set_capabilities(&self, arg0);
                }
            }
            n => {
                let _ = client;
                let _ = msg;
                let _ = fds;
                let _ = handler;
                return Err(ObjectError(ObjectErrorKind::UnknownMessageId(n)));
            }
        }
        Ok(())
    }

    fn handle_event(self: Rc<Self>, server: &Endpoint, msg: &[u32], fds: &mut VecDeque<Rc<OwnedFd>>) -> Result<(), ObjectError> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err(ObjectError(ObjectErrorKind::HandlerBorrowed));
        };
        let handler = &mut *handler;
        match msg[1] & 0xffff {
            0 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> river_workspace_v1#{}.activate_requested()\n", id);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0]);
                }
                if let Some(handler) = handler {
                    (**handler).handle_activate_requested(&self);
                } else {
                    DefaultHandler.handle_activate_requested(&self);
                }
            }
            1 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> river_workspace_v1#{}.deactivate_requested()\n", id);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0]);
                }
                if let Some(handler) = handler {
                    (**handler).handle_deactivate_requested(&self);
                } else {
                    DefaultHandler.handle_deactivate_requested(&self);
                }
            }
            2 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> river_workspace_v1#{}.assign_requested(group: river_workspace_group_v1#{})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                let arg0_id = arg0;
                let Some(arg0) = server.lookup(arg0_id) else {
                    return Err(ObjectError(ObjectErrorKind::NoServerObject(arg0_id)));
                };
                let Ok(arg0) = (arg0 as Rc<dyn Any>).downcast::<RiverWorkspaceGroupV1>() else {
                    let o = server.lookup(arg0_id).unwrap();
                    return Err(ObjectError(ObjectErrorKind::WrongObjectType("group", o.core().interface, ObjectInterface::RiverWorkspaceGroupV1)));
                };
                let arg0 = &arg0;
                if let Some(handler) = handler {
                    (**handler).handle_assign_requested(&self, arg0);
                } else {
                    DefaultHandler.handle_assign_requested(&self, arg0);
                }
            }
            3 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> river_workspace_v1#{}.remove_requested()\n", id);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0]);
                }
                if let Some(handler) = handler {
                    (**handler).handle_remove_requested(&self);
                } else {
                    DefaultHandler.handle_remove_requested(&self);
                }
            }
            n => {
                let _ = server;
                let _ = msg;
                let _ = fds;
                let _ = handler;
                return Err(ObjectError(ObjectErrorKind::UnknownMessageId(n)));
            }
        }
        Ok(())
    }

    fn get_request_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "destroy",
            1 => "assign",
            2 => "set_name",
            3 => "set_coordinates",
            4 => "set_state",
            5 => "set_capabilities",
            _ => return None,
        };
        Some(name)
    }

    fn get_event_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "activate_requested",
            1 => "deactivate_requested",
            2 => "assign_requested",
            3 => "remove_requested",
            _ => return None,
        };
        Some(name)
    }

    fn create_zombie(&self) -> Rc<dyn Object> {
        let slf = Self::new(&self.core.state, self.core.version);
        slf.core.make_zombie();
        slf
    }
}

impl Object for RiverWorkspaceV1 {
    fn core(&self) -> &ObjectCore {
        &self.core
    }

    fn unset_handler(&self) {
        self.handler.set(None);
    }

    fn get_handler_any_ref(&self) -> Result<HandlerRef<'_, dyn Any>, HandlerAccessError> {
        let borrowed = self.handler.try_borrow().ok_or(HandlerAccessError::AlreadyBorrowed)?;
        if borrowed.is_none() {
            return Err(HandlerAccessError::NoHandler);
        }
        Ok(HandlerRef::map(borrowed, |handler| &**handler.as_ref().unwrap() as &dyn Any))
    }

    fn get_handler_any_mut(&self) -> Result<HandlerMut<'_, dyn Any>, HandlerAccessError> {
        let borrowed = self.handler.try_borrow_mut().ok_or(HandlerAccessError::AlreadyBorrowed)?;
        if borrowed.is_none() {
            return Err(HandlerAccessError::NoHandler);
        }
        Ok(HandlerMut::map(borrowed, |handler| &mut **handler.as_mut().unwrap() as &mut dyn Any))
    }
}

impl RiverWorkspaceV1 {
    /// Since when the error.invalid_coordinates enum variant is available.
    pub const ENM__ERROR_INVALID_COORDINATES__SINCE: u32 = 1;

    /// Since when the state.default enum variant is available.
    pub const ENM__STATE_DEFAULT__SINCE: u32 = 1;
    /// Since when the state.active enum variant is available.
    pub const ENM__STATE_ACTIVE__SINCE: u32 = 1;
    /// Since when the state.urgent enum variant is available.
    pub const ENM__STATE_URGENT__SINCE: u32 = 1;
    /// Since when the state.hidden enum variant is available.
    pub const ENM__STATE_HIDDEN__SINCE: u32 = 1;

    /// Since when the capabilities.activate enum variant is available.
    pub const ENM__CAPABILITIES_ACTIVATE__SINCE: u32 = 1;
    /// Since when the capabilities.deactivate enum variant is available.
    pub const ENM__CAPABILITIES_DEACTIVATE__SINCE: u32 = 1;
    /// Since when the capabilities.remove enum variant is available.
    pub const ENM__CAPABILITIES_REMOVE__SINCE: u32 = 1;
    /// Since when the capabilities.assign enum variant is available.
    pub const ENM__CAPABILITIES_ASSIGN__SINCE: u32 = 1;
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct RiverWorkspaceV1Error(pub u32);

impl RiverWorkspaceV1Error {
    pub const INVALID_COORDINATES: Self = Self(0);
}

impl Debug for RiverWorkspaceV1Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::INVALID_COORDINATES => "INVALID_COORDINATES",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[derive(Default)]
pub struct RiverWorkspaceV1State(pub u32);

/// An iterator over the set bits in a [`RiverWorkspaceV1State`].
///
/// You can construct this with the `IntoIterator` implementation of `RiverWorkspaceV1State`.
#[derive(Clone, Debug)]
pub struct RiverWorkspaceV1StateIter(pub u32);

impl RiverWorkspaceV1State {
    /// default state
    pub const DEFAULT: Self = Self(0);

    /// the workspace is active
    pub const ACTIVE: Self = Self(1);

    /// the workspace requests attention
    pub const URGENT: Self = Self(2);

    /// the workspace is hidden
    ///
    /// The workspace is not visible in its workspace group, and clients
    /// attempting to visualize the window manager workspace state should not
    /// display it.
    pub const HIDDEN: Self = Self(4);
}

impl RiverWorkspaceV1State {
    #[inline]
    pub const fn empty() -> Self {
        Self(0)
    }

    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline]
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    #[inline]
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    #[inline]
    pub const fn insert(&mut self, other: Self) {
        *self = self.union(other);
    }

    #[inline]
    pub const fn remove(&mut self, other: Self) {
        *self = self.difference(other);
    }

    #[inline]
    pub const fn toggle(&mut self, other: Self) {
        *self = self.symmetric_difference(other);
    }

    #[inline]
    pub const fn set(&mut self, other: Self, value: bool) {
        if value {
            self.insert(other);
        } else {
            self.remove(other);
        }
    }

    #[inline]
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    #[inline]
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[inline]
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    #[inline]
    #[must_use]
    pub const fn complement(self) -> Self {
        Self(!self.0)
    }

    #[inline]
    #[must_use]
    pub const fn symmetric_difference(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }

    #[inline]
    pub const fn all_known() -> Self {
        #[allow(clippy::eq_op, clippy::identity_op)]
        Self(0 | 0 | 1 | 2 | 4)
    }
}

impl Iterator for RiverWorkspaceV1StateIter {
    type Item = RiverWorkspaceV1State;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let bit = 1 << self.0.trailing_zeros();
        self.0 &= !bit;
        Some(RiverWorkspaceV1State(bit))
    }
}

impl IntoIterator for RiverWorkspaceV1State {
    type Item = RiverWorkspaceV1State;
    type IntoIter = RiverWorkspaceV1StateIter;

    fn into_iter(self) -> Self::IntoIter {
        RiverWorkspaceV1StateIter(self.0)
    }
}

impl BitAnd for RiverWorkspaceV1State {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersection(rhs)
    }
}

impl BitAndAssign for RiverWorkspaceV1State {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = self.intersection(rhs);
    }
}

impl BitOr for RiverWorkspaceV1State {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl BitOrAssign for RiverWorkspaceV1State {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.union(rhs);
    }
}

impl BitXor for RiverWorkspaceV1State {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        self.symmetric_difference(rhs)
    }
}

impl BitXorAssign for RiverWorkspaceV1State {
    fn bitxor_assign(&mut self, rhs: Self) {
        *self = self.symmetric_difference(rhs);
    }
}

impl Sub for RiverWorkspaceV1State {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.difference(rhs)
    }
}

impl SubAssign for RiverWorkspaceV1State {
    fn sub_assign(&mut self, rhs: Self) {
        *self = self.difference(rhs);
    }
}

impl Not for RiverWorkspaceV1State {
    type Output = Self;

    fn not(self) -> Self::Output {
        self.complement()
    }
}

impl Debug for RiverWorkspaceV1State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut v = self.0;
        let mut first = true;
        if v & 1 == 1 {
            v &= !1;
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            f.write_str("ACTIVE")?;
        }
        if v & 2 == 2 {
            v &= !2;
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            f.write_str("URGENT")?;
        }
        if v & 4 == 4 {
            v &= !4;
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            f.write_str("HIDDEN")?;
        }
        if v != 0 {
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            write!(f, "0x{v:032x}")?;
        }
        if first {
            f.write_str("DEFAULT")?;
        }
        Ok(())
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[derive(Default)]
pub struct RiverWorkspaceV1Capabilities(pub u32);

/// An iterator over the set bits in a [`RiverWorkspaceV1Capabilities`].
///
/// You can construct this with the `IntoIterator` implementation of `RiverWorkspaceV1Capabilities`.
#[derive(Clone, Debug)]
pub struct RiverWorkspaceV1CapabilitiesIter(pub u32);

impl RiverWorkspaceV1Capabilities {
    /// allow ext_workspace_handle_v1.activate requests
    pub const ACTIVATE: Self = Self(1);

    /// allow ext_workspace_handle_v1.deactivate requests
    pub const DEACTIVATE: Self = Self(2);

    /// allow ext_workspace_handle_v1.remove requests
    pub const REMOVE: Self = Self(4);

    /// allow ext_workspace_handle_v1.assign requests
    pub const ASSIGN: Self = Self(8);
}

impl RiverWorkspaceV1Capabilities {
    #[inline]
    pub const fn empty() -> Self {
        Self(0)
    }

    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline]
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    #[inline]
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    #[inline]
    pub const fn insert(&mut self, other: Self) {
        *self = self.union(other);
    }

    #[inline]
    pub const fn remove(&mut self, other: Self) {
        *self = self.difference(other);
    }

    #[inline]
    pub const fn toggle(&mut self, other: Self) {
        *self = self.symmetric_difference(other);
    }

    #[inline]
    pub const fn set(&mut self, other: Self, value: bool) {
        if value {
            self.insert(other);
        } else {
            self.remove(other);
        }
    }

    #[inline]
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    #[inline]
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[inline]
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    #[inline]
    #[must_use]
    pub const fn complement(self) -> Self {
        Self(!self.0)
    }

    #[inline]
    #[must_use]
    pub const fn symmetric_difference(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }

    #[inline]
    pub const fn all_known() -> Self {
        #[allow(clippy::eq_op, clippy::identity_op)]
        Self(0 | 1 | 2 | 4 | 8)
    }
}

impl Iterator for RiverWorkspaceV1CapabilitiesIter {
    type Item = RiverWorkspaceV1Capabilities;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let bit = 1 << self.0.trailing_zeros();
        self.0 &= !bit;
        Some(RiverWorkspaceV1Capabilities(bit))
    }
}

impl IntoIterator for RiverWorkspaceV1Capabilities {
    type Item = RiverWorkspaceV1Capabilities;
    type IntoIter = RiverWorkspaceV1CapabilitiesIter;

    fn into_iter(self) -> Self::IntoIter {
        RiverWorkspaceV1CapabilitiesIter(self.0)
    }
}

impl BitAnd for RiverWorkspaceV1Capabilities {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersection(rhs)
    }
}

impl BitAndAssign for RiverWorkspaceV1Capabilities {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = self.intersection(rhs);
    }
}

impl BitOr for RiverWorkspaceV1Capabilities {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl BitOrAssign for RiverWorkspaceV1Capabilities {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.union(rhs);
    }
}

impl BitXor for RiverWorkspaceV1Capabilities {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        self.symmetric_difference(rhs)
    }
}

impl BitXorAssign for RiverWorkspaceV1Capabilities {
    fn bitxor_assign(&mut self, rhs: Self) {
        *self = self.symmetric_difference(rhs);
    }
}

impl Sub for RiverWorkspaceV1Capabilities {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.difference(rhs)
    }
}

impl SubAssign for RiverWorkspaceV1Capabilities {
    fn sub_assign(&mut self, rhs: Self) {
        *self = self.difference(rhs);
    }
}

impl Not for RiverWorkspaceV1Capabilities {
    type Output = Self;

    fn not(self) -> Self::Output {
        self.complement()
    }
}

impl Debug for RiverWorkspaceV1Capabilities {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut v = self.0;
        let mut first = true;
        if v & 1 == 1 {
            v &= !1;
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            f.write_str("ACTIVATE")?;
        }
        if v & 2 == 2 {
            v &= !2;
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            f.write_str("DEACTIVATE")?;
        }
        if v & 4 == 4 {
            v &= !4;
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            f.write_str("REMOVE")?;
        }
        if v & 8 == 8 {
            v &= !8;
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            f.write_str("ASSIGN")?;
        }
        if v != 0 {
            if first {
                first = false;
            } else {
                f.write_str(" | ")?;
            }
            write!(f, "0x{v:032x}")?;
        }
        if first {
            f.write_str("0")?;
        }
        Ok(())
    }
}
