//! Verify time projection, navigation and bounded rendering independently of the platform painter.
use rustyui_canvas::lanes::*;

const M: i64 = 60_000;
/// Draw a sample grid and a pointer-transparent marker in application units.
fn project(frame: &mut Frame, data: &Lanes, state: &State, v: Viewport, position: i64) {
    frame.project(
        data,
        state,
        v,
        Decorations {
            ticks: Some(Ticks {
                origin: 0,
                step: 1_800_000u64.try_into().unwrap(),
            }),
            markers: &[Marker {
                id: 0,
                position,
                width: 1,
                input: MarkerInput::PassThrough,
            }],
        },
    );
}
/// Make an interval on the fixture axis.
fn show(id: u64, a: i64, b: i64) -> Interval {
    Interval {
        id,
        start: a * M,
        end: b * M,
    }
}
/// Create a measured slot with unequal ruler and lane dimensions.
fn viewport(slot: [i32; 4], clip: [i32; 4]) -> Viewport {
    Viewport::new(
        slot,
        clip,
        Metrics {
            label_width: 70,
            ruler_height: 20,
            row_height: 40,
        },
    )
    .unwrap()
}
/// Build lanes with unequal durations, duplicated cross-lane interval keys and explicit gaps.
fn schedule() -> Lanes {
    Lanes::new(vec![
        Lane {
            id: 2,
            intervals: vec![show(7, -10, 15), show(8, 15, 60), show(9, 60, 120)],
        },
        Lane {
            id: 6,
            intervals: vec![show(7, 0, 45), show(12, 45, 160)],
        },
        Lane {
            id: 9,
            intervals: vec![],
        },
    ])
    .unwrap()
}
#[test]
/// The label stays pinned, adjacent cells meet exactly, the marker passes clicks through, and the ruler stays fixed.
fn clip_and_pan_share_one_pixel_grid() {
    let data = schedule();
    let v = viewport([10, 10, 310, 100], [12, 14, 300, 87]);
    let mut s = State::new(0..120 * M, 60 * M).unwrap();
    let mut frame = Frame::default();
    project(&mut frame, &data, &s, v, 15 * M);
    let rect = |f: &Frame, item| f.regions().iter().find(|r| r.item == item).map(|r| r.rect);
    assert_eq!(rect(&frame, Item::Tick(0)), Some([80, 14, 120, 16]));
    assert_eq!(rect(&frame, Item::Marker(0)), Some([140, 14, 1, 87]));
    assert_eq!(rect(&frame, Item::Lane(2)), Some([12, 30, 68, 40]));
    assert_eq!(
        frame.hit(139, 31).unwrap().item(),
        Item::Interval {
            lane: 2,
            interval: 7
        }
    );
    assert_eq!(
        frame.hit(140, 31).unwrap().item(),
        Item::Interval {
            lane: 2,
            interval: 8
        }
    );
    assert_eq!(frame.hit(79, 31), Some(Hit::Lane(2)));
    assert!(frame.hit(140, 22).is_none() && frame.hit(312, 66).is_none());
    s.pan_pixels(&data, v, 60, 20);
    project(&mut frame, &data, &s, v, 30 * M);
    assert_eq!(s.start(), 15 * M);
    assert_eq!(rect(&frame, Item::Tick(30 * M)), Some([140, 14, 120, 16]));
    assert_eq!(rect(&frame, Item::Marker(0)), Some([140, 14, 1, 87]));
    assert_eq!(rect(&frame, Item::Lane(2)), Some([12, 30, 68, 20]));
    assert_eq!(
        frame.hit(259, 32).unwrap().item(),
        Item::Interval {
            lane: 2,
            interval: 8
        }
    );
    assert!(matches!(
        frame.hit(260, 32),
        Some(Hit::Interval { interval: 9, .. })
    ));
    assert_eq!(
        frame.hit(140, 66).unwrap().item(),
        Item::Interval {
            lane: 6,
            interval: 7
        }
    );
    project(&mut frame, &data, &s, v, 120 * M);
    assert!(rect(&frame, Item::Marker(0)).is_none());
}
#[test]
/// Retain the exact absolute time across long and short cells, model replacement and paging.
fn anchor_survives_range_and_model_replacement() {
    let data = schedule();
    let v = viewport([0, 0, 310, 100], [0, 0, 310, 100]);
    let mut s = State::new(0..90 * M, 60 * M).unwrap();
    s.set_start(25 * M);
    assert_eq!(s.start(), 25 * M);
    let cursor = Cursor {
        lane: 2,
        position: 53 * M,
    };
    assert!(s.focus(&data, v, cursor));
    assert_eq!(
        s.navigate(&data, v, Direction::Down, FocusPolicy::default()),
        Movement::Moved
    );
    let next = s.cursor().unwrap();
    assert_eq!(next, Cursor { lane: 6, ..cursor });
    assert_eq!(data.at(6, next.position).unwrap().id, 12);
    assert_eq!(
        s.navigate(&data, v, Direction::Up, FocusPolicy::default()),
        Movement::Moved
    );
    assert_eq!(s.cursor(), Some(cursor));
    s.navigate(&data, v, Direction::Right, FocusPolicy::default());
    let boundary = s.cursor().unwrap();
    assert_eq!(data.at(2, boundary.position).unwrap().id, 9);
    assert_eq!(
        s.navigate(&data, v, Direction::Right, FocusPolicy::default()),
        Movement::Boundary
    );
    let mut rows = schedule().lane(2).unwrap().intervals.clone();
    rows.push(show(13, 120, 180));
    let extended = Lanes::new(vec![
        Lane {
            id: 6,
            intervals: vec![],
        },
        Lane {
            id: 2,
            intervals: rows,
        },
    ])
    .unwrap();
    let old = s.start();
    s.set_window(-60 * M..180 * M).unwrap();
    assert_eq!((s.start(), s.cursor()), (old, Some(boundary)));
    assert_eq!(
        s.navigate(&extended, v, Direction::Right, FocusPolicy::default()),
        Movement::Moved
    );
    assert_eq!(extended.at(2, s.cursor().unwrap().position).unwrap().id, 13);
}
#[test]
/// A vast time range and thousands of mostly invisible records produce at most viewport-sized geometry.
fn bounded_projection_and_epoch_edges() {
    let intervals = (0..50_000)
        .map(|i| Interval {
            id: i as u64,
            start: i,
            end: i + 1,
        })
        .collect();
    let data = Lanes::new(vec![Lane { id: 1, intervals }]).unwrap();
    let v = viewport([0, 0, 310, 100], [0, 0, 310, 100]);
    let mut s = State::new(0..50_000, 50_000).unwrap();
    let mut f = Frame::default();
    project(&mut f, &data, &s, v, 2);
    assert!(f.regions().len() <= 243);
    for x in 70..310 {
        let Some(Hit::Interval {
            cursor, interval, ..
        }) = f.hit(x, 21)
        else {
            panic!("uncovered pixel {x}")
        };
        assert_eq!(data.at(1, cursor.position).unwrap().id, interval);
    }
    s = State::new(i64::MIN..i64::MAX, i64::MAX).unwrap();
    s.set_start(i64::MAX);
    project(&mut f, &data, &s, v, i64::MAX - 1);
    assert!(f.regions().len() <= 245);
    let empty = viewport([0, 0, 20, 5], [100, 100, 5, 5]);
    project(&mut f, &data, &s, empty, 0);
    assert!(f.regions().is_empty() && f.hit(2, 2).is_none());
}
#[test]
/// Reject ambiguous data once on ingestion and preserve the last legal time range.
fn invalid_geometry_is_rejected() {
    assert!(Lanes::new(vec![Lane {
        id: 1,
        intervals: vec![show(4, 0, 5), show(6, 4, 7)]
    }])
    .is_err());
    assert!(Lanes::new(vec![
        Lane {
            id: 1,
            intervals: vec![]
        },
        Lane {
            id: 1,
            intervals: vec![]
        }
    ])
    .is_err());
    assert!(Lanes::new(vec![Lane {
        id: 2,
        intervals: vec![show(1, 0, 5), show(1, 5, 7)]
    }])
    .is_err());
    let mut s = State::new(0..10, 4).unwrap();
    s.set_start(6);
    assert!(s.set_window(5..5).is_err());
    assert_eq!(s.start(), 6);
    assert!(Viewport::new(
        [0, 0, 10, 10],
        [0, 0, 10, 10],
        Metrics {
            label_width: 1,
            ruler_height: 1,
            row_height: 0
        }
    )
    .is_err());
}

