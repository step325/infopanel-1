//! The web server, kept as the settings ask (`ConfigModel.cs:411-550`).

use std::net::SocketAddr;

use ip_model::Profile;
use ip_ui::AppState;
use ip_web::ProfileSummary;

use super::{Program, SOURCE};
use crate::redact::words;

const TITLE: &str = "Web server";

impl Program {
    /// Where the web server listens, while it does.
    pub fn web_address(&self) -> Option<SocketAddr> {
        self.system.web.address()
    }

    /// Starts, stops or moves the server when its settings have changed.
    pub(super) fn run_web(&mut self, state: &mut AppState) {
        match self.system.web.apply(&state.settings.web_server) {
            Ok(None) => {}
            Ok(Some(address)) => {
                let said = format!("web server listening on {address}");
                self.log.info(SOURCE, &words(&said));
            }
            // The address in it is what the settings file says, whatever that is.
            Err(error) => self.failed(state, TITLE, &words(&error.to_string())),
        }
    }

    /// Hands the server the list of the profiles, in its order.
    pub(super) fn show_on_web(&self, profiles: &[Profile]) {
        let summary = |profile: &Profile| ProfileSummary {
            name: profile.name.clone(),
            width: profile.width,
            height: profile.height,
        };
        let listed = profiles.iter().map(|p| (p.guid, summary(p)));
        self.system.web.show(listed.collect());
    }
}
