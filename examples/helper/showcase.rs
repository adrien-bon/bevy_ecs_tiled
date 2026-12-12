//! Scripted capture used to produce the showcase GIFs (see `tools/showcase/`).
//!
//! The plugin does nothing unless the `SHOWCASE` environment variable points to a
//! timeline script. When it does, the app runs with a fixed time step, replays
//! the timeline (camera moves, key presses, file edits, captions) and saves every
//! recorded frame as a PNG file, then exits.
//!
//! Timeline format: one event per line, `<seconds> <action> [args...]`, `#` starts a comment.
//!
//! | action                      | effect                                                      |
//! |-----------------------------|-------------------------------------------------------------|
//! | `window <w> <h>`            | resize the primary window                                   |
//! | `hide_ui`                   | hide every root UI node (help texts, overlays...)           |
//! | `record`                    | start saving frames                                         |
//! | `camera <x> <y> <scale>`    | camera keyframe, smoothly interpolated with the next one    |
//! | `zoom <scale>`              | set the camera zoom only (for cameras moved by the app)     |
//! | `press <KeyCode>`           | press a key (e.g. `KeyD`, `F2`, `Space`)                     |
//! | `release <KeyCode>`         | release a key                                               |
//! | `copy <src> <dst>`          | copy a file (relative to the crate root), e.g. to hot-reload |
//! | `caption <text...>`         | display a caption at the bottom of the screen (empty: hide) |
//! | `end`                       | stop recording and exit                                     |

use std::path::PathBuf;
use std::time::Duration;

use bevy::{
    camera::RenderTarget,
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
    ui::widget::ViewportNode,
    window::PrimaryWindow,
};

/// Frame rate of the capture: one frame of the app is one frame of the GIF.
const FPS: f64 = 30.;
/// Real time to wait before starting the timeline. Until the first screenshot, frames
/// run much faster than real time while assets (maps, fonts...) load in real time:
/// without this delay, the first recorded frames can miss tiles or captions.
const WARMUP: Duration = Duration::from_secs(3);
/// Number of screenshots discarded at the start of a recording (see [`capture`]).
const SKIPPED_FRAMES: u32 = 2;
/// Number of frames to wait after `end` so pending screenshots are written.
const EXIT_DELAY_FRAMES: u32 = 20;

pub struct ShowcasePlugin;

impl Plugin for ShowcasePlugin {
    fn build(&self, app: &mut App) {
        let Some(timeline) = Timeline::from_env() else {
            return;
        };
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1. / FPS,
        )))
        .insert_resource(timeline)
        .add_systems(Startup, spawn_caption)
        .add_systems(PreUpdate, run_timeline.after(InputSystems))
        .add_systems(Update, (move_camera, hide_ui))
        .add_systems(Last, capture);
    }
}

/// Is a showcase capture running?
pub fn is_active() -> bool {
    std::env::var_os("SHOWCASE").is_some()
}

#[derive(Clone, Debug)]
enum Action {
    Window(f32, f32),
    HideUi,
    Record,
    Camera(Vec2, f32),
    Zoom(f32),
    Press(KeyCode),
    Release(KeyCode),
    Copy(String, String),
    Caption(String),
    End,
}

#[derive(Resource)]
struct Timeline {
    events: Vec<(f64, Action)>,
    cameras: Vec<(f64, Vec2, f32)>,
    next: usize,
    frame: u32,
    recorded: u32,
    recording: bool,
    hide_ui: bool,
    started: std::time::Instant,
    /// Width requested by the `window` action: camera scales and caption size are given
    /// for this width, then adapted to the actual window width (the window manager may
    /// not honor the requested size).
    reference_width: Option<f32>,
    /// Zoom set by the `zoom` action.
    zoom: Option<f32>,
    /// Screenshots to discard at the start of the recording.
    skip: u32,
    end_frame: Option<u32>,
    out_dir: PathBuf,
}

