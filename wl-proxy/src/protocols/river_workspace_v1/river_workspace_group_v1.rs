//! a set of workspaces associated with a set of outputs
//!
//! A workspace group has a set of member workspaces and a set of associated
//! outputs.
//!
//! For example, a window manager with a set of workspaces for each output may
//! advertise a separate workspace group and set of workspaces for each output
//! while a window manager in which workspaces span all outputs may only
//! advertise a single workspace group for all outputs and workspaces.
//!
//! See also ext_workspace_group_handle_v1.

use crate::protocol_helpers::prelude::*;
use super::super::all_types::*;

/// A river_workspace_group_v1 object.
///
/// See the documentation of [the module][self] for the interface description.
pub struct RiverWorkspaceGroupV1 {
    core: ObjectCore,
    handler: HandlerHolder<dyn RiverWorkspaceGroupV1Handler>,
}

struct DefaultHandler;

impl RiverWorkspaceGroupV1Handler for DefaultHandler { }

impl ConcreteObject for RiverWorkspaceGroupV1 {
    const XML_VERSION: u32 = 1;
    const INTERFACE: ObjectInterface = ObjectInterface::RiverWorkspaceGroupV1;
    const INTERFACE_NAME: &str = "river_workspace_group_v1";
}

impl RiverWorkspaceGroupV1 {
    /// Sets a new handler.
    pub fn set_handler(&self, handler: impl RiverWorkspaceGroupV1Handler) {
        self.set_boxed_handler(Box::new(handler));
    }

    /// Sets a new, already boxed handler.
    pub fn set_boxed_handler(&self, handler: Box<dyn RiverWorkspaceGroupV1Handler>) {
        if self.core.state.destroyed.get() {
            return;
        }
        self.handler.set(Some(handler));
    }
}

impl Debug for RiverWorkspaceGroupV1 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RiverWorkspaceGroupV1")
            .field("server_obj_id", &self.core.server_obj_id.get())
            .field("client_id", &self.core.client_id.get())
            .field("client_obj_id", &self.core.client_obj_id.get())
            .finish()
    }
}

impl RiverWorkspaceGroupV1 {
    /// Since when the destroy message is available.
    pub const MSG__DESTROY__SINCE: u32 = 1;

    /// destroy the river_workspace_group_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_group_v1 object, that the workspace group no longer
    /// exists, and that the corresponding ext_workspace_group_handle_v1 should
    /// be removed by the compositor.
    ///
    /// All river_workspace_v1 objects currently assigned to the removed
    /// river_workspace_group_v1 become inert and their corresponding
    /// ext_workspace_handle_v1 objects are removed.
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
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_group_v1#{}.destroy()\n", id);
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

