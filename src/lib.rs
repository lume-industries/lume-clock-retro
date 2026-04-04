#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]

#[path = "../../lume-slides-shared/text_slide.rs"]
mod text_slide;
mod time_utils;

use lume_slide::{
    ABI_VERSION, DrawSource, DrawSpec, FilterMode, Limits, PipelineKind, SceneSpace, ShaderSources,
    SlideSpec, StaticMesh, TextureDesc, TextureFormat, WrapMode,
};
use once_cell::sync::Lazy;
use text_slide::{TextAlign, TextBlock, VIRTUAL_HEIGHT, VIRTUAL_WIDTH, Vertex};

const WIRE_VERSION: u8 = 1;
const MODE_STARFIELD: f32 = 0.0;
const MODE_SOLID: f32 = 1.0;
const MODE_ACCENT: f32 = 2.0;
const WHITE_RGBA: [u8; 4] = [255, 255, 255, 255];

static SPEC_BYTES: Lazy<Vec<u8>> = Lazy::new(build_spec_bytes);

fn build_spec_bytes() -> Vec<u8> {
    let mut bytes = vec![WIRE_VERSION];
    bytes.extend(postcard::to_stdvec(&retro_clock_spec()).expect("serialize retro clock spec"));
    bytes
}

fn retro_clock_spec() -> SlideSpec<Vertex> {
    let background = background_mesh();
    let ornaments = ornament_mesh();

    SlideSpec {
        name: "clock_retro".into(),
        limits: Limits::pi4(),
        scene_space: SceneSpace::Screen2D,
        camera_path: None,
        shaders: Some(ShaderSources {
            vertex_wgsl: Some(include_str!("retro_clock.wgsl").to_string()),
            fragment_wgsl: Some(include_str!("retro_clock.wgsl").to_string()),
        }),
        overlay: Some(build_overlay(time_utils::display_for_epoch(
            time_utils::now_unix_secs(),
        ))),
        font: Some(text_slide::font_atlas()),
        textures_used: 1,
        textures: vec![TextureDesc {
            label: "blank".into(),
            width: 1,
            height: 1,
            format: TextureFormat::Rgba8Unorm,
            wrap_u: WrapMode::ClampToEdge,
            wrap_v: WrapMode::ClampToEdge,
            wrap_w: WrapMode::ClampToEdge,
            mag_filter: FilterMode::Nearest,
            min_filter: FilterMode::Nearest,
            mip_filter: FilterMode::Nearest,
            data: WHITE_RGBA.to_vec(),
        }],
        static_meshes: vec![background.clone(), ornaments.clone()],
        dynamic_meshes: vec![],
        draws: vec![
            DrawSpec {
                label: "clock_retro_bg".into(),
                source: DrawSource::Static(0),
                pipeline: PipelineKind::Opaque,
                index_range: 0..background.indices.len() as u32,
            },
            DrawSpec {
                label: "clock_retro_ornaments".into(),
                source: DrawSource::Static(1),
                pipeline: PipelineKind::Transparent,
                index_range: 0..ornaments.indices.len() as u32,
            },
        ],
        lighting: None,
    }
}

fn build_overlay(display: time_utils::RetroClockDisplay) -> lume_slide::RuntimeOverlay<Vertex> {
    build_overlay_labels(&display.time, &display.date)
}

fn build_overlay_labels(time_label: &str, date_label: &str) -> lume_slide::RuntimeOverlay<Vertex> {
    text_slide::compose_overlay(&[
        TextBlock {
            text: time_label,
            x: 160.0,
            y: 96.0,
            scale: 3.20,
            color: [0.97, 0.99, 1.0, 1.0],
            align: TextAlign::Center,
            wrap_cols: None,
        },
        TextBlock {
            text: date_label,
            x: 160.0,
            y: 138.0,
            scale: 1.15,
            color: [0.60, 0.68, 0.80, 1.0],
            align: TextAlign::Center,
            wrap_cols: None,
        },
    ])
}

fn background_mesh() -> StaticMesh<Vertex> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    push_ndc_quad(
        &mut vertices,
        &mut indices,
        [-1.0, -1.0, 1.0, 1.0],
        [0.0, 0.0],
        [1.0, 1.0],
        [1.0, 1.0, 1.0, 1.0],
        MODE_STARFIELD,
        0.98,
    );
    StaticMesh {
        label: "retro_starfield".into(),
        vertices,
        indices,
    }
}

