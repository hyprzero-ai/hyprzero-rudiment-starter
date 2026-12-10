//! Entry point for the commands and the panel declared in rudiment.template.json.
//!
//! **Run** answers `Ready` and sets the panel's level. **Show panel** opens a
//! small floating panel. Two things in it are worth copying:
//!
//! - The level meter shows a live value. The program sets it with
//!   `set_live_level`; HyprZero repaints the meter without drawing the view
//!   again. Anything that moves (a level, a clock, a playhead) works this way.
//! - The program watches the `access` topic: what the manifest's
//!   `application.access` asks for and whether the person allowed it. A topic
//!   arrives once with `watch` and again as `Event::Changed` when it changes,
//!   so nothing asks on a timer.
use hyprzero_rudiment_sdk::prelude::*;

const PANEL: &str = "panel";
const LEVEL: &str = "level";

struct Program {
    /// How many times Run ran: it picks the next level.
    runs: usize,
    /// The panel shows its details: its drawing asks for a larger window.
    large: bool,
    /// The `access` topic as HyprZero last sent it.
    access: Json,
    /// The panel as HyprZero last asked for it, to have it drawn again.
    panel: Option<View>,
}

impl Rudiment for Program {
    fn new(hypr: &Hypr) -> Self {
        let access = hypr
            .app()
            .watch("access")
            .unwrap_or_else(|_| Json::array(Vec::<Json>::new()));
        Self {
            runs: 0,
            large: false,
            access,
            panel: None,
        }
    }

    fn command(&mut self, command: &Command, hypr: &Hypr) -> Result<Json> {
        match command.id.as_str() {
            "run" => {
                self.runs += 1;
                // Linear amplitude: 1 is 0 dBFS.
                let level = [0.1, 0.35, 0.9][self.runs % 3];
                hypr.set_live_level(LEVEL, level, level, false)?;
                Ok(Json::from("Ready"))
            }
            "panel" => {
                hypr.app().show_panel(PANEL)?;
                Ok(Json::Null)
            }
            id => Err(Error::failed(format!("Unknown command {id}"))),
        }
    }

    fn event(&mut self, event: &Event, hypr: &Hypr) {
        if let Event::Changed { topic, value } = event
            && topic == "access"
        {
            self.access = value.clone();
            if let Some(panel) = &self.panel {
                hypr.redraw(panel);
            }
        }
    }

    fn view(&mut self, view: &View, ui: &mut Ui, _hypr: &Hypr) {
        if view.surface != Surface::Panel {
            return;
        }
        self.panel = Some(view.clone());
        // The window takes the size the drawing asks for. `Keep` leaves it
        // where the person put it.
        let size = if self.large {
            [300., 220.]
        } else {
            [240., 160.]
        };
        ui.window(size, Anchor::Keep);
        ui.row(|ui| {
            ui.window_grip();
            ui.label("My Rudiment");
            ui.spacer();
            ui.close_panel_button("close", "Close");
        });
        ui.meter(Live::Value(LEVEL))
            .size(size[0] - 32., 8.)
            .label("Level");
        ui.row(|ui| {
            ui.button("size", if self.large { "Smaller" } else { "Larger" });
            ui.button("hide", "Hide");
        });
        if self.large {
            // A label does not wrap: one short line each.
            for line in access_lines(&self.access) {
                ui.label(&line).muted();
            }
        }
    }

    fn input(&mut self, _view: &View, element: &str, input: &Input, hypr: &Hypr) -> bool {
        match (element, input) {
            ("size", Input::Click) => {
                self.large = !self.large;
                true
            }
            // The panel leaves the screen and keeps its state. Show panel
            // brings it back.
            ("hide", Input::Click) => {
                if let Err(error) = hypr.app().hide_panel(PANEL) {
                    hypr.log(&format!("My Rudiment: {error}"));
                }
                false
            }
            _ => false,
        }
    }
}

/// What the `access` topic says, a line per capability.
fn access_lines(access: &Json) -> Vec<String> {
    let rows = access.as_array().unwrap_or_default();
    if rows.is_empty() {
        return vec![
            "Asks for no access.".into(),
            "Add it under application.access.".into(),
        ];
    }
    rows.iter()
        .map(|row| {
            format!(
                "{}: {}",
                row["capability"].as_str().unwrap_or("?"),
                row["grant"].as_str().unwrap_or("?").replace('_', " ")
            )
        })
        .collect()
}

rudiment!(Program);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_access_lines_name_each_capability_and_its_grant() {
        assert_eq!(
            access_lines(&Json::array(Vec::<Json>::new()))[0],
            "Asks for no access."
        );
        let access = Json::array([Json::object()
            .with("capability", "microphone")
            .with("grant", "not_asked")]);
        assert_eq!(access_lines(&access), ["microphone: not asked"]);
    }
}
