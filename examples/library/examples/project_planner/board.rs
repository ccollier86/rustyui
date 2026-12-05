//! Present project days, team tasks and an interactive deadline through the shared interval layout.
use super::{plan, view};
use rustyui_sdl2::{
    canvas::{lanes::*, Face, Interaction, MediaPainter, MediaSlot, Painter},
    SdlPainter,
};

pub(super) struct Board {
    lanes: Lanes,
    state: State,
    pub(super) frame: Frame,
    viewport: Option<Viewport>,
    pub(super) selection: String,
}
impl Board {
    /// Load the project plan with an eight-day visible span that can pan within ten working days.
    pub(super) fn new() -> Result<Self, String> {
        Ok(Self {
            lanes: plan::lanes()?,
            state: State::new(0..10, 8)?,
            frame: Frame::default(),
            viewport: None,
            selection: "Project day 1 · Research".into(),
        })
    }
    /// Resolve keyboard focus to a work package using the planner's independent task catalog.
    fn describe(&mut self) {
        if let Some(c) = self.state.cursor() {
            let task = self
                .lanes
                .at(c.lane, c.position)
                .map_or("Unallocated", |i| plan::TASKS[i.id as usize]);
            self.selection = format!(
                "{} · {task} · Day {}",
                plan::TEAMS[c.lane as usize],
                c.position + 1
            );
        }
    }
    /// Snap a cross-team move to the nearest task's first working day.
    pub(super) fn navigate(&mut self, d: Direction) -> bool {
        let Some(v) = self.viewport else { return false };
        if self.state.navigate(
            &self.lanes,
            v,
            d,
            FocusPolicy {
                across: Across::NearestInterval,
                anchor: Anchor::Start,
            },
        ) == Movement::Boundary
        {
            return false;
        }
        self.describe();
        true
    }
    /// Route a released pointer to a milestone, team or specific task in the painted frame.
    pub(super) fn select(&mut self, hit: Hit) {
        let Some(v) = self.viewport else { return };
        let cursor = match hit {
            Hit::Marker(_) => {
                self.selection = "Release candidate due · Day 7".into();
                return;
            }
            Hit::Lane(lane) => Cursor {
                lane,
                position: self
                    .state
                    .cursor()
                    .map_or(self.state.start(), |c| c.position),
            },
            Hit::Interval { cursor, .. } => cursor,
        };
        self.state.focus(&self.lanes, v, cursor);
        self.describe();
    }
    /// Pan all teams together when the pointer is inside the authored board.
    pub(super) fn pan(&mut self, x: i32, y: i32, dx: i32, dy: i32) -> bool {
        let Some(v) = self.viewport.filter(|v| v.contains(x, y)) else {
            return false;
        };
        self.state.pan_pixels(&self.lanes, v, dx, dy);
        true
    }
    /// Project the board and paint only clipped regions using application typography and labels.
    fn paint_board(&mut self, p: &mut SdlPainter<'_>, slot: MediaSlot<'_>) -> Result<(), String> {
        let v = Viewport::from_slot(
            slot,
            Metrics {
                label_width: 128,
                ruler_height: 30,
                row_height: 46,
            },
        )?;
        self.viewport = Some(v);
        if self.state.cursor().is_none() {
            self.state.focus(
                &self.lanes,
                v,
                Cursor {
                    lane: 0,
                    position: 0,
                },
            );
        }
        self.frame.project(
            &self.lanes,
            &self.state,
            v,
            Decorations {
                ticks: Some(Ticks::new(0, 2)?),
                markers: &[Marker {
                    id: 7,
                    position: 6,
                    width: 4,
                    input: MarkerInput::Capture,
                }],
            },
        );
        let selected = self
            .state
            .cursor()
            .and_then(|c| self.lanes.at(c.lane, c.position).map(|i| (c.lane, i.id)));
        for region in self.frame.regions() {
            let [x, y, w, h] = region.rect;
            let (label, color) = match region.item {
                Item::Tick(day) => (format!("Day {}", day + 1), 0x34423d),
                Item::Lane(id) => (plan::TEAMS[id as usize].to_owned(), 0x384640),
                Item::Interval { lane, interval } => (
                    plan::TASKS[interval as usize].to_owned(),
                    if selected == Some((lane, interval)) {
                        0x427b6c
                    } else {
                        0x485d56
                    },
                ),
                Item::Marker(_) => {
                    p.rect(x, y, w as u32, h as u32, 0xf4c884)?;
                    continue;
                }
            };
            p.with_clip(region.rect, |p| {
                p.rect(x, y, (w - 1) as u32, (h - 1) as u32, color)?;
                if w > 10 {
                    p.ellipsized(
                        (x + 5, y + 5, (w - 10) as u32),
                        Face::Sans,
                        14,
                        0xf2f5eb,
                        &label,
                    )?;
                }
                Ok(())
            })?;
        }
        Ok(())
    }
    /// Compose the native board into the compiled HTML and clear any stale pointer geometry.
    pub(super) fn draw(
        &mut self,
        p: &mut SdlPainter<'_>,
        ui: &mut Interaction,
    ) -> Result<(), String> {
        self.frame.clear();
        self.viewport = None;
        let selection = self.selection.clone();
        let mut present = |p: &mut SdlPainter<'_>, slot: MediaSlot<'_>| self.paint_board(p, slot);
        view::paint_with_props(
            &mut MediaPainter::new(p, &mut present),
            ui,
            &view::Props {
                selection: Some(&selection),
            },
        )
    }
}