#[test]
/// Compare indexed hits with every visible pixel of sparse clipped rows, including empty lanes and holes.
fn indexed_hits_match_a_linear_reference() {
    let data = Lanes::new(vec![
        Lane {
            id: 0,
            intervals: vec![],
        },
        Lane {
            id: 1,
            intervals: vec![
                Interval {
                    id: 9,
                    start: -7,
                    end: 2,
                },
                Interval {
                    id: 1,
                    start: 6,
                    end: 9,
                },
            ],
        },
    ])
    .unwrap();
    for (width, labels) in [(5, 5), (7, 0), (13, 3), (42, 8)] {
        let v = Viewport::new(
            [-4, -3, width, 23],
            [-2, -2, width, 19],
            Metrics {
                row_height: 8,
                label_width: labels,
                ruler_height: 4,
            },
        )
        .unwrap();
        let mut s = State::new(-10..15, 13).unwrap();
        s.set_start(-3);
        let mut frame = Frame::default();
        project(&mut frame, &data, &s, v, 6);
        for y in -5..24 {
            for x in -6..44 {
                let expected = frame
                    .regions()
                    .iter()
                    .find(|r| {
                        let [l, t, w, h] = r.rect;
                        matches!(r.item, Item::Lane(_) | Item::Interval { .. })
                            && (l..l + w).contains(&x)
                            && (t..t + h).contains(&y)
                    })
                    .map(|r| r.item);
                let hit = frame.hit(x, y);
                assert_eq!(hit.map(Hit::item), expected);
                if let Some(Hit::Interval {
                    cursor, interval, ..
                }) = hit
                {
                    assert_eq!(data.at(cursor.lane, cursor.position).unwrap().id, interval);
                }
            }
        }
        frame.clear();
        assert!(frame.hit(0, 7).is_none());
    }
}