impl Timeline {
    fn from_env() -> Option<Self> {
        let path = PathBuf::from(std::env::var_os("SHOWCASE")?);
        let script = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read showcase script {path:?}: {e}"));
        let out_dir = std::env::var_os("SHOWCASE_OUT")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from("target/showcase").join(path.file_stem().unwrap_or_default())
            });
        let _ = std::fs::remove_dir_all(&out_dir);
        std::fs::create_dir_all(&out_dir).expect("cannot create showcase output directory");

        let mut events = Vec::new();
        for (n, line) in script.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let (t, action) = parse_line(line)
                .unwrap_or_else(|| panic!("{path:?}:{}: invalid line '{line}'", n + 1));
            events.push((t, action));
        }
        events.sort_by(|a, b| a.0.total_cmp(&b.0));
        let cameras = events
            .iter()
            .filter_map(|(t, a)| match a {
                Action::Camera(pos, scale) => Some((*t, *pos, *scale)),
                _ => None,
            })
            .collect();

        Some(Self {
            events,
            cameras,
            next: 0,
            frame: 0,
            recorded: 0,
            recording: false,
            hide_ui: false,
            started: std::time::Instant::now(),
            reference_width: None,
            skip: 0,
            zoom: None,
            end_frame: None,
            out_dir,
        })
    }

    fn time(&self) -> f64 {
        self.frame as f64 / FPS
    }

    /// Camera position and scale at the current time, if the timeline drives the camera.
    fn camera(&self) -> Option<(Vec2, f32)> {
        let t = self.time();
        let first = self.cameras.first()?;
        if t <= first.0 {
            return Some((first.1, first.2));
        }
        for w in self.cameras.windows(2) {
            let ((t0, p0, s0), (t1, p1, s1)) = (w[0], w[1]);
            if t <= t1 {
                let x = ((t - t0) / (t1 - t0)) as f32;
                let x = x * x * (3. - 2. * x); // smoothstep
                // Interpolate zoom geometrically so it feels linear.
                return Some((p0.lerp(p1, x), s0 * (s1 / s0).powf(x)));
            }
        }
        let last = self.cameras.last()?;
        Some((last.1, last.2))
    }
}

fn parse_line(line: &str) -> Option<(f64, Action)> {
    let mut words = line.split_whitespace();
    let t: f64 = words.next()?.parse().ok()?;
    let action = words.next()?;
    let args: Vec<&str> = words.collect();
    let num = |i: usize| args.get(i).and_then(|s| s.parse::<f32>().ok());
    let action = match action {
        "window" => Action::Window(num(0)?, num(1)?),
        "hide_ui" => Action::HideUi,
        "record" => Action::Record,
        "camera" => Action::Camera(Vec2::new(num(0)?, num(1)?), num(2)?),
        "zoom" => Action::Zoom(num(0)?),
        "press" => Action::Press(parse_key(args.first()?)?),
        "release" => Action::Release(parse_key(args.first()?)?),
        "copy" => Action::Copy(args.first()?.to_string(), args.get(1)?.to_string()),
        "caption" => Action::Caption(args.join(" ")),
        "end" => Action::End,
        _ => return None,
    };
    Some((t, action))
}

fn parse_key(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    [
        KeyA,
        KeyB,
        KeyC,
        KeyD,
        KeyE,
        KeyF,
        KeyG,
        KeyH,
        KeyI,
        KeyJ,
        KeyK,
        KeyL,
        KeyM,
        KeyN,
        KeyO,
        KeyP,
        KeyQ,
        KeyR,
        KeyS,
        KeyT,
        KeyU,
        KeyV,
        KeyW,
        KeyX,
        KeyY,
        KeyZ,
        Digit0,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        F1,
        F2,
        F3,
        F4,
        F5,
        Space,
        Enter,
        Escape,
        Tab,
        ShiftLeft,
        ControlLeft,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        Equal,
        Minus,
    ]
    .into_iter()
    .find(|k| format!("{k:?}") == name)
}

#[derive(Component)]
struct Caption;

fn spawn_caption(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Showcase caption"),
            Caption,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(16.),
                width: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            GlobalZIndex(i32::MAX),
        ))
        .with_child((
            Node {
                padding: UiRect::axes(Val::Px(14.), Val::Px(6.)),
                border_radius: BorderRadius::all(Val::Px(6.)),
                ..default()
            },
            BackgroundColor(Color::srgba(0., 0., 0., 0.7)),
            Text::default(),
            TextFont {
                font_size: FontSize::Px(24.),
                ..default()
            },
            TextColor(Color::WHITE),
        ));
}