    /// destroy the river_workspace_group_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_group_v1 object, that the workspace group no longer
    /// exists, and that the corresponding ext_workspace_group_handle_v1 should
    /// be removed by the compositor.
    ///
    /// All river_workspace_v1 objects currently assigned to the removed
    /// river_workspace_group_v1 become inert and their corresponding
    /// ext_workspace_handle_v1 objects are removed.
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
            log_send("river_workspace_group_v1.destroy", &e);
        }
    }

    /// Since when the set_capabilities message is available.
    pub const MSG__SET_CAPABILITIES__SINCE: u32 = 1;

    /// set capabilities of the group
    ///
    /// Set the new capabilities of the group.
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
        capabilities: RiverWorkspaceGroupV1Capabilities,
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
            fn log(state: &State, id: u32, arg0: RiverWorkspaceGroupV1Capabilities) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_group_v1#{}.set_capabilities(capabilities: {:?})\n", id, arg0);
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
            1,
            arg0.0,
        ]);
        Ok(())
    }

    /// set capabilities of the group
    ///
    /// Set the new capabilities of the group.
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
        capabilities: RiverWorkspaceGroupV1Capabilities,
    ) {
        let res = self.try_send_set_capabilities(
            capabilities,
        );
        if let Err(e) = res {
            log_send("river_workspace_group_v1.set_capabilities", &e);
        }
    }

    /// Since when the output_add message is available.
    pub const MSG__OUTPUT_ADD__SINCE: u32 = 1;

    /// add an output to the group
    ///
    /// Add an output to the set of outputs associated with the group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `output`: output added
    #[inline]
    pub fn try_send_output_add(
        &self,
        output: &Rc<RiverOutputV1>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            output,
        );
        let arg0 = arg0.core();
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        let arg0_id = match arg0.server_obj_id.get() {
            None => return Err(ObjectError(ObjectErrorKind::ArgNoServerId("output"))),
            Some(id) => id,
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_group_v1#{}.output_add(output: river_output_v1#{})\n", id, arg0);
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
            2,
            arg0_id,
        ]);
        Ok(())
    }

    /// add an output to the group
    ///
    /// Add an output to the set of outputs associated with the group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `output`: output added
    #[inline]
    pub fn send_output_add(
        &self,
        output: &Rc<RiverOutputV1>,
    ) {
        let res = self.try_send_output_add(
            output,
        );
        if let Err(e) = res {
            log_send("river_workspace_group_v1.output_add", &e);
        }
    }

    /// Since when the output_remove message is available.
    pub const MSG__OUTPUT_REMOVE__SINCE: u32 = 1;

    /// remove an output from the group
    ///
    /// Remove an output from the set of outputs associated with the group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `output`: output removed
    #[inline]
    pub fn try_send_output_remove(
        &self,
        output: &Rc<RiverOutputV1>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            output,
        );
        let arg0 = arg0.core();
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        let arg0_id = match arg0.server_obj_id.get() {
            None => return Err(ObjectError(ObjectErrorKind::ArgNoServerId("output"))),
            Some(id) => id,
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_group_v1#{}.output_remove(output: river_output_v1#{})\n", id, arg0);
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
            3,
            arg0_id,
        ]);
        Ok(())
    }

    /// remove an output from the group
    ///
    /// Remove an output from the set of outputs associated with the group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `output`: output removed
    #[inline]
    pub fn send_output_remove(
        &self,
        output: &Rc<RiverOutputV1>,
    ) {
        let res = self.try_send_output_remove(
            output,
        );
        if let Err(e) = res {
            log_send("river_workspace_group_v1.output_remove", &e);
        }
    }

    /// Since when the create_workspace message is available.
    pub const MSG__CREATE_WORKSPACE__SINCE: u32 = 1;

    /// create a new workspace in the group
    ///
    /// Create a new workspace in the workspace group.
    ///
    /// The identifier argument is an optional identifier that is expected to be
    /// stable across multiple sessions and can be used by clients to store e.g.
    /// workspace preferences. If the workspace is expected to be stable across
    /// multiple sessions, the identifier argument should be set to null. The
    /// identifier is not human readable.
    ///
    /// The name argument must be human-readable and is user-facing but is not
    /// required to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `id`: new workspace
    /// - `identifier`: optional workspace id
    /// - `name`: initial workspace name
    /// - `capabilities`: initial workspace capabilities
    #[inline]
    pub fn try_send_create_workspace(
        &self,
        id: &Rc<RiverWorkspaceV1>,
        identifier: Option<&str>,
        name: &str,
        capabilities: RiverWorkspaceV1Capabilities,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
            arg1,
            arg2,
            arg3,
        ) = (
            id,
            identifier,
            name,
            capabilities,
        );
        let arg0_obj = arg0;
        let arg0 = arg0_obj.core();
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        arg0.generate_server_id(arg0_obj.clone())
            .map_err(|e| ObjectError(ObjectErrorKind::GenerateServerId("id", e)))?;
        let arg0_id = arg0.server_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32, arg1: Option<&str>, arg2: &str, arg3: RiverWorkspaceV1Capabilities) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_group_v1#{}.create_workspace(id: river_workspace_v1#{}, identifier: {:?}, name: {:?}, capabilities: {:?})\n", id, arg0, arg1, arg2, arg3);
                state.log(args);
            }
            log(&self.core.state, id, arg0_id, arg1, arg2, arg3);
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
            arg0_id,
        ]);
        if let Some(arg1) = arg1 {
            fmt.string(arg1);
        } else {
            fmt.words([0]);
        }
        fmt.string(arg2);
        fmt.words([
            arg3.0,
        ]);
        Ok(())
    }

    /// create a new workspace in the group
    ///
    /// Create a new workspace in the workspace group.
    ///
    /// The identifier argument is an optional identifier that is expected to be
    /// stable across multiple sessions and can be used by clients to store e.g.
    /// workspace preferences. If the workspace is expected to be stable across
    /// multiple sessions, the identifier argument should be set to null. The
    /// identifier is not human readable.
    ///
    /// The name argument must be human-readable and is user-facing but is not
    /// required to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `id`: new workspace
    /// - `identifier`: optional workspace id
    /// - `name`: initial workspace name
    /// - `capabilities`: initial workspace capabilities
    #[inline]
    pub fn send_create_workspace(
        &self,
        id: &Rc<RiverWorkspaceV1>,
        identifier: Option<&str>,
        name: &str,
        capabilities: RiverWorkspaceV1Capabilities,
    ) {
        let res = self.try_send_create_workspace(
            id,
            identifier,
            name,
            capabilities,
        );
        if let Err(e) = res {
            log_send("river_workspace_group_v1.create_workspace", &e);
        }
    }

    /// create a new workspace in the group
    ///
    /// Create a new workspace in the workspace group.
    ///
    /// The identifier argument is an optional identifier that is expected to be
    /// stable across multiple sessions and can be used by clients to store e.g.
    /// workspace preferences. If the workspace is expected to be stable across
    /// multiple sessions, the identifier argument should be set to null. The
    /// identifier is not human readable.
    ///
    /// The name argument must be human-readable and is user-facing but is not
    /// required to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `identifier`: optional workspace id
    /// - `name`: initial workspace name
    /// - `capabilities`: initial workspace capabilities
    #[inline]
    pub fn new_try_send_create_workspace(
        &self,
        identifier: Option<&str>,
        name: &str,
        capabilities: RiverWorkspaceV1Capabilities,
    ) -> Result<Rc<RiverWorkspaceV1>, ObjectError> {
        let id = self.core.create_child();
        self.try_send_create_workspace(
            &id,
            identifier,
            name,
            capabilities,
        )?;
        Ok(id)
    }

    /// create a new workspace in the group
    ///
    /// Create a new workspace in the workspace group.
    ///
    /// The identifier argument is an optional identifier that is expected to be
    /// stable across multiple sessions and can be used by clients to store e.g.
    /// workspace preferences. If the workspace is expected to be stable across
    /// multiple sessions, the identifier argument should be set to null. The
    /// identifier is not human readable.
    ///
    /// The name argument must be human-readable and is user-facing but is not
    /// required to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `identifier`: optional workspace id
    /// - `name`: initial workspace name
    /// - `capabilities`: initial workspace capabilities
    #[inline]
    pub fn new_send_create_workspace(
        &self,
        identifier: Option<&str>,
        name: &str,
        capabilities: RiverWorkspaceV1Capabilities,
    ) -> Rc<RiverWorkspaceV1> {
        let id = self.core.create_child();
        self.send_create_workspace(
            &id,
            identifier,
            name,
            capabilities,
        );
        id
    }

    /// Since when the create_workspace_requested message is available.
    pub const MSG__CREATE_WORKSPACE_REQUESTED__SINCE: u32 = 1;

    /// a client requested that a new workspace be created
    ///
    /// An ext-workspace-v1 client requested that a new workspace be created.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    ///
    /// # Arguments
    ///
    /// - `name`: requested workspace name
    #[inline]
    pub fn try_send_create_workspace_requested(
        &self,
        name: &str,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            name,
        );
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32, arg0: &str) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= river_workspace_group_v1#{}.create_workspace_requested(name: {:?})\n", client_id, id, arg0);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id, arg0);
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
        fmt.string(arg0);
        Ok(())
    }

    /// a client requested that a new workspace be created
    ///
    /// An ext-workspace-v1 client requested that a new workspace be created.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    ///
    /// # Arguments
    ///
    /// - `name`: requested workspace name
    #[inline]
    pub fn send_create_workspace_requested(
        &self,
        name: &str,
    ) {
        let res = self.try_send_create_workspace_requested(
            name,
        );
        if let Err(e) = res {
            log_send("river_workspace_group_v1.create_workspace_requested", &e);
        }
    }
}

