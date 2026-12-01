//! settings of the panel an applet is embedded in
//!
//! Provides the settings of the panel this applet is embedded in, so that
//! the applet can lay itself out and size its window for that panel.
//! After creating the cosmic_panel_applet_v1 the compositor MUST send the
//! initial values of all settings followed by done. Later updates to the
//! settings may emit any number of events followed by done.

use crate::protocol_helpers::prelude::*;
use super::super::all_types::*;

/// A cosmic_panel_applet_v1 object.
///
/// See the documentation of [the module][self] for the interface description.
pub struct CosmicPanelAppletV1 {
    core: ObjectCore,
    handler: HandlerHolder<dyn CosmicPanelAppletV1Handler>,
}

struct DefaultHandler;

impl CosmicPanelAppletV1Handler for DefaultHandler { }

impl ConcreteObject for CosmicPanelAppletV1 {
    const XML_VERSION: u32 = 1;
    const INTERFACE: ObjectInterface = ObjectInterface::CosmicPanelAppletV1;
    const INTERFACE_NAME: &str = "cosmic_panel_applet_v1";
}

impl CosmicPanelAppletV1 {
    /// Sets a new handler.
    pub fn set_handler(&self, handler: impl CosmicPanelAppletV1Handler) {
        self.set_boxed_handler(Box::new(handler));
    }

    /// Sets a new, already boxed handler.
    pub fn set_boxed_handler(&self, handler: Box<dyn CosmicPanelAppletV1Handler>) {
        if self.core.state.destroyed.get() {
            return;
        }
        self.handler.set(Some(handler));
    }
}

impl Debug for CosmicPanelAppletV1 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CosmicPanelAppletV1")
            .field("server_obj_id", &self.core.server_obj_id.get())
            .field("client_id", &self.core.client_id.get())
            .field("client_obj_id", &self.core.client_obj_id.get())
            .finish()
    }
}

impl CosmicPanelAppletV1 {
    /// Since when the panel_name message is available.
    pub const MSG__PANEL_NAME__SINCE: u32 = 1;

