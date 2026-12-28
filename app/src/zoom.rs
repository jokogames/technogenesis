//! How close one looks: the wheel or two fingers zoom, a drag moves the view, and a life form
//! picked while close is followed, down to the atoms of its strand.

use crate::lab::{Blocks, Lab};
use bevy::camera::ScalingMode;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::input::touch::Touches;
use bevy::prelude::*;

/// The side of the water a magnification of 1 shows whole.
const USUAL_ARENA: f32 = 900.0;
/// Closest look: an atom is then a few millimeters wide on the screen.
const MAX_ZOOM: f32 = 40.0;
/// The whole square in view, whatever the window's shape, with a little water around it.
const MARGIN: f32 = 1.08;
/// Pixels the pointer moves before a press is a drag and no longer a click.
const DRAG: f32 = 6.0;

pub struct ZoomPlugin;

impl Plugin for ZoomPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Zoom>()
            .add_systems(Update, (gestures, ease, keyboard).chain())
            .add_systems(PostUpdate, aim.before(TransformSystems::Propagate));
    }
}

#[derive(Resource)]
pub struct Zoom {
    /// How many times closer than the whole lab, now.
    pub now: f32,
    /// Where `now` is going.
    wanted: f32,
    /// The point of the lab in the middle of the window.
    pub center: Vec2,
    /// The point that stays where it is on the screen while the zoom changes.
    anchor: Option<Vec2>,
    /// Whether the view goes along with the life form picked.
    follow: bool,
    /// Half of what the window shows, in lab units.
    pub half_view: Vec2,
    /// The side of the water, which the settings can change at any time.
    arena: f32,
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            now: 1.0,
            wanted: 1.0,
            center: Vec2::ZERO,
            anchor: None,
            follow: false,
            half_view: Vec2::splat(1e6),
            arena: USUAL_ARENA,
        }
    }
}

impl Zoom {
    /// The smallest side the camera shows of a lab this wide, before any zoom.
    pub fn whole(arena: f32) -> f32 {
        arena * MARGIN
    }

    /// Close enough that strands are what one looks at.
    pub fn is_close(&self) -> bool {
        self.wanted * USUAL_ARENA / self.arena > 4.0
    }

    /// How large things look, whatever the size of the water: 1 for the usual one seen whole.
    pub fn magnification(&self) -> f32 {
        self.now * USUAL_ARENA / self.arena
    }

    fn closest(&self) -> f32 {
        MAX_ZOOM * self.arena / USUAL_ARENA
    }

    /// How much of the strands shows, from 0 (from afar) to 1.
    pub fn detail(&self) -> f32 {
        let t = ((self.magnification() - 1.8) / 2.2).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Whether a disc is in the window.
    pub fn sees(&self, center: Vec2, radius: f32) -> bool {
        let gap = (center - self.center).abs() - self.half_view;
        gap.max_element() < radius
    }

    /// Goes to the life form picked, close enough for its body to fill the window.
    pub fn go_to_strand(&mut self, radius: f32) {
        self.wanted = (Self::whole(self.arena) / (radius * 2.6)).clamp(1.0, self.closest());
        self.anchor = None;
        self.follow = true;
    }

    pub fn go_back(&mut self) {
        self.wanted = 1.0;
        self.anchor = None;
        self.follow = false;
    }

    pub fn follow(&mut self) {
        self.follow = true;
    }

    /// Looks from this close, for the pictures.
    #[cfg(feature = "shots")]
    pub fn look(&mut self, zoom: f32) {
        self.wanted = zoom;
    }

    fn scale(&mut self, factor: f32, anchor: Vec2) {
        self.wanted = (self.wanted * factor).clamp(1.0, self.closest());
        self.anchor = Some(anchor);
    }
}

/// A press on the lab, not on a panel, that may turn into a drag.
#[derive(Default)]
struct Press {
    from: Option<Vec2>,
    last: Vec2,
    dragged: bool,
}

type Panels<'w, 's> = Query<
    'w,
    's,
    (
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static InheritedVisibility,
    ),
    With<Blocks>,
>;

/// The wheel, drags and pinches move the view; a press that did not move picks the life form
/// under it to inspect, or lets go of it.
#[allow(clippy::too_many_arguments)]
fn gestures(
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    touches: Res<Touches>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    panels: Panels,
    mut lab: ResMut<Lab>,
    mut zoom: ResMut<Zoom>,
    mut press: Local<Press>,
    mut pinch: Local<Option<f32>>,
) {
    let (Ok(window), Ok((camera, placed))) = (windows.single(), cameras.single()) else {
        return;
    };
    let on_panel = |point: Vec2| {
        let physical = point * window.scale_factor();
        panels.iter().any(|(node, transform, visible)| {
            visible.get() && !node.is_empty() && node.contains_point(*transform, physical)
        })
    };
    let in_lab = |point: Vec2| camera.viewport_to_world_2d(placed, point).ok();

    if scroll.delta.y != 0.0
        && let Some(point) = window.cursor_position()
        && !on_panel(point)
        && let Some(anchor) = in_lab(point)
    {
        let notches = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 100.0,
        };
        zoom.scale(1.3f32.powf(notches.clamp(-4.0, 4.0)), anchor);
    }