/// A message handler for [`RiverWorkspaceGroupV1`] proxies.
pub trait RiverWorkspaceGroupV1Handler: Any {
    /// Event handler for wl_display.delete_id messages deleting the ID of this object.
    ///
    /// The default handler forwards the event to the client, if any.
    #[inline]
    fn delete_id(&mut self, slf: &Rc<RiverWorkspaceGroupV1>) {
        slf.core.delete_id();
    }

    /// destroy the river_workspace_group_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_group_v1 object, that the workspace group no longer
    /// exists, and that the corresponding ext_workspace_group_handle_v1 should
    /// be removed by the compositor.
    ///
    /// All river_workspace_v1 objects currently assigned to the removed
    /// river_workspace_group_v1 become inert and their corresponding
    /// ext_workspace_handle_v1 objects are removed.
    ///
    /// The resulting ext-workspace-v1 changes are applied with the next manage
    /// sequence.
    #[inline]
    fn handle_destroy(
        &mut self,
        slf: &Rc<RiverWorkspaceGroupV1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_destroy(
        );
        if let Err(e) = res {
            log_forward("river_workspace_group_v1.destroy", &e);
        }
    }

    /// set capabilities of the group
    ///
    /// Set the new capabilities of the group.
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
        slf: &Rc<RiverWorkspaceGroupV1>,
        capabilities: RiverWorkspaceGroupV1Capabilities,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_capabilities(
            capabilities,
        );
        if let Err(e) = res {
            log_forward("river_workspace_group_v1.set_capabilities", &e);
        }
    }

    /// add an output to the group
    ///
    /// Add an output to the set of outputs associated with the group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `output`: output added
    ///
    /// All borrowed proxies passed to this function are guaranteed to be
    /// immutable and non-null.
    #[inline]
    fn handle_output_add(
        &mut self,
        slf: &Rc<RiverWorkspaceGroupV1>,
        output: &Rc<RiverOutputV1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_output_add(
            output,
        );
        if let Err(e) = res {
            log_forward("river_workspace_group_v1.output_add", &e);
        }
    }

    /// remove an output from the group
    ///
    /// Remove an output from the set of outputs associated with the group.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `output`: output removed
    ///
    /// All borrowed proxies passed to this function are guaranteed to be
    /// immutable and non-null.
    #[inline]
    fn handle_output_remove(
        &mut self,
        slf: &Rc<RiverWorkspaceGroupV1>,
        output: &Rc<RiverOutputV1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_output_remove(
            output,
        );
        if let Err(e) = res {
            log_forward("river_workspace_group_v1.output_remove", &e);
        }
    }

    /// create a new workspace in the group
    ///
    /// Create a new workspace in the workspace group.
    ///
    /// The identifier argument is an optional identifier that is expected to be
    /// stable across multiple sessions and can be used by clients to store e.g.
    /// workspace preferences. If the workspace is expected to be stable across
    /// multiple sessions, the identifier argument should be set to null. The
    /// identifier is not human readable.
    ///
    /// The name argument must be human-readable and is user-facing but is not
    /// required to be unique nor stable across sessions.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `id`: new workspace
    /// - `identifier`: optional workspace id
    /// - `name`: initial workspace name
    /// - `capabilities`: initial workspace capabilities
    #[inline]
    fn handle_create_workspace(
        &mut self,
        slf: &Rc<RiverWorkspaceGroupV1>,
        id: &Rc<RiverWorkspaceV1>,
        identifier: Option<&str>,
        name: &str,
        capabilities: RiverWorkspaceV1Capabilities,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_create_workspace(
            id,
            identifier,
            name,
            capabilities,
        );
        if let Err(e) = res {
            log_forward("river_workspace_group_v1.create_workspace", &e);
        }
    }

    /// a client requested that a new workspace be created
    ///
    /// An ext-workspace-v1 client requested that a new workspace be created.
    ///
    /// This event will be followed by a river_window_manager_v1.manage_start
    /// event after all other new state has been sent by the server.
    ///
    /// # Arguments
    ///
    /// - `name`: requested workspace name
    #[inline]
    fn handle_create_workspace_requested(
        &mut self,
        slf: &Rc<RiverWorkspaceGroupV1>,
        name: &str,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_create_workspace_requested(
            name,
        );
        if let Err(e) = res {
            log_forward("river_workspace_group_v1.create_workspace_requested", &e);
        }
    }
}