    /// name of the panel
    ///
    /// Name of the panel profile this applet is embedded in, e.g. "Panel" or
    /// "Dock".
    ///
    /// # Arguments
    ///
    /// - `name`: panel profile name
    #[inline]
    pub fn try_send_panel_name(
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
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.panel_name(name: {:?})\n", client_id, id, arg0);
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

    /// name of the panel
    ///
    /// Name of the panel profile this applet is embedded in, e.g. "Panel" or
    /// "Dock".
    ///
    /// # Arguments
    ///
    /// - `name`: panel profile name
    #[inline]
    pub fn send_panel_name(
        &self,
        name: &str,
    ) {
        let res = self.try_send_panel_name(
            name,
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.panel_name", &e);
        }
    }

    /// Since when the output message is available.
    pub const MSG__OUTPUT__SINCE: u32 = 1;

    /// name of the output the panel is displayed on
    ///
    /// Name of the output the panel is displayed on, or an empty string if
    /// the name of the output is not known.
    ///
    /// # Arguments
    ///
    /// - `output`: output name
    #[inline]
    pub fn try_send_output(
        &self,
        output: &str,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            output,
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
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.output(output: {:?})\n", client_id, id, arg0);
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
            1,
        ]);
        fmt.string(arg0);
        Ok(())
    }

    /// name of the output the panel is displayed on
    ///
    /// Name of the output the panel is displayed on, or an empty string if
    /// the name of the output is not known.
    ///
    /// # Arguments
    ///
    /// - `output`: output name
    #[inline]
    pub fn send_output(
        &self,
        output: &str,
    ) {
        let res = self.try_send_output(
            output,
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.output", &e);
        }
    }

    /// Since when the anchor message is available.
    pub const MSG__ANCHOR__SINCE: u32 = 1;

    /// edge of the output the panel is anchored to
    ///
    /// Edge of the output the panel is anchored to. The anchor also
    /// determines the orientation of the panel and of the applets in it:
    /// a panel anchored to the left or right edge is vertical, a panel
    /// anchored to the top or bottom edge is horizontal.
    ///
    /// # Arguments
    ///
    /// - `anchor`: panel anchor
    #[inline]
    pub fn try_send_anchor(
        &self,
        anchor: CosmicPanelAppletV1Anchor,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            anchor,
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
            fn log(state: &State, client_id: u64, id: u32, arg0: CosmicPanelAppletV1Anchor) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.anchor(anchor: {:?})\n", client_id, id, arg0);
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
            2,
            arg0.0,
        ]);
        Ok(())
    }

    /// edge of the output the panel is anchored to
    ///
    /// Edge of the output the panel is anchored to. The anchor also
    /// determines the orientation of the panel and of the applets in it:
    /// a panel anchored to the left or right edge is vertical, a panel
    /// anchored to the top or bottom edge is horizontal.
    ///
    /// # Arguments
    ///
    /// - `anchor`: panel anchor
    #[inline]
    pub fn send_anchor(
        &self,
        anchor: CosmicPanelAppletV1Anchor,
    ) {
        let res = self.try_send_anchor(
            anchor,
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.anchor", &e);
        }
    }

    /// Since when the applet_size message is available.
    pub const MSG__APPLET_SIZE__SINCE: u32 = 1;

    /// size of the applet in the panel
    ///
    /// Size the applet should use inside the panel.
    ///
    /// If size is applet_size.custom, the custom argument contains the
    /// configured size in logical pixels; it is zero otherwise.
    ///
    /// # Arguments
    ///
    /// - `size`: size preset for applets
    /// - `custom`: custom size in logical pixels
    #[inline]
    pub fn try_send_applet_size(
        &self,
        size: CosmicPanelAppletV1AppletSize,
        custom: u32,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
            arg1,
        ) = (
            size,
            custom,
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
            fn log(state: &State, client_id: u64, id: u32, arg0: CosmicPanelAppletV1AppletSize, arg1: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.applet_size(size: {:?}, custom: {})\n", client_id, id, arg0, arg1);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id, arg0, arg1);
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
            arg0.0,
            arg1,
        ]);
        Ok(())
    }

    /// size of the applet in the panel
    ///
    /// Size the applet should use inside the panel.
    ///
    /// If size is applet_size.custom, the custom argument contains the
    /// configured size in logical pixels; it is zero otherwise.
    ///
    /// # Arguments
    ///
    /// - `size`: size preset for applets
    /// - `custom`: custom size in logical pixels
    #[inline]
    pub fn send_applet_size(
        &self,
        size: CosmicPanelAppletV1AppletSize,
        custom: u32,
    ) {
        let res = self.try_send_applet_size(
            size,
            custom,
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.applet_size", &e);
        }
    }

    /// Since when the spacing message is available.
    pub const MSG__SPACING__SINCE: u32 = 1;

    /// spacing between applets
    ///
    /// Spacing in logical pixels the panel leaves between the applets of a
    /// section of the panel.
    ///
    /// # Arguments
    ///
    /// - `spacing`: spacing in logical pixels
    #[inline]
    pub fn try_send_spacing(
        &self,
        spacing: u32,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            spacing,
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
            fn log(state: &State, client_id: u64, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.spacing(spacing: {})\n", client_id, id, arg0);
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
            4,
            arg0,
        ]);
        Ok(())
    }

    /// spacing between applets
    ///
    /// Spacing in logical pixels the panel leaves between the applets of a
    /// section of the panel.
    ///
    /// # Arguments
    ///
    /// - `spacing`: spacing in logical pixels
    #[inline]
    pub fn send_spacing(
        &self,
        spacing: u32,
    ) {
        let res = self.try_send_spacing(
            spacing,
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.spacing", &e);
        }
    }

    /// Since when the background message is available.
    pub const MSG__BACKGROUND__SINCE: u32 = 1;

    /// background of the panel
    ///
    /// Background of the panel the applet is embedded in.
    ///
    /// The red, green and blue arguments are in the range [0, 1] and are
    /// only meaningful if background is background.color; they are zero
    /// otherwise. The color space is sRGB.
    ///
    /// # Arguments
    ///
    /// - `background`: panel background
    /// - `red`: red channel of a custom background
    /// - `green`: green channel of a custom background
    /// - `blue`: blue channel of a custom background
    #[inline]
    pub fn try_send_background(
        &self,
        background: CosmicPanelAppletV1Background,
        red: Fixed,
        green: Fixed,
        blue: Fixed,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
            arg1,
            arg2,
            arg3,
        ) = (
            background,
            red,
            green,
            blue,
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
            fn log(state: &State, client_id: u64, id: u32, arg0: CosmicPanelAppletV1Background, arg1: Fixed, arg2: Fixed, arg3: Fixed) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.background(background: {:?}, red: {}, green: {}, blue: {})\n", client_id, id, arg0, arg1, arg2, arg3);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id, arg0, arg1, arg2, arg3);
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
            5,
            arg0.0,
            arg1.to_wire() as u32,
            arg2.to_wire() as u32,
            arg3.to_wire() as u32,
        ]);
        Ok(())
    }

    /// background of the panel
    ///
    /// Background of the panel the applet is embedded in.
    ///
    /// The red, green and blue arguments are in the range [0, 1] and are
    /// only meaningful if background is background.color; they are zero
    /// otherwise. The color space is sRGB.
    ///
    /// # Arguments
    ///
    /// - `background`: panel background
    /// - `red`: red channel of a custom background
    /// - `green`: green channel of a custom background
    /// - `blue`: blue channel of a custom background
    #[inline]
    pub fn send_background(
        &self,
        background: CosmicPanelAppletV1Background,
        red: Fixed,
        green: Fixed,
        blue: Fixed,
    ) {
        let res = self.try_send_background(
            background,
            red,
            green,
            blue,
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.background", &e);
        }
    }

    /// Since when the padding_overlap message is available.
    pub const MSG__PADDING_OVERLAP__SINCE: u32 = 1;

    /// ratio of applet padding overlapping the panel
    ///
    /// Ratio in the range [0, 1] of the padding of an applet that overlaps
    /// the panel background. Applets can use this to size their clickable
    /// area.
    ///
    /// # Arguments
    ///
    /// - `padding_overlap`: overlap ratio in the range [0, 1]
    #[inline]
    pub fn try_send_padding_overlap(
        &self,
        padding_overlap: Fixed,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            padding_overlap,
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
            fn log(state: &State, client_id: u64, id: u32, arg0: Fixed) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.padding_overlap(padding_overlap: {})\n", client_id, id, arg0);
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
            6,
            arg0.to_wire() as u32,
        ]);
        Ok(())
    }

    /// ratio of applet padding overlapping the panel
    ///
    /// Ratio in the range [0, 1] of the padding of an applet that overlaps
    /// the panel background. Applets can use this to size their clickable
    /// area.
    ///
    /// # Arguments
    ///
    /// - `padding_overlap`: overlap ratio in the range [0, 1]
    #[inline]
    pub fn send_padding_overlap(
        &self,
        padding_overlap: Fixed,
    ) {
        let res = self.try_send_padding_overlap(
            padding_overlap,
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.padding_overlap", &e);
        }
    }

    /// Since when the done message is available.
    pub const MSG__DONE__SINCE: u32 = 1;

    /// end of a batch of settings
    ///
    /// This event is sent after the panel has sent all the settings when this object is created,
    /// and only the settings that changed afterwards. An applet applies the settings when it
    /// receives this event, so that a batch of events is applied as one update.
    #[inline]
    pub fn try_send_done(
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
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= cosmic_panel_applet_v1#{}.done()\n", client_id, id);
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
            7,
        ]);
        Ok(())
    }

    /// end of a batch of settings
    ///
    /// This event is sent after the panel has sent all the settings when this object is created,
    /// and only the settings that changed afterwards. An applet applies the settings when it
    /// receives this event, so that a batch of events is applied as one update.
    #[inline]
    pub fn send_done(
        &self,
    ) {
        let res = self.try_send_done(
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.done", &e);
        }
    }

    /// Since when the destroy message is available.
    pub const MSG__DESTROY__SINCE: u32 = 1;

    /// destroy the settings object
    ///
    /// Informs the panel that the client is no longer interested in the
    /// settings of its panel. The panel will not send any further events to
    /// this object.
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
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= cosmic_panel_applet_v1#{}.destroy()\n", id);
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

    /// destroy the settings object
    ///
    /// Informs the panel that the client is no longer interested in the
    /// settings of its panel. The panel will not send any further events to
    /// this object.
    #[inline]
    pub fn send_destroy(
        &self,
    ) {
        let res = self.try_send_destroy(
        );
        if let Err(e) = res {
            log_send("cosmic_panel_applet_v1.destroy", &e);
        }
    }
}