    let fingers: Vec<Vec2> = touches.iter().map(|t| t.position()).collect();
    if let [a, b, ..] = fingers[..] {
        let spread = a.distance(b).max(1.0);
        if let Some(before) = *pinch
            && let Some(anchor) = in_lab((a + b) * 0.5)
        {
            zoom.scale(spread / before, anchor);
        }
        *pinch = Some(spread);
        press.from = None;
        return;
    }
    if pinch.is_some() {
        // The finger that stays after a pinch neither picks nor drags.
        if fingers.is_empty() {
            *pinch = None;
        }
        return;
    }

    let started = if mouse.just_pressed(MouseButton::Left) {
        window.cursor_position()
    } else {
        touches.iter_just_pressed().next().map(|t| t.position())
    };
    if let Some(point) = started {
        *press = Press {
            from: (!on_panel(point)).then_some(point),
            last: point,
            dragged: false,
        };
    }
    let Some(from) = press.from else {
        return;
    };
    let held = if let Some(&finger) = fingers.first() {
        Some(finger)
    } else if mouse.pressed(MouseButton::Left) {
        window.cursor_position()
    } else {
        None
    };
    if let Some(point) = held {
        press.dragged |= point.distance(from) > DRAG;
        if press.dragged
            && let (Some(before), Some(after)) = (in_lab(press.last), in_lab(point))
        {
            zoom.center += before - after;
            zoom.anchor = None;
            zoom.follow = false;
        }
        press.last = point;
    } else {
        if !press.dragged
            && let Some(point) = in_lab(press.last)
        {
            lab.selected = lab.world.pick(point);
            if lab.selected.is_some() {
                zoom.follow();
            }
        }
        press.from = None;
    }
}

fn keyboard(keys: Res<ButtonInput<KeyCode>>, lab: Res<Lab>, mut zoom: ResMut<Zoom>) {
    if keys.just_pressed(KeyCode::KeyZ) {
        toggle(&lab, &mut zoom);
    }
}

/// To the strand of the life form picked, or back to the whole lab.
pub fn toggle(lab: &Lab, zoom: &mut Zoom) {
    if zoom.is_close() {
        zoom.go_back();
    } else if let Some(life) = lab.selected.and_then(|id| lab.world.get(id)) {
        zoom.go_to_strand(life.traits.radius);
    }
}

/// Moves the view smoothly to where it is wanted.
fn ease(time: Res<Time<Real>>, lab: Res<Lab>, mut zoom: ResMut<Zoom>) {
    let zoom = &mut *zoom;
    let dt = time.delta_secs();
    zoom.arena = lab.world.params().arena;
    zoom.wanted = zoom.wanted.min(zoom.closest());
    let before = zoom.now;
    zoom.now *= (zoom.wanted / zoom.now).powf(1.0 - (-7.0 * dt).exp());
    if (zoom.now / zoom.wanted - 1.0).abs() < 1e-3 {
        zoom.now = zoom.wanted;
    }
    let followed = lab
        .selected
        .filter(|_| zoom.follow && zoom.wanted > 1.0)
        .and_then(|id| lab.world.get(id));
    if let Some(life) = followed {
        zoom.center += (life.position - zoom.center) * (1.0 - (-12.0 * dt).exp());
    } else if let Some(anchor) = zoom.anchor {
        zoom.center = anchor - (anchor - zoom.center) * (before / zoom.now);
    }
    // From afar the lab stays centered; the closer, the nearer to its edges one can go.
    let reach = lab.world.half() * (1.0 - 1.0 / (zoom.now * zoom.now));
    zoom.center = zoom.center.clamp(Vec2::splat(-reach), Vec2::splat(reach));
}

fn aim(
    lab: Res<Lab>,
    windows: Query<&Window>,
    mut zoom: ResMut<Zoom>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    if let Ok(window) = windows.single()
        && window.width().min(window.height()) > 0.0
    {
        let size = window.size();
        zoom.half_view =
            size / size.min_element() * Zoom::whole(lab.world.params().arena) * 0.5 / zoom.now;
    }
    for (mut transform, mut projection) in &mut cameras {
        transform.translation.x = zoom.center.x;
        transform.translation.y = zoom.center.y;
        if let Projection::Orthographic(projection) = &mut *projection {
            projection.scale = 1.0 / zoom.now;
            let side = Zoom::whole(zoom.arena);
            projection.scaling_mode = ScalingMode::AutoMin {
                min_width: side,
                min_height: side,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_comes_with_the_zoom() {
        let mut zoom = Zoom::default();
        assert_eq!(zoom.detail(), 0.0);
        zoom.now = 10.0;
        assert_eq!(zoom.detail(), 1.0);
    }

    #[test]
    fn only_what_is_in_the_window_is_seen() {
        let zoom = Zoom {
            center: Vec2::new(100.0, 0.0),
            half_view: Vec2::new(30.0, 20.0),
            ..Zoom::default()
        };
        assert!(zoom.sees(Vec2::new(135.0, 0.0), 10.0));
        assert!(!zoom.sees(Vec2::new(145.0, 0.0), 10.0));
        assert!(!zoom.sees(Vec2::new(100.0, 40.0), 10.0));
    }

    #[test]
    fn the_strand_fills_the_view() {
        let mut zoom = Zoom::default();
        zoom.go_to_strand(10.0);
        assert!(zoom.is_close());
        assert!(zoom.wanted <= MAX_ZOOM);
        zoom.go_back();
        assert!(!zoom.is_close());
    }
}
