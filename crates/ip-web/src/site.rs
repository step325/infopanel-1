//! From a request to its response.

use std::sync::Arc;

use ip_frame::{Frame, JpegEncoder};

use crate::cache::{Kept, Pictures, lock};
use crate::registry::Connections;
use crate::request::Request;
use crate::response::{Response, Status};
use crate::route::{ImageFormat, Route, authority, route};
use crate::{PanelSource, pages, picture};

const FORBIDDEN_HOST: &str =
    "Forbidden: open this page with the IP address of the computer, not with a host name.\n";

pub(crate) struct Site {
    source: Arc<dyn PanelSource>,
    jpeg: Box<dyn JpegEncoder + Send + Sync>,
    pictures: Pictures,
    connections: Arc<Connections>,
    allowed_hosts: Vec<String>,
}

impl Site {
    pub(crate) fn new(
        source: Arc<dyn PanelSource>,
        jpeg: Box<dyn JpegEncoder + Send + Sync>,
        connections: Arc<Connections>,
        allowed_hosts: Vec<String>,
    ) -> Self {
        let pictures = Pictures::default();
        Self {
            source,
            jpeg,
            pictures,
            connections,
            allowed_hosts,
        }
    }

    pub(crate) fn answer(&self, request: &Request) -> Response {
        // Once stopping, the source is not called again.
        if self.connections.stopping() {
            return Response::empty(Status::Unavailable);
        }
        // Ahead of everything a request can ask for.
        if let Some(refusal) = self.misdirected(request) {
            return refusal;
        }
        let route = route(&request.target);
        if route == Route::NotFound {
            return Response::empty(Status::NotFound);
        }
        if !matches!(request.method.as_str(), "GET" | "HEAD") {
            return Response::empty(Status::MethodNotAllowed);
        }
        match route {
            Route::Index => {
                let page = pages::index(&self.source.profiles());
                Response::file("text/html; charset=utf-8", page.into_bytes())
            }
            Route::Viewer(index) if index < self.source.profiles().len() => self.viewer(),
            Route::Image(index, format) => self.image(index, format),
            Route::BadFormat => Response::empty(Status::BadRequest),
            Route::Viewer(_) | Route::NotFound => Response::empty(Status::NotFound),
        }
    }

    /// The answer to a request that was not meant for this server, None if it was.
    fn misdirected(&self, request: &Request) -> Option<Response> {
        let host = &request.host;
        match host.check(request.old_protocol, &self.allowed_hosts) {
            Ok(()) => {}
            Err(Status::Forbidden) => {
                return Some(Response::explained(Status::Forbidden, FORBIDDEN_HOST));
            }
            Err(status) => return Some(Response::empty(status)),
        }
        let other = authority(&request.target).is_some_and(|named| !host.repeats(named));
        other.then(|| Response::empty(Status::BadRequest))
    }

    fn viewer(&self) -> Response {
        // The list may have been long in coming.
        if self.connections.stopping() {
            return Response::empty(Status::Unavailable);
        }
        let page = pages::viewer(self.source.refresh_rate_ms());
        Response::file("text/html", page.into_bytes())
    }

    fn image(&self, index: usize, format: ImageFormat) -> Response {
        let count = self.source.profiles().len();
        if index >= count {
            return Response::empty(Status::NotFound);
        }
        let slot = self.pictures.slot(index, format, count);
        // The frame is asked under the lock, so that a late request cannot put an
        // older picture back. The server may have been stopped while waiting for it.
        let mut kept = lock(&slot);
        if self.connections.stopping() {
            return Response::empty(Status::Unavailable);
        }
        let frame = self.source.frame(index);
        // Nor is anything encoded for a client already cut.
        let Some(frame) = frame.filter(|_| !self.connections.stopping()) else {
            return Response::empty(Status::Unavailable);
        };
        match self.file(&mut kept, &frame, format) {
            Ok(file) => {
                kept.failed = None;
                Response::shared(content_type(format), file)
            }
            Err(error) => {
                let reason = Some(error.to_string());
                let news = kept.failed != reason;
                kept.failed = reason;
                drop(kept);
                // The encoding too may have outlasted the server.
                if news && !self.connections.stopping() {
                    self.source.failed(index, &error);
                }
                Response::empty(Status::Failed)
            }
        }
    }

    /// The file of this frame: the one kept, or a new one that is then kept.
    fn file(
        &self,
        kept: &mut Kept,
        frame: &Frame,
        format: ImageFormat,
    ) -> Result<Arc<Vec<u8>>, picture::PictureError> {
        if let Some((version, file)) = kept.file.as_ref()
            && *version == frame.version()
        {
            return Ok(file.clone());
        }
        let file = Arc::new(picture::encode(frame, format, self.jpeg.as_ref())?);
        kept.file = Some((frame.version(), file.clone()));
        Ok(file)
    }
}

const fn content_type(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
    }
}