/// A message handler for [`CosmicPanelAppletV1`] proxies.
pub trait CosmicPanelAppletV1Handler: Any {
    /// Event handler for wl_display.delete_id messages deleting the ID of this object.
    ///
    /// The default handler forwards the event to the client, if any.
    #[inline]
    fn delete_id(&mut self, slf: &Rc<CosmicPanelAppletV1>) {
        slf.core.delete_id();
    }

    /// name of the panel
    ///
    /// Name of the panel profile this applet is embedded in, e.g. "Panel" or
    /// "Dock".
    ///
    /// # Arguments
    ///
    /// - `name`: panel profile name
    #[inline]
    fn handle_panel_name(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
        name: &str,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_panel_name(
            name,
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.panel_name", &e);
        }
    }

    /// name of the output the panel is displayed on
    ///
    /// Name of the output the panel is displayed on, or an empty string if
    /// the name of the output is not known.
    ///
    /// # Arguments
    ///
    /// - `output`: output name
    #[inline]
    fn handle_output(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
        output: &str,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_output(
            output,
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.output", &e);
        }
    }

    /// edge of the output the panel is anchored to
    ///
    /// Edge of the output the panel is anchored to. The anchor also
    /// determines the orientation of the panel and of the applets in it:
    /// a panel anchored to the left or right edge is vertical, a panel
    /// anchored to the top or bottom edge is horizontal.
    ///
    /// # Arguments
    ///
    /// - `anchor`: panel anchor
    #[inline]
    fn handle_anchor(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
        anchor: CosmicPanelAppletV1Anchor,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_anchor(
            anchor,
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.anchor", &e);
        }
    }

