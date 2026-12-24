//! From a request to its response.

use std::sync::Arc;

use ip_frame::JpegEncoder;

use crate::cache::{Pictures, lock};
use crate::response::{Response, Status};
use crate::route::{ImageFormat, Route, route};
use crate::{PanelSource, pages, picture};

pub(crate) struct Site {
    source: Arc<dyn PanelSource>,
    jpeg: Box<dyn JpegEncoder + Send + Sync>,
    pictures: Pictures,
}

impl Site {
    pub(crate) fn new(
        source: Arc<dyn PanelSource>,
        jpeg: Box<dyn JpegEncoder + Send + Sync>,
    ) -> Self {
        let pictures = Pictures::default();
        Self {
            source,
            jpeg,
            pictures,
        }
    }

    pub(crate) fn answer(&self, method: &str, target: &str) -> Response {
        let route = route(target);
        if route == Route::NotFound {
            return Response::empty(Status::NotFound);
        }
        if !matches!(method, "GET" | "HEAD") {
            return Response::empty(Status::MethodNotAllowed);
        }
        match route {
            Route::Index => {
                let page = pages::index(&self.source.profiles());
                Response::file("text/html; charset=utf-8", page.into_bytes())
            }
            Route::Viewer(index) if index < self.source.profiles().len() => {
                let page = pages::viewer(self.source.refresh_rate_ms());
                Response::file("text/html", page.into_bytes())
            }
            Route::Image(index, format) => self.image(index, format),
            Route::BadFormat => Response::empty(Status::BadRequest),
            Route::Viewer(_) | Route::NotFound => Response::empty(Status::NotFound),
        }
    }

    fn image(&self, index: usize, format: ImageFormat) -> Response {
        let count = self.source.profiles().len();
        if index >= count {
            return Response::empty(Status::NotFound);
        }
        let slot = self.pictures.slot(index, format, count);
        // The frame is asked under the lock, so that a late request cannot put an
        // older picture back.
        let mut kept = lock(&slot);
        let Some(frame) = self.source.frame(index) else {
            return Response::empty(Status::Unavailable);
        };
        let content_type = match format {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
        };
        if let Some((version, file)) = kept.as_ref()
            && *version == frame.version()
        {
            return Response::shared(content_type, file.clone());
        }
        let Ok(file) = picture::encode(&frame, format, self.jpeg.as_ref()) else {
            return Response::empty(Status::Failed);
        };
        let file = Arc::new(file);
        *kept = Some((frame.version(), file.clone()));
        Response::shared(content_type, file)
    }
}