impl ObjectPrivate for RiverWorkspaceGroupV1 {
    fn new(state: &Rc<State>, version: u32) -> Rc<Self> {
        Rc::<Self>::new_cyclic(|slf| Self {
            core: ObjectCore::new(state, slf.clone(), ObjectInterface::RiverWorkspaceGroupV1, version),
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
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_group_v1#{}.destroy()\n", client_id, id);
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
                let arg0 = RiverWorkspaceGroupV1Capabilities(arg0);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: RiverWorkspaceGroupV1Capabilities) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_group_v1#{}.set_capabilities(capabilities: {:?})\n", client_id, id, arg0);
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
            2 => {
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
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_group_v1#{}.output_add(output: river_output_v1#{})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                let arg0_id = arg0;
                let Some(arg0) = client.endpoint.lookup(arg0_id) else {
                    return Err(ObjectError(ObjectErrorKind::NoClientObject(client.endpoint.id, arg0_id)));
                };
                let Ok(arg0) = (arg0 as Rc<dyn Any>).downcast::<RiverOutputV1>() else {
                    let o = client.endpoint.lookup(arg0_id).unwrap();
                    return Err(ObjectError(ObjectErrorKind::WrongObjectType("output", o.core().interface, ObjectInterface::RiverOutputV1)));
                };
                let arg0 = &arg0;
                if let Some(handler) = handler {
                    (**handler).handle_output_add(&self, arg0);
                } else {
                    DefaultHandler.handle_output_add(&self, arg0);
                }
            }
            3 => {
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
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_group_v1#{}.output_remove(output: river_output_v1#{})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                let arg0_id = arg0;
                let Some(arg0) = client.endpoint.lookup(arg0_id) else {
                    return Err(ObjectError(ObjectErrorKind::NoClientObject(client.endpoint.id, arg0_id)));
                };
                let Ok(arg0) = (arg0 as Rc<dyn Any>).downcast::<RiverOutputV1>() else {
                    let o = client.endpoint.lookup(arg0_id).unwrap();
                    return Err(ObjectError(ObjectErrorKind::WrongObjectType("output", o.core().interface, ObjectInterface::RiverOutputV1)));
                };
                let arg0 = &arg0;
                if let Some(handler) = handler {
                    (**handler).handle_output_remove(&self, arg0);
                } else {
                    DefaultHandler.handle_output_remove(&self, arg0);
                }
            }
            4 => {
                let mut offset = 2;
                let Some(&arg0) = msg.get(offset) else {
                    return Err(ObjectError(ObjectErrorKind::MissingArgument("id")));
                };
                offset += 1;
                let arg1;
                (arg1, offset) = parse_string::<NullableString>(msg, offset, "identifier")?;
                let arg2;
                (arg2, offset) = parse_string::<NonNullString>(msg, offset, "name")?;
                let Some(&arg3) = msg.get(offset) else {
                    return Err(ObjectError(ObjectErrorKind::MissingArgument("capabilities")));
                };
                offset += 1;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                let arg3 = RiverWorkspaceV1Capabilities(arg3);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: u32, arg1: Option<&str>, arg2: &str, arg3: RiverWorkspaceV1Capabilities) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_group_v1#{}.create_workspace(id: river_workspace_v1#{}, identifier: {:?}, name: {:?}, capabilities: {:?})\n", client_id, id, arg0, arg1, arg2, arg3);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0, arg1, arg2, arg3);
                }
                let arg0_id = arg0;
                let arg0 = RiverWorkspaceV1::new(&self.core.state, self.core.version);
                arg0.core().set_client_id(client, arg0_id, arg0.clone())
                    .map_err(|e| ObjectError(ObjectErrorKind::SetClientId(arg0_id, "id", e)))?;
                let arg0 = &arg0;
                if let Some(handler) = handler {
                    (**handler).handle_create_workspace(&self, arg0, arg1, arg2, arg3);
                } else {
                    DefaultHandler.handle_create_workspace(&self, arg0, arg1, arg2, arg3);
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
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_string::<NonNullString>(msg, offset, "name")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: &str) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> river_workspace_group_v1#{}.create_workspace_requested(name: {:?})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_create_workspace_requested(&self, arg0);
                } else {
                    DefaultHandler.handle_create_workspace_requested(&self, arg0);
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
            1 => "set_capabilities",
            2 => "output_add",
            3 => "output_remove",
            4 => "create_workspace",
            _ => return None,
        };
        Some(name)
    }

    fn get_event_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "create_workspace_requested",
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