fn ornament_mesh() -> StaticMesh<Vertex> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    let frame = [0.10, 0.18, 0.32, 0.86];
    let accent = [0.30, 0.75, 0.92, 0.92];
    let accent_soft = [0.19, 0.40, 0.62, 0.62];
    let shadow = [0.01, 0.03, 0.08, 0.48];

    // Outer frame shadow.
    push_px_quad(
        &mut vertices,
        &mut indices,
        18.0,
        18.0,
        VIRTUAL_WIDTH - 18.0,
        22.0,
        shadow,
        MODE_SOLID,
        0.70,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        18.0,
        VIRTUAL_HEIGHT - 22.0,
        VIRTUAL_WIDTH - 18.0,
        VIRTUAL_HEIGHT - 18.0,
        shadow,
        MODE_SOLID,
        0.70,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        18.0,
        18.0,
        22.0,
        VIRTUAL_HEIGHT - 18.0,
        shadow,
        MODE_SOLID,
        0.70,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        VIRTUAL_WIDTH - 22.0,
        18.0,
        VIRTUAL_WIDTH - 18.0,
        VIRTUAL_HEIGHT - 18.0,
        shadow,
        MODE_SOLID,
        0.70,
    );

    // Main frame strips.
    push_px_quad(
        &mut vertices,
        &mut indices,
        22.0,
        22.0,
        VIRTUAL_WIDTH - 22.0,
        26.0,
        frame,
        MODE_SOLID,
        0.68,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        22.0,
        VIRTUAL_HEIGHT - 26.0,
        VIRTUAL_WIDTH - 22.0,
        VIRTUAL_HEIGHT - 22.0,
        frame,
        MODE_SOLID,
        0.68,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        22.0,
        22.0,
        26.0,
        VIRTUAL_HEIGHT - 22.0,
        frame,
        MODE_SOLID,
        0.68,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        VIRTUAL_WIDTH - 26.0,
        22.0,
        VIRTUAL_WIDTH - 22.0,
        VIRTUAL_HEIGHT - 22.0,
        frame,
        MODE_SOLID,
        0.68,
    );

    push_px_quad(
        &mut vertices,
        &mut indices,
        24.0,
        24.0,
        VIRTUAL_WIDTH - 24.0,
        28.0,
        accent,
        MODE_ACCENT,
        0.67,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        24.0,
        VIRTUAL_HEIGHT - 28.0,
        VIRTUAL_WIDTH - 24.0,
        VIRTUAL_HEIGHT - 24.0,
        accent_soft,
        MODE_SOLID,
        0.67,
    );
    push_px_quad(
        &mut vertices,
        &mut indices,
        40.0,
        160.0,
        VIRTUAL_WIDTH - 40.0,
        164.0,
        [1.0, 1.0, 1.0, 0.08],
        MODE_SOLID,
        0.66,
    );

    for &(x0, y0, x1, y1) in &corner_brackets() {
        push_px_quad(
            &mut vertices,
            &mut indices,
            x0,
            y0,
            x1,
            y1,
            accent,
            MODE_ACCENT,
            0.66,
        );
    }

    StaticMesh {
        label: "retro_ornaments".into(),
        vertices,
        indices,
    }
}

fn corner_brackets() -> [(f32, f32, f32, f32); 16] {
    [
        (30.0, 30.0, 54.0, 34.0),
        (30.0, 30.0, 34.0, 54.0),
        (266.0, 30.0, 290.0, 34.0),
        (286.0, 30.0, 290.0, 54.0),
        (30.0, 206.0, 54.0, 210.0),
        (30.0, 186.0, 34.0, 210.0),
        (266.0, 206.0, 290.0, 210.0),
        (286.0, 186.0, 290.0, 210.0),
        (74.0, 30.0, 88.0, 34.0),
        (232.0, 30.0, 246.0, 34.0),
        (74.0, 206.0, 88.0, 210.0),
        (232.0, 206.0, 246.0, 210.0),
        (30.0, 74.0, 34.0, 88.0),
        (286.0, 74.0, 290.0, 88.0),
        (30.0, 152.0, 34.0, 166.0),
        (286.0, 152.0, 290.0, 166.0),
    ]
}