#[test]
/// Overlay input order follows painted intersections, including clipping and a fully hidden pane.
fn capturing_markers_obey_paint_order() {
    let lanes = schedule();
    let state = State::new(0..100, 100).unwrap();
    let v = viewport([0, 0, 170, 100], [72, 5, 40, 52]);
    let marker = |id, position, width, input| Marker {
        id,
        position,
        width,
        input,
    };
    let overlays = [
        marker(10, 0, 10, MarkerInput::Capture),
        marker(11, 4, 8, MarkerInput::Capture),
        marker(12, 5, 8, MarkerInput::PassThrough),
        marker(13, 8, 0, MarkerInput::Capture),
    ];
    let mut frame = Frame::default();
    frame.project(
        &lanes,
        &state,
        v,
        Decorations {
            ticks: None,
            markers: &overlays,
        },
    );
    assert_eq!(frame.hit(72, 8), Some(Hit::Marker(10)));
    assert_eq!(frame.hit(77, 22), Some(Hit::Marker(11)));
    assert!(matches!(frame.hit(82, 22), Some(Hit::Interval { .. })));
    assert_eq!(frame.hit(71, 8), None);
    frame.project(&lanes, &state, v, Decorations::default());
    assert!(frame.hit(77, 8).is_none());
    assert!(Ticks::new(0, 0).is_err());
}
#[test]
/// Nearest-interval focus breaks equal distances toward the previous interval and honors range clipping.
fn focus_can_snap_to_task_starts() {
    let data = Lanes::new(vec![
        Lane {
            id: 1,
            intervals: vec![],
        },
        Lane {
            id: 2,
            intervals: vec![
                Interval {
                    id: 4,
                    start: -3,
                    end: 3,
                },
                Interval {
                    id: 5,
                    start: 8,
                    end: 12,
                },
            ],
        },
        Lane {
            id: 3,
            intervals: vec![],
        },
    ])
    .unwrap();
    let v = viewport([0, 0, 160, 80], [0, 0, 160, 80]);
    let mut state = State::new(0..10, 10).unwrap();
    let policy = FocusPolicy {
        across: Across::NearestInterval,
        anchor: Anchor::Start,
    };
    assert!(state.focus(
        &data,
        v,
        Cursor {
            lane: 1,
            position: 5
        }
    ));
    assert_eq!(
        state.navigate(&data, v, Direction::Down, policy),
        Movement::Moved
    );
    assert_eq!(
        state.cursor(),
        Some(Cursor {
            lane: 2,
            position: 0
        })
    );
    assert_eq!(
        state.navigate(&data, v, Direction::Right, policy),
        Movement::Moved
    );
    assert_eq!(
        state.cursor(),
        Some(Cursor {
            lane: 2,
            position: 8
        })
    );
    assert_eq!(
        state.navigate(&data, v, Direction::Down, policy),
        Movement::Boundary
    );
}