impl Object for RiverWorkspaceGroupV1 {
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

impl RiverWorkspaceGroupV1 {
    /// Since when the capabilities.create_workspace enum variant is available.
    pub const ENM__CAPABILITIES_CREATE_WORKSPACE__SINCE: u32 = 1;
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[derive(Default)]
pub struct RiverWorkspaceGroupV1Capabilities(pub u32);

/// An iterator over the set bits in a [`RiverWorkspaceGroupV1Capabilities`].
///
/// You can construct this with the `IntoIterator` implementation of `RiverWorkspaceGroupV1Capabilities`.
#[derive(Clone, Debug)]
pub struct RiverWorkspaceGroupV1CapabilitiesIter(pub u32);

impl RiverWorkspaceGroupV1Capabilities {
    /// allow ext_workspace_group_handle_v1.create_workspace requests
    pub const CREATE_WORKSPACE: Self = Self(1);
}

impl RiverWorkspaceGroupV1Capabilities {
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
        Self(0 | 1)
    }
}

impl Iterator for RiverWorkspaceGroupV1CapabilitiesIter {
    type Item = RiverWorkspaceGroupV1Capabilities;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let bit = 1 << self.0.trailing_zeros();
        self.0 &= !bit;
        Some(RiverWorkspaceGroupV1Capabilities(bit))
    }
}

