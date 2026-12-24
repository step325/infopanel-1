//! The messages at the corner of the window.

use std::time::Duration;

use eframe::egui::{Align2, Area, Color32, Context, Frame, Id, RichText, Ui};

use crate::text::dialogs;
use crate::{Notice, NoticeKind};

/// The messages on the screen, each with the time it leaves at.
#[derive(Default)]
pub(crate) struct Toasts(Vec<(Notice, f64)>);

fn color(kind: NoticeKind) -> Color32 {
    match kind {
        NoticeKind::Success => Color32::from_rgb(46, 160, 67),
        NoticeKind::Info => Color32::from_rgb(56, 139, 253),
        NoticeKind::Error => Color32::from_rgb(218, 54, 51),
    }
}

/// One message; true when the user closes it.
fn draw(ui: &mut Ui, notice: &Notice) -> bool {
    let mut closed = false;
    Frame::popup(ui.style()).show(ui, |ui| {
        ui.set_width(320.0);
        ui.horizontal(|ui| {
            let title = RichText::new(&notice.title).strong();
            ui.label(title.color(color(notice.kind)));
            closed = ui.small_button(dialogs::DISMISS_NOTICE).clicked();
        });
        ui.label(&notice.message);
    });
    closed
}

impl Toasts {
    pub(crate) fn show(&mut self, ctx: &Context, fresh: Vec<Notice>) {
        let now = ctx.input(|input| input.time);
        let timed = fresh.into_iter().map(|notice| {
            let until = now + notice.duration.as_secs_f64();
            (notice, until)
        });
        self.0.extend(timed);
        self.0.retain(|(_, until)| *until > now);
        let Some(next) = self.0.iter().map(|(_, until)| *until).reduce(f64::min) else {
            return;
        };
        Area::new(Id::unique("toasts"))
            .anchor(Align2::RIGHT_BOTTOM, [-12.0, -12.0])
            .show(ctx, |ui| self.0.retain(|(notice, _)| !draw(ui, notice)));
        let left = (next - now).clamp(0.0, 60.0);
        ctx.request_repaint_after(Duration::from_secs_f64(left));
    }
}