    /// size of the applet in the panel
    ///
    /// Size the applet should use inside the panel.
    ///
    /// If size is applet_size.custom, the custom argument contains the
    /// configured size in logical pixels; it is zero otherwise.
    ///
    /// # Arguments
    ///
    /// - `size`: size preset for applets
    /// - `custom`: custom size in logical pixels
    #[inline]
    fn handle_applet_size(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
        size: CosmicPanelAppletV1AppletSize,
        custom: u32,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_applet_size(
            size,
            custom,
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.applet_size", &e);
        }
    }

    /// spacing between applets
    ///
    /// Spacing in logical pixels the panel leaves between the applets of a
    /// section of the panel.
    ///
    /// # Arguments
    ///
    /// - `spacing`: spacing in logical pixels
    #[inline]
    fn handle_spacing(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
        spacing: u32,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_spacing(
            spacing,
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.spacing", &e);
        }
    }

    /// background of the panel
    ///
    /// Background of the panel the applet is embedded in.
    ///
    /// The red, green and blue arguments are in the range [0, 1] and are
    /// only meaningful if background is background.color; they are zero
    /// otherwise. The color space is sRGB.
    ///
    /// # Arguments
    ///
    /// - `background`: panel background
    /// - `red`: red channel of a custom background
    /// - `green`: green channel of a custom background
    /// - `blue`: blue channel of a custom background
    #[inline]
    fn handle_background(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
        background: CosmicPanelAppletV1Background,
        red: Fixed,
        green: Fixed,
        blue: Fixed,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_background(
            background,
            red,
            green,
            blue,
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.background", &e);
        }
    }

    /// ratio of applet padding overlapping the panel
    ///
    /// Ratio in the range [0, 1] of the padding of an applet that overlaps
    /// the panel background. Applets can use this to size their clickable
    /// area.
    ///
    /// # Arguments
    ///
    /// - `padding_overlap`: overlap ratio in the range [0, 1]
    #[inline]
    fn handle_padding_overlap(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
        padding_overlap: Fixed,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_padding_overlap(
            padding_overlap,
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.padding_overlap", &e);
        }
    }

    /// end of a batch of settings
    ///
    /// This event is sent after the panel has sent all the settings when this object is created,
    /// and only the settings that changed afterwards. An applet applies the settings when it
    /// receives this event, so that a batch of events is applied as one update.
    #[inline]
    fn handle_done(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_done(
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.done", &e);
        }
    }

