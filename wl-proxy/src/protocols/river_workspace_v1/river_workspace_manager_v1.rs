//! workspace manager global interface
//!
//! This global interface must only be advertised after the
//! river_window_manager_v1 global has been advertised.
//!
//! All requests except for the destroy request will be ignored unless the
//! client is the active river window manager.

use crate::protocol_helpers::prelude::*;
use super::super::all_types::*;

/// A river_workspace_manager_v1 object.
///
/// See the documentation of [the module][self] for the interface description.
pub struct RiverWorkspaceManagerV1 {
    core: ObjectCore,
    handler: HandlerHolder<dyn RiverWorkspaceManagerV1Handler>,
}

struct DefaultHandler;

impl RiverWorkspaceManagerV1Handler for DefaultHandler { }

impl ConcreteObject for RiverWorkspaceManagerV1 {
    const XML_VERSION: u32 = 1;
    const INTERFACE: ObjectInterface = ObjectInterface::RiverWorkspaceManagerV1;
    const INTERFACE_NAME: &str = "river_workspace_manager_v1";
}

impl RiverWorkspaceManagerV1 {
    /// Sets a new handler.
    pub fn set_handler(&self, handler: impl RiverWorkspaceManagerV1Handler) {
        self.set_boxed_handler(Box::new(handler));
    }

    /// Sets a new, already boxed handler.
    pub fn set_boxed_handler(&self, handler: Box<dyn RiverWorkspaceManagerV1Handler>) {
        if self.core.state.destroyed.get() {
            return;
        }
        self.handler.set(Some(handler));
    }
}

impl Debug for RiverWorkspaceManagerV1 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RiverWorkspaceManagerV1")
            .field("server_obj_id", &self.core.server_obj_id.get())
            .field("client_id", &self.core.client_id.get())
            .field("client_obj_id", &self.core.client_obj_id.get())
            .finish()
    }
}

impl RiverWorkspaceManagerV1 {
    /// Since when the destroy message is available.
    pub const MSG__DESTROY__SINCE: u32 = 1;

    /// destroy the river_workspace_manager_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_manager_v1 object.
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
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_manager_v1#{}.destroy()\n", id);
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

    /// destroy the river_workspace_manager_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_manager_v1 object.
    #[inline]
    pub fn send_destroy(
        &self,
    ) {
        let res = self.try_send_destroy(
        );
        if let Err(e) = res {
            log_send("river_workspace_manager_v1.destroy", &e);
        }
    }

    /// Since when the create_workspace_group message is available.
    pub const MSG__CREATE_WORKSPACE_GROUP__SINCE: u32 = 1;

    /// create a new workspace group
    ///
    /// Create a new workspace group which will be exposed by the compositor
    /// through the ext_workspace_manager_v1.workspace_group event.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `id`: new group
    /// - `capabilities`: initial group capabilities
    #[inline]
    pub fn try_send_create_workspace_group(
        &self,
        id: &Rc<RiverWorkspaceGroupV1>,
        capabilities: RiverWorkspaceGroupV1Capabilities,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
            arg1,
        ) = (
            id,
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
            fn log(state: &State, id: u32, arg0: u32, arg1: RiverWorkspaceGroupV1Capabilities) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= river_workspace_manager_v1#{}.create_workspace_group(id: river_workspace_group_v1#{}, capabilities: {:?})\n", id, arg0, arg1);
                state.log(args);
            }
            log(&self.core.state, id, arg0_id, arg1);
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
            arg1.0,
        ]);
        Ok(())
    }

    /// create a new workspace group
    ///
    /// Create a new workspace group which will be exposed by the compositor
    /// through the ext_workspace_manager_v1.workspace_group event.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `id`: new group
    /// - `capabilities`: initial group capabilities
    #[inline]
    pub fn send_create_workspace_group(
        &self,
        id: &Rc<RiverWorkspaceGroupV1>,
        capabilities: RiverWorkspaceGroupV1Capabilities,
    ) {
        let res = self.try_send_create_workspace_group(
            id,
            capabilities,
        );
        if let Err(e) = res {
            log_send("river_workspace_manager_v1.create_workspace_group", &e);
        }
    }

    /// create a new workspace group
    ///
    /// Create a new workspace group which will be exposed by the compositor
    /// through the ext_workspace_manager_v1.workspace_group event.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `capabilities`: initial group capabilities
    #[inline]
    pub fn new_try_send_create_workspace_group(
        &self,
        capabilities: RiverWorkspaceGroupV1Capabilities,
    ) -> Result<Rc<RiverWorkspaceGroupV1>, ObjectError> {
        let id = self.core.create_child();
        self.try_send_create_workspace_group(
            &id,
            capabilities,
        )?;
        Ok(id)
    }

    /// create a new workspace group
    ///
    /// Create a new workspace group which will be exposed by the compositor
    /// through the ext_workspace_manager_v1.workspace_group event.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `capabilities`: initial group capabilities
    #[inline]
    pub fn new_send_create_workspace_group(
        &self,
        capabilities: RiverWorkspaceGroupV1Capabilities,
    ) -> Rc<RiverWorkspaceGroupV1> {
        let id = self.core.create_child();
        self.send_create_workspace_group(
            &id,
            capabilities,
        );
        id
    }
}

