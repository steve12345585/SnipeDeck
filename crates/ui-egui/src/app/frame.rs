use super::{SlideApp, json, media};
use craft::platform::autosave::{Autosave, AutosaveDoc, INTERVAL_CHOICES_MINUTES, interval_for_minutes};
use std::time::{Duration, Instant};

impl SlideApp {
    /// AutoRecover on a monotonic deadline, even when nothing is painted.
    pub(super) fn autosave_if_due(&mut self, ctx: &egui::Context) {
        if self.session.recovery_dir.is_none() {
            self.autosave = None;
            return;
        }
        let interval = Duration::try_from_secs_f64((self.session.prefs.recovery_minutes * 60.0).max(10.0))
            .ok()
            .or_else(|| INTERVAL_CHOICES_MINUTES.into_iter().max().and_then(interval_for_minutes));
        let autosave = self.autosave.get_or_insert_with(|| Autosave::new(interval));
        autosave.set_interval(interval);
        let docs: Vec<_> = self.session.documents().iter().map(|d| AutosaveDoc { id: d.uid, revision: d.revision, dirty: d.is_dirty() }).collect();
        let due = autosave.due(Instant::now(), docs.iter().copied());
        let mut failure = None;
        for uid in due.discard {
            if let Err(error) = self.session.execute("file.recovery.discard", &json!({"uid": uid})) {
                failure = Some(error.to_string());
            }
        }
        if !due.save.is_empty() {
            let result = self.session.execute("file.recovery.save", &json!({})).map(|_| ()).map_err(|error| error.to_string());
            for doc in docs.into_iter().filter(|doc| due.save.contains(&doc.id)) {
                let _ = autosave.finished(doc.id, doc.revision, result.clone());
            }
            if let Err(error) = result {
                failure = Some(error);
            }
        }
        if let Some(deadline) = autosave.deadline() {
            ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
        }
        if let Some(error) = failure {
            self.set_status_message(crate::i18n::Message::Fmt("Couldn't save AutoRecover information: {error}", vec![("error", error.to_string())]));
        }
    }

    /// Record where the editor was for the voice of `id` just started from the editor (its media
    /// bar, or a `media.*` command run with the editor at `selection`), so a slide or selection
    /// change before the next tick is measured from there.
    pub(crate) fn note_editor_media(&mut self, id: deckcraft_model::ShapeId, selection: &deckcraft_engine::Selection) {
        let (Some(d), Some(play)) = (self.session.active(), self.media.play_count(id)) else { return };
        if self.media.owner(id) != Some(media::Owner::Editor) || self.media_seen.get(&id).is_some_and(|(p, ..)| *p == play) {
            return;
        }
        let (slide, selected) = editor_place(&d.doc, selection);
        self.media_seen.insert(id, (play, slide, selected));
    }

    /// Media clocks. Voices belong to the open presentation: closing the last one, or switching
    /// decks, stops them. The editor's media also stops, as in PowerPoint, when its slide is left
    /// (#2329) or the clip is deselected (#2328); it keeps no position, so Play then starts it
    /// over. This runs from `logic` on every call so a minimized window keeps playing; texture
    /// upload stays in `ui`.
    pub(super) fn tick_media_clock(&mut self) {
        let uid = self.session.active().map(|d| d.uid);
        self.media.set_document(uid);
        if !self.media.any_active() {
            self.media_seen.clear();
            return;
        }
        if self.show.is_none()
            && let Some(d) = self.session.active()
        {
            let here: Vec<snipedeck_model::ShapeId> = if d.selection.target == snipedeck_engine::Target::Slides {
                media::slide_media(&d.doc, d.selection.slide).into_iter().map(|m| m.0).collect()
            } else {
                vec![]
            };
            let gone: Vec<_> =
                self.media.ids().into_iter().filter(|id| !here.contains(id) && self.media.owner(*id) == Some(media::Owner::Editor)).collect();
            for id in gone {
                self.media.stop(id);
            }
            self.media_seen.retain(|id, _| editor.contains(id) && self.media.status(*id).is_some());
        }
        self.media.tick_clock(self.clock.now());
    }
}

/// Where the editor is: its slide (none outside the slides) and the selected shapes.
/// The editor's slide (none away from the slides) and its selected shapes, sorted so selections
/// compare as sets.
fn editor_place(
    doc: &deckcraft_model::Presentation,
    sel: &deckcraft_engine::Selection,
) -> (Option<deckcraft_model::SlideId>, Vec<deckcraft_model::ShapeId>) {
    let slide = (sel.target == deckcraft_engine::Target::Slides).then(|| doc.slides.get(sel.slide).map(|s| s.id)).flatten();
    let mut shapes = sel.shapes.clone();
    shapes.sort_unstable();
    shapes.dedup();
    (slide, shapes)
}