    /// destroy the settings object
    ///
    /// Informs the panel that the client is no longer interested in the
    /// settings of its panel. The panel will not send any further events to
    /// this object.
    #[inline]
    fn handle_destroy(
        &mut self,
        slf: &Rc<CosmicPanelAppletV1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_destroy(
        );
        if let Err(e) = res {
            log_forward("cosmic_panel_applet_v1.destroy", &e);
        }
    }
}

impl ObjectPrivate for CosmicPanelAppletV1 {
    fn new(state: &Rc<State>, version: u32) -> Rc<Self> {
        Rc::<Self>::new_cyclic(|slf| Self {
            core: ObjectCore::new(state, slf.clone(), ObjectInterface::CosmicPanelAppletV1, version),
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
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> cosmic_panel_applet_v1#{}.destroy()\n", client_id, id);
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
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.panel_name(name: {:?})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_panel_name(&self, arg0);
                } else {
                    DefaultHandler.handle_panel_name(&self, arg0);
                }
            }
            1 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_string::<NonNullString>(msg, offset, "output")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: &str) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.output(output: {:?})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_output(&self, arg0);
                } else {
                    DefaultHandler.handle_output(&self, arg0);
                }
            }
            2 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                let arg0 = CosmicPanelAppletV1Anchor(arg0);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: CosmicPanelAppletV1Anchor) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.anchor(anchor: {:?})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_anchor(&self, arg0);
                } else {
                    DefaultHandler.handle_anchor(&self, arg0);
                }
            }
            3 => {
                let [
                    arg0,
                    arg1,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 16)));
                };
                let arg0 = CosmicPanelAppletV1AppletSize(arg0);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: CosmicPanelAppletV1AppletSize, arg1: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.applet_size(size: {:?}, custom: {})\n", id, arg0, arg1);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0, arg1);
                }
                if let Some(handler) = handler {
                    (**handler).handle_applet_size(&self, arg0, arg1);
                } else {
                    DefaultHandler.handle_applet_size(&self, arg0, arg1);
                }
            }
            4 => {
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
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.spacing(spacing: {})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_spacing(&self, arg0);
                } else {
                    DefaultHandler.handle_spacing(&self, arg0);
                }
            }
            5 => {
                let [
                    arg0,
                    arg1,
                    arg2,
                    arg3,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 24)));
                };
                let arg0 = CosmicPanelAppletV1Background(arg0);
                let arg1 = Fixed::from_wire(arg1 as i32);
                let arg2 = Fixed::from_wire(arg2 as i32);
                let arg3 = Fixed::from_wire(arg3 as i32);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: CosmicPanelAppletV1Background, arg1: Fixed, arg2: Fixed, arg3: Fixed) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.background(background: {:?}, red: {}, green: {}, blue: {})\n", id, arg0, arg1, arg2, arg3);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0, arg1, arg2, arg3);
                }
                if let Some(handler) = handler {
                    (**handler).handle_background(&self, arg0, arg1, arg2, arg3);
                } else {
                    DefaultHandler.handle_background(&self, arg0, arg1, arg2, arg3);
                }
            }
            6 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                let arg0 = Fixed::from_wire(arg0 as i32);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: Fixed) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.padding_overlap(padding_overlap: {})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_padding_overlap(&self, arg0);
                } else {
                    DefaultHandler.handle_padding_overlap(&self, arg0);
                }
            }
            7 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> cosmic_panel_applet_v1#{}.done()\n", id);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0]);
                }
                if let Some(handler) = handler {
                    (**handler).handle_done(&self);
                } else {
                    DefaultHandler.handle_done(&self);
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
            _ => return None,
        };
        Some(name)
    }

    fn get_event_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "panel_name",
            1 => "output",
            2 => "anchor",
            3 => "applet_size",
            4 => "spacing",
            5 => "background",
            6 => "padding_overlap",
            7 => "done",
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