/// A message handler for [`RiverWorkspaceManagerV1`] proxies.
pub trait RiverWorkspaceManagerV1Handler: Any {
    /// Event handler for wl_display.delete_id messages deleting the ID of this object.
    ///
    /// The default handler forwards the event to the client, if any.
    #[inline]
    fn delete_id(&mut self, slf: &Rc<RiverWorkspaceManagerV1>) {
        slf.core.delete_id();
    }

    /// destroy the river_workspace_manager_v1 object
    ///
    /// This request indicates that the client will no longer use the
    /// river_workspace_manager_v1 object.
    #[inline]
    fn handle_destroy(
        &mut self,
        slf: &Rc<RiverWorkspaceManagerV1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_destroy(
        );
        if let Err(e) = res {
            log_forward("river_workspace_manager_v1.destroy", &e);
        }
    }

    /// create a new workspace group
    ///
    /// Create a new workspace group which will be exposed by the compositor
    /// through the ext_workspace_manager_v1.workspace_group event.
    ///
    /// This request modifies window management state and may only be made as
    /// part of a manage sequence, see the river_window_manager_v1 description.
    ///
    /// # Arguments
    ///
    /// - `id`: new group
    /// - `capabilities`: initial group capabilities
    #[inline]
    fn handle_create_workspace_group(
        &mut self,
        slf: &Rc<RiverWorkspaceManagerV1>,
        id: &Rc<RiverWorkspaceGroupV1>,
        capabilities: RiverWorkspaceGroupV1Capabilities,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_create_workspace_group(
            id,
            capabilities,
        );
        if let Err(e) = res {
            log_forward("river_workspace_manager_v1.create_workspace_group", &e);
        }
    }
}

impl ObjectPrivate for RiverWorkspaceManagerV1 {
    fn new(state: &Rc<State>, version: u32) -> Rc<Self> {
        Rc::<Self>::new_cyclic(|slf| Self {
            core: ObjectCore::new(state, slf.clone(), ObjectInterface::RiverWorkspaceManagerV1, version),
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
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_manager_v1#{}.destroy()\n", client_id, id);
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
                    arg1,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 16)));
                };
                let arg1 = RiverWorkspaceGroupV1Capabilities(arg1);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: u32, arg1: RiverWorkspaceGroupV1Capabilities) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> river_workspace_manager_v1#{}.create_workspace_group(id: river_workspace_group_v1#{}, capabilities: {:?})\n", client_id, id, arg0, arg1);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0, arg1);
                }
                let arg0_id = arg0;
                let arg0 = RiverWorkspaceGroupV1::new(&self.core.state, self.core.version);
                arg0.core().set_client_id(client, arg0_id, arg0.clone())
                    .map_err(|e| ObjectError(ObjectErrorKind::SetClientId(arg0_id, "id", e)))?;
                let arg0 = &arg0;
                if let Some(handler) = handler {
                    (**handler).handle_create_workspace_group(&self, arg0, arg1);
                } else {
                    DefaultHandler.handle_create_workspace_group(&self, arg0, arg1);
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
            n => {
                let _ = server;
                let _ = msg;
                let _ = fds;
                let _ = handler;
                return Err(ObjectError(ObjectErrorKind::UnknownMessageId(n)));
            }
        }
    }

    fn get_request_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "destroy",
            1 => "create_workspace_group",
            _ => return None,
        };
        Some(name)
    }

    fn get_event_name(&self, id: u32) -> Option<&'static str> {
        let _ = id;
        None
    }

    fn create_zombie(&self) -> Rc<dyn Object> {
        let slf = Self::new(&self.core.state, self.core.version);
        slf.core.make_zombie();
        slf
    }
}

impl Object for RiverWorkspaceManagerV1 {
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