#[allow(clippy::too_many_arguments)]
fn run_timeline(
    mut timeline: ResMut<Timeline>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut caption: Query<(&mut Visibility, &Children), With<Caption>>,
    mut texts: Query<&mut Text>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(end) = timeline.end_frame {
        if timeline.frame >= end + EXIT_DELAY_FRAMES {
            info!(
                "Showcase: {} frames saved to {:?}",
                timeline.recorded, timeline.out_dir
            );
            exit.write(AppExit::Success);
        }
        timeline.frame += 1;
        return;
    }

    if timeline.frame == 0 && timeline.started.elapsed() < WARMUP {
        return;
    }
    let now = timeline.time();
    while let Some((t, action)) = timeline.events.get(timeline.next).cloned() {
        if t > now {
            break;
        }
        timeline.next += 1;
        debug!(
            "Showcase: frame {} (t={now:.2}): {action:?}",
            timeline.frame
        );
        match action {
            Action::Window(w, h) => {
                timeline.reference_width = Some(w);
                if let Ok(mut window) = windows.single_mut() {
                    window.resolution.set_scale_factor_override(Some(1.));
                    window.resolution.set(w, h);
                    window.resizable = false;
                }
            }
            Action::HideUi => timeline.hide_ui = true,
            Action::Record => {
                timeline.recording = true;
                timeline.skip = SKIPPED_FRAMES;
            }
            Action::Camera(..) => {}
            Action::Zoom(scale) => timeline.zoom = Some(scale),
            Action::Press(key) => keys.press(key),
            Action::Release(key) => keys.release(key),
            Action::Copy(src, dst) => {
                if let Err(e) = std::fs::copy(&src, &dst) {
                    error!("Showcase: cannot copy {src} to {dst}: {e}");
                }
            }
            Action::Caption(text) => {
                for (mut visibility, children) in &mut caption {
                    *visibility = if text.is_empty() {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                    for child in children {
                        if let Ok(mut t) = texts.get_mut(*child) {
                            t.0.clone_from(&text);
                        }
                    }
                }
            }
            Action::End => {
                timeline.recording = false;
                timeline.end_frame = Some(timeline.frame);
            }
        }
    }
    timeline.frame += 1;
}

/// Ratio between the reference width (`window` action) and the actual window width.
fn width_ratio(timeline: &Timeline, windows: &Query<&Window, With<PrimaryWindow>>) -> f32 {
    match (timeline.reference_width, windows.single()) {
        (Some(reference), Ok(window)) if window.width() > 0. => reference / window.width(),
        _ => 1.,
    }
}

fn move_camera(
    timeline: Res<Timeline>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Transform, &mut Projection, Option<&RenderTarget>), With<Camera2d>>,
    mut ui_scale: ResMut<UiScale>,
) {
    let ratio = width_ratio(&timeline, &windows);
    // Keep the caption size proportional to the window.
    let ui = 1. / ratio;
    if (ui_scale.0 - ui).abs() > f32::EPSILON {
        ui_scale.0 = ui;
    }
    let keyframe = timeline.camera();
    let Some(scale) = keyframe.map(|(_, scale)| scale).or(timeline.zoom) else {
        return;
    };
    let scale = scale * ratio;
    for (mut transform, mut projection, target) in &mut cameras {
        // Only drive cameras rendering to the window (not a minimap rendering to an image).
        if matches!(target, Some(RenderTarget::Image(_))) {
            continue;
        }
        if let Some((pos, _)) = keyframe {
            transform.translation.x = pos.x;
            transform.translation.y = pos.y;
        }
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scale = scale;
        }
    }
}

/// Root UI nodes hidden by the `hide_ui` action: everything but the caption and
/// viewports (e.g. a minimap).
type HiddenUiFilter = (
    With<Node>,
    Without<ChildOf>,
    Without<Caption>,
    Without<ViewportNode>,
);

fn hide_ui(timeline: Res<Timeline>, mut nodes: Query<&mut Visibility, HiddenUiFilter>) {
    if !timeline.hide_ui {
        return;
    }
    for mut visibility in &mut nodes {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

fn capture(mut commands: Commands, mut timeline: ResMut<Timeline>) {
    if !timeline.recording {
        return;
    }
    // The first screenshots of a recording miss the UI layer (captions): take them
    // but do not save them.
    if timeline.skip > 0 {
        timeline.skip -= 1;
        commands.spawn(Screenshot::primary_window());
        return;
    }
    let path = timeline
        .out_dir
        .join(format!("frame_{:05}.png", timeline.recorded));
    timeline.recorded += 1;
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path));
}