fn push_px_quad(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: [f32; 4],
    mode: f32,
    z: f32,
) {
    push_ndc_quad(
        vertices,
        indices,
        rect_to_ndc(x0, y0, x1, y1),
        [0.0, 0.0],
        [1.0, 1.0],
        color,
        mode,
        z,
    );
}

fn rect_to_ndc(x0: f32, y0: f32, x1: f32, y1: f32) -> [f32; 4] {
    [
        px_to_ndc_x(x0),
        px_to_ndc_y(y1),
        px_to_ndc_x(x1),
        px_to_ndc_y(y0),
    ]
}

fn px_to_ndc_x(px: f32) -> f32 {
    px / (VIRTUAL_WIDTH * 0.5) - 1.0
}

fn px_to_ndc_y(py: f32) -> f32 {
    1.0 - py / (VIRTUAL_HEIGHT * 0.5)
}

fn push_ndc_quad(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
    rect: [f32; 4],
    uv0: [f32; 2],
    uv1: [f32; 2],
    color: [f32; 4],
    mode: f32,
    z: f32,
) {
    let base = vertices.len() as u16;
    let [x0, y0, x1, y1] = rect;
    vertices.extend_from_slice(&[
        Vertex {
            position: [x0, y0, z],
            tex_coords: [uv0[0], uv1[1]],
            color,
            mode,
        },
        Vertex {
            position: [x1, y0, z],
            tex_coords: [uv1[0], uv1[1]],
            color,
            mode,
        },
        Vertex {
            position: [x1, y1, z],
            tex_coords: [uv1[0], uv0[1]],
            color,
            mode,
        },
        Vertex {
            position: [x0, y1, z],
            tex_coords: [uv0[0], uv0[1]],
            color,
            mode,
        },
    ]);
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

#[cfg(target_arch = "wasm32")]
mod runtime_state {
    use std::sync::{Mutex, MutexGuard, OnceLock};

    pub struct RuntimeState {
        pub display: super::time_utils::RetroClockDisplay,
        pub overlay_bytes: Vec<u8>,
    }

    impl RuntimeState {
        fn new() -> Self {
            let display = super::time_utils::display_for_epoch(super::time_utils::now_unix_secs());
            let overlay_bytes =
                super::text_slide::serialize_overlay(&super::build_overlay(display.clone()));
            Self {
                display,
                overlay_bytes,
            }
        }

        pub fn refresh(&mut self) -> bool {
            let next = super::time_utils::display_for_epoch(super::time_utils::now_unix_secs());
            if next == self.display {
                return false;
            }
            self.overlay_bytes =
                super::text_slide::serialize_overlay(&super::build_overlay(next.clone()));
            self.display = next;
            true
        }
    }

    static STATE: OnceLock<Mutex<RuntimeState>> = OnceLock::new();

    pub fn state() -> MutexGuard<'static, RuntimeState> {
        STATE
            .get_or_init(|| Mutex::new(RuntimeState::new()))
            .lock()
            .unwrap()
    }
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_spec_ptr() -> *const u8 {
    SPEC_BYTES.as_ptr()
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_spec_len() -> u32 {
    SPEC_BYTES.len() as u32
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_abi_version() -> u32 {
    ABI_VERSION
}

#[cfg(target_arch = "wasm32")]
fn slide_init() -> i32 {
    drop(runtime_state::state());
    0
}

#[cfg(target_arch = "wasm32")]
fn slide_update(_dt: f32) -> i32 {
    i32::from(runtime_state::state().refresh())
}

#[cfg(target_arch = "wasm32")]
lume_slide::export_traced_entrypoints! {
    init = slide_init,
    update = slide_update,
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_overlay_ptr() -> i32 {
    runtime_state::state().overlay_bytes.as_ptr() as i32
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_overlay_len() -> i32 {
    runtime_state::state().overlay_bytes.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_valid() {
        retro_clock_spec().validate().unwrap();
    }

    #[test]
    fn overlay_changes_when_labels_change() {
        let first = build_overlay_labels("12:05", "Thu 15 Jan");
        let second = build_overlay_labels("12:06", "Thu 15 Jan");
        assert_ne!(first.vertices, second.vertices);
    }

    #[test]
    fn overlay_keeps_original_dashboard_wording() {
        let display =
            time_utils::display_for_epoch(time_utils::epoch_from_utc(2026, 4, 3, 7, 31, 0));
        assert_eq!(display.time, "18:31");
        assert_eq!(display.date, "Fri 03 Apr");
    }
}