impl Object for CosmicPanelAppletV1 {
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

impl CosmicPanelAppletV1 {
    /// Since when the anchor.left enum variant is available.
    pub const ENM__ANCHOR_LEFT__SINCE: u32 = 1;
    /// Since when the anchor.right enum variant is available.
    pub const ENM__ANCHOR_RIGHT__SINCE: u32 = 1;
    /// Since when the anchor.top enum variant is available.
    pub const ENM__ANCHOR_TOP__SINCE: u32 = 1;
    /// Since when the anchor.bottom enum variant is available.
    pub const ENM__ANCHOR_BOTTOM__SINCE: u32 = 1;

    /// Since when the applet_size.extra_small enum variant is available.
    pub const ENM__APPLET_SIZE_EXTRA_SMALL__SINCE: u32 = 1;
    /// Since when the applet_size.small enum variant is available.
    pub const ENM__APPLET_SIZE_SMALL__SINCE: u32 = 1;
    /// Since when the applet_size.medium enum variant is available.
    pub const ENM__APPLET_SIZE_MEDIUM__SINCE: u32 = 1;
    /// Since when the applet_size.large enum variant is available.
    pub const ENM__APPLET_SIZE_LARGE__SINCE: u32 = 1;
    /// Since when the applet_size.extra_large enum variant is available.
    pub const ENM__APPLET_SIZE_EXTRA_LARGE__SINCE: u32 = 1;
    /// Since when the applet_size.custom enum variant is available.
    pub const ENM__APPLET_SIZE_CUSTOM__SINCE: u32 = 1;

    /// Since when the background.theme_default enum variant is available.
    pub const ENM__BACKGROUND_THEME_DEFAULT__SINCE: u32 = 1;
    /// Since when the background.dark enum variant is available.
    pub const ENM__BACKGROUND_DARK__SINCE: u32 = 1;
    /// Since when the background.light enum variant is available.
    pub const ENM__BACKGROUND_LIGHT__SINCE: u32 = 1;
    /// Since when the background.color enum variant is available.
    pub const ENM__BACKGROUND_COLOR__SINCE: u32 = 1;
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct CosmicPanelAppletV1Anchor(pub u32);

impl CosmicPanelAppletV1Anchor {
    /// the panel is anchored to the left edge
    pub const LEFT: Self = Self(0);

    /// the panel is anchored to the right edge
    pub const RIGHT: Self = Self(1);

    /// the panel is anchored to the top edge
    pub const TOP: Self = Self(2);

    /// the panel is anchored to the bottom edge
    pub const BOTTOM: Self = Self(3);
}

impl Debug for CosmicPanelAppletV1Anchor {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::LEFT => "LEFT",
            Self::RIGHT => "RIGHT",
            Self::TOP => "TOP",
            Self::BOTTOM => "BOTTOM",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct CosmicPanelAppletV1AppletSize(pub u32);

impl CosmicPanelAppletV1AppletSize {
    /// extra small applets
    pub const EXTRA_SMALL: Self = Self(0);

    /// small applets
    pub const SMALL: Self = Self(1);

    /// medium applets
    pub const MEDIUM: Self = Self(2);

    /// large applets
    pub const LARGE: Self = Self(3);

    /// extra large applets
    pub const EXTRA_LARGE: Self = Self(4);

    /// custom applet size, see the custom argument
    pub const CUSTOM: Self = Self(5);
}

impl Debug for CosmicPanelAppletV1AppletSize {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::EXTRA_SMALL => "EXTRA_SMALL",
            Self::SMALL => "SMALL",
            Self::MEDIUM => "MEDIUM",
            Self::LARGE => "LARGE",
            Self::EXTRA_LARGE => "EXTRA_LARGE",
            Self::CUSTOM => "CUSTOM",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct CosmicPanelAppletV1Background(pub u32);

impl CosmicPanelAppletV1Background {
    /// the default background of the theme
    pub const THEME_DEFAULT: Self = Self(0);

    /// a dark background
    pub const DARK: Self = Self(1);

    /// a light background
    pub const LIGHT: Self = Self(2);

    /// a custom solid color, see the color arguments
    pub const COLOR: Self = Self(3);
}

impl Debug for CosmicPanelAppletV1Background {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::THEME_DEFAULT => "THEME_DEFAULT",
            Self::DARK => "DARK",
            Self::LIGHT => "LIGHT",
            Self::COLOR => "COLOR",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}