impl IntoIterator for RiverWorkspaceGroupV1Capabilities {
    type Item = RiverWorkspaceGroupV1Capabilities;
    type IntoIter = RiverWorkspaceGroupV1CapabilitiesIter;

    fn into_iter(self) -> Self::IntoIter {
        RiverWorkspaceGroupV1CapabilitiesIter(self.0)
    }
}

impl BitAnd for RiverWorkspaceGroupV1Capabilities {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersection(rhs)
    }
}

impl BitAndAssign for RiverWorkspaceGroupV1Capabilities {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = self.intersection(rhs);
    }
}

impl BitOr for RiverWorkspaceGroupV1Capabilities {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl BitOrAssign for RiverWorkspaceGroupV1Capabilities {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.union(rhs);
    }
}

impl BitXor for RiverWorkspaceGroupV1Capabilities {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        self.symmetric_difference(rhs)
    }
}

impl BitXorAssign for RiverWorkspaceGroupV1Capabilities {
    fn bitxor_assign(&mut self, rhs: Self) {
        *self = self.symmetric_difference(rhs);
    }
}

impl Sub for RiverWorkspaceGroupV1Capabilities {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.difference(rhs)
    }
}

impl SubAssign for RiverWorkspaceGroupV1Capabilities {
    fn sub_assign(&mut self, rhs: Self) {
        *self = self.difference(rhs);
    }
}

impl Not for RiverWorkspaceGroupV1Capabilities {
    type Output = Self;

    fn not(self) -> Self::Output {
        self.complement()
    }
}

impl Debug for RiverWorkspaceGroupV1Capabilities {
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
            f.write_str("CREATE_WORKSPACE")?;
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
