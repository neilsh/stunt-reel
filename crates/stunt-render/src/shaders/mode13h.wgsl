// `vs_edge` writes clip distances (wgpu::Features::CLIP_DISTANCES); `shader.rs` strips them for a
// device without the feature.
enable clip_distances;

// The view's rotation and projection only: every model matrix arrives eye-relative, with the
// eye's translation applied on the CPU in f64 (camera/controller.rs `eye_relative_matrix`), so the only
// world-scale arithmetic left here is a world vertex's `position - eye`, rounded once
// (research/parity/lavapipe/lavapipe-depth-ties.md).
struct CameraUniform {
    rotation_proj: mat4x4<f32>,
    // Half a Mode 13h pixel of the view in NDC.
    line_half_ndc: vec2<f32>,
    // The lens zoom over PLAYONE's default lens, the factor a disc is squeezed by along the
    // view's depth (`squeeze_disc`).
    disc_depth_scale: f32,
    // The eye-relative height of the ground plane, world height 0 (`painted_depth`).
    ground_y: f32,
    // PLAYONE's sky for this view (sky.rs `SkyLayout`): band i + 1 lies past edge i
    // (`beyond_sky_edge`). The walk's step in columns a row, integer and 16-bit fraction.
    sky_step: vec2<u32>,
    sky_edge_count: u32,
    // Bit 0: the sun disc is drawn; bit 1: the last band fill covers it; bit 2: the band past
    // an edge lies left of the walk; bit 3: the view is upside down.
    sky_flags: u32,
    sky_colours: array<vec4<u32>, 4>,
    // The sun disc's centre pixel and radius.
    sun_disc: vec4<i32>,
    // Each drawn edge's segment clipped to the view: its upper end's column and row, then its
    // lower end's row.
    sky_spans: array<vec4<i32>, 16>,
    // One register unit left, up and nearer in view space, eye-relative, in a default lens's
    // units, so longer under a zoomed lens (camera/controller.rs `floor_step`); zero for a parallel view.
    // `w` is 1 for the film camera's perspective, else 0 (`reaches_eye_plane`).
    floor_step: vec4<f32>,
    // Each terrain patch's place in the scenery walk's paint order at this frame's eye, by
    // `MAP.BIN` area, four to a row (camera/controller.rs `terrain_ranks`); 0 for an area with no place.
    terrain_ranks: array<vec4<u32>, 64>,
};

// SodVertex::flags bits of a line corner (contracts/shape/mod.rs VERTEX_FLAG_LINE*).
const FLAG_LINE: u32 = 0x08u;
const FLAG_LINE_SIDE: u32 = 0x10u;
const FLAG_LINE_END: u32 = 0x20u;
// SodVertex::flags bit 1, a two-sided polygon.
const FLAG_TWO_SIDED: u32 = 0x02u;

// Whether the triangle `p`, `q`, `r` (clip space) winds back-facing on screen, as the
// rasteriser culls it (pipeline/mod.rs: `FrontFace::Cw`, `cull_mode: Some(Face::Back)`), and
// covers at least one Mode 13h pixel. The determinant of their homogeneous screen coordinates
// is positive when it winds back; over `|p.w q.w r.w|` it is twice its area in NDC, and a
// pixel is `4 * line_half_ndc.x * line_half_ndc.y` of NDC. A thinner triangle (an edge-on
// polygon) winds by rounding noise, which differs between the corners of one outline quad
// and between its edges, so its outline is kept whole.
fn is_back_facing(p: vec4<f32>, q: vec4<f32>, r: vec4<f32>) -> bool {
    let det = determinant(mat3x3<f32>(p.xyw, q.xyw, r.xyw));
    let pixel = 8.0 * camera.line_half_ndc.x * camera.line_half_ndc.y;
    return det > pixel * abs(p.w * q.w * r.w);
}

// SodVertex::flags bit of an OP_PERFDISK rim vertex (contracts/shape/mod.rs VERTEX_FLAG_DISC).
const FLAG_DISC: u32 = 0x40u;
// SodVertex::flags under this mask of an OP_SPHERE corner, FLAG_DISC with FLAG_LINE_SIDE
// (contracts/shape/mod.rs VERTEX_FLAG_SPHERE); an OP_PERFDISK rim vertex has FLAG_DISC alone.
const FLAG_SPHERE: u32 = 0x50u;
// SodVertex::flags under this mask of an OP_BLOCK corner, FLAG_SPHERE with FLAG_LINE_END
// (contracts/shape/mod.rs VERTEX_FLAG_BLOCK); a line corner always has FLAG_LINE, which it lacks.
const FLAG_BLOCK: u32 = 0x70u;

// Whether `flags` mark an OP_PERFDISK rim vertex.
fn is_perfdisk(flags: u32) -> bool {
    return (flags & FLAG_SPHERE) == FLAG_DISC;
}

// Whether `flags` mark an OP_SPHERE corner.
fn is_sphere(flags: u32) -> bool {
    return (flags & FLAG_SPHERE) == FLAG_SPHERE;
}

// Whether `flags` mark an OP_BLOCK corner, drawn as an axis-aligned square rather than a disc.
fn is_block(flags: u32) -> bool {
    return (flags & FLAG_BLOCK) == FLAG_BLOCK;
}

// Moves a disc's rim vertex at `clip`, whose disc centre is at `centre`, to where PLAYONE's
// outline puts it: its offset from the centre scaled along the view's depth by
// `camera.disc_depth_scale`, the lens zoom. PLAYONE builds the outline from the centre's depth
// in the zoomed matrix's depth units (true depth over the zoom) and the normal rescaled to the
// screen rows' units (0xA08E..0xA106), so the disc it outlines is the true one with every depth
// offset from the centre times the zoom
// (research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc). The projection is symmetric,
// so clip x and y hold no depth term: the depth offset lives in clip z and w alone.
fn squeeze_disc(clip: vec4<f32>, centre: vec4<f32>) -> vec4<f32> {
    let offset = clip - centre;
    return centre + vec4<f32>(offset.xy, offset.zw * camera.disc_depth_scale);
}

// Whether any of the rim of the disc of `in`, a rim vertex, is at or behind the plane through
// the eye, where `OP_PERFDISK` drops the whole disc rather than clipping it (0xA156,
// research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc). `depth` is its centre's clip
// `w`; the rim's least is that less the radius times the depth gradient within the disc's plane
// (`smooth_normal`), lens squeeze included. Only the film camera's perspective (`floor_step.w`):
// the free camera and a parallel view clip the disc as any face. Never a disc with no normal.
fn reaches_eye_plane(in: VertexInput, depth: f32) -> bool {
    let m = camera.rotation_proj;
    let n = (model.model_matrix * vec4<f32>(in.smooth_normal.xyz, 0.0)).xyz;
    if (camera.floor_step.w == 0.0 || dot(n, n) == 0.0) {
        return false;
    }
    let gradient = vec3<f32>(m[0].w, m[1].w, m[2].w);
    let in_plane = gradient - n * (dot(gradient, n) / dot(n, n));
    let radius = length((model.model_matrix * vec4<f32>(in.normal, 0.0)).xyz);
    return depth <= camera.disc_depth_scale * radius * length(in_plane);
}

// Moves a disc's rim vertex at `clip`, whose disc centre is at `centre`, so that the disc's
// filled triangles, drawn without an outline, cover the pixels 0xD11D fills
// (research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc). 0xD11D fills rows y - H to
// y + H - 1 and each row from x - w to x + w, with the centre pixel (x, y) the projection's
// centre plus the offset truncated toward it (0xA235..0xA25E) and H truncated (0xA27B). So
// the disc is centred on pixel x's centre and on the boundary above row y, and its vertical
// half-extent is half a pixel short of the radius: sampling pixel centres, that covers
// exactly 2 * trunc(r) rows and 2 * trunc(r) + 1 columns of a disc of radius r pixels. The
// rim vertex's distance from the centre stands in for the vertical half-extent, which it
// equals at the top and bottom of the rim. The viewer looks (`unsnapped`) keep the true disc.
fn snap_disc(clip: vec4<f32>, centre: vec4<f32>) -> vec4<f32> {
    if (centre.w <= 0.0 || clip.w <= 0.0 || unsnapped()) {
        return clip;
    }
    // Pixels from the top-left of the view, and the projection's centre in them.
    let half = 0.5 / camera.line_half_ndc;
    let to_pixels = vec2<f32>(half.x, -half.y);
    let middle = half;
    let c = middle + centre.xy / centre.w * to_pixels;
    let v = middle + clip.xy / clip.w * to_pixels;
    let o = c - middle;
    let snapped = vec2<f32>(
        middle.x + trunc(o.x) + 0.5,
        floor(middle.y) + trunc(o.y),
    );
    let rim = v - c;
    let len = length(rim);
    let shrink = select(0.0, max(0.0, 1.0 - 0.5 / len), len > 0.0);
    let moved = snapped + vec2<f32>(rim.x, rim.y * shrink);
    return vec4<f32>((moved - middle) / to_pixels * clip.w, clip.zw);
}

// Moves a line corner at `clip`, whose segment's other end is at `other`, to the corner of a
// screen quad one pixel wide: half a pixel across the segment's minor screen axis (to the
// side the flags name) and half a pixel past its endpoint along the major one. A steep
// segment then covers one pixel per row and a shallow one one pixel per column, end pixels
// included, as PLAYONE's inclusive spans draw a two-vertex polygon
// (research/playone-exe/sod-vm-lines.md#polygons-of-two-vertices). Depth stays the endpoint's,
// except in the modern look (`modern.raster.z`) and for an actor of our own shape
// (`model.layer.w`), where it follows the line out to the moved end and a hair toward the eye,
// so that an outline is in front of the fill it borders (#3573).
fn widen_line(clip: vec4<f32>, other: vec4<f32>, flags: u32) -> vec4<f32> {
    // The screen direction toward `other`, times clip.w squared (positive), so it holds while
    // `other` is behind the eye; in half-pixel units on each axis.
    let toward = (other.xy * clip.w - clip.xy * other.w) / camera.line_half_ndc;
    // From the first endpoint to the second; a segment seen end-on falls back to +x.
    var along = toward;
    if ((flags & FLAG_LINE_END) != 0u) {
        along = -toward;
    }
    var end = select(-1.0, 1.0, (flags & FLAG_LINE_END) != 0u);
    // Half a pixel past an end along the major axis alone is off the line, by at most that between
    // two ends in view but without limit toward the eye's plane on a line that crosses it, so the
    // modern look leaves such a line's ends where they are (#3936).
    if (modern.raster.z != 0.0 && clip.w * other.w <= 0.0) {
        end = 0.0;
    }
    let side = select(-1.0, 1.0, (flags & FLAG_LINE_SIDE) != 0u);
    var offset: vec2<f32>;
    // Two ends on one pixel (`playone_vertex` puts a snapped end on a pixel centre) draw that
    // pixel, as the spans draw a polygon on one row (0xCAB4): `along` is rounding noise there.
    // In the viewer looks, which leave the ends unsnapped, two ends within half a pixel of each
    // other on both axes take the same offsets, each corner half a pixel out from its own end,
    // so the quad spans from half a pixel before the first end to half a pixel past the second.
    let gap = other.xy / other.w - clip.xy / clip.w;
    let one_pixel = clip.w > 0.0 && other.w > 0.0 && all(abs(gap) < camera.line_half_ndc);
    if (one_pixel) {
        offset = vec2<f32>(end, side);
    } else if (abs(along.x) >= abs(along.y)) {
        offset = vec2<f32>(end * select(1.0, -1.0, along.x < 0.0), side);
    } else {
        offset = vec2<f32>(side, end * select(1.0, -1.0, along.y < 0.0));
    }
    var z = clip.z;
    // An end in front of the near plane keeps its depth, so that it is clipped there.
    if ((modern.raster.z != 0.0 || (model.layer.w != 0u && model.layer.y == 0u))
        && clip.w > 0.0 && other.w > 0.0
        && clip.z <= clip.w && other.z <= other.w) {
        if (!one_pixel) {
            // Depth over w is linear on the screen, and the end moves one half pixel.
            let length_px = abs(gap) / camera.line_half_ndc;
            z += (clip.z / clip.w - other.z / other.w) / max(length_px.x, length_px.y) * clip.w;
        }
        // Depth is reversed. Under the modern decal bias, so a decal still covers the outline.
        z = clamp(z * 1.000001, 0.0, clip.w);
    }
    return vec4<f32>(clip.xy + offset * camera.line_half_ndc * clip.w, z, clip.w);
}

struct ModelUniform {
    model_matrix: mat4x4<f32>,
    layer: vec4<u32>, // x: layer id written to the plane target, y: nonzero for a shadow, z: shape word (shape id + 1, 0 for none), w: nonzero for a blitted image or, in the parity look, an actor of our own shape; in the modern look 1 + its cel's slot in `sprite_cels`
    cel_blend: vec4<u32>, // the modern look's cel cross-fade: x 1 + the neighbouring cel's slot in `sprite_cels` (0 for none), y its weight's f32 bits; z: nonzero for a shape drawn without fog or haze (backdrop.rs); w: bit 0: shade Gouraud faces in perspective; bit 1: shade a flat sea-coloured actor shape as the ocean (#3790); bits 8 to 15: 1 + an actor's shape's scale index in the parity look, 0 for none (`register_unit`)
};

@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(1) @binding(0) var palette_lut: texture_2d<f32>;
// Row 31 of `palette_lut` for the viewer looks, which read it several times a pixel; lavapipe
// reads a uniform faster than it fetches a texel.
@group(1) @binding(1) var<uniform> modern_colours: array<vec4<f32>, 256>;
@group(2) @binding(0) var<uniform> model: ModelUniform;

// One corner of a Gouraud polygon of a shape drawn per frame (gouraud.rs `GpuCorner`).
struct GouraudCorner {
    // The corner in the shape's frame; w its `SodVertex::floor_bias`.
    position: vec4<f32>,
    // x: its 8.8 shade, (palette index << 8) | fraction, in the low half, and in the high half
    // the polygon's flat index plus 1 (0 for none); y: its polygon's first corner;
    // z: the polygon's corner count; w: its authored normal in the shape's frame, as
    // `pack4x8snorm` packs it (0 for none), which only the modern look's highlight reads.
    info: vec4<u32>,
};

// The shape's Gouraud corners, which a vertex names by its shape word (`VertexInput::
// prop_shape`, corner + 1); one zeroed corner for every other draw.
@group(3) @binding(0) var<storage, read> gouraud_corners: array<GouraudCorner>;

// One visible copy of a shared mesh (`PropInstance` in world_instances.rs), for the instanced
// entry points.
struct PropInstance {
    pos: vec3<f32>,
    base_y: f32,
    // The copy's shape word, shape id + 1.
    prop_shape: u32,
    // The share of its distance each vertex is pushed back by, ordering the copies that tie
    // with another in one plane (`PLANE_PUSH` in `world_instances.rs`).
    push: f32,
    pad0: u32,
    pad1: u32,
}

@group(3) @binding(5) var<storage, read> prop_instances: array<PropInstance>;

// Scenery class of a world prop vertex (contracts/shape/mod.rs SCENERY_PROP).
const SCENERY_PROP: u32 = 3u;
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) attr: vec4<u32>, // x: palette_index, y: flags, z: scenery_class, w: decal_tie
    // The second vertex stream (outline.rs `Outlined`): for an outline corner, the third
    // vertex of the triangle its edge bounds, and 0; for a list-ranked filled vertex, its
    // rank sphere's centre and radius; for any other vertex, its own position, and 0.
    @location(3) apex: vec4<f32>,
    // The vertex's polygon's place in its shape's display list, from 1; 0 when unranked.
    @location(4) list_rank: u32,
    // The same stream's shape word: for a world prop vertex, `shape id + 1` of the prop it
    // belongs to (stunt_core::world::PropRun); for a Gouraud polygon's corner of a shape
    // drawn per frame, `corner + 1` in `gouraud_corners` (gouraud.rs); 0 for any other vertex.
    @location(5) prop_shape: u32,
    // The register units PLAYONE's integer registers are expected to lose to floors at this
    // vertex (contracts/shape/mod.rs `SodVertex::floor_bias`).
    @location(6) floor_bias: f32,
    // The same stream's terrain word (mesh.rs `terrain_word`): for a world terrain vertex,
    // its `MAP.BIN` area + 1 in the low half and, in the high half, + 1 of the area across its
    // patch's edge from this corner to the next (0 for none); 0 for every other vertex.
    @location(7) terrain_edge: u32,
    // `SodVertex::true_colour`: a palette ramp (`is_ramp`), or an open model's sRGB corner colour
    // that the modern look draws in place of the palette index; alpha 0 for none.
    @location(8) true_colour: vec4<f32>,
    // `SodVertex::smooth_normal`: `xyz` the corner normal the modern look lights `true_colour` by,
    // zero to light by the facet; `w` the face's material slot over 127 (`with_material`).
    @location(9) smooth_normal: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    // The palette index again, interpolated linearly in screen space as PLAYONE's polygon
    // filler interpolates a Gouraud polygon's index (research/playone-exe/terrain-shade.md
    // section 6). A flat polygon has one index at every vertex, so it is unchanged.
    @location(3) @interpolate(linear) shade: f32,
    // `shade * w` and `w` at the vertex, both interpolated perspective-correct: their ratio is
    // the screen-space linear interpolation of `shade` (`fragment_index`). For a Gouraud face
    // of our own shape drawn as an actor (in the viewer looks, also as a view-facing prop) they
    // are `shade` and 1, so the ratio is `shade` interpolated in perspective (`drawn_index`,
    // `modern_shade`, `diagnostic_shade`).
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    // The shape word of the pixel: a world prop vertex's own (`VertexInput::prop_shape`),
    // else the draw's (`ModelUniform` `layer.z`). Every vertex of a triangle or line lies in
    // the same prop run, so whichever vertex provokes names it.
    @location(6) @interpolate(flat) shape: u32,
    // An OP_SPHERE's screen square (`sphere_corner`): `xy` the pixel offset from the top-left
    // corner of the disc's centre pixel and `z` its radius in pixels; `z` is `NO_SPHERE` for
    // any other polygon. An OP_BLOCK's square (`sphere_corner`) keeps `xy` and writes `z` as
    // `-(h + 2)` for its half-side `h`, which `outside_sphere` tells from a disc's radius by
    // `z < -1.5`. The square's corners share one `w`, so `xy` interpolates linearly on
    // screen. `w` is the disc's unfloored radius the modern look draws (`modern_disc`),
    // negative for an unlit one, and 0 off an OP_SPHERE; the parity looks ignore it.
    @location(7) disc: vec4<f32>,
    // The position in Mode 13h pixels from the top-left of the view, interpolated linearly in
    // screen space, so a fragment's is its own pixel's (`gouraud_index`).
    @location(8) @interpolate(linear) pix: vec2<f32>,
    // `corner + 1` of a Gouraud polygon's corner in `gouraud_corners`, 0 for any other
    // polygon and for a shadow.
    @location(9) @interpolate(flat) gouraud: u32,
};

// The `disc` varying's radius off an OP_SPHERE.
const NO_SPHERE: f32 = -1.0;

// Whether `x` is NaN or infinite: all exponent bits set. WGSL has no isNan, and `x != x`
// may be folded.
fn is_non_finite(x: f32) -> bool {
    return (bitcast<u32>(x) & 0x7f800000u) == 0x7f800000u;
}

// The whole palette index a fragment draws [I3]. Mesa's software clipper (lavapipe) can
// interpolate a `linear` varying to NaN on a polygon that reaches behind the eye past a side
// plane, while it interpolates a `perspective` one with a finite weight
// (research/parity/lavapipe/lavapipe.md section 2). There a Gouraud polygon reads the ratio of the
// perspective copies of `shade * w` and `w`, which is `shade` interpolated linearly in screen
// space, the way PLAYONE's filler interpolates it (research/playone-exe/terrain-shade.md
// section 6); the provoking vertex's index is the last resort when that ratio is not finite
// either. A GPU interpolates finite values to finite ones, so neither branch should fire
// there: the RTX 4070's renders of the reference films are byte-identical with and without
// them.
fn fragment_index(in: VertexOutput) -> u32 {
    var shade = in.shade;
    if (is_non_finite(shade)) {
        let screen_linear = in.shade_w / in.w;
        if (is_non_finite(screen_linear)) {
            return in.palette_index;
        }
        shade = screen_linear;
    }
    // A walked polygon's 8.8 shade is floored, as PLAYONE's filler writes its high byte;
    // whole vertex levels are rounded.
    let half = select(0.5, 0.0, in.gouraud != 0u);
    return u32(clamp(floor(shade + half), 0.0, 255.0));
}

// The parity look's palette index of a fragment: an actor of our own shape's Gouraud face by
// its interpolated shade, a walked Gouraud polygon's by `gouraud_index`, else `fragment_index`'s. A walked polygon's fragment, outline quads'
// included, outside the span PLAYONE's filler writes is discarded, so the walk decides the
// polygon's coverage as well as its colour. The modern and diagnostic looks, exempt from [I3],
// interpolate the fan.
fn drawn_index(in: VertexOutput) -> u32 {
    if (in.gouraud != 0u) {
        // An actor of our own shape (`ModelUniform` `layer.w`) is not walked: its 8.8 shade is
        // interpolated in perspective (`vertex_output`) and floored. The added half of a
        // shade's last bit keeps a whole shade from flooring to the index below.
        if (model.layer.w != 0u) {
            let shade = in.shade_w / in.w;
            if (is_non_finite(shade)) {
                return in.palette_index;
            }
            return u32(clamp(floor(shade + 1.0 / 512.0), 0.0, 255.0));
        }
        let walked = gouraud_index(in.gouraud, in.pix);
        if (walked == OFF_SPAN) {
            discard;
        }
        if (walked != NO_WALK) {
            return walked;
        }
    }
    return fragment_index(in);
}

// `gouraud_index`'s answer when PLAYONE's walk is not reproduced, and `fragment_index`
// interpolates the fan instead.
const NO_WALK: u32 = 0xFFFFFFFFu;
// `gouraud_index`'s answer for a fragment outside the span PLAYONE's filler writes.
const OFF_SPAN: u32 = 0xFFFFFFFEu;
// The most corners `gouraud_index` walks; a polygon with more interpolates its fan.
const MAX_WALK_CORNERS: u32 = 16u;

// Whether PLAYONE clips any of the `count` corners from `first`: one behind the eye, or 256 or
// more pixels from the view's centre on either axis
// (research/playone-exe/sod-vm-spans.md, "The clip volume has no near plane").
fn any_corner_clipped(first: u32, count: u32) -> bool {
    for (var i = 0u; i < count; i++) {
        let eye = model.model_matrix * vec4<f32>(gouraud_corners[first + i].position.xyz, 1.0);
        let clip = camera.rotation_proj * eye;
        let out_of_reach = abs(clip.xy) * 0.5 / camera.line_half_ndc >= vec2<f32>(256.0 * clip.w);
        if (!(clip.w > 0.0) || any(out_of_reach)) {
            return true;
        }
    }
    return false;
}

// The palette index PLAYONE's Gouraud filler writes at the fragment at `pix` (Mode 13h pixels
// from the view's top-left) of the polygon whose corner `gouraud - 1` the fragment's vertex
// is: the high byte of `walk_value`'s 8.8 shade (stunt_core::sod::gouraud, the
// specification this follows integer for integer; research/playone-exe/terrain-shade.md
// section 6). `OFF_SPAN` when the walk runs and the filler does not write `pix`
// (`walk_covers`). A polygon with a flat index and a clipped corner (`any_corner_clipped`)
// is that index throughout, as PLAYONE's Gouraud route gives up and fills it flat. `NO_WALK`
// when the polygon has more than `MAX_WALK_CORNERS` corners or a corner behind the eye or off
// the view, in an orthographic view, or when `pix` is not finite.
fn gouraud_index(gouraud: u32, pix: vec2<f32>) -> u32 {
    let own = gouraud_corners[gouraud - 1u].info;
    let count = own.z;
    if (count < 1u || camera.rotation_proj[3][3] != 0.0) {
        return NO_WALK;
    }
    // Before `pix` is looked at: lavapipe gives a non-finite one on a triangle the near plane
    // cuts.
    let flat_index = own.x >> 16u;
    if (flat_index != 0u && any_corner_clipped(own.y, count)) {
        return flat_index - 1u;
    }
    if (count > MAX_WALK_CORNERS || is_non_finite(pix.x) || is_non_finite(pix.y)) {
        return NO_WALK;
    }
    let view = vec2<i32>(round(1.0 / camera.line_half_ndc));
    var columns: array<vec2<i32>, 16>;
    var shades: array<vec2<i32>, 16>;
    for (var i = 0u; i < count; i++) {
        let corner = gouraud_corners[own.y + i];
        // The corner's pixel is its floored point's, as its fan vertex's is (`floored`).
        let eye = model.model_matrix * vec4<f32>(corner.position.xyz, 1.0);
        let clip = camera.rotation_proj * floor_moved(corner.position.w, eye, model.model_matrix[3].xyz);
        if (!(clip.w > 0.0)) {
            return NO_WALK;
        }
        let p = vec2<i32>(playone_pixel(clip));
        if (any(p < vec2<i32>(0)) || any(p >= view)) {
            return NO_WALK;
        }
        columns[i] = vec2<i32>(p.y, p.x);
        shades[i] = vec2<i32>(p.y, i32(corner.info.x & 0xFFFFu));
    }
    let pixel = vec2<i32>(floor(pix));
    let shade = walk_shade(&columns, &shades, i32(count), pixel);
    if (shade == NO_WALK) {
        return NO_WALK;
    }
    if (walk_covers(&columns, i32(count), pixel) == 0u) {
        return OFF_SPAN;
    }
    return (shade >> 8u) & 255u;
}

// `stunt_core::sod::gouraud::walk_value`: the 8.8 shade PLAYONE's filler writes at `pixel` of
// the polygon whose corners, in stream order, are at `columns[i] = (row, column)` with shades
// `shades[i] = (row, shade)`, `i < count`; `NO_WALK` when a walk does not reach the bottom row.
fn walk_shade(columns: ptr<function, array<vec2<i32>, 16>>, shades: ptr<function, array<vec2<i32>, 16>>, count: i32, pixel: vec2<i32>) -> u32 {
    var top = 0x7FFFFFFF;
    var bottom = -0x7FFFFFFF;
    var least = 0x7FFFFFFF;
    var greatest = -0x7FFFFFFF;
    for (var i = 0; i < count; i++) {
        top = min(top, (*columns)[i].x);
        bottom = max(bottom, (*columns)[i].x);
        least = min(least, (*columns)[i].y);
        greatest = max(greatest, (*columns)[i].y);
    }
    let row = clamp(pixel.y, top, bottom);
    var ends: vec4<i32>;
    if (top == bottom) {
        // 0xCAB4: one span from the least to the greatest column, which the shade pass
        // takes as its two shades too.
        ends = vec4<i32>(least, greatest, least, greatest);
    } else {
        // The column pass starts at the first topmost corner, the shade pass at the last.
        var first = -1;
        var last = 0;
        for (var i = 0; i < count; i++) {
            if ((*columns)[i].x == top) {
                if (first < 0) {
                    first = i;
                }
                last = i;
            }
        }
        let left_x = walk_side(columns, count, first, true, row, bottom);
        let right_x = walk_side(columns, count, first, false, row, bottom);
        let left_v = walk_side(shades, count, last, true, row, bottom);
        let right_v = walk_side(shades, count, last, false, row, bottom);
        if (left_x.y == 0 || right_x.y == 0 || left_v.y == 0 || right_v.y == 0) {
            return NO_WALK;
        }
        ends = vec4<i32>(left_x.x, right_x.x, left_v.x, right_v.x);
    }
    return span_value(ends, pixel.x);
}

// `stunt_core::sod::gouraud::walk_covers`: 1 when PLAYONE's filler writes `pixel` of the
// polygon whose corners are at `columns[i] = (row, column)`, `i < count` (its row from the top
// corner's to the bottom's and its column from the row's left end to its right, all
// inclusive), 0 when it does not, `NO_WALK` when a walk does not reach the bottom row.
fn walk_covers(columns: ptr<function, array<vec2<i32>, 16>>, count: i32, pixel: vec2<i32>) -> u32 {
    var top = 0x7FFFFFFF;
    var bottom = -0x7FFFFFFF;
    var least = 0x7FFFFFFF;
    var greatest = -0x7FFFFFFF;
    var first = -1;
    for (var i = 0; i < count; i++) {
        let row = (*columns)[i].x;
        if (row < top) {
            top = row;
            first = i;
        }
        bottom = max(bottom, row);
        least = min(least, (*columns)[i].y);
        greatest = max(greatest, (*columns)[i].y);
    }
    let row = clamp(pixel.y, top, bottom);
    var left = least;
    var right = greatest;
    if (top != bottom) {
        let l = walk_side(columns, count, first, true, row, bottom);
        let r = walk_side(columns, count, first, false, row, bottom);
        if (l.y == 0 || r.y == 0) {
            return NO_WALK;
        }
        left = l.x;
        right = r.x;
    }
    return select(0u, 1u, pixel.y == row && pixel.x >= left && pixel.x <= right);
}

// The low word of `v` as a signed word.
fn signed_word(v: i32) -> i32 {
    return (v << 16u) >> 16u;
}

// The value a walk of the span-table builder 0xCA5D writes at `row`, between the top row and
// `bottom`, over `points[0..n]` (each `(row, value)`), from the topmost point `start`: the
// left walk (backward, the Gouraud stepper 0xCB18) when `left`, else the right (forward, the
// POLYZ walk 0xCDE6). `y` is 0 when the walk does not reach `bottom`.
fn walk_side(points: ptr<function, array<vec2<i32>, 16>>, n: i32, start: i32, left: bool, row: i32, bottom: i32) -> vec2<i32> {
    let dir = select(1, n - 1, left);
    var at = start;
    for (var e = 0; e <= 2 * n; e++) {
        let p0 = (*points)[at];
        var to = (at + dir) % n;
        var level = false;
        for (var k = 0; k < n; k++) {
            let y = (*points)[to].x;
            if (y == p0.x) {
                level = true;
                break;
            }
            if (y > p0.x) {
                break;
            }
            to = (to + dir) % n;
        }
        if (level) {
            at = to;
            continue;
        }
        let p1 = (*points)[to];
        if (p1.x <= p0.x) {
            return vec2<i32>(0, 0);
        }
        let rows = p1.x - p0.x;
        if (row < p1.x) {
            let r = row - p0.x;
            return vec2<i32>(select(edge_polyz(p0.y, p1.y, rows, r), edge_stepped(p0.y, p1.y, rows, r), left), 1);
        }
        if (p1.x == bottom) {
            return vec2<i32>(select(edge_polyz_last(p0.y, p1.y, rows), p1.y, left), 1);
        }
        at = to;
    }
    return vec2<i32>(0, 0);
}

// The 16.16 step of `magnitude` over `rows` by two `div`s (x), and the second's remainder (y).
fn edge_step(magnitude: u32, rows: u32) -> vec2<u32> {
    let rest = (magnitude % rows) << 16u;
    return vec2<u32>(((magnitude / rows) << 16u) | (rest / rows), rest % rows);
}

// The Gouraud stepper 0xCB18 at row `r` of an edge from `v0` to `v1` over `rows` rows.
fn edge_stepped(v0: i32, v1: i32, rows: i32, r: i32) -> i32 {
    let d = signed_word(v0 - v1);
    let s = edge_step(u32(abs(d)), u32(rows));
    let step = select(s.x, 0u - s.x, d >= 0);
    let acc = (u32(v0 & 0xFFFF) << 16u) + s.y + step * u32(r);
    return i32(acc >> 16u);
}

// The POLYZ forward walk 0xCDE6 at row `r` (below the last) of an edge from `v0` to `v1`.
fn edge_polyz(v0: i32, v1: i32, rows: i32, r: i32) -> i32 {
    let d = signed_word(v0 - v1);
    let magnitude = u32(abs(d));
    let ur = u32(r);
    let urows = u32(rows);
    if (magnitude <= urows) {
        let units = i32((2u * magnitude * ur + urows - 1u) / (2u * urows));
        return select(v0 + units, v0 - units, d >= 0);
    }
    let step = edge_step(magnitude, urows).x;
    let half = step >> 1u;
    let start = u32(v0 & 0xFFFF) << 16u;
    if (d >= 0) {
        if (r == 0) {
            return v0;
        }
        return i32((start - half - step * (ur - 1u)) >> 16u);
    }
    return i32((start + half + step * ur) >> 16u);
}

// The POLYZ walk's value at the polygon's bottom row when an edge from `v0` to `v1` ends there.
fn edge_polyz_last(v0: i32, v1: i32, rows: i32) -> i32 {
    let d = signed_word(v0 - v1);
    let magnitude = u32(abs(d));
    if (d >= 0 && magnitude > u32(rows)) {
        return v1 + (i32(magnitude / u32(rows)) >> 1u);
    }
    return v1;
}

// The filler 0x75DB at column `x` of the span `ends` (left column, right column, left shade,
// right shade): the signed word difference over the width by `idiv`, accumulated in 16 bits.
fn span_value(ends: vec4<i32>, x: i32) -> u32 {
    let start = u32(ends.z) & 0xFFFFu;
    let width = ends.y - ends.x + 1;
    if (width <= 0) {
        return start;
    }
    let difference = signed_word(i32((u32(ends.w) & 0xFFFFu) - start));
    let step = difference / width;
    let k = clamp(x - ends.x, 0, width - 1);
    return (start + u32(k * step)) & 0xFFFFu;
}

struct PlaneOutput {
    @location(0) color: vec4<f32>,
    // x: layer id in bits 8.., unlit palette index in bits 0..8; y: the shape word, `shape id
    // + 1` of the prop that drew the pixel, 0 for none.
    @location(1) plane: vec2<u32>,
};

// Beyond this many times its own distance, a vertex slid along its plane by `playone_vertex` is
// treated as having missed the plane (the ray through its pixel runs almost along it).
const PLANE_SLIDE_MAX: f32 = 1.0e6;

// The first actor's layer id (stunt_core::frame::LAYER_FIRST_ACTOR); `ModelUniform` `layer.x`
// of an actor's draw is this or more.
const LAYER_FIRST_ACTOR: u32 = 16u;

// Whether the vertices are drawn where they project rather than on the Mode 13h pixels
// `PLAYONE` puts them on: true in the viewer looks (camera/modern.rs `ModernUniform::raster`), false in
// the parity look, which never writes the modern buffer and reads its default of 0.
fn unsnapped() -> bool {
    return modern.raster.x != 0.0;
}

// The view's width in raster pixels (camera/controller.rs `raster_columns`): 320, or wider for a viewer
// look's page wider than 4:3 (Hor+); the parity look leaves the field 0, for 320.
fn raster_columns() -> f32 {
    return select(320.0, modern.raster.y, modern.raster.y > 0.0);
}

// The direction of the ray through the view point at NDC `ndc`: where the planes `x = ndc.x * w`
// and `y = ndc.y * w` of the projection meet, turned to the side where `w` is positive.
fn pixel_ray(ndc: vec2<f32>) -> vec3<f32> {
    let row_x = vec3<f32>(camera.rotation_proj[0][0], camera.rotation_proj[1][0], camera.rotation_proj[2][0]);
    let row_y = vec3<f32>(camera.rotation_proj[0][1], camera.rotation_proj[1][1], camera.rotation_proj[2][1]);
    let row_w = vec3<f32>(camera.rotation_proj[0][3], camera.rotation_proj[1][3], camera.rotation_proj[2][3]);
    var on_ray = cross(row_x - ndc.x * row_w, row_y - ndc.y * row_w);
    if (dot(row_w, on_ray) < 0.0) {
        on_ray = -on_ray;
    }
    return on_ray;
}

// The pixel, from the top-left of the view, that PLAYONE's register projectors put a point
// projected at `clip` (w > 0, perspective) on: its offset from the projection centre truncated
// toward the centre (`idiv`, 0x9CF1 and 0x9D3A). Its top-left corner, in whole pixels.
fn playone_pixel(clip: vec4<f32>) -> vec2<f32> {
    let half = 0.5 / camera.line_half_ndc;
    let to_pixels = vec2<f32>(half.x, -half.y);
    let offset = clip.xy / clip.w * to_pixels;
    return floor(half) + trunc(offset);
}

// Moves a projected vertex at `clip` (eye-relative position `eye`) to the pixel PLAYONE's
// register projectors put it on: its offset from the projection centre truncated toward the
// centre (`idiv`, 0x9CF1 and 0x9D3A), drawn at that pixel's centre, as the inclusive span
// filler fills the vertex's own pixel
// (research/playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre). The
// vertex slides along the ray through that pixel to the plane through it with eye-relative normal
// `normal` (`slide_normal`), so facets in one plane (a decal and its base, the ground and the
// ocean) stay coplanar and their depth ties hold. A vertex of an actor's draw (layer
// LAYER_FIRST_ACTOR up) whose ray does not meet that plane in front of the eye, or meets it beyond
// PLANE_SLIDE_MAX (as on a near-horizontal facet at about the eye's height), is drawn at that
// pixel's centre at its own depth, where PLAYONE's walk puts the polygon's corner
// (`gouraud_index`). Any other such vertex, and a vertex behind the eye, keeps its own
// projection, as does every vertex of an orthographic
// view (shape views), whose clip w does not come from depth, every vertex of the viewer looks
// (`unsnapped`), and every vertex of a draw with `model.layer.w` set: a blitted image (an
// OP_ANIMATE sprite, which PLAYONE blits from its corner with no projected vertex:
// research/playone-exe/sod-animate.md) or an actor of our own shape, whose strokes are about a
// 320x200 pixel wide and would collapse or double.
fn playone_vertex(clip: vec4<f32>, eye: vec4<f32>, normal: vec3<f32>) -> vec4<f32> {
    if (clip.w <= 0.0 || camera.rotation_proj[3][3] != 0.0 || unsnapped() || model.layer.w != 0u) {
        return clip;
    }
    // Pixels from the top-left of the view, and our projection's centre in them.
    let half = 0.5 / camera.line_half_ndc;
    let to_pixels = vec2<f32>(half.x, -half.y);
    let middle = half;
    let pixel = playone_pixel(clip) + 0.5;
    let ndc = (pixel - middle) / to_pixels;
    let on_ray = pixel_ray(ndc);
    let t = dot(normal, eye.xyz) / dot(normal, on_ray);
    if (!(t > 0.0) || t > PLANE_SLIDE_MAX) {
        return select(clip, vec4<f32>(ndc * clip.w, clip.zw), model.layer.x >= LAYER_FIRST_ACTOR);
    }
    return camera.rotation_proj * vec4<f32>(on_ray * t, 1.0);
}

// A raised or steep-faced world prop vertex the slide would pull nearer than this share of its own depth keeps
// its own depth instead (`held_prop_slide`).
const PROP_SLIDE_PULL_MIN: f32 = 0.9;

// A raised or steep-faced world prop vertex the slide would push farther than this share of its own depth keeps
// its own depth instead (`held_prop_slide`).
const PROP_SLIDE_PUSH_MAX: f32 = 1.02;

// How far above the ground plane, in metres, a world prop vertex of a flat facet (`steep_facet`)
// stands before `held_prop_slide` bounds its slide: a flat prop on the ground keeps the whole
// slide, and its tie with the ground and the terrain around it.
const PROP_SLIDE_RAISED: f32 = 1.0;

// Whether `in` belongs to a polygon steeper than `NEAR_HORIZONTAL` allows a flat one. A line's
// `normal` is its segment, not a plane, and a zero normal has none: both count as flat.
fn steep_facet(in: VertexInput) -> bool {
    let n = (model.model_matrix * vec4<f32>(in.normal, 0.0)).xyz;
    return (in.attr.y & FLAG_LINE) == 0u && abs(n.y) < NEAR_HORIZONTAL * length(n);
}

// `slid`, the clip position `playone_vertex` gave world prop vertex `in` (eye-relative `eye`,
// floored to `placed`), or `slid`'s pixel at `placed`'s depth when the vertex stands more than
// `PROP_SLIDE_RAISED` above the ground or its facet is steep (`steep_facet`), is in no decal tie,
// and the slide moves it nearer than `PROP_SLIDE_PULL_MIN` or farther than `PROP_SLIDE_PUSH_MAX`
// of that depth. A snapped ray that grazes the horizontal plane meets it far from the vertex:
// far off and just below the eye's height, far nearer, in front of faces that hide it; just
// above, far beyond, behind faces it hides; and from near the ground, a wall's foot far beyond,
// which leans the wall back behind them
// (docs/adr/0065-a-raised-world-prop-is-not-slid-far-toward-the-eye.md).
fn held_prop_slide(in: VertexInput, eye: vec4<f32>, placed: vec4<f32>, slid: vec4<f32>) -> vec4<f32> {
    if (in.attr.z != SCENERY_PROP || (in.attr.w & 1u) != 0u || model.layer.y != 0u
        || placed.w <= 0.0 || slid.w <= 0.0
        || (eye.y <= model.model_matrix[3].y + PROP_SLIDE_RAISED && !steep_facet(in))
        || (slid.w >= PROP_SLIDE_PULL_MIN * placed.w && slid.w <= PROP_SLIDE_PUSH_MAX * placed.w)) {
        return slid;
    }
    return vec4<f32>(slid.xy / slid.w * placed.w, placed.z, placed.w);
}

// The size in metres of the integer unit PLAYONE's registers hold for an object at eye-relative
// `origin`: `0x31CF` shifts the object's 16.16 view position right by `s`, one more than the
// bit length of the whole metres of its largest coordinate, and the vertex loaders keep half
// of that unit's rotated words, so a unit is `2^(s - 15)` m under the default lens; a zoomed
// lens lengthens it per axis through `floor_step` (research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane,
// research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis). `PLAYONE` keeps an
// actor's unit no finer than its shape's own, `2^(1 - scale_index)` m, so `s` is at least
// `16 - scale_index` for an actor that carries one (`model.cel_blend.w`,
// research/playone-exe/scene-walk-actors.md). A world prop carries none.
fn register_unit(origin: vec3<f32>) -> f32 {
    let largest = max(max(abs(origin.x), abs(origin.y)), abs(origin.z));
    let high = u32(min(floor(largest), 65535.0));
    var s = 33u - countLeadingZeros(high);
    let scale = (model.cel_blend.w >> 8u) & 0xffu;
    if (scale != 0u) {
        s = max(s, 17u - min(scale, 17u));
    }
    return exp2(f32(s) - 15.0);
}

// Eye-relative `eye_pos` of vertex `in` moved by what PLAYONE's integer registers lose to
// floors: `in.floor_bias` register units left, up and nearer in view space (`floor_step`), in
// the unit of the vertex's object, a world prop's taken at the vertex. A parallel view and the
// viewer looks (`unsnapped`) keep it.
fn floored(in: VertexInput, eye_pos: vec4<f32>) -> vec4<f32> {
    let origin = select(model.model_matrix[3].xyz, eye_pos.xyz, in.attr.z == SCENERY_PROP);
    return floor_moved(in.floor_bias, eye_pos, origin);
}

// Eye-relative `eye_pos` moved `bias` register units left, up and nearer in view space, in the
// unit of an object at eye-relative `origin` (`floored`); a parallel view, the viewer looks and
// a shadow draw keep it.
fn floor_moved(bias: f32, eye_pos: vec4<f32>, origin: vec3<f32>) -> vec4<f32> {
    if (bias == 0.0 || camera.rotation_proj[3][3] != 0.0 || unsnapped() || model.layer.y != 0u) {
        return eye_pos;
    }
    let shift = bias * register_unit(origin) * camera.floor_step.xyz;
    return vec4<f32>(eye_pos.xyz + shift, eye_pos.w);
}

// The depth one place in a display list adds: eight steps of a 24-bit depth buffer (an eighth
// of that in the modern look, `rank_step`). Depth
// is near / distance, so a step spans a distance growing with its square (about 5 cm at
// 100 m, 5 m at 1 km at the 0.1 m near plane, up to five times that on a frame a close actor
// lowers it).
const RANK_STEP: f32 = 4.8e-7;

// A viewer look's near plane over the 0.1 m `RANK_STEP` and `SPHERE_FLOOR` are written for, 1 in
// the Mode 13h look. Scaled by it, a step spans the same distance at any near plane, and the floor
// stays inside it.
fn near_scale() -> f32 {
    return select(1.0, camera.rotation_proj[3].z / 0.1, unsnapped());
}

fn rank_step() -> f32 {
    return RANK_STEP * near_scale();
}

// The nearest, in metres, a rank sphere's or disc's point nearest the eye is brought.
const SPHERE_FLOOR: f32 = 0.05;

// The clip z of a list-ranked vertex (`VertexInput::list_rank`) of a perspective, unshadowed
// draw: the depth of its apex point moved toward the eye by the apex radius (for a filled
// vertex, its rank sphere's point nearest the eye, no nearer than `SPHERE_FLOOR`), one RANK_STEP nearer
// per rank, so the shape's polygons cover each other in list order as PLAYONE paints them and
// still depth-test against other shapes (docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md).
// Any other vertex keeps `clip`'s z.
fn list_order_depth(in: VertexInput, clip: vec4<f32>) -> f32 {
    if (in.list_rank == 0u || model.layer.y != 0u || camera.rotation_proj[3][3] != 0.0
        || clip.w < clip.z) {
        return clip.z;
    }
    var origin = (model.model_matrix * vec4<f32>(in.apex.xyz, 1.0)).xyz;
    let dist = length(origin);
    if (dist > 0.0) {
        origin = origin * (max(dist - in.apex.w, SPHERE_FLOOR * near_scale()) / dist);
    }
    let o = camera.rotation_proj * vec4<f32>(origin, 1.0);
    if (o.w <= 0.0) {
        return clip.z;
    }
    return min(o.z / o.w + f32(in.list_rank) * rank_step(), 1.0) * clip.w;
}

// World up, the plane normal of a vertex with no facet of its own (`slide_normal`).
const UP: vec3<f32> = vec3<f32>(0.0, 1.0, 0.0);

// A facet whose normal lies within this cosine of vertical slides horizontally (`slide_normal`).
const NEAR_HORIZONTAL: f32 = 0.9;

// The eye-relative normal of the plane `playone_vertex` slides a vertex in. A world mesh vertex
// (terrain, ocean, prop) and a shape facet within about 26 degrees of horizontal slide in the
// horizontal plane through them: the ground, the ocean and a flat prop snapped onto a slope
// (the river) lie in different planes but share one, so their depth ties hold. Any other
// polygon vertex slides in its facet's plane (`normal`, model space; for an outline corner the
// plane of its edge and apex), which keeps a decal on a steep facet on its base; so does a
// world prop's vertex in a decal tie (`SodVertex::decal_tie`), such as a hangar's wall stripe.
// A ZLINETO line or a two-vertex polygon (no facet), a degenerate facet and every vertex of a
// shadow, whose model matrix flattens it onto the ground, slide horizontally too.
fn slide_normal(in: VertexInput) -> vec3<f32> {
    var n = in.normal;
    if ((in.attr.y & FLAG_LINE) != 0u) {
        n = cross(in.normal, in.apex.xyz - in.position);
    }
    let eye_n = (model.model_matrix * vec4<f32>(n, 0.0)).xyz;
    let decal_tie = in.attr.z == SCENERY_PROP && (in.attr.w & 1u) != 0u;
    let world = in.attr.z != 0u && !decal_tie;
    if (model.layer.y != 0u || world || dot(eye_n, eye_n) == 0.0
        || abs(eye_n.y) >= NEAR_HORIZONTAL * length(eye_n)) {
        return UP;
    }
    return eye_n;
}

// A vertex of an OP_SPHERE's screen square, and its `disc` varying.
struct SphereCorner {
    clip: vec4<f32>,
    disc: vec4<f32>,
}

// Moves an OP_SPHERE corner (`is_sphere`, its `normal` the vector to the sphere's centre, √3
// radii long) to its corner of a screen square about the disc `0x9DB5` draws; an OP_BLOCK's
// corner (`is_block`) moves the same way, and its `disc` names the square `0xA405` fills
// (`outside_sphere`)
// (research/playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc). The disc's centre pixel
// is the centre's projection truncated toward the projection centre, as `playone_vertex` takes it,
// and its radius `trunc(focal · R / w)` pixels, `0x9DB5`'s `((R · work:0x8070) >> 8) / (z +
// work:0x8088)`. The square reaches a pixel past the disc on every side; the fragment stage keeps
// the disc's own pixels (`outside_sphere`). Nothing draws when the centre is at or behind the eye
// or, in perspective, 256 or more pixels off the projection centre (the register's outcode,
// `+0x0A`, which only the clipping projector `0x9D3A` sets; `PLAYONE`'s other projector `0x9CF1`
// stores 0, so there this test is ours alone), even where the disc would reach into the view, nor
// in shadow mode at a radius of 0 (`0x7FFB`). The parity look takes twice `R` for a shadow. On a
// page wide enough that half its raster passes 160 columns the horizontal limit grows to 96 pixels
// past the view's side, so a sphere centred on screen is never dropped.
// Its depth is its rank sphere's for a list-ranked shape (`list_order_depth`), its centre's in
// shadow mode and in an orthographic view, and otherwise its centre's moved toward the eye by its
// radius. In the viewer looks (`unsnapped`) the square stands about the true projected centre
// instead, so the round disc `modern_disc` centres in the box, or a block's square, is centred on
// it.
fn sphere_corner(in: VertexInput) -> SphereCorner {
    var out: SphereCorner;
    out.clip = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.disc = vec4<f32>(0.0, 0.0, NO_SPHERE, 0.0);
    let centre_eye = model.model_matrix * vec4<f32>(in.position + in.normal, 1.0);
    let centre = camera.rotation_proj * centre_eye;
    if (centre.w <= 0.0) {
        return out;
    }
    let ortho = camera.rotation_proj[3][3] != 0.0;
    let half = 0.5 / camera.line_half_ndc;
    let to_pixels = vec2<f32>(half.x, -half.y);
    let o = centre.xy / centre.w * to_pixels;
    // `half.x` passes 160 only on a page wider than 4:3; up to there the limit is the game's 256.
    if (!ortho && (abs(o.x) >= max(256.0, half.x + 96.0) || abs(o.y) >= 256.0)) {
        return out;
    }
    let shadow = model.layer.y != 0u;
    var radius = length(in.normal) / sqrt(3.0);
    // PLAYONE's shadow draw halves the matrix and the origin and not the radius
    // (research/playone-exe/actor-shadow.md), so its disc or square is twice as large; the
    // viewer looks keep the true size, except on a blackout shadow (cel_blend.z != 0u).
    if (shadow && (!unsnapped() || model.cel_blend.z != 0u)) {
        radius *= 2.0;
    }
    // The projection's x row is the view's right axis times its horizontal scale.
    let row_x = vec3<f32>(camera.rotation_proj[0][0], camera.rotation_proj[1][0], camera.rotation_proj[2][0]);
    let focal = length(row_x) * half.x;
    let r = floor(focal * radius / centre.w);
    if (shadow && r < 1.0) {
        return out;
    }
    var z = list_order_depth(in, centre);
    if (in.list_rank == 0u && !shadow && !ortho) {
        let dist = length(centre_eye.xyz);
        let near = centre_eye.xyz * (max(dist - radius, SPHERE_FLOOR * near_scale()) / dist);
        let n = camera.rotation_proj * vec4<f32>(near, 1.0);
        if (n.w > 0.0) {
            z = clamp(n.z / n.w, 0.0, 1.0) * centre.w;
        }
    }
    // The corner the signs of the vector from the centre name: +x right, +y up.
    let right = in.normal.x < 0.0;
    let up = in.normal.y < 0.0;
    var rel = vec2<f32>(select(-(r + 1.0), r + 2.0, right), select(r + 1.0, -(r + 1.0), up));
    if (unsnapped() && is_block(in.attr.y) && !up) {
        // The modern look's lamp block reaches a pixel past the square on every side
        // (`modern_outside_sphere`), and the box's bottom edge, shaped to `0xCF39`'s rows, would
        // cut it.
        rel.y = r + 2.0;
    }
    var pixel = floor(half) + trunc(o) + rel;
    if (unsnapped()) {
        // The disc's centre is half a pixel right of the box's corner pixel's left edge, on its
        // top edge (`modern_disc`); a block's square, the middle of that pixel (`outside_sphere`).
        let corner = select(vec2<f32>(0.5, 0.0), vec2<f32>(0.5), is_block(in.attr.y));
        pixel = half + o - corner + rel;
    }
    let ndc = (pixel - half) / to_pixels;
    out.clip = vec4<f32>(ndc * centre.w, z, centre.w);
    // A disc's `w` is its radius unfloored, for the modern look's round disc (`modern_disc`),
    // negative where that disc takes no light (`modern_light_normal`): a shadow's, or one of a
    // pre-shaded colour. A block's is 1 where it never glows (`modern_block_is_lamp`): a shadow's,
    // or one of a pre-shaded colour; otherwise 0.
    var rho = focal * radius / centre.w;
    if (shadow || (in.attr.y & FLAG_PRESHADED) != 0u) {
        rho = -rho;
    }
    // A block's square of half-side `r` pixels: `outside_sphere` keeps the pixels whose
    // offset from the centre pixel is within `r` on both axes.
    let glowless = select(0.0, 1.0, rho < 0.0);
    out.disc = select(vec4<f32>(rel, r, rho), vec4<f32>(rel, -(r + 2.0), glowless), is_block(in.attr.y));
    return out;
}

// Whether the pixel `d` from a disc's centre pixel lies in the disc of radius `r` pixels that
// `0xCF39` fills: rows `-r` to `r - 1`, row `i` from the centre spanning `round(sqrt(r^2 - i^2))`
// either side (research/playone-exe/memory-map-raster.md). None for an `r` of 0.
fn in_circle(d: vec2<i32>, r: i32) -> bool {
    let i = select(-1 - d.y, d.y, d.y >= 0);
    if (i >= r) {
        return false;
    }
    let half = i32(floor(sqrt(f32(r * r - i * i)) + 0.5));
    return abs(d.x) <= half;
}

// Whether a fragment whose `disc` varying is `disc` lies outside the pixels its OP_SPHERE or
// OP_BLOCK draws: `0xCF39`'s disc or `0xBECE`'s square, or at a radius of 0 the centre pixel
// alone (`0x7FFB`). False off an OP_SPHERE or OP_BLOCK (`NO_SPHERE`), and for a varying the clipper left non-finite.
fn outside_sphere(disc: vec4<f32>) -> bool {
    if (disc.z < -1.5) {
        // An OP_BLOCK's square of half-side `h` (`sphere_corner`): the pixels within `h` on both
        // axes, the centre pixel alone for `h` of 0.
        let h = i32(round(-disc.z - 2.0));
        let d = vec2<i32>(floor(disc.xy));
        return max(abs(d.x), abs(d.y)) > h;
    }
    if (!(disc.z > -0.5)) {
        return false;
    }
    let r = i32(round(disc.z));
    let d = vec2<i32>(floor(disc.xy));
    if (r == 0) {
        return any(d != vec2<i32>(0));
    }
    return !in_circle(d, r);
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    return vertex_output(in);
}

// An outline of a part of ours is drawn only where the part is at most this many page pixels
// wide, where it would all but vanish without one (#3518).
const THIN_PART_PX: f32 = 1.5;
// The `disc.z` of an outline of ours that `is_dropped_outline` tests by the pixel, and of one it
// always drops; neither is a sphere's, disc's, block's or lamp's value.
const OUTLINE_SIZED: f32 = -0.75;
const OUTLINE_DROP: f32 = -0.65;
// The clip `w`, in metres of depth, `wide_on_page` brings an apex behind the eye to.
const NEAR_W: f32 = 0.0125;

// `SodVertex::decal_tie`'s width code of a part of ours, 0 for none, and whether
// `smooth_normal` holds the part's long axis instead of a corner normal (outline.rs `set_axis`).
fn width_bits(in: VertexInput) -> u32 {
    return (in.attr.w >> 1u) & 63u;
}

fn has_axis(in: VertexInput) -> bool {
    return (in.attr.w & 128u) != 0u;
}

// `in`'s corner normal for lighting, zero where the vertex holds a part's axis there.
fn corner_normal(in: VertexInput) -> vec3<f32> {
    return select(in.smooth_normal.xyz, vec3<f32>(0.0), has_axis(in));
}

// The page's size in pixels per unit of NDC.
fn ndc_to_pixels() -> vec2<f32> {
    return modern.view.zw * 0.5;
}

// The `disc` of the outline list's endpoint `in`: `disc` itself unless `in` carries the width
// code of a part of ours (outline.rs `width_code`: 1 cm at code 1, four codes to a doubling),
// which only the modern look's vertices do. `xyw` is then the face's eye-relative unit normal
// times `sqrt(width * focal / h)`, `h` the eye's distance from the face's plane: with the part's
// long axis, what `is_dropped_outline` takes the width on the page from at each pixel. Endpoints
// of one face and width carry the same value, which no clipped line can interpolate wrong.
fn outline_width(in: VertexInput, disc: vec4<f32>) -> vec4<f32> {
    let code = width_bits(in);
    let n = (model.model_matrix * vec4<f32>(in.normal, 0.0)).xyz;
    if (code == 0u || dot(n, n) == 0.0) {
        return disc;
    }
    let width = 0.01 * exp2(f32(code - 1u) / 4.0);
    let m = camera.rotation_proj;
    let focal = length(vec3<f32>(m[0].y, m[1].y, m[2].y)) * ndc_to_pixels().y;
    let eye = (model.model_matrix * vec4<f32>(in.position, 1.0)).xyz;
    let unit = normalize(n);
    let scaled = unit * sqrt(width * focal / max(abs(dot(unit, eye)), 1e-3));
    return vec4<f32>(scaled.x, scaled.y, OUTLINE_SIZED, scaled.z);
}

// Whether a shape's outline corner with the edge `first` to `second` and the apex `apex`, all in
// clip space, is of a triangle of ours more than `THIN_PART_PX` page pixels wide across that edge.
// The edge's line on the page is that of its endpoints as homogeneous points, which may lie
// behind the eye; an apex there is moved along its side to just in front of it.
fn wide_on_page(in: VertexInput, first: vec4<f32>, second: vec4<f32>, apex: vec4<f32>) -> bool {
    if (width_bits(in) == 0u) {
        return false;
    }
    var c = apex;
    if (c.w < NEAR_W) {
        var front = first;
        if (second.w > first.w) {
            front = second;
        }
        if (front.w < NEAR_W) {
            return false;
        }
        c = mix(apex, front, (NEAR_W - apex.w) / (front.w - apex.w));
    }
    let px = ndc_to_pixels();
    let line = cross(vec3<f32>(first.xy * px, first.w), vec3<f32>(second.xy * px, second.w));
    return abs(dot(line, vec3<f32>(c.xy * px, c.w))) > THIN_PART_PX * c.w * length(line.xy);
}

// Whether a modern fragment at page position `at` is of an outline too wide a part to draw.
// `axis` is a sized outline's long axis, zero for none: a part running away from the eye is
// foreshortened along its length, not across it.
fn is_dropped_outline(disc: vec4<f32>, at: vec2<f32>, axis: vec3<f32>) -> bool {
    if (abs(disc.z - OUTLINE_DROP) < 0.01) {
        return true;
    }
    if (abs(disc.z - OUTLINE_SIZED) >= 0.01) {
        return false;
    }
    let ndc = vec2<f32>(at.x / ndc_to_pixels().x - 1.0, 1.0 - at.y / ndc_to_pixels().y);
    let ray = normalize(pixel_ray(ndc));
    let across = dot(vec3<f32>(disc.x, disc.y, disc.w), ray);
    var along = 0.0;
    if (dot(axis, axis) > 0.0) {
        along = dot(normalize(axis), ray);
    }
    return across * across > THIN_PART_PX * sqrt(max(1.0 - along * along, 1e-4));
}

// `vs_main`'s work, callable from the other vertex entry points.
fn vertex_output(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    // Model space to eye-relative space to clip space.
    let eye_pos = model.model_matrix * vec4<f32>(in.position, 1.0);
    let projected = camera.rotation_proj * eye_pos;
    // The pixel is the floored point's; the slide keeps the vertex's own plane, which a point
    // moved off it would turn about the eye on an edge-on polygon.
    let placed = camera.rotation_proj * floored(in, eye_pos);
    let plane = slide_normal(in);
    out.clip_position = held_prop_slide(in, eye_pos, placed, playone_vertex(placed, eye_pos, plane));
    var collapsed = false;
    out.disc = vec4<f32>(0.0, 0.0, NO_SPHERE, 0.0);
    // OP_PERFDISK skips when shadow mode (work:0x806C) is set
    // (research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc).
    if (model.layer.y != 0u && is_perfdisk(in.attr.y)) {
        out.clip_position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        collapsed = true;
    } else if (is_sphere(in.attr.y)) {
        let corner = sphere_corner(in);
        out.clip_position = corner.clip;
        out.disc = corner.disc;
        // `sphere_corner` sets its depth, the rank sphere's for a ranked shape.
        collapsed = true;
    } else if ((in.attr.y & FLAG_LINE) != 0u) {
        let other_eye = model.model_matrix * vec4<f32>(in.position + in.normal, 1.0);
        let other_projected = camera.rotation_proj * other_eye;
        let other = playone_vertex(camera.rotation_proj * floored(in, other_eye), other_eye, plane);
        // An outline corner culls with the triangle its edge bounds, which winds from the
        // edge's first endpoint to its second and on to the apex; a two-sided polygon's and a
        // shadow's stay. The test takes the three points' own projections, the polygon's true
        // facing, as PLAYONE's facing flags test unplaced points (REJ 0x9567,
        // research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis): placed on their
        // pixels, a polygon facing away can flatten into a sliver whose outline draws, and a thin
        // one facing the eye can turn away and lose its outline
        // (research/parity/lavapipe/lavapipe-pixel-centres.md section 4).
        let apex = camera.rotation_proj * (model.model_matrix * vec4<f32>(in.apex.xyz, 1.0));
        let at_end = (in.attr.y & FLAG_LINE_END) != 0u;
        let first = select(projected, other_projected, at_end);
        let second = select(other_projected, projected, at_end);
        // A corner whose apex is its own position (a ZLINETO's) bounds no triangle; it is
        // tested by position, since a determinant with two equal rows can round off zero.
        let bounds_triangle = any(in.apex.xyz != in.position);
        let two_sided = (in.attr.y & FLAG_TWO_SIDED) != 0u;
        // A shadow draws through a pipeline that culls no face, so its outline culls nothing.
        let shadow = model.layer.y != 0u;
        // A zero-length line: a DOT's, which PLAYONE plots none of in a shadow (0x7FFB), or a
        // degenerate outline edge, whose pixel its neighbouring edges cover.
        let dot = all(in.normal == vec3<f32>(0.0));
        if ((shadow && dot) || (bounds_triangle && !two_sided && !shadow && is_back_facing(first, second, apex))) {
            // Every corner of the quad collapses to one point, so it covers no pixel.
            out.clip_position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
            collapsed = true;
        } else {
            // An outline corner keeps its floored point's depth, not the depth `playone_vertex`
            // slides it to: on a polygon seen nearly edge-on the slide runs far along its plane,
            // so the quad shows through nearer faces, and two faces sharing an edge fight over
            // its row (BALLOON 749's canopy, work/2026-12/1690_outline-slide-depth/journal.md).
            if (bounds_triangle) {
                out.clip_position.z = placed.z / placed.w * out.clip_position.w;
            }
            out.clip_position = widen_line(out.clip_position, other, in.attr.y);
            if (bounds_triangle && wide_on_page(in, first, second, apex)) {
                out.disc = vec4<f32>(0.0, 0.0, OUTLINE_DROP, 0.0);
            }
        }
    } else if (is_perfdisk(in.attr.y)) {
        let centre = camera.rotation_proj * (model.model_matrix * vec4<f32>(in.position + in.normal, 1.0));
        if (reaches_eye_plane(in, centre.w)) {
            out.clip_position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
            collapsed = true;
        } else {
            out.clip_position = snap_disc(squeeze_disc(projected, centre), centre);
        }
    }
    if (!collapsed) {
        out.clip_position.z = list_order_depth(in, out.clip_position);
    }
    out.palette_index = in.attr.x & 255u;
    // A shadow draw fills every polygon flat in palette index 0, Gouraud ones included
    // (research/playone-exe/actor-shadow.md).
    if (model.layer.y != 0u) {
        out.palette_index = 0u;
    }
    out.shade = f32(out.palette_index);
    // A Gouraud polygon's corner of a shape drawn per frame carries its 8.8 shade, which
    // the parity look's `drawn_index` floors as PLAYONE's filler writes its high byte
    // (terrain-shade.md section 6) and the modern look shades with as it is.
    out.gouraud = 0u;
    if (model.layer.y == 0u && in.attr.z != SCENERY_PROP && in.prop_shape != 0u) {
        out.gouraud = in.prop_shape;
        out.shade = f32(gouraud_corners[in.prop_shape - 1u].info.x & 0xFFFFu) / 256.0;
    }
    let to_pixels = vec2<f32>(0.5, -0.5) / camera.line_half_ndc;
    out.pix = 0.5 / camera.line_half_ndc + out.clip_position.xy / out.clip_position.w * to_pixels;
    // `shade * w` and `w` at the vertex. `widen_line` keeps `clip.w`, so `w` is the vertex's
    // own; a line is flat, and its ratio is its `shade`.
    let w = out.clip_position.w;
    out.shade_w = out.shade * w;
    out.w = w;
    // A draw of our own shape (an actor, or in the viewer looks a view-facing prop) shades a
    // Gouraud face in perspective, as a face reaching behind the eye needs: there `shade_w / w`
    // is `shade` itself, interpolated by depth.
    if (out.gouraud != 0u && (model.layer.w != 0u || (model.cel_blend.w & 1u) != 0u)) {
        out.shade_w = out.shade;
        out.w = 1.0;
    }
    out.layer = model.layer.x + in.attr.z;
    out.shape = select(model.layer.z, in.prop_shape, in.attr.z == SCENERY_PROP);

    // Polygons are drawn at their palette index with no directional lighting: against
    // PLAYONE captures of CTRY.FLM the unlit colour scores higher than any sun/ambient ramp
    // (research/formats/concepts/palette-and-shading.md), and the original picks shades with explicit
    // palette offsets (OP_SHADES, OP_SHADE16), not a sun vector. Row 31 is full brightness.
    out.light_level = 31u;

    return out;
}

// How far outside the view an outline line is clipped, as a multiple of `w`: 1.1 puts the
// planes a twentieth of the view's width or height past each side (a tenth of its
// half-extent) at any page size, beyond any pixel a line `edge_brush` stamps draws on screen.
// Lavapipe does not clip a line against the view's sides (Mesa's `bypass_clip_points_lines`),
// so a line cut beside the eye by the near plane reached its rasteriser tens of thousands of
// pixels off the page and was drawn as a wedge; it does clip against these user planes
// (research/parity/lavapipe/lavapipe-line-clip.md).
const EDGE_CLIP_BAND: f32 = 1.1;

// `clip` shifted for brush stamp `instance` of an outline line list, so the world's outlines
// are one Mode 13h column wide across their minor axis on any page (a shallow `widen_line`
// quad is a Mode 13h row tall, so up to one page pixel thicker in some columns). With
// `s = max(floor(view width / raster_columns() + 0.5), 1)` page pixels to a column, stamp k < s shifts it
// `d(k)` page pixels across and stamp k >= s `d(k - s)` down, `d(j) = j - (s - 1) / 2`; the
// draw issues `2s` stamps (stunt-render camera/controller.rs `edge_brush_instances`), or one, unshifted,
// when s is 1.
fn edge_brush(clip: vec4<f32>, instance: u32) -> vec4<f32> {
    let s = max(floor(modern.view.z / raster_columns() + 0.5), 1.0);
    if (s <= 1.0) {
        return clip;
    }
    let k = f32(instance);
    var offset_px = vec2<f32>(0.0, k - s - 0.5 * (s - 1.0));
    if (k < s) {
        offset_px = vec2<f32>(k - 0.5 * (s - 1.0), 0.0);
    }
    return vec4<f32>(clip.xy + offset_px * 2.0 / modern.view.zw * clip.w, clip.zw);
}

// `VertexOutput` with the clip distances `vs_edge` adds: a fragment input cannot hold them, so
// the varyings are repeated here and must match `VertexOutput`'s.
struct EdgeVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) disc: vec4<f32>,
    @location(8) @interpolate(linear) pix: vec2<f32>,
    @location(9) @interpolate(flat) gouraud: u32,
    @builtin(clip_distances) clip_distances: array<f32, 4>,
    // A terrain line's patch plane as `vs_terrain` passes it, zero for any other line.
    @location(10) @interpolate(flat) terrain_plane: vec4<f32>,
    // The clip position's `x`, `y` and `w`, and the ground's eye-relative height (`vs_terrain`'s
    // `clip_xyw` and `ground_y`).
    @location(11) @interpolate(perspective) clip_ground: vec4<f32>,
    // The line's first end's terrain word (`VertexInput::terrain_edge`): a terrain line runs
    // from a corner to the next in its patch's winding, so it names the patches on its sides.
    @location(12) @interpolate(flat) terrain_edge: u32,
};

// How much farther than its patch's plane a terrain line's depth lies, as a share of the
// distance along the pixel's ray, so that a line loses to the neighbouring patch across a ridge,
// where its plane runs just in front, and draws over the sky, the ground and farther terrain.
// 0.01 to 0.25 scored alike (work/2026-12/1578_terrain-borders/journal.md).
const TERRAIN_EDGE_FARTHER: f32 = 0.25;
// How far in front of the ground plane, as a share of the same distance, a terrain line's depth
// is held at most, so that a hill's foot wins over the flat ground under it.
const TERRAIN_EDGE_OVER_GROUND: f32 = 0.001;
// How much nearer than its patch's plane a terrain line's depth lies, as a share of the same
// distance, when its patch is painted after the patch across its edge, so that the line wins
// the shared row over that patch, as the later polygon's inclusive spans do in PLAYONE
// (research/playone-exe/world-scene-ground-pass.md section 6.11).
const TERRAIN_EDGE_NEARER: f32 = 0.05;

// Patch `area`'s place in this frame's paint order (`CameraUniform::terrain_ranks`), 0 for none.
fn terrain_rank(area: u32) -> u32 {
    if (area >= 256u) {
        return 0u;
    }
    return camera.terrain_ranks[area / 4u][area % 4u];
}

// Whether the terrain line with terrain word `edge` belongs to the patch the scenery walk paints
// after the patch across it, both placed in this frame's order.
fn painted_after_across(edge: u32) -> bool {
    let mine = edge & 0xFFFFu;
    let across = edge >> 16u;
    if (mine == 0u || across == 0u) {
        return false;
    }
    let a = terrain_rank(mine - 1u);
    let b = terrain_rank(across - 1u);
    return a != 0u && b != 0u && a > b;
}

// `EdgeVertexOutput` as a fragment reads it, without the clip distances.
struct EdgeFragmentInput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) disc: vec4<f32>,
    @location(8) @interpolate(linear) pix: vec2<f32>,
    @location(9) @interpolate(flat) gouraud: u32,
    @location(10) @interpolate(flat) terrain_plane: vec4<f32>,
    @location(11) @interpolate(perspective) clip_ground: vec4<f32>,
    @location(12) @interpolate(flat) terrain_edge: u32,
};

// The `VertexOutput` `main_colour` and `main_plane` read, rebuilt from `in`.
fn edge_input(in: EdgeFragmentInput) -> VertexOutput {
    var v: VertexOutput;
    v.clip_position = in.clip_position;
    v.palette_index = in.palette_index;
    v.light_level = in.light_level;
    v.layer = in.layer;
    v.shade = in.shade;
    v.shade_w = in.shade_w;
    v.w = in.w;
    v.shape = in.shape;
    v.disc = in.disc;
    v.pix = in.pix;
    v.gouraud = in.gouraud;
    return v;
}

// A line fragment's depth: for a terrain line, its patch's plane along the pixel's ray pushed
// `TERRAIN_EDGE_FARTHER` farther, then no farther than just in front of the ground plane, so the
// line widens the patch by the row `PLAYONE`'s inclusive spans add only over what lies behind it
// (research/parity/drawing/terrain-loss.md § 4); the rasteriser's depth for any other line.
fn edge_depth(in: EdgeFragmentInput) -> f32 {
    if (dot(in.terrain_plane.xyz, in.terrain_plane.xyz) == 0.0) {
        return in.clip_position.z;
    }
    let on_ray = pixel_ray(in.clip_ground.xy / in.clip_ground.z);
    var t = in.terrain_plane.w / dot(in.terrain_plane.xyz, on_ray);
    if (!(t > 0.0)) {
        return in.clip_position.z;
    }
    if (painted_after_across(in.terrain_edge)) {
        t = t * (1.0 - TERRAIN_EDGE_NEARER);
    } else {
        t = t * (1.0 + TERRAIN_EDGE_FARTHER);
    }
    let t_ground = in.clip_ground.w / on_ray.y;
    if (t_ground > 0.0) {
        t = min(t, t_ground * (1.0 - TERRAIN_EDGE_OVER_GROUND));
    }
    let p = camera.rotation_proj * vec4<f32>(on_ray * t, 1.0);
    return clamp(p.z / p.w, 0.0, 1.0);
}

struct EdgeOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

struct EdgePlaneOutput {
    @location(0) color: vec4<f32>,
    @location(1) plane: vec2<u32>,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_edge(in: EdgeFragmentInput) -> EdgeOutput {
    var out: EdgeOutput;
    out.color = main_colour(edge_input(in));
    out.depth = edge_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

@fragment
fn fs_edge_plane(in: EdgeFragmentInput) -> EdgePlaneOutput {
    let base = main_plane(edge_input(in));
    var out: EdgePlaneOutput;
    out.color = base.color;
    out.plane = base.plane;
    out.depth = edge_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

// `vs_main` for the outline line lists, clipped to `EDGE_CLIP_BAND` times the view on each side.
@vertex
fn vs_edge(in: VertexInput, @builtin(instance_index) instance: u32) -> EdgeVertexOutput {
    let v = vertex_output(in);
    var out: EdgeVertexOutput;
    out.clip_position = edge_brush(v.clip_position, instance);
    out.palette_index = v.palette_index;
    out.light_level = v.light_level;
    out.layer = v.layer;
    out.shade = v.shade;
    out.shade_w = v.shade_w;
    out.w = v.w;
    out.shape = v.shape;
    out.disc = v.disc;
    out.pix = v.pix;
    out.gouraud = v.gouraud;
    let c = out.clip_position;
    let band = EDGE_CLIP_BAND * c.w;
    out.clip_distances = array<f32, 4>(band - c.x, band + c.x, band - c.y, band + c.y);
    out.terrain_plane = terrain_plane(in);
    out.clip_ground = vec4<f32>(c.xyw, model.model_matrix[3].y);
    out.terrain_edge = in.terrain_edge;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let colour = main_colour(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return colour;
}

// `fs_main`'s colour: the Mode 13h flat-shaded pixel lookup with zero bilinear bleed [I3].
fn main_colour(in: VertexOutput) -> vec4<f32> {
    let coords = vec2<i32>(i32(drawn_index(in)), i32(in.light_level & 31u));
    return textureLoad(palette_lut, coords, 0);
}

@fragment
fn fs_main_plane(in: VertexOutput) -> PlaneOutput {
    let out = main_plane(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

// `fs_main_plane`'s outputs.
fn main_plane(in: VertexOutput) -> PlaneOutput {
    var out: PlaneOutput;
    let index = drawn_index(in);
    let coords = vec2<i32>(i32(index), i32(in.light_level & 31u));
    out.color = textureLoad(palette_lut, coords, 0);
    out.plane = vec2<u32>((in.layer << 8u) | index, in.shape);
    return out;
}

// Terrain in the world's base slice takes its depth per fragment from its own patch's plane
// in the parity look (docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md).
// Its vertices move only their edges, to the pixel `playone_vertex` picks, because a far patch
// just below the eye slid in the horizontal plane meets it along a grazing ray kilometres off,
// and a hill's foot flickered behind the mountain behind it (#1197). The modern and diagnostic
// looks draw it through the same vertex stage (`fs_modern_terrain`, `fs_diagnostic_terrain`),
// but their vertices stay where they project (`unsnapped`), so the rasteriser's depth is the
// true one and they take it, with no plane.
struct TerrainVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    // The patch's eye-relative plane, `xyz` its unit normal and `w` its offset
    // (`dot(xyz, point) = w`); zero for a vertex that keeps `vs_main`'s depth.
    @location(7) @interpolate(flat) plane: vec4<f32>,
    // The eye-relative height of the ground plane, world height 0.
    @location(8) @interpolate(flat) ground_y: f32,
    // The clip position's `x`, `y` and `w`, so a fragment finds its own NDC point whatever the
    // viewport's place on the page (a letterboxed view does not start at the page's top row).
    @location(9) @interpolate(perspective) clip_xyw: vec3<f32>,
    // What the viewer looks' terrain fragments read (`modern_terrain_input`,
    // `diagnostic_terrain_input`): the vertex's eye-relative position, its lighting normal and its
    // decal tie, class and shadow flag. The parity fragments ignore them.
    @location(10) @interpolate(perspective) eye_pos: vec3<f32>,
    // Interpolated, so an open model's corner normals (`VertexInput::smooth_normal`) shade
    // smoothly; any other vertex's is its facet's, the same at every corner.
    @location(11) @interpolate(perspective) normal: vec3<f32>,
    // `x` the decal tie; `y` the vertex's scenery class (the base slice holds world props as
    // well as terrain, and the diagnostic look tints a flat prop by it); `z` nonzero for a
    // shadow draw (`ModelUniform` `layer.y`); `w` an open model's true colour
    // (`VertexInput::true_colour`, `pack4x8unorm`, flat: the provoking corner's), 0 for none.
    // One location, so `disc` and `facet` fit the device's 15.
    @location(12) @interpolate(flat) tie_class_shadow: vec4<u32>,
    @location(13) disc: vec4<f32>,
    // `modern_facet_normal`, for a pre-shaded world polygon's cast sun shadow.
    @location(14) @interpolate(flat) facet: vec3<f32>,
};

// Scenery class of a terrain vertex (contracts/shape/mod.rs SCENERY_TERRAIN).
const SCENERY_TERRAIN: u32 = 2u;

// `clip` moved in x and y to the pixel `playone_vertex` puts it on, keeping its own depth; a
// vertex `playone_vertex` leaves unmoved (behind the eye, or whose ray misses the horizontal
// plane through it at eye-relative height `eye_y`) keeps its own projection here too, as does
// every vertex of the viewer looks (`unsnapped`).
fn snap_edges(clip: vec4<f32>, eye_y: f32) -> vec4<f32> {
    if (clip.w <= 0.0 || unsnapped()) {
        return clip;
    }
    let half = 0.5 / camera.line_half_ndc;
    let to_pixels = vec2<f32>(half.x, -half.y);
    let offset = clip.xy / clip.w * to_pixels;
    let pixel = floor(half) + trunc(offset) + 0.5;
    let ndc = (pixel - half) / to_pixels;
    let t = eye_y / pixel_ray(ndc).y;
    if (!(t > 0.0) || t > PLANE_SLIDE_MAX) {
        return clip;
    }
    return vec4<f32>(ndc * clip.w, clip.z, clip.w);
}

// The eye-relative plane of the terrain patch `in` belongs to, `xyz` its unit normal and `w` its
// offset, for a world terrain vertex drawn in perspective in the parity look; zero otherwise.
fn terrain_plane(in: VertexInput) -> vec4<f32> {
    let eye_n = (model.model_matrix * vec4<f32>(in.normal, 0.0)).xyz;
    if (!is_world_terrain(in) || camera.rotation_proj[3][3] != 0.0
        || (in.attr.y & (FLAG_LINE | FLAG_DISC)) != 0u || dot(eye_n, eye_n) == 0.0
        || unsnapped()) {
        return vec4<f32>(0.0);
    }
    let n = normalize(eye_n);
    let eye_pos = model.model_matrix * vec4<f32>(in.position, 1.0);
    return vec4<f32>(n, dot(n, eye_pos.xyz));
}

// Whether `in` is a terrain vertex of the world's own draw, not a shadow's.
fn is_world_terrain(in: VertexInput) -> bool {
    return in.attr.z == SCENERY_TERRAIN && model.layer.y == 0u;
}

// The clip distances that drop a terrain outline from a viewer look, which draws terrain
// without the parity look's widened borders; `band`'s own for any other line.
fn viewer_edge_clip(in: VertexInput, band: array<f32, 4>) -> array<f32, 4> {
    if (is_world_terrain(in)) {
        return array<f32, 4>(-1.0, -1.0, -1.0, -1.0);
    }
    return band;
}

// `in`'s clip position, or for a terrain outline in a viewer look one beyond the far plane and
// the view's right and top: what `viewer_edge_clip` drops, dropped without clip distances (the
// variant `shader.rs` builds for adapters without them).
fn viewer_edge_drop(in: VertexInput, clip: vec4<f32>) -> vec4<f32> {
    if (is_world_terrain(in)) {
        return vec4<f32>(2.0, 2.0, -1.0, 1.0);
    }
    return clip;
}

// `SodVertex`'s own locations of `VertexInput`: what a shared mesh's buffer holds.
struct SharedVertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) attr: vec4<u32>,
    @location(4) list_rank: u32,
    @location(6) floor_bias: f32,
    @location(8) true_colour: vec4<f32>,
    @location(9) smooth_normal: vec4<f32>,
}

// The `VertexInput` the stream would hold for shared vertex `v` of copy `i`: its position is
// the bake's left-to-right sum (`placed_position`), its apex its own position (`own_apex` of a
// mesh with no rank sphere) and its terrain word none.
fn placed_input(v: SharedVertexInput, i: PropInstance) -> VertexInput {
    let at = v.position + i.pos;
    var out: VertexInput;
    out.position = vec3<f32>(at.x, at.y + i.base_y, at.z);
    out.normal = v.normal;
    out.attr = v.attr;
    out.apex = vec4<f32>(out.position, 0.0);
    out.list_rank = v.list_rank;
    out.prop_shape = i.prop_shape;
    out.floor_bias = v.floor_bias;
    out.terrain_edge = 0u;
    out.true_colour = v.true_colour;
    out.smooth_normal = v.smooth_normal;
    return out;
}

@vertex
fn vs_terrain(in: VertexInput) -> TerrainVertexOutput {
    return terrain_vertex(in);
}

// `vs_terrain` for a shared mesh's vertex, one instance a copy.
@vertex
fn vs_terrain_instanced(v: SharedVertexInput, @builtin(instance_index) instance: u32) -> TerrainVertexOutput {
    var out = terrain_vertex(placed_input(v, prop_instances[instance]));
    out.clip_position.z *= 1.0 - prop_instances[instance].push;
    return out;
}

// `vs_terrain`'s work.
fn terrain_vertex(in: VertexInput) -> TerrainVertexOutput {
    let v = vertex_output(in);
    var out: TerrainVertexOutput;
    out.clip_position = v.clip_position;
    out.palette_index = v.palette_index;
    out.light_level = with_material(v.light_level, in);
    out.layer = v.layer;
    out.shade = v.shade;
    out.shade_w = v.shade_w;
    out.w = v.w;
    out.shape = v.shape;
    out.disc = modern_perfdisk_disc(in, v.disc);
    out.plane = vec4<f32>(0.0);
    // The world's model matrix is a translation by minus the eye (camera/controller.rs
    // `eye_relative_matrix`), so its `y` is the ground's height relative to the eye.
    out.ground_y = model.model_matrix[3].y;
    let eye_pos = model.model_matrix * vec4<f32>(in.position, 1.0);
    out.plane = terrain_plane(in);
    if (dot(out.plane.xyz, out.plane.xyz) != 0.0) {
        out.clip_position = snap_edges(camera.rotation_proj * eye_pos, eye_pos.y);
    }
    if (is_lamp(in)) {
        out.clip_position = lamp_clip(in, out.clip_position, length(eye_pos.xyz));
        out.disc = lamp_disc(in);
    }
    out.clip_xyw = out.clip_position.xyw;
    out.eye_pos = eye_pos.xyz;
    out.normal = modern_normal(in);
    let corner = corner_normal(in);
    if (modern.raster.z != 0.0 && dot(out.normal, out.normal) > 0.0 && dot(corner, corner) > 1e-6
        && model.layer.y == 0u) {
        // In the modern look alone, an open model's corner normal, on its facet's side, as
        // `modern_light_normal` lights one.
        let n = normalize((model.model_matrix * vec4<f32>(corner, 0.0)).xyz);
        out.normal = select(-n, n, dot(n, out.normal) >= 0.0);
    }
    out.facet = modern_facet_normal(in);
    var colour = 0u;
    if (in.true_colour.a > 0.5 && model.layer.y == 0u) {
        colour = pack4x8unorm(in.true_colour);
    }
    out.tie_class_shadow = vec4<u32>(in.attr.w & 1u, in.attr.z, model.layer.y, colour);
    return out;
}

// The depth at a terrain fragment's pixel centre on its patch's plane, no farther than the
// ground plane's along the same ray, so a raised face is not lost to the ground or the ocean
// beside its foot where its snapped edge lies below the true one; the rasteriser's depth for a
// fragment with no plane (every fragment of the viewer looks), or whose ray misses it.
fn terrain_depth(in: TerrainVertexOutput) -> f32 {
    if (dot(in.plane.xyz, in.plane.xyz) == 0.0) {
        return in.clip_position.z;
    }
    let on_ray = pixel_ray(in.clip_xyw.xy / in.clip_xyw.z);
    let t = in.plane.w / dot(in.plane.xyz, on_ray);
    if (!(t > 0.0)) {
        return in.clip_position.z;
    }
    let p = camera.rotation_proj * vec4<f32>(on_ray * t, 1.0);
    var depth = clamp(p.z / p.w, 0.0, 1.0);
    let t_ground = in.ground_y / on_ray.y;
    if (t_ground > 0.0) {
        // Depth is reversed: nearer is larger.
        let g = camera.rotation_proj * vec4<f32>(on_ray * t_ground, 1.0);
        depth = max(depth, clamp(g.z / g.w, 0.0, 1.0));
    }
    return depth;
}

// The `VertexOutput` `fragment_index` reads, rebuilt from `in`.
fn terrain_input(in: TerrainVertexOutput) -> VertexOutput {
    var v: VertexOutput;
    v.clip_position = in.clip_position;
    v.palette_index = in.palette_index;
    v.light_level = in.light_level;
    v.layer = in.layer;
    v.shade = in.shade;
    v.shade_w = in.shade_w;
    v.w = in.w;
    v.shape = in.shape;
    v.disc = in.disc;
    return v;
}

struct TerrainOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

struct TerrainPlaneOutput {
    @location(0) color: vec4<f32>,
    @location(1) plane: vec2<u32>,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_terrain(in: TerrainVertexOutput) -> TerrainOutput {
    var out: TerrainOutput;
    out.color = main_colour(terrain_input(in));
    out.depth = terrain_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

@fragment
fn fs_terrain_plane(in: TerrainVertexOutput) -> TerrainPlaneOutput {
    let base = main_plane(terrain_input(in));
    var out: TerrainPlaneOutput;
    out.color = base.color;
    out.plane = base.plane;
    out.depth = terrain_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

// An actor painted in the scenery walk's order (ADR 0081): `vs_main`'s output, and the clip
// position's `x`, `y` and `w` as `TerrainVertexOutput` carries them.
struct PaintedVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) disc: vec4<f32>,
    @location(8) @interpolate(linear) pix: vec2<f32>,
    @location(9) @interpolate(flat) gouraud: u32,
    @location(10) @interpolate(perspective) clip_xyw: vec3<f32>,
};

@vertex
fn vs_painted(in: VertexInput) -> PaintedVertexOutput {
    let v = vertex_output(in);
    var out: PaintedVertexOutput;
    out.clip_position = v.clip_position;
    out.palette_index = v.palette_index;
    out.light_level = v.light_level;
    out.layer = v.layer;
    out.shade = v.shade;
    out.shade_w = v.shade_w;
    out.w = v.w;
    out.shape = v.shape;
    out.disc = v.disc;
    out.pix = v.pix;
    out.gouraud = v.gouraud;
    out.clip_xyw = v.clip_position.xyw;
    return out;
}

// The depth a painted actor's or shadow's fragment is tested at: its own, or just in front of the ground
// plane's along the same ray where that is nearer, so flat ground never hides either, as
// PLAYONE paints the ground first. Anything else standing before the ground still hides it.
fn painted_depth(in: PaintedVertexOutput) -> f32 {
    let on_ray = pixel_ray(in.clip_xyw.xy / in.clip_xyw.z);
    let t_ground = camera.ground_y / on_ray.y;
    if (!(camera.ground_y < 0.0 && t_ground > 0.0)) {
        return in.clip_position.z;
    }
    let g = camera.rotation_proj * vec4<f32>(on_ray * t_ground, 1.0);
    // Depth is reversed: nearer is larger. The margin beats the ground's own rounding: a
    // share of the depth, and two steps of a 24-bit buffer. A huge ground polygon's
    // rasterised depth over its snapped corners can round up to about half a percent in
    // front of this analytic plane at a grazing eye (egalloc-egalloc4 tick 9120), so the
    // share is a whole percent.
    let ground = min(clamp(g.z / g.w, 0.0, 1.0) * 1.01 + 1.2e-7, 1.0);
    return max(in.clip_position.z, ground);
}

// The `VertexOutput` `fragment_index` reads, rebuilt from `in`.
fn painted_input(in: PaintedVertexOutput) -> VertexOutput {
    var v: VertexOutput;
    v.clip_position = in.clip_position;
    v.palette_index = in.palette_index;
    v.light_level = in.light_level;
    v.layer = in.layer;
    v.shade = in.shade;
    v.shade_w = in.shade_w;
    v.w = in.w;
    v.shape = in.shape;
    v.disc = in.disc;
    v.pix = in.pix;
    v.gouraud = in.gouraud;
    return v;
}

@fragment
fn fs_painted(in: PaintedVertexOutput) -> TerrainOutput {
    var out: TerrainOutput;
    out.color = main_colour(painted_input(in));
    out.depth = painted_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

@fragment
fn fs_painted_plane(in: PaintedVertexOutput) -> TerrainPlaneOutput {
    let base = main_plane(painted_input(in));
    var out: TerrainPlaneOutput;
    out.color = base.color;
    out.plane = base.plane;
    out.depth = painted_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

// Sky: PLAYONE paints the sky as band polygons of palette indices 224 to 238 and 0xD0, each
// edge a straight screen line parallel to the horizon, and the sun as a flat disc of index 239
// (crates/stunt-render/src/sky.rs, research/formats/concepts/palette-and-shading.md Sky Bands).
// The CPU lays them out per view; the pass picks a pixel's band and tests the disc.
const SUN_INDEX: u32 = 239u;

struct SkyVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) vertex_index: u32) -> SkyVertexOutput {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var out: SkyVertexOutput;
    // Depth 0 is the far plane and the cleared value, which the sky's `Equal` test keeps.
    out.clip_position = vec4<f32>(positions[vertex_index], 0.0, 1.0);
    out.ndc = positions[vertex_index];
    return out;
}

// Whether raster pixel `pixel` is in the sun disc: PLAYONE's rows run from `cy - r` to
// `cy + r - 1`, row `i` from the centre spanning `round(sqrt(r^2 - i^2))` either side of `cx`
// (0xCF39's span generator).
fn in_sun_disc(pixel: vec2<i32>) -> bool {
    return in_circle(pixel - camera.sun_disc.xy, camera.sun_disc.z);
}

// Whether `pixel` lies past band edge `span` (sky.rs `SkyWalk::past`): `0x8E6C` ends each
// row's span where its walk along the clipped edge reaches, `floor(column ± k * step)` on the
// row `k` below the upper end, and the band past the edge, drawn after the one before, takes
// that column.
fn beyond_sky_edge(span: vec4<i32>, pixel: vec2<i32>) -> bool {
    let past_left = (camera.sky_flags & 4u) != 0u;
    let upside_down = (camera.sky_flags & 8u) != 0u;
    let k = pixel.y - span.y;
    let whole = k * i32(camera.sky_step.x);
    let part = k * i32(camera.sky_step.y);
    // The walk runs right when the band past the edge lies on its left, below it, or on its
    // right, above it.
    var reached = span.x + whole + (part >> 16u);
    if (past_left == upside_down) {
        reached = span.x - whole + ((-part) >> 16u);
    }
    let side = select(pixel.x >= reached, pixel.x <= reached, past_left);
    if (upside_down) {
        return pixel.y < span.y || (pixel.y < span.z && side);
    }
    return pixel.y >= span.z || (pixel.y >= span.y && side);
}

fn sky_index(ndc: vec2<f32>) -> u32 {
    // The Mode 13h pixel under the fragment: line_half_ndc is half a pixel in NDC.
    let raster = vec2<f32>(
        (ndc.x + 1.0) * 0.5 / camera.line_half_ndc.x,
        (1.0 - ndc.y) * 0.5 / camera.line_half_ndc.y,
    );
    let pixel = floor(raster);
    var band = 0u;
    for (var i = 0u; i < camera.sky_edge_count; i = i + 1u) {
        if (beyond_sky_edge(camera.sky_spans[i], vec2<i32>(pixel))) {
            band = i + 1u;
        }
    }
    var index = camera.sky_colours[band / 4u][band % 4u];
    let covered = (camera.sky_flags & 2u) != 0u && band == camera.sky_edge_count;
    if ((camera.sky_flags & 1u) != 0u && !covered && in_sun_disc(vec2<i32>(pixel))) {
        index = SUN_INDEX;
    }
    return index;
}

@fragment
fn fs_sky(in: SkyVertexOutput) -> @location(0) vec4<f32> {
    return textureLoad(palette_lut, vec2<i32>(i32(sky_index(in.ndc)), 31), 0);
}

@fragment
fn fs_sky_plane(in: SkyVertexOutput) -> PlaneOutput {
    var out: PlaneOutput;
    let index = sky_index(in.ndc);
    out.color = textureLoad(palette_lut, vec2<i32>(i32(index), 31), 0);
    out.plane = vec2<u32>(index, 0u);
    return out;
}

// The modern look (`--look modern`): directional lighting and distance fog, drawn through entry
// points of its own beside the parity ones above, which keep their code. Viewer-only: never
// scored or stored (docs/SPEC.md [I3]). It reuses `vertex_output`, so the culling is the parity
// look's, but its vertices stay where they project (`unsnapped`), not on Mode 13h pixels; lines,
// outlines, `is_back_facing`'s threshold and a block's square keep Mode 13h sizes as a style, but
// an OP_DOT is a glowing disc (`lamp_clip`). The plane output holds a whole index, `modern_shade`
// rounded.
// Its sky (`fs_sky_modern`) is a smooth gradient reusing `vs_sky`. Both end in `modern_finish`, the
// optional colour grade and vignette (the grade and vignette fields); the letterbox bars have their own
// pipeline and take neither.

// The sun and fog the modern entry points read (camera/modern.rs `ModernUniform`).
struct ModernUniform {
    // xyz: the unit direction toward the sun in [I1] axes; w: the sun's strength, the share of
    // full brightness a facet facing it gains.
    sun: vec4<f32>,
    // x, y: the fog's start and end distance from a low eye in metres (`modern_fog_amount`); z: 1 when the atmosphere is
    // off, with no fog and no haze, and 0 when it fades with distance.
    fog: vec4<f32>,
    // x: the sky fill's brightness on a facet facing up; y: facing down; z: how far the fill's
    // colour leans toward the sky's rather than white; w: the share by which night-lit faces glow
    // (`modern_night_light`), 0 by day.
    fill: vec4<f32>,
    // The sky's view ray at Mode 13h raster pixel (x, y): sky_ray[0].xyz + x * sky_ray[1].xyz
    // + y * sky_ray[2].xyz, unnormalised, in [I1] axes; sky_ray[0].w is 1 for a perspective view
    // and 0 for an orthographic one, whose sky is the horizon colour throughout.
    sky_ray: array<vec4<f32>, 3>,
    // x: the cosine of the sun glow's inner angle (full strength within it); y: the cosine of its
    // outer angle (none beyond it); z: the glow's strength at its centre; w: the light level
    // ground takes (`modern_sun_fill`), 0 for dawn and dusk, whose light is not measured against it.
    glow: vec4<f32>,
    // The colour grade: x: saturation, y: contrast about mid-grey, z: the warm shift (red up by
    // this much, green by 0.35 of it, blue down by it); w is 1 when the grade is on, 0 when it
    // is off and skipped.
    grade: vec4<f32>,
    // The vignette: x: the darkening at the view's corners, 0 when off; y, z: the radius, as a
    // share of the half-diagonal from the view's centre, where the darkening starts and where it
    // is full.
    vignette: vec4<f32>,
    // xyz: the eye's world position in [I1] axes (the diagnostic grid adds it to an eye-relative
    // position); w: 1 when bloom is on, which makes `bloom_mask` write its mask.
    eye: vec4<f32>,
    // The procedural surface detail (`ModernEffects::detail`, `modern_detail`): x is 1 when it is on and 0
    // when it is off and skipped; y: the amplitude scale (1 is the base amplitude); z: the
    // frame's film tick, fractional between ticks, which the ocean's ripples move by; w: where the
    // ocean glint's sun stands (`glint_sun`).
    detail: vec4<f32>,
    // x: 1 when the vertices are drawn where they project (the viewer looks, `unsnapped`), 0
    // when they are moved to PLAYONE's pixels (the parity look); y: the view's width in raster
    // pixels, 0 for 320 (`raster_columns`); z: 1 when an OP_DOT is a lamp (`is_lamp`), the modern
    // look alone, which also moves an outline's depth (`widen_line`), 0 when it is PLAYONE's pixel;
    // w: how far in metres a surface occludes another's sky (`--ambient-occlusion`), 0 when off.
    raster: vec4<f32>,
    // The sun shadow maps' matrices, near to far (camera/modern.rs `SunShadows::view_matrix`):
    // eye-relative position to each map's clip space; zero when sun shadows are off.
    sun_view: array<mat4x4<f32>, 3>,
    // The sun shadows: x is 1 when on and 0 when off, where they are skipped; y: the share of the
    // colour a facet keeps in a cast shadow (and turned from a dawn or dusk sun); z: the maps' depth per metre toward the sun; w
    // unused.
    sun_shadow: vec4<f32>,
    // x, y, z: each sun map's texel in metres, near to far; w unused.
    sun_texel: vec4<f32>,
    // The modern look's explosion lights (`sprite_light`, stunt-render `sprite_light.rs`): light
    // `i`'s eye-relative position and, in w, its reach in metres at `2i`, its colour times its
    // strength at `2i + 1`; the kept lights first, then a reach of 0. All zero in other looks.
    sprite_lights: array<vec4<f32>, 16>,
    // The clouds (`--clouds`, `modern_clouds`): x is 1 when on and 0 when off, where they are
    // skipped; y: the layer's height in metres; z: the noise's base cell in metres; w: the share
    // of a lit facet's colour the thickest cloud's shadow takes away.
    clouds: vec4<f32>,
    // The time of day (camera/modern.rs `ModernUniform::tod`, `--sun`): [0] the sun's colour, w 1 when a
    // preset is on and 0 for the film's own sun, where the rest is skipped but the lit windows;
    // [1] the zenith sky's multiplier, w the share of window panes lit; [2] the horizon's warm
    // colour, w its strength; [3] the fill's multiplier, w the lamps' strength (below 1 is 1).
    tod: array<vec4<f32>, 4>,
    // The film's fades (`film_tone`, `film_light`): x: the scene brightness, night darkening
    // included; y: the plain brightness; z: the saturation; w: the plain brightness as linear
    // light. All 1 changes nothing.
    film: vec4<f32>,
    // x: 1 when the frame draws an ocean, whose far water then keeps its own colour
    // (`modern_far_sea`); the rest unused.
    sea: vec4<f32>,
    // The view rectangle the scene is drawn into, in target pixels: x, y of its top-left corner,
    // then its width and height. Written where the viewport is set, after the rest.
    view: vec4<f32>,
};

@group(0) @binding(1) var<uniform> modern: ModernUniform;
// The sun shadow maps (`--sun-shadows`, camera/modern.rs `SunShadows`), near to far: depth along the
// sun, less toward it, from `vs_sun_depth`; and their comparison sampler, which passes where a
// reference is less. `sun_cascade` is the matrix of the map a depth pass draws, bound in that
// pass alone.
@group(0) @binding(2) var sun_map: texture_depth_2d_array;
@group(0) @binding(3) var sun_sampler: sampler_comparison;
@group(0) @binding(4) var<uniform> sun_cascade: mat4x4<f32>;

// The scene's face materials (camera/gpu.rs `gpu_materials`, contracts/shape/material.rs
// `MaterialTable`), a face naming its own by slot (`with_material`): `light.rgb` the linear light
// it adds, strength included; `mode.x` 1 when it glows by day too, `mode.y` the windows drawn on
// it, 0 none, 1 a grid and 2 a pane (`modern_windows`), `mode.z` what a level face is drawn
// as, a `GROUND_*` (`modern_detail`), and `mode.w` its sheen, 0 or a `SHEEN_*` (`modern_sheen`).
struct FaceMaterial {
    light: vec4<f32>,
    mode: vec4<f32>,
};
@group(0) @binding(5) var<uniform> face_materials: array<FaceMaterial, 128>;

// Where a modern draw's `light_level` holds its face's material slot: above the palette row, which
// every reader masks off. A varying of its own would pass the device's limit once the outline
// stages' clip distances are counted.
const MATERIAL_SHIFT: u32 = 8u;

// `light_level` with the material slot of the vertex `in`, in the modern look alone; a shadow
// keeps none.
fn with_material(light_level: u32, in: VertexInput) -> u32 {
    if (modern.raster.z == 0.0 || model.layer.y != 0u) {
        return light_level;
    }
    return light_level | (u32(round(max(in.smooth_normal.w, 0.0) * 127.0)) << MATERIAL_SHIFT);
}

// SodVertex::flags bit 7 (contracts/shape/mod.rs VERTEX_FLAG_PRESHADED): the palette index
// already carries the light, so Lambert would light it twice.
const FLAG_PRESHADED: u32 = 0x80u;
// SodVertex::flags bit 6 of an OP_PERFDISK rim vertex is `FLAG_DISC` above.

// The horizon sky band (sky.rs `SKY_ZENITH_INDEX + LAST_EDGE`), the colour distance fades to.
const FOG_INDEX: i32 = 238;

// `VertexOutput` with the eye-relative position and the facet normal the modern fragment needs.
struct ModernVertexOutput {
    // Invariant: the painted actors' repaint tests `GreaterEqual` against the depth their lay
    // pass wrote through another pipeline.
    @invariant @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    // The vertex's eye-relative position, interpolated perspective-correct.
    @location(7) @interpolate(perspective) eye_pos: vec3<f32>,
    // The eye-relative unit facet normal; zero where the fragment takes no Lambert light.
    @location(8) @interpolate(flat) normal: vec3<f32>,
    // `VertexOutput::disc`, an OP_PERFDISK corner's offset from its centre in the modern look
    // (`modern_perfdisk_disc`).
    @location(9) disc: vec4<f32>,
    // The eye-relative authored normal of a Gouraud corner of a shape drawn per frame
    // (`modern_gloss_normal`), interpolated across the polygon; zero for any other vertex.
    @location(10) @interpolate(perspective) gloss: vec3<f32>,
    // `modern_facet_normal`: the facet normal, a pre-shaded polygon's too; zero for a shadow, a
    // disc and a line with no facet.
    @location(11) @interpolate(flat) facet: vec3<f32>,
    // `VertexInput::true_colour`, interpolated across the triangle; alpha 0 for none, 1/255 for a
    // palette ramp.
    @location(12) @interpolate(perspective) true_colour: vec4<f32>,
    // `VertexInput::smooth_normal` turned eye-relative, interpolated; zero for none.
    @location(13) @interpolate(perspective) smooth_normal: vec3<f32>,
};

struct ModernEdgeVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) @interpolate(perspective) eye_pos: vec3<f32>,
    @location(8) @interpolate(flat) normal: vec3<f32>,
    @location(9) disc: vec4<f32>,
    @location(10) @interpolate(perspective) gloss: vec3<f32>,
    @location(11) @interpolate(flat) facet: vec3<f32>,
    @location(12) @interpolate(perspective) true_colour: vec4<f32>,
    @location(13) @interpolate(perspective) smooth_normal: vec3<f32>,
    @builtin(clip_distances) clip_distances: array<f32, 4>,
};

// Whether `c`, a `VertexInput::true_colour` or its interpolation, is a palette ramp
// `[hi, lo, 0, 1]` (`SodVertex::set_ramp`); false for a blend with an untagged corner.
fn is_ramp(c: vec4<f32>) -> bool {
    return abs(c.a * 255.0 - 1.0) < 0.001;
}

// The eye-relative unit normal of the surface `in` lights, zero when it takes no Lambert light:
// a pre-shaded vertex, a shadow, a disc's rim, and a line with no facet that is drawn on no lit
// face. A ZLINETO on a lit face takes that face's normal (`smooth_normal`), its facet staying
// zero (`lit_line`).
fn modern_normal(in: VertexInput) -> vec3<f32> {
    if ((in.attr.y & FLAG_PRESHADED) != 0u) {
        return vec3<f32>(0.0);
    }
    let facet = modern_facet_normal(in);
    if (model.layer.y != 0u || (in.attr.y & FLAG_LINE) == 0u || dot(facet, facet) != 0.0) {
        return facet;
    }
    let host = (model.model_matrix * vec4<f32>(corner_normal(in), 0.0)).xyz;
    let len = length(host);
    if (len == 0.0) {
        return vec3<f32>(0.0);
    }
    return host / len;
}

// Whether the fragment `in` is a line lit by the face it is drawn on (`modern_normal`). It takes
// that face's light and openness, and none of its surface detail or sheen.
fn lit_line(in: ModernVertexOutput) -> bool {
    return dot(in.facet, in.facet) == 0.0 && dot(in.normal, in.normal) > 0.0;
}

// `modern_normal`, a pre-shaded vertex's facet included: the facet a cast sun shadow
// (`--sun-shadows`) darkens a pre-shaded polygon about.
fn modern_facet_normal(in: VertexInput) -> vec3<f32> {
    if (model.layer.y != 0u || (in.attr.y & FLAG_DISC) != 0u) {
        return vec3<f32>(0.0);
    }
    var n = in.normal;
    if ((in.attr.y & FLAG_LINE) != 0u) {
        // An outline corner's `normal` is its segment: light it by its edge's facet, as
        // `slide_normal` slides it.
        n = cross(in.normal, in.apex.xyz - in.position);
    }
    // Turned by the model matrix itself, not its inverse transpose: right for the rotations and
    // uniform scales of an actor's or the world's matrix.
    let eye_n = (model.model_matrix * vec4<f32>(n, 0.0)).xyz;
    let len = length(eye_n);
    if (len == 0.0) {
        return vec3<f32>(0.0);
    }
    return eye_n / len;
}

// The eye-relative unit authored normal of a Gouraud polygon's corner of a shape drawn per frame,
// the `SHADES` normal its shade was lit by (gouraud.rs `GpuCorner`); zero for any other vertex,
// for a shadow, and for a corner with no normal. An outline corner carries its end vertex's word,
// so a Gouraud polygon's edge pixels take a highlight too, their normal interpolated between the
// edge's end corners.
fn modern_gloss_normal(in: VertexInput) -> vec3<f32> {
    if (model.layer.y != 0u || in.attr.z == SCENERY_PROP || in.prop_shape == 0u) {
        return vec3<f32>(0.0);
    }
    let n = unpack4x8snorm(gouraud_corners[in.prop_shape - 1u].info.w).xyz;
    let eye_n = (model.model_matrix * vec4<f32>(n, 0.0)).xyz;
    let len = length(eye_n);
    if (len == 0.0) {
        return vec3<f32>(0.0);
    }
    return eye_n / len;
}

fn modern_vertex(in: VertexInput) -> ModernVertexOutput {
    let v = vertex_output(in);
    var out: ModernVertexOutput;
    out.clip_position = v.clip_position;
    out.palette_index = v.palette_index;
    out.light_level = with_material(v.light_level, in);
    out.layer = v.layer;
    out.shade = v.shade;
    out.shade_w = v.shade_w;
    out.w = v.w;
    out.shape = v.shape;
    out.eye_pos = (model.model_matrix * vec4<f32>(in.position, 1.0)).xyz;
    // A sphere's square stands at its centre.
    if (is_sphere(in.attr.y)) {
        out.eye_pos = (model.model_matrix * vec4<f32>(in.position + in.normal, 1.0)).xyz;
    }
    out.normal = modern_normal(in);
    out.disc = modern_perfdisk_disc(in, v.disc);
    out.gloss = modern_gloss_normal(in);
    out.facet = modern_facet_normal(in);
    if (model.layer.y == 0u) {
        out.true_colour = in.true_colour;
        out.smooth_normal = (model.model_matrix * vec4<f32>(corner_normal(in), 0.0)).xyz;
    }
    return out;
}

// The modern look's OP_DOT lamps. `vertex_output` draws a dot as PLAYONE's one pixel
// (research/playone-exe/sod-vm-lines.md#dots-dot), which all but vanishes on a large page, so in
// the modern look alone (`modern.raster.z`) `vs_modern` and `vs_terrain` widen it to a disc whose
// centre is pushed toward white, bright enough for the bloom's bright pass (`post.wgsl`) to take.
// The outline lists and the other looks keep the pixel.
// The disc's radius in Mode 13h columns: `LAMP_RADIUS` within `LAMP_NEAR` metres of the eye,
// shrinking with distance to `LAMP_RADIUS_FAR`, which it reaches at twice `LAMP_NEAR`, then grown at
// night (`LAMP_NIGHT_GROW`).
const LAMP_RADIUS: f32 = 1.5;
const LAMP_RADIUS_FAR: f32 = 0.75;
const LAMP_NEAR: f32 = 50.0;
// The share of white mixed into the lamp's centre, falling to none at its rim.
const LAMP_CORE: f32 = 0.5;
// The lamp's opaque core, as a share of its radius: the main pass draws only the core, and the
// glow pass (`fs_modern_lamp_glow`) draws the light round it, over what lies behind, to the rim.
const LAMP_CORE_RADIUS: f32 = 0.35;
// The glow's opacity just outside the core (`fs_modern_lamp_glow`), falling to none at the rim.
const LAMP_GLOW: f32 = 1.0;
// The share of a lamp's distance in front of it within which nothing hides the glow of a lamp
// whose centre shows (`vs_modern_lamp`).
const LAMP_GLOW_REACH: f32 = 0.1;
// The share of its distance a lamp's disc is drawn nearer the eye than its dot (`lamp_clip`): the
// depth its core writes, which the glow pass looks for at the lamp's centre, then differs from
// that of the surface the lamp sits on, should a later ground slice paint over it.
const LAMP_CORE_PULL: f32 = 0.01;
// How far, as a share of the core's depth, the depth at a lamp's centre may lie from it with the
// core still taken to show (`fs_modern_lamp_glow`), and the least such distance: a quarter step
// of a 24-bit depth buffer, about two at the 0.1 m near plane (ADR 0082, modern look only).
const LAMP_SEEN_SLACK: f32 = 0.003;
const LAMP_SEEN_FLOOR: f32 = 1.5e-8;
// The flicker: the share of `LAMP_CORE` it takes away at its deepest, and its rate in cycles a
// second of film time (50 ticks a second, [I4]).
const LAMP_FLICKER: f32 = 0.1;
const LAMP_FLICKER_HZ: f32 = 1.5;
// At night (`modern.fill.w`, the night-lit faces' share, 1 at full night and under `--sun dusk`)
// a lamp's radius grows by up to `LAMP_NIGHT_GROW` of itself and its strength rises to
// `LAMP_NIGHT_BOOST`, so a far lamp, such as a runway edge light, still reads (#2488).
const LAMP_NIGHT_GROW: f32 = 1.0;
const LAMP_NIGHT_BOOST: f32 = 1.5;

// Whether `in` is a corner of an OP_DOT's quad that the modern look draws as a lamp: a line
// corner with a zero-length segment (`normal`) that bounds no triangle (its `apex` is its own
// position, so not a degenerate outline edge), outside a shadow, with lamps on.
fn is_lamp(in: VertexInput) -> bool {
    return modern.raster.z != 0.0
        && model.layer.y == 0u
        && (in.attr.y & (FLAG_LINE | FLAG_DISC)) == FLAG_LINE
        && all(in.normal == vec3<f32>(0.0))
        && all(in.apex.xyz == in.position);
}

// A lamp's radius in Mode 13h columns at `distance` metres from the eye, grown at night.
fn lamp_radius(distance: f32) -> f32 {
    let r = clamp(LAMP_RADIUS * LAMP_NEAR / max(distance, 1e-3), LAMP_RADIUS_FAR, LAMP_RADIUS);
    return r * (1.0 + LAMP_NIGHT_GROW * modern.fill.w);
}

// A lamp corner's quad corner, each axis -1 or 1, from its line flags.
fn lamp_corner(in: VertexInput) -> vec2<f32> {
    return vec2<f32>(
        select(-1.0, 1.0, (in.attr.y & FLAG_LINE_END) != 0u),
        select(-1.0, 1.0, (in.attr.y & FLAG_LINE_SIDE) != 0u),
    );
}

// `clip`, a lamp corner that `vertex_output` placed half a Mode 13h pixel out from its dot on each
// axis (`widen_line`, whose one-pixel case a dot always takes in front of the eye), moved out to
// the radius of the lamp `distance` metres away, as many page pixels down as across so the disc
// is round on the page (Mode 13h's rows are taller than its columns are wide), and
// `LAMP_CORE_PULL` of its distance nearer the eye (`fs_modern_lamp_glow`). Depth is `near / w`
// (ADR 0054), so a depth over `1 - LAMP_CORE_PULL` is the depth that much nearer; a lamp so near
// that this passes the near plane stays on it, and the glow pass may then not find its core.
fn lamp_clip(in: VertexInput, clip: vec4<f32>, distance: f32) -> vec4<f32> {
    var half = vec2<f32>(camera.line_half_ndc.x);
    if (modern.view.w > 0.0) {
        half.y = half.x * modern.view.z / modern.view.w;
    }
    let reach = 2.0 * lamp_radius(distance) * half - camera.line_half_ndc;
    let z = min(clip.z / (1.0 - LAMP_CORE_PULL), clip.w);
    return vec4<f32>(clip.xy + lamp_corner(in) * reach * clip.w, z, clip.w);
}

// A lamp corner's `disc` (`VertexOutput::disc`): `z` is `NO_SPHERE`, so the parity tests take it
// for no sphere; `xy` the corner, so a fragment's is its offset from the centre over the radius;
// `w` one plus the lamp's flicker phase in radians (`0` off a lamp), hashed from the dot's
// model-space position, so the lamps of one shape or of the world flicker out of step (copies of a
// shape drawn per frame share their phases), each the same at a tick every time.
fn lamp_disc(in: VertexInput) -> vec4<f32> {
    let phase = 6.2831853 * fract(sin(dot(in.position, vec3<f32>(12.9898, 78.233, 37.719))) * 43758.5453);
    return vec4<f32>(lamp_corner(in), NO_SPHERE, 1.0 + phase);
}

// Whether `disc` is a lamp fragment's (`lamp_disc`). A non-finite one is not: lavapipe's clipper
// can interpolate a varying to NaN across a large polygon reaching behind the eye (the ocean's),
// as `fragment_index` notes.
fn is_lamp_disc(disc: vec4<f32>) -> bool {
    let finite = !is_non_finite(disc.x) && !is_non_finite(disc.y) && !is_non_finite(disc.w);
    return finite && disc.z < -0.9 && disc.z > -1.5 && disc.w > 0.5;
}

// The share of white a lamp fragment mixes in: `LAMP_CORE` at the centre, less the flicker at the
// film tick (`modern.detail.z`), falling as one less the squared offset to none at the rim; zero
// for any other fragment.
fn lamp_core(disc: vec4<f32>) -> f32 {
    let d2 = dot(disc.xy, disc.xy);
    if (!is_lamp_disc(disc) || d2 >= 1.0) {
        return 0.0;
    }
    let wave = 0.5 + 0.5 * sin(6.2831853 * LAMP_FLICKER_HZ * modern.detail.z / 50.0 + disc.w - 1.0);
    let k = LAMP_CORE * (1.0 - LAMP_FLICKER * wave);
    return k * (1.0 - d2);
}

// How far a dot of colour `c`, under the film's fades, counts as a light: a black or near-black dot
// (an eye's pupil) is paint, and takes no white core and no bloom.
const LAMP_DARK = vec2<f32>(0.05, 0.25);
fn lamp_lit(c: vec3<f32>) -> f32 {
    return smoothstep(LAMP_DARK.x, LAMP_DARK.y, max(c.r, max(c.g, c.b)) / max(modern.film.x, 1e-3));
}

// `modern_vertex`, with a lamp corner moved out to its disc (`lamp_clip`, `lamp_disc`).
fn modern_lamp_vertex(in: VertexInput) -> ModernVertexOutput {
    var out = modern_vertex(in);
    if (is_lamp(in)) {
        out.clip_position = lamp_clip(in, out.clip_position, length(out.eye_pos));
        out.disc = lamp_disc(in);
    }
    return out;
}

@vertex
fn vs_modern(in: VertexInput) -> ModernVertexOutput {
    return modern_lamp_vertex(in);
}

// `vs_modern` for the lamp glow pass (`renderer/lamps.rs`), which redraws every draw that may
// hold a lamp: a lamp corner as `vs_modern` places it, any other vertex outside the clip volume,
// so its triangles shade no fragment. A lamp corner's clip position is the same through
// `vs_terrain`, whose snap applies to no line corner (`terrain_plane`), so this one entry serves
// the world's base slices too.
// The glow stands `LAMP_GLOW_REACH` of the lamp's distance nearer the eye than the lamp: the
// quad faces the eye, so the ground a runway lamp sits on lies in front of its lower half, which
// a glow at the lamp's own depth would lose. Depth is `near / w` (ADR 0054), so a depth over
// `1 - LAMP_GLOW_REACH` is the depth that much nearer; `fs_modern_lamp_glow` undoes it.
@vertex
fn vs_modern_lamp(in: VertexInput) -> ModernVertexOutput {
    if (!is_lamp(in)) {
        var out: ModernVertexOutput;
        out.clip_position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    var out = modern_lamp_vertex(in);
    let c = out.clip_position;
    out.clip_position.z = min(c.z * (1.0 - LAMP_CORE_PULL) / (1.0 - LAMP_GLOW_REACH), c.w);
    return out;
}

// `vs_modern` for the outline line lists, clipped as `vs_edge` clips them.
@vertex
fn vs_modern_edge(in: VertexInput, @builtin(instance_index) instance: u32) -> ModernEdgeVertexOutput {
    return modern_edge_vertex(in, instance);
}

// `vs_modern_edge` for a decal's outline: one of a mark of ours keeps the mark's own colour.
@vertex
fn vs_modern_edge_decal(in: VertexInput, @builtin(instance_index) instance: u32) -> ModernEdgeVertexOutput {
    var out = modern_edge_vertex(in, instance);
    if (width_bits(in) != 0u && model.layer.y == 0u) {
        out.true_colour = in.true_colour;
    }
    return out;
}

// The most an instanced outline is pulled toward the eye by how squarely its face looks at the
// camera: matching `widen_line`'s bound (`1.000001`), under the modern decal triangle bias (32)
// and `PLANE_PUSH` (`1/262_144`), so a face seen squarely beats a grazing one sharing an edge
// (#3686). Zero-bias decal outlines (`edge_decal_pipeline`) are unaffected by decal triangle bias.
const EDGE_FACING_PULL: f32 = 1e-6;

// The cosine of how squarely a world prop outline's owning face looks at the eye, negative when
// it faces away. Returns 0 (never culled, no pull) for shadows, two-sided faces, zero normals
// (including pre-shaded and disc vertices via `modern_normal`), and a zero eye vector.
fn prop_outline_facing(normal: vec3<f32>, eye: vec3<f32>, flags: u32) -> f32 {
    if (model.layer.y != 0u || (flags & FLAG_TWO_SIDED) != 0u || dot(normal, normal) == 0.0) {
        return 0.0;
    }
    let len = length(eye);
    if (len == 0.0) {
        return 0.0;
    }
    return -dot(normalize(normal), eye / len);
}

// The outline segments of the instanced props' shared meshes: two vertices a segment, each a
// `SodVertex` as eleven words.
@group(3) @binding(6) var<storage, read> prop_segments: array<u32>;

const SOD_WORDS: u32 = 11u;

fn segment_vertex(at: u32) -> SharedVertexInput {
    let o = at * SOD_WORDS;
    var v: SharedVertexInput;
    v.position = vec3<f32>(bitcast<f32>(prop_segments[o]), bitcast<f32>(prop_segments[o + 1u]), bitcast<f32>(prop_segments[o + 2u]));
    v.normal = vec3<f32>(bitcast<f32>(prop_segments[o + 3u]), bitcast<f32>(prop_segments[o + 4u]), bitcast<f32>(prop_segments[o + 5u]));
    let attr = prop_segments[o + 6u];
    v.attr = vec4<u32>(attr & 255u, (attr >> 8u) & 255u, (attr >> 16u) & 255u, attr >> 24u);
    v.list_rank = prop_segments[o + 7u];
    v.floor_bias = bitcast<f32>(prop_segments[o + 8u]);
    v.true_colour = unpack4x8unorm(prop_segments[o + 9u]);
    v.smooth_normal = unpack4x8snorm(prop_segments[o + 10u]);
    return v;
}

// `end` moved fraction `t` of the way to `other`: its position and what is interpolated from
// it; the flat values stay.
fn toward(end: ModernVertexOutput, other: ModernVertexOutput, t: f32) -> ModernVertexOutput {
    var out = end;
    out.clip_position = mix(end.clip_position, other.clip_position, t);
    out.shade = mix(end.shade, other.shade, t);
    out.shade_w = mix(end.shade_w, other.shade_w, t);
    out.w = mix(end.w, other.w, t);
    out.eye_pos = mix(end.eye_pos, other.eye_pos, t);
    out.gloss = mix(end.gloss, other.gloss, t);
    return out;
}

// An instanced outline corner and whether its segment is gone before any lighting.
struct InstancedEdge {
    corner: ModernEdgeVertexOutput,
    gone: bool,
}

// A gone instanced outline segment: the flag saves a sentinel value in the vertex data.
fn gone_instanced_edge() -> InstancedEdge {
    var gone: InstancedEdge;
    gone.gone = true;
    return gone;
}

// Whether `first`'s face clearly looks away, by a margin a rounding cannot cross: a face near
// edge-on still goes to `segment_quad`'s exact test, so both sides of the boundary keep their
// picture. The sign is the same for every point on a planar face.
fn looks_away(first: VertexInput) -> bool {
    let n = modern_normal(first);
    let eye = (model.model_matrix * vec4<f32>(first.position, 1.0)).xyz;
    return prop_outline_facing(n, eye, first.attr.y) < -1e-3;
}

// Each outline segment as one quad, `edge_brush`'s footprint: `s` pixels thick across the
// segment's minor screen axis, and reaching `s / 2` pixels past each end along the major
// one. Corners 0 and 1 are the first end's, 2 and 3 the second's; both triangles start at one of
// the first end's (`Arena::new`), so the flat values are its, as a line's are.
fn instanced_edge(index: u32, copy: u32) -> InstancedEdge {
    let segment = index / 4u;
    let corner = index % 4u;
    let at_second = corner >= 2u;
    let side = select(-1.0, 1.0, (corner & 1u) != 0u);
    let p = prop_instances[copy];
    let first = placed_input(segment_vertex(segment * 2u), p);
    // A back-facing outline draws nothing, and the same first end gives the same answer at all
    // four corners: leave before reading the second end or lighting the corner.
    if (looks_away(first)) {
        return gone_instanced_edge();
    }
    let second = placed_input(segment_vertex(segment * 2u + 1u), p);
    var out = segment_quad(first, second, at_second, side, true);
    out.clip_position.z *= 1.0 - p.push;
    return InstancedEdge(out, false);
}

// The corner of the quad of the segment `first` to `second` that stands at its second end if
// `at_second`, `side` across it. `faced`, for instanced props, also reaches half the line's
// width past each end, culls a back-facing outline and pulls it toward the eye by how squarely
// its face looks at it. The ground's quads end at their segment's ends, so that short
// neighbouring segments do not cover one another (#3817).
fn segment_quad(first: VertexInput, second: VertexInput, at_second: bool, side: f32, faced: bool) -> ModernEdgeVertexOutput {
    var a = modern_vertex(first);
    var b = modern_vertex(second);
    // An end behind the eye is moved along the segment to just in front of it: offsets scaled
    // by a negative `w` would fan the quad across the page once clipped.
    let wa = a.clip_position.w;
    let wb = b.clip_position.w;
    if (wa < NEAR_W && wb >= NEAR_W) {
        a = toward(a, b, (NEAR_W - wa) / (wb - wa));
    } else if (wb < NEAR_W && wa >= NEAR_W) {
        b = toward(b, a, (NEAR_W - wb) / (wa - wb));
    }
    var in = first;
    var v = a;
    if (at_second) {
        in = second;
        v = b;
    }
    // Cull outlines of back-facing triangles by normal, including sub-pixel ones (#3686);
    // unlike FLAG_LINE in vertex_output, which tests clip-space winding and keeps thin ones whole.
    var edge_facing = 0.0;
    if (faced) {
        edge_facing = prop_outline_facing(a.normal, 0.5 * (a.eye_pos + b.eye_pos), first.attr.y);
    }
    if (edge_facing < 0.0) {
        return modern_edge_output(in, v, vec4<f32>(0.0, 0.0, 0.0, 1.0));
    }
    let ca = a.clip_position;
    let cb = b.clip_position;
    // The screen direction from the first end to the second, valid with an end behind the eye.
    let along = (cb.xy * ca.w - ca.xy * cb.w) * modern.view.zw;
    let s = max(floor(modern.view.z / raster_columns() + 0.5), 1.0);
    let shallow = abs(along.x) >= abs(along.y);
    let major = select(vec2<f32>(0.0, sign(along.y)), vec2<f32>(sign(along.x), 0.0), shallow);
    let minor = select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), shallow);
    let end = select(-1.0, 1.0, at_second);
    var offset_px = minor * (side * 0.5 * s);
    let c = v.clip_position;
    var z = c.z;
    if (faced) {
        offset_px += major * (end * 0.5 * s);
        // The depth runs on along the line past its ends, as it is linear in screen space.
        if (ca.w > 0.0 && cb.w > 0.0) {
            let span = (cb.xy / cb.w - ca.xy / ca.w) * modern.view.zw * 0.5;
            let major_px = max(abs(dot(span, major)), 1.0);
            z += end * (cb.z / cb.w - ca.z / ca.w) * (0.5 * s / major_px) * c.w;
        }
        if (c.w > 0.0 && z <= c.w) {
            z = clamp(z * (1.0 + EDGE_FACING_PULL * edge_facing), 0.0, c.w);
        }
    }
    let clip = vec4<f32>(c.xy + offset_px * 2.0 / modern.view.zw * c.w, z, c.w);
    return modern_edge_output(in, v, clip);
}

// The ground cache's vertices (`SOD_WORDS` each), their second stream (`APEX_WORDS` each) and
// its outline list, two vertex indices a segment (`ground_cache.rs`).
@group(3) @binding(7) var<storage, read> ground_vertices: array<u32>;
@group(3) @binding(8) var<storage, read> ground_apexes: array<u32>;
@group(3) @binding(9) var<storage, read> ground_outlines: array<u32>;

const APEX_WORDS: u32 = 6u;

// The `VertexInput` the ground cache holds at entry `at` of its outline list.
fn ground_end(at: u32) -> VertexInput {
    let vertex = ground_outlines[at];
    let o = vertex * SOD_WORDS;
    let q = vertex * APEX_WORDS;
    var v: VertexInput;
    v.position = vec3<f32>(bitcast<f32>(ground_vertices[o]), bitcast<f32>(ground_vertices[o + 1u]), bitcast<f32>(ground_vertices[o + 2u]));
    v.normal = vec3<f32>(bitcast<f32>(ground_vertices[o + 3u]), bitcast<f32>(ground_vertices[o + 4u]), bitcast<f32>(ground_vertices[o + 5u]));
    let attr = ground_vertices[o + 6u];
    v.attr = vec4<u32>(attr & 255u, (attr >> 8u) & 255u, (attr >> 16u) & 255u, attr >> 24u);
    v.list_rank = ground_vertices[o + 7u];
    v.floor_bias = bitcast<f32>(ground_vertices[o + 8u]);
    v.true_colour = unpack4x8unorm(ground_vertices[o + 9u]);
    v.smooth_normal = unpack4x8snorm(ground_vertices[o + 10u]);
    v.apex = vec4<f32>(bitcast<f32>(ground_apexes[q]), bitcast<f32>(ground_apexes[q + 1u]), bitcast<f32>(ground_apexes[q + 2u]), bitcast<f32>(ground_apexes[q + 3u]));
    v.prop_shape = ground_apexes[q + 4u];
    v.terrain_edge = ground_apexes[q + 5u];
    return v;
}

// A corner of a ground outline segment's quad: `instanced_edge`'s footprint without its ends.
// A slice draws from base vertex `edge_offset * 2`, so that `vertex_index / 4` counts the outline list's segments.
fn ground_edge(index: u32) -> ModernEdgeVertexOutput {
    let segment = index / 4u;
    let corner = index % 4u;
    let first = ground_end(segment * 2u);
    let second = ground_end(segment * 2u + 1u);
    return segment_quad(first, second, corner >= 2u, select(-1.0, 1.0, (corner & 1u) != 0u), false);
}

// The depth-only draw of the ground's outlines, as quads.
@vertex
fn vs_modern_ground_edge(@builtin(vertex_index) index: u32) -> ModernEdgeVertexOutput {
    return ground_edge(index);
}

// The colour draw of the ground's outlines, as quads, lit.
@vertex
fn vs_modern_ground_edge_lit(@builtin(vertex_index) index: u32) -> LitEdgeVertexOutput {
    return lit_edge(ground_edge(index));
}

// `vs_modern_edge`'s work.
fn modern_edge_vertex(in: VertexInput, instance: u32) -> ModernEdgeVertexOutput {
    let v = modern_vertex(in);
    return modern_edge_output(in, v, edge_brush(v.clip_position, instance));
}

// The outline corner of `in`, whose modern vertex is `v`, placed at `clip`.
fn modern_edge_output(in: VertexInput, v: ModernVertexOutput, clip: vec4<f32>) -> ModernEdgeVertexOutput {
    var out: ModernEdgeVertexOutput;
    out.clip_position = clip;
    out.palette_index = v.palette_index;
    out.light_level = v.light_level;
    out.layer = v.layer;
    out.shade = v.shade;
    out.shade_w = v.shade_w;
    out.w = v.w;
    out.shape = v.shape;
    out.eye_pos = v.eye_pos;
    out.normal = v.normal;
    out.disc = outline_width(in, v.disc);
    // A sized outline carries its part's long axis where a shape's Gouraud corner carries its
    // normal, which no world vertex does and only an actor's fragment reads.
    out.gloss = v.gloss;
    if (abs(out.disc.z - OUTLINE_SIZED) < 0.01 && has_axis(in)) {
        out.gloss = (model.model_matrix * vec4<f32>(in.smooth_normal.xyz, 0.0)).xyz;
    }
    out.facet = v.facet;
    // An outline keeps its palette colour: its line lights by its edge's facet, not the corners'.
    out.true_colour = vec4<f32>(0.0);
    out.smooth_normal = vec3<f32>(0.0);
    let c = out.clip_position;
    let band = EDGE_CLIP_BAND * c.w;
    out.clip_distances = viewer_edge_clip(in, array<f32, 4>(band - c.x, band + c.x, band - c.y, band + c.y));
    return out;
}

// The world's outlines in the modern look, except decals', lit at their corners (#3818): an outline is a few
// pixels of one face's colour, so `modern_colour` for each of its pixels cost much for little.
// The corners take the palette colour, the sun and fill on the edge's facet, the night light and
// the material's glow; the fragment only discards a dropped outline, fogs and finishes. Unlike
// their faces, outlines take no ripples, sun glint on water or ground pattern, no windows, sheen,
// openness, sun or cloud shadow, or light from explosions.
struct LitEdgeVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    // rgb: the lit colour; a: 1 where it gives light (`bloom_mask`).
    @location(0) colour: vec4<f32>,
    @location(1) @interpolate(perspective) eye_pos: vec3<f32>,
    @location(2) disc: vec4<f32>,
    @location(3) @interpolate(perspective) gloss: vec3<f32>,
    // The rest is what the plane target stores, as in `ModernVertexOutput`.
    @location(4) @interpolate(flat) palette_index: u32,
    @location(5) @interpolate(flat) layer: u32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) @interpolate(linear) shade: f32,
    @location(8) @interpolate(perspective) shade_w: f32,
    @location(9) @interpolate(perspective) w: f32,
    @builtin(clip_distances) clip_distances: array<f32, 4>,
};

// `LitEdgeVertexOutput` as the fragment stage takes it.
struct LitEdgeInput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) colour: vec4<f32>,
    @location(1) @interpolate(perspective) eye_pos: vec3<f32>,
    @location(2) disc: vec4<f32>,
    @location(3) @interpolate(perspective) gloss: vec3<f32>,
    @location(4) @interpolate(flat) palette_index: u32,
    @location(5) @interpolate(flat) layer: u32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) @interpolate(linear) shade: f32,
    @location(8) @interpolate(perspective) shade_w: f32,
    @location(9) @interpolate(perspective) w: f32,
};

// The outline corner `e`, lit.
fn lit_edge(e: ModernEdgeVertexOutput) -> LitEdgeVertexOutput {
    var v: ModernVertexOutput;
    v.palette_index = e.palette_index;
    v.light_level = e.light_level;
    v.shade = e.shade;
    v.shade_w = e.shade_w;
    v.w = e.w;
    let s = modern_shade(v);
    let i0 = i32(floor(s));
    var base = mix(modern_palette(i0), modern_palette(min(i0 + 1, 255)), s - floor(s));
    let n = select(e.normal, -e.normal, dot(e.normal, e.eye_pos) > 0.0);
    if (dot(n, n) > 0.0) {
        base = base * modern_light(n, true);
    }
    base = modern_night_light(base, v);
    // Water keeps its sky reflection, without the ripples: a shore outlined in the water's own
    // colour would draw a dark line along it.
    v.layer = e.layer;
    v.normal = e.normal;
    v.facet = e.facet;
    if (modern.detail.x != 0.0 && modern_sheen_kind(v) == 0.0 && e.eye_pos.y < 0.0 && is_water(v)) {
        let view = -normalize(e.eye_pos);
        let fog = select(modern_fog_amount(e.eye_pos), 0.0, model.cel_blend.z != 0u);
        base = mix(base, water_sky(vec3<f32>(0.0, 1.0, 0.0), view), water_share(view.y) * (1.0 - fog));
    }
    let glow = modern_glow(base, v);
    let night_light = modern.fill.w > 0.0 && (e.palette_index == 213u || e.palette_index == 214u);
    var out: LitEdgeVertexOutput;
    out.clip_position = e.clip_position;
    out.colour = vec4<f32>(glow.rgb, max(select(0.0, 1.0, night_light), glow.a));
    out.eye_pos = e.eye_pos;
    out.disc = e.disc;
    out.gloss = e.gloss;
    out.palette_index = e.palette_index;
    out.layer = e.layer;
    out.shape = e.shape;
    out.shade = e.shade;
    out.shade_w = e.shade_w;
    out.w = e.w;
    out.clip_distances = e.clip_distances;
    return out;
}

// `vs_modern_edge`, and the instanced props' quads, lit.
@vertex
fn vs_modern_edge_lit(in: VertexInput, @builtin(instance_index) instance: u32) -> LitEdgeVertexOutput {
    return lit_edge(modern_edge_vertex(in, instance));
}

@vertex
fn vs_modern_edge_instanced_lit(@builtin(vertex_index) index: u32, @builtin(instance_index) copy: u32) -> LitEdgeVertexOutput {
    let segment = instanced_edge(index, copy);
    if (segment.gone) {
        var gone: LitEdgeVertexOutput;
        gone.clip_position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        return gone;
    }
    return lit_edge(segment.corner);
}

fn lit_edge_colour(in: LitEdgeInput) -> vec4<f32> {
    var seen = in.colour.rgb;
    if (model.cel_blend.z == 0u) {
        seen = modern_atmosphere(seen, in.eye_pos, false);
    }
    return vec4<f32>(modern_finish(seen, in.clip_position.xy), bloom_mask(in.colour.a));
}

// An outline is no sphere or block, so only the width test discards.
@fragment
fn fs_modern_edge_lit(in: LitEdgeInput) -> @location(0) vec4<f32> {
    let colour = lit_edge_colour(in);
    if (is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return colour;
}

@fragment
fn fs_modern_edge_lit_plane(in: LitEdgeInput) -> PlaneOutput {
    var v: ModernVertexOutput;
    v.palette_index = in.palette_index;
    v.shade = in.shade;
    v.shade_w = in.shade_w;
    v.w = in.w;
    var out: PlaneOutput;
    let index = u32(floor(modern_shade(v) + 0.5));
    out.color = lit_edge_colour(in);
    out.plane = vec2<u32>((in.layer << 8u) | index, in.shape);
    if (is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return out;
}

// The fractional palette index the modern look colours a fragment by: `fragment_index`'s guarded
// read of `shade`, unrounded. A modern copy of that logic, not a refactor of it, so the parity
// entry points keep their code. A shape of ours reads it in perspective (`cel_blend.w` bit 0),
// since screen-linear shading leaves the corners' range on a face reaching behind the eye. The
// same lavapipe guard applies: where `shade` interpolates to NaN, the ratio `shade_w / w` stands
// in, then the provoking vertex's index.
fn modern_shade(in: ModernVertexOutput) -> f32 {
    var shade = in.shade;
    if ((model.cel_blend.w & 1u) != 0u) {
        shade = in.shade_w / in.w;
    }
    if (is_non_finite(shade)) {
        let screen_linear = in.shade_w / in.w;
        if (is_non_finite(screen_linear)) {
            return f32(in.palette_index);
        }
        shade = screen_linear;
    }
    return clamp(shade, 0.0, 255.0);
}

// The palette colour of index `index` at full brightness (row 31, so palette fades still apply).
fn modern_palette(index: i32) -> vec3<f32> {
    return modern_colours[index].rgb;
}

// `c` toward its grey by the film's saturation, then by `brightness`; `c` itself, to the bit,
// where neither fades.
fn film_fade(c: vec3<f32>, brightness: f32) -> vec3<f32> {
    if (brightness == 1.0 && modern.film.z == 1.0) {
        return c;
    }
    let grey = vec3<f32>(dot(c, vec3<f32>(0.375, 0.5, 0.125)));
    return mix(grey, c, modern.film.z) * brightness;
}

// `c`, a colour of the scene's own, under the film's fades, as `PLAYONE` darkens the palette's
// scene entries (`PaletteControls::film_palette`), night included.
fn film_tone(c: vec3<f32>) -> vec3<f32> {
    return film_fade(c, modern.film.x);
}

// `c`, a light's colour, under the film's fades, as `PLAYONE` darkens its night lights (entries
// 213 and 214): without the night darkening.
fn film_light(c: vec3<f32>) -> vec3<f32> {
    return film_fade(c, modern.film.y);
}

// `colour` with the share `k` of white mixed in: the emissive core of a lamp (`lamp_core`) or of a
// sprite's fire (`sprite_colour`), which lifts it past the bloom's bright pass (`post.wgsl`). The
// white fades with the film's brightness, so a black screen stays black.
fn modern_emissive(colour: vec3<f32>, k: f32) -> vec3<f32> {
    return mix(colour, vec3<f32>(modern.film.y), k);
}

// `colour` scaled to unit luminance (Rec. 601 weights): a tint that changes no brightness.
fn modern_tint(colour: vec3<f32>) -> vec3<f32> {
    return colour / max(dot(colour, vec3<f32>(0.299, 0.587, 0.114)), 1e-4);
}

// The time of day's sun colour, white for the film's own sun.
fn modern_sun_colour() -> vec3<f32> {
    return select(vec3<f32>(1.0), modern.tod[0].rgb, modern.tod[0].w != 0.0);
}

// The time of day's sky fill multiplier, white for the film's own sun.
fn modern_fill_colour() -> vec3<f32> {
    return select(vec3<f32>(1.0), modern.tod[3].rgb, modern.tod[0].w != 0.0);
}

// The sun's and the sky fill's light on a facet, kept apart: their sum, capped at 1, is what
// the facet's colour is multiplied by.
struct SunFill {
    sun: vec3<f32>,
    fill: vec3<f32>,
}

// The fill's colour on a facet `up` of the way from facing down to facing up: white leaning
// toward the horizon and zenith sky colours.
fn modern_sky_tint(up: f32) -> vec3<f32> {
    return mix(
        vec3<f32>(1.0),
        mix(modern_tint(modern_palette(FOG_INDEX)), modern_tint(modern_palette(224)), up),
        modern.fill.z,
    );
}

// Cel shading (on by default in the modern look).
fn cel() -> bool {
    return modern.vignette.w != 0.0;
}

// How far cel shading moves the lambert toward its three tones, and the share of the ground
// materials' pattern it keeps: the look is meant to be faint.
const CEL_BANDING: f32 = 0.35;
const CEL_GROUND: f32 = 0.7;

// `lambert`, leaned under cel shading toward three flat tones with a narrow soft step between them.
fn cel_lambert(lambert: f32) -> f32 {
    if (cel()) {
        let tone = 0.55 * smoothstep(0.08, 0.12, lambert) + 0.40 * smoothstep(0.66, 0.70, lambert);
        return mix(lambert, tone, CEL_BANDING);
    }
    return lambert;
}

// The light on a facet of unit normal `n`. With `modern.glow.w` set, it is measured channel by
// channel against what level ground takes, which then gets exactly `glow.w`, so slopes keep
// distinct shades and the sky's tint does not colour the ground. At 0 (dawn and dusk) it is the
// sun and fill as they stand, the fill tinted only when `tinted`.
fn modern_sun_fill(n: vec3<f32>, tinted: bool) -> SunFill {
    return modern_sun_fill_by(n, max(dot(n, modern.sun.xyz), 0.0), tinted);
}

// [`modern_sun_fill`] with the sun's lambert on the facet, `facing`, given.
fn modern_sun_fill_by(n: vec3<f32>, facing: f32, tinted: bool) -> SunFill {
    let level = modern.glow.w;
    let lambert = cel_lambert(facing);
    var up = 0.5 + 0.5 * n.y;
    if (cel()) {
        up = 0.5 * smoothstep(0.20, 0.25, up) + 0.5 * smoothstep(0.55, 0.60, up);
    }
    var sun = modern.sun.w * lambert * modern_sun_colour();
    var fill = vec3<f32>(mix(modern.fill.y, modern.fill.x, up));
    if (tinted || level != 0.0) {
        fill = fill * modern_sky_tint(up);
    }
    fill = fill * modern_fill_colour();
    if (level != 0.0) {
        let on_level = modern.sun.w * cel_lambert(max(modern.sun.y, 0.0)) * modern_sun_colour()
            + modern.fill.x * modern_sky_tint(1.0) * modern_fill_colour();
        let scale = level / on_level;
        sun = sun * scale;
        fill = fill * scale;
    }
    return SunFill(sun, fill);
}

// [`modern_light`] with the sky fill scaled for a facet that sees the share `open` of its sky
// (`modern_openness`); 1 gives `modern_light`'s value.
fn modern_light_open(n: vec3<f32>, tinted: bool, open: f32) -> vec3<f32> {
    return modern_light_by(n, max(dot(n, modern.sun.xyz), 0.0), tinted, open);
}

// [`modern_light_open`] with the sun's lambert on the facet, `facing`, given.
fn modern_light_by(n: vec3<f32>, facing: f32, tinted: bool, open: f32) -> vec3<f32> {
    let light = modern_sun_fill_by(n, facing, tinted);
    return min(light.sun + light.fill * mix(1.0 - OCCLUSION_STRENGTH, 1.0, open), vec3<f32>(1.0));
}

// [`modern_sun_fill`]'s two parts summed and capped.
fn modern_light(n: vec3<f32>, tinted: bool) -> vec3<f32> {
    let light = modern_sun_fill(n, tinted);
    return min(light.sun + light.fill, vec3<f32>(1.0));
}

// The sky or air `colour` seen along the unit `dir` under the time of day: deeper toward the
// zenith, warm near the horizon toward the sun's bearing; unchanged for the film's own sun.
fn modern_tod_sky(colour: vec3<f32>, dir: vec3<f32>) -> vec3<f32> {
    if (modern.tod[0].w == 0.0) {
        return colour;
    }
    let up = smoothstep(0.0, 0.6, dir.y);
    var c = colour * mix(mix(vec3<f32>(1.0), modern.tod[1].rgb, 0.4), modern.tod[1].rgb, up);
    let flat_dir = dir.xz / max(length(dir.xz), 1e-4);
    let sun_flat = modern.sun.xz / max(length(modern.sun.xz), 1e-4);
    let facing = 0.5 + 0.5 * dot(flat_dir, sun_flat);
    let band = 1.0 - smoothstep(-0.02, 0.45, dir.y);
    let warm = modern.tod[2].w * band * (0.2 + 0.8 * pow(facing, 4.0));
    c = mix(c, modern.tod[2].rgb * max(max(c.r, c.g), c.b) * 1.15, warm);
    return min(c, vec3<f32>(1.0));
}

// The lamps' strength under the time of day and at night: 1 for the film's own sun by day.
fn modern_lamp_boost() -> f32 {
    return max(max(modern.tod[3].w, 1.0), mix(1.0, LAMP_NIGHT_BOOST, modern.fill.w));
}

// The optional finish on a modern fragment's colour, in the target's sRGB values: `grade` then
// `vignette`, each skipped when off so that with both off the colour is untouched. The grade
// scales the colour's distance from its luma by the saturation, its distance from mid-grey by the
// contrast, then adds the warm shift (`grade.z` to red, 0.35 of it to green, minus it to blue).
// The vignette scales the colour by `1 - strength * smoothstep(r0, r1, r)`, `r` the fragment's
// distance from the view's centre over the view's half-diagonal. FXAA, when on, runs after this
// as a post pass over the finished page (`post.wgsl`).
fn modern_finish(colour: vec3<f32>, frag_xy: vec2<f32>) -> vec3<f32> {
    var rgb = colour;
    if (modern.grade.w != 0.0) {
        let luma = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        rgb = mix(vec3<f32>(luma), rgb, modern.grade.x);
        rgb = (rgb - 0.5) * modern.grade.y + 0.5;
        rgb = rgb + modern.grade.z * vec3<f32>(1.0, 0.35, -1.0);
        rgb = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    if (modern.vignette.x > 0.0 && modern.view.z > 0.0 && modern.view.w > 0.0) {
        let centre = modern.view.xy + 0.5 * modern.view.zw;
        let r = length(frag_xy - centre) / (0.5 * length(modern.view.zw));
        let edge = smoothstep(modern.vignette.y, modern.vignette.z, r);
        rgb = rgb * (1.0 - modern.vignette.x * edge);
    }
    return rgb;
}

// The optional procedural surface detail (`ModernEffects::detail`): a brightness multiplier on the lit base,
// applied before the fog mix so distance fades it. Each octave fades out where its cells are
// under about 2 px (from `fwidth` of the eye-relative position, whose derivative is the world's),
// so far ground does not shimmer. The ground is static; the ocean's ripples move with the film
// tick (`modern.detail.z`, 50 a second, [I4]), so a frame renders the same every time.

// A hash of the integer cell `c` in `0..1`.
fn detail_hash(c: vec2<i32>) -> f32 {
    var h = bitcast<u32>(c.x) * 747796405u + bitcast<u32>(c.y) * 2891336453u;
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    h = h ^ (h >> 16u);
    return f32(h) * (1.0 / 4294967295.0);
}

// Value noise at `p`, in `-1..1`: the cell corners' hashes, smoothly interpolated.
fn detail_noise(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = detail_hash(i);
    let b = detail_hash(i + vec2<i32>(1, 0));
    let c = detail_hash(i + vec2<i32>(0, 1));
    let d = detail_hash(i + vec2<i32>(1, 1));
    return 2.0 * mix(mix(a, b, u.x), mix(c, d, u.x), u.y) - 1.0;
}

// `detail_noise` at `p` (xy) with its gradient in `p` (z along x, w along y).
fn detail_noise_grad(p: vec2<f32>) -> vec3<f32> {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = detail_hash(i);
    let b = detail_hash(i + vec2<i32>(1, 0));
    let c = detail_hash(i + vec2<i32>(0, 1));
    let d = detail_hash(i + vec2<i32>(1, 1));
    let k = a - b - c + d;
    return vec3<f32>(
        2.0 * mix(mix(a, b, u.x), mix(c, d, u.x), u.y) - 1.0,
        2.0 * du.x * (b - a + k * u.y),
        2.0 * du.y * (c - a + k * u.x),
    );
}

// The ocean's ripple octaves: x: the cell in metres; y, z: the drift in metres a second along
// world x and z; w: the octave's share of the slope.
const RIPPLE_OCTAVES = array<vec4<f32>, 3>(
    vec4<f32>(11.0, 0.9, 0.35, 0.5),
    vec4<f32>(4.0, -0.3, 0.6, 0.3),
    vec4<f32>(1.5, 0.35, -0.25, 0.2),
);
// Water besides the ocean (#1760): a terrain or prop facet within `acos(WATER_LEVEL_COS)` of
// level ripples, glints and reflects the sky as the ocean does when its ground kind is water, or
// when it names none and is drawn in a water entry (`water_index`). `WATER_REFLECT` is the most of
// the sky colour the reflection mixes in, at grazing angles.
const WATER_LEVEL_COS: f32 = 0.95;
const WATER_REFLECT: f32 = 0.8;

// The game palette's deep-blue ramp, the one scene ramp below 200 that draws water; an open
// model's water snaps here too.
const WATER_RAMP_FIRST: u32 = 136u;
const WATER_RAMP_LAST: u32 = 143u;
// The first entry the open-model island's palette leaves as the game drew it.
const UNRECOLOURED_FIRST: u32 = 200u;

// Whether an unlit palette colour reads as water: blue clearly over red, and not under green.
fn water_colour(c: vec3<f32>) -> bool {
    return c.b > c.r + 0.08 && c.b >= c.g;
}

// Whether palette entry `index` draws water: the deep-blue ramp, or an entry from 200 (the
// sky-water ramp's) whose colour is in the blue family. Scene entries below 200 are judged by
// index, as the island's palette gives every grey a blue cast that `water_colour` would take for
// water (#2469), and the slate greys (144-159) draw roofs and, snapped, open-model asphalt.
fn water_index(index: u32) -> bool {
    if (index >= UNRECOLOURED_FIRST) {
        return water_colour(modern_palette(i32(index)));
    }
    return index >= WATER_RAMP_FIRST && index <= WATER_RAMP_LAST;
}

// The ripples' slope scale, rise over run per unit of the octaves' summed noise gradient.
const RIPPLE_SLOPE: f32 = 0.12;
// How much a ripple facing the eye brightens the water, per unit of slope toward it, at
// amplitude scale 1.
const RIPPLE_SHADE: f32 = 0.3;
// The glint's strength at its centre and its Blinn-Phong exponent.
const GLINT: f32 = 0.5;
const GLINT_POWER: f32 = 600.0;
// The share of the ripples' slope the glint's normal takes: calmer than the shading's, so the sun
// path breaks into fewer, steadier flecks.
const GLINT_SLOPE: f32 = 0.5;

// The ocean's surface slope (rise over run along world x and z) at world `xz`, film time `t`
// seconds, where a pixel spans `footprint` metres: each octave fades by `detail_fade`.
fn ripple_slope(xz: vec2<f32>, t: f32, footprint: f32) -> vec2<f32> {
    var slope = vec2<f32>(0.0);
    for (var k = 0; k < 3; k = k + 1) {
        let o = RIPPLE_OCTAVES[k];
        let fade = detail_fade(o.x, footprint);
        if (fade == 0.0) {
            continue;
        }
        let g = detail_noise_grad((xz - o.yz * t) / o.x);
        slope = slope + o.w * fade * g.yz;
    }
    return slope * RIPPLE_SLOPE;
}

// The direction the ocean glint reflects. `modern.detail.w` is the sine of the highest elevation
// it stands at: positive, the sun keeps its bearing and is lowered to that elevation when it stands
// higher (1 is the true sun); negative, the glint's sun stands at that elevation on the camera's
// heading, so a level view sees a streak toward the horizon whatever the real sun. A bearing of
// zero length takes +x.
fn glint_sun() -> vec3<f32> {
    var sun = modern.sun.xyz;
    var cap = modern.detail.w;
    if (cap < 0.0) {
        cap = -cap;
        let ahead = pixel_ray(vec2<f32>(0.0));
        sun = vec3<f32>(ahead.x, 1.0, ahead.z);
    }
    if (sun.y <= cap) {
        return sun;
    }
    var bearing = sun.xz;
    if (dot(bearing, bearing) < 1e-12) {
        bearing = vec2<f32>(1.0, 0.0);
    }
    let level = normalize(bearing) * sqrt(max(1.0 - cap * cap, 0.0));
    return vec3<f32>(level.x, cap, level.y);
}

// How much of a pattern of `cell` metres shows where a pixel spans `footprint` metres: none under
// 2 px per cell, all from 4.
fn detail_fade(cell: f32, footprint: f32) -> f32 {
    return smoothstep(2.0, 4.0, cell / max(footprint, 1e-4));
}

// The share of a ground material's pattern that shows at full surface detail, about a third softer
// than the brainstorm prototype's 0.5.
const GROUND_AMP: f32 = 0.33;
// A rotation for successive noise octaves, so their lattices do not line up.
const GROUND_ROT: mat2x2<f32> = mat2x2<f32>(0.8, -0.6, 0.6, 0.8);

// Value noise in -1..1 summed over `n` octaves from cells of `cell` metres at world `p`, each
// octave half the last's weight and faded by `detail_fade` at footprint `fp`.
fn ground_fbm(p: vec2<f32>, cell: f32, n: i32, fp: f32) -> f32 {
    var q = p / cell;
    var c = cell;
    var a = 0.5;
    var sum = 0.0;
    var norm = 0.0;
    for (var i = 0; i < n; i = i + 1) {
        // Finer octaves fade first; an `if` saves on lavapipe where leaving the loop did not.
        let fade = detail_fade(c, fp);
        if (fade != 0.0) {
            sum = sum + a * detail_noise(q) * fade;
        }
        norm = norm + a;
        q = GROUND_ROT * q * 2.03 + vec2<f32>(7.1, 3.3);
        c = c / 2.03;
        a = a * 0.5;
    }
    return sum / norm;
}

// `FaceMaterial::mode.z`: what a level face is drawn as; 0, by its palette colour.
const GROUND_BY_COLOUR: f32 = 0.0;
const GROUND_PLAIN: f32 = 1.0;
const GROUND_GRASS: f32 = 2.0;
const GROUND_SAND: f32 = 3.0;
const GROUND_TARMAC: f32 = 4.0;
const GROUND_WATER: f32 = 5.0;

// `detail_noise(p) * fade`, without computing the noise where `fade` is 0.
fn faded_noise(p: vec2<f32>, fade: f32) -> f32 {
    if (fade == 0.0) {
        return 0.0;
    }
    return detail_noise(p) * fade;
}

// `colour` with the surface material of level ground or a hill whose lit colour is `base`, at
// `world`, footprint `fp`, `strength` the detail scale times the fog's clear share. The family is
// `kind`'s when it names one (`GROUND_GRASS`, `GROUND_SAND`, `GROUND_TARMAC`), else it follows
// `base`: green takes hue patches, clumps and speckle (grass); warm takes warped wind ripples and
// dune shading (sand, dirt); grey takes fine aggregate and stains (tarmac, concrete, rock); blue
// takes nothing. A terrain slope adds warped strata and mottling. Patterns key on world position
// alone, so they hold still as the camera moves, and change brightness, not lighting (no relief).
fn ground_material(
    colour: vec3<f32>,
    base: vec3<f32>,
    in: ModernVertexOutput,
    world: vec3<f32>,
    fp: f32,
    strength: f32,
    kind: f32,
) -> vec3<f32> {
    let by_colour = kind == GROUND_BY_COLOUR;
    if (by_colour && base.b > base.r + 0.08 && base.b >= base.g) {
        return colour;
    }
    let xz = world.xz;
    let mx = max(base.r, max(base.g, base.b));
    let mn = min(base.r, min(base.g, base.b));
    let sat = (mx - mn) / max(mx, 1e-3);
    var green = select(0.0, 1.0, kind == GROUND_GRASS);
    var warm = select(0.0, 1.0, kind == GROUND_SAND);
    var grey = select(0.0, 1.0, kind == GROUND_TARMAC);
    if (by_colour) {
        green = smoothstep(0.03, 0.10, base.g - max(base.r, base.b));
        warm = select(0.0, 1.0, base.r >= base.g && base.g >= base.b)
            * smoothstep(0.2, 0.35, sat) * (1.0 - green);
        grey = (1.0 - smoothstep(0.08, 0.2, sat)) * (1.0 - green);
    }
    var f = in.facet;
    if (dot(f, f) == 0.0) {
        f = in.normal;
    }
    let slope = select(0.0, 1.0 - smoothstep(0.85, 0.95, abs(f.y)), dot(f, f) > 0.0);
    var k = vec3<f32>(1.0);
    if (green > 0.0) {
        let m = ground_fbm(xz, 160.0, 2, fp);
        // Yellow-green to blue-green, scaled to keep the colour's luma, so the patches shift hue
        // and only the 10% term below moves brightness.
        let tint = mix(vec3<f32>(0.90, 1.0, 1.05), vec3<f32>(1.12, 1.04, 0.78), 0.5 + 0.5 * m);
        let luma = vec3<f32>(0.299, 0.587, 0.114);
        let hue = tint * dot(base, luma) / max(dot(base * tint, luma), 1e-4);
        let clumps = ground_fbm(xz, 6.0, 2, fp);
        let fine = faded_noise(GROUND_ROT * xz / 0.7, detail_fade(0.7, fp));
        let g = hue * (1.0 + 0.10 * m) * (1.0 + 0.12 * clumps) * (1.0 + 0.08 * fine);
        k = mix(k, g, green);
    }
    if (warm > 0.0) {
        let dir = normalize(vec2<f32>(0.8, 0.6));
        let warp = 2.5 * ground_fbm(xz, 14.0, 2, fp);
        let ripple = sin((dot(xz, dir) + warp) / 1.3 * 6.2831853) * detail_fade(1.3, fp);
        let dune = ground_fbm(xz, 70.0, 2, fp);
        let speck = faded_noise(xz / 0.25, detail_fade(0.25, fp));
        let w = (1.0 + 0.05 * ripple) * (1.0 + 0.09 * dune) * (1.0 + 0.05 * speck);
        k = mix(k, vec3<f32>(w), warm);
    }
    if (grey > 0.0) {
        let speck = faded_noise(GROUND_ROT * xz / 0.3, detail_fade(0.3, fp));
        let stain = ground_fbm(xz, 18.0, 3, fp);
        k = mix(k, vec3<f32>((1.0 + 0.06 * speck) * (1.0 + 0.07 * stain)), grey);
    }
    if (slope > 0.0 && in.layer == LAYER_TERRAIN) {
        let warp = 1.5 * ground_fbm(xz, 60.0, 2, fp);
        let strata = faded_noise(vec2<f32>(world.y / 7.0 + warp, 0.37), detail_fade(7.0, fp));
        let mottle = ground_fbm(xz + world.y, 25.0, 3, fp);
        let rock = (1.0 + 0.06 * strata) * (1.0 + 0.08 * mottle);
        k = k * mix(vec3<f32>(1.0), vec3<f32>(rock), slope);
    }
    return colour * mix(vec3<f32>(1.0), k, strength * GROUND_AMP * mix(1.0, CEL_GROUND, modern.vignette.w));
}

// Whether the face of the fragment or corner `in` is water: the ocean, or a level terrain or
// prop facet of water.
fn is_water(in: ModernVertexOutput) -> bool {
    if (dot(in.normal, in.normal) == 0.0 || lit_line(in)) {
        return false;
    }
    let kind = ground_kind(in);
    return in.layer == LAYER_OCEAN
        || ((in.layer == LAYER_TERRAIN || in.layer == LAYER_PROP) && abs(in.normal.y) > WATER_LEVEL_COS
            && (kind == GROUND_WATER || (kind == GROUND_BY_COLOUR && water_index(in.palette_index))));
}

// The sky water of unit normal `n` mirrors toward the unit `v` to the eye; a reflection below
// the horizon is lifted just above it.
fn water_sky(n: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    let r = reflect(-v, n);
    return modern_sky_ray(normalize(vec3<f32>(r.x, max(r.y, 0.02), r.z)));
}

// The share of that sky water shows at the cosine `facing` between its normal and the eye
// (Schlick's Fresnel), so it lightens toward the horizon.
fn water_share(facing: f32) -> f32 {
    let fresnel = 0.02 + 0.98 * pow(1.0 - max(facing, 0.0), 5.0);
    return min(fresnel, 1.0) * WATER_REFLECT;
}

// `base` with the surface detail of the fragment whose pixel shows the eye-relative point
// `surface`, `fw` that point's change over a pixel, `clear` the share of the colour the fog leaves
// (one minus its mix, so fogged ground stays clean). `modern.detail.y` scales the amplitude; only
// level ground and hills take a material, by colour family or the face's ground kind
// (`ground_material`, `ground_kind`). The ocean (seen from
// above) takes moving ripples, which shade it by their slope toward the eye, and the sun's glint
// off them (`glint_sun`), Blinn-Phong on a calmer rippled normal (`GLINT_SLOPE`) mixed toward the sun colour; the glint
// fades only by the fog mix the caller applies after. Level water facets, of ground kind water or
// by colour in the water ramp (`water_index`), take the same, and all water mixes toward the
// reflected sky by Fresnel (`WATER_REFLECT`). A plain face takes neither.
fn modern_detail(
    base: vec3<f32>,
    in: ModernVertexOutput,
    surface: vec3<f32>,
    fw: vec3<f32>,
    clear: f32,
) -> vec3<f32> {
    let world = surface + modern.eye.xyz;
    let scale = modern.detail.y;
    let has_normal = dot(in.normal, in.normal) > 0.0;
    let flat_ground = in.layer == 2u
        || (in.layer == 3u && has_normal && abs(in.normal.y) > 0.95 && !lit_line(in));
    let ground_fp = max(fw.x, fw.z);
    var colour = base;
    // A face with a sheen reflects the sky itself (`modern_sheen`).
    if (modern_sheen_kind(in) != 0.0) {
        return base;
    }
    let kind = ground_kind(in);
    let water = is_water(in);
    let lake = water && in.layer != LAYER_OCEAN;
    if (water && surface.y < 0.0) {
        let slope = ripple_slope(world.xz, modern.detail.z / 50.0, ground_fp);
        let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
        let v = -normalize(surface);
        let toward_eye = normalize(v.xz + vec2<f32>(1e-6, 0.0));
        colour = colour * (1.0 + RIPPLE_SHADE * scale * clear * dot(slope, -toward_eye));
        let sun = glint_sun();
        if (sun.y > 0.0) {
            let h = normalize(sun + v);
            let ng = normalize(vec3<f32>(-slope.x * GLINT_SLOPE, 1.0, -slope.y * GLINT_SLOPE));
            let glint = GLINT * pow(max(dot(ng, h), 0.0), GLINT_POWER);
            colour = mix(colour, modern_palette(i32(SUN_INDEX)), clamp(glint, 0.0, 1.0));
        }
        // Lighten toward the sky along the rippled reflection.
        colour = mix(colour, water_sky(n, v), water_share(dot(n, v)) * clear);
    }
    // A face marked water that is not level or not below the eye takes no pattern either.
    if (flat_ground && !lake && in.layer != LAYER_OCEAN && kind != GROUND_PLAIN
        && kind != GROUND_WATER) {
        colour = ground_material(colour, base, in, world, ground_fp, clear * scale, kind);
    }
    return colour;
}

// The windows surface detail draws on a face whose material asks for them ([#2857]): an upright
// facet of a scenery prop, within about 6 degrees of vertical. A grid ([#1763]) puts panes on
// world-space cells `WINDOW_COLUMN` wide and `WINDOW_FLOOR` tall, from one floor above world
// height `WINDOW_BASE` (walls do not know their base, so the ground floor is measured from
// there); a pane (`WindowMode::Glass`) is all glass at any height. Glass is dark, mixed with the
// sky reflected about the wall and varied per cell. Where a cell spans under about 12 pixels it
// fades toward its mean colour, gone by about 3, so far walls do not shimmer. The windows are
// static, so a tick renders the same every time ([I4]).
const WINDOW_COLUMN: f32 = 3.2;
const WINDOW_FLOOR: f32 = 3.6;
const WINDOW_BASE: f32 = 1.0;
const WINDOW_VERTICAL: f32 = 0.1;
// `FaceMaterial::mode.y`; 0 is no windows.
const WINDOW_GRID: f32 = 1.0;
const WINDOW_PANE: f32 = 2.0;
const WINDOW_GLASS: vec3<f32> = vec3<f32>(0.10, 0.13, 0.17);
// A lit pane's warm colour (`ModernUniform::tod`), before its emissive share.
const WINDOW_LIT: vec3<f32> = vec3<f32>(1.0, 0.72, 0.38);

// What the face of the fragment `in` is drawn as when level: its material's `GROUND_*`.
fn ground_kind(in: ModernVertexOutput) -> f32 {
    return face_materials[in.light_level >> MATERIAL_SHIFT].mode.z;
}

// The windows the fragment `in` takes: its material's, on an upright prop face.
fn window_mode(in: ModernVertexOutput) -> f32 {
    if (in.layer != LAYER_PROP || dot(in.normal, in.normal) == 0.0 || lit_line(in)
        || abs(in.normal.y) > WINDOW_VERTICAL) {
        return 0.0;
    }
    return face_materials[in.light_level >> MATERIAL_SHIFT].mode.y;
}

// `colour` with the windows of the fragment `in` showing the eye-relative point `surface`, `fw`
// that point's change over a pixel and `clear` the share of the colour the fog leaves.
fn modern_windows(
    colour: vec3<f32>,
    in: ModernVertexOutput,
    surface: vec3<f32>,
    fw: vec3<f32>,
    clear: f32,
) -> vec4<f32> {
    let mode = window_mode(in);
    if (mode == 0.0) {
        return vec4<f32>(colour, 0.0);
    }
    let world = surface + modern.eye.xyz;
    let along = normalize(vec2<f32>(-in.normal.z, in.normal.x));
    let uv = vec2<f32>(dot(world.xz, along) / WINDOW_COLUMN, (world.y - WINDOW_BASE) / WINDOW_FLOOR);
    if (mode == WINDOW_GRID && uv.y < 1.0) {
        return vec4<f32>(colour, 0.0);
    }
    let cell = vec2<i32>(floor(uv));
    let f = fract(uv);
    let fpx = max(length(fw), 1e-4) / WINDOW_COLUMN;
    let aa = max(fpx * 1.5, 0.02);
    let wx = smoothstep(0.18 - aa, 0.18 + aa, f.x) * (1.0 - smoothstep(0.82 - aa, 0.82 + aa, f.x));
    let wy = smoothstep(0.25 - aa, 0.25 + aa, f.y) * (1.0 - smoothstep(0.80 - aa, 0.80 + aa, f.y));
    let r = reflect(normalize(surface), in.normal);
    let sky = modern_sky_ray(normalize(vec3<f32>(r.x, abs(r.y) * 0.6 + 0.05, r.z)));
    let far = smoothstep(0.08, 0.3, fpx);
    let h = mix(detail_hash(cell), 0.5, far);
    let glass = mix(film_tone(WINDOW_GLASS), sky * 0.85, 0.45 + 0.3 * h);
    // A grid's panes cover 0.64 of a cell across and 0.55 up; a pane is all glass.
    var mask = 1.0;
    if (mode == WINDOW_GRID) {
        mask = mix(wx * wy, 0.64 * 0.55, far);
    }
    // Lit panes at dusk and at night: a share of the cells, hashed, glow warm past bloom's pass,
    // the fog dimming them half as much as unlit glass.
    if (modern.tod[1].w > 0.0) {
        let on = select(0.0, 1.0, detail_hash(cell + vec2<i32>(7919, 104729)) < modern.tod[1].w);
        let lit = mix(on, modern.tod[1].w, far);
        let lit_glass = mix(glass, modern_emissive(film_light(WINDOW_LIT), 0.25), lit);
        return vec4<f32>(mix(colour, lit_glass, mask * mix(clear, 1.0, 0.5)), select(0.0, 1.0, lit * mask > 0.0));
    }
    return vec4<f32>(mix(colour, glass, mask * clear), 0.0);
}

// The eye-relative point the fragment's pixel centre sees on the facet's plane. Where vertices
// are snapped to Mode 13h pixels (`playone_vertex`) but the `eye_pos` they carry is exact, the
// interpolated `eye_pos` lies in the facet's plane but off the point the pixel shows, by a
// distance that grows with the facet's size and changes as the camera moves: a pattern keyed on
// it swims. The viewer looks draw unsnapped (`unsnapped`), where the two agree up to the
// rasteriser's rounding; re-intersecting costs little and holds either way. A facet with no
// normal, or a view rectangle not yet written, keeps the interpolated `eye_pos`. The fog reads it
// too.
fn modern_surface_point(in: ModernVertexOutput) -> vec3<f32> {
    if (dot(in.normal, in.normal) == 0.0 || modern.view.z <= 0.0 || modern.view.w <= 0.0) {
        return in.eye_pos;
    }
    let ndc = vec2<f32>(
        2.0 * (in.clip_position.x - modern.view.x) / modern.view.z - 1.0,
        1.0 - 2.0 * (in.clip_position.y - modern.view.y) / modern.view.w,
    );
    let ray = pixel_ray(ndc);
    let along = dot(in.normal, ray);
    if (abs(along) < 1e-6) {
        return in.eye_pos;
    }
    let t = dot(in.normal, in.eye_pos) / along;
    if (!(t > 0.0)) {
        return in.eye_pos;
    }
    return ray * t;
}

// The eye height above y = 0 up to which fog and haze are measured in true metres, and past
// which their distances grow with it, so a view from high up still shows the ground.
const FOG_EYE_HEIGHT: f32 = 2000.0;
// Where the fog must be complete for a high eye, short of `WORLD_EXTENT`, the ocean quad's
// half-width about the world's origin (stunt-core `world/mesh.rs`).
const FOG_END_MAX: f32 = 30000.0;
const OCEAN_HALF_WIDTH: f32 = 32000.0;

// How many times farther an eye at `modern.eye.y` sees through the air than one near the ground.
fn modern_fog_stretch() -> f32 {
    return max(modern.eye.y / FOG_EYE_HEIGHT, 1.0);
}

// How much of the horizon sky the fog mixes into a fragment whose pixel shows the eye-relative
// point `surface`: none before the fog's start, all past its end, and none at all when the
// atmosphere is off (`modern.fog.z`). Start and end are `modern.fog.xy` metres for a low eye and
// grow with its height; the end stays short of the ocean's edge, though never below `fog.y`.
fn modern_fog_amount(surface: vec3<f32>) -> f32 {
    if (modern.fog.z != 0.0) {
        return 0.0;
    }
    let edge = OCEAN_HALF_WIDTH - max(abs(modern.eye.x), abs(modern.eye.z));
    let end = min(modern.fog.y * modern_fog_stretch(), max(modern.fog.y, min(FOG_END_MAX, edge)));
    let start = end * modern.fog.x / modern.fog.y;
    return clamp((length(surface) - start) / (end - start), 0.0, 1.0);
}

// Aerial haze (#1759): peak, onset and scale in metres, and the height over which it thins.
const HAZE_MAX: f32 = 0.4;
const HAZE_START: f32 = 300.0;
const HAZE_SCALE: f32 = 2500.0;
const HAZE_THIN_HEIGHT: f32 = 1200.0;

// How much of its own colour the sea keeps past the fog's end, the rest being the fog's.
const FAR_SEA_KEEP: f32 = 0.75;
const OCEAN_INDEX: i32 = 208;

// The far sea's colour seen along the unit `dir`: the ocean's paint under level light, part of the
// way to the horizon's. The fog takes the ocean to it (`modern_atmosphere`) and the sky paints it
// below the horizon where the ocean mesh has ended (`modern_sky`), so the two meet with no edge where the mesh
// reaches full fog.
fn modern_far_sea(dir: vec3<f32>) -> vec3<f32> {
    let fog = modern_tod_sky(modern_palette(FOG_INDEX), dir);
    let sea = modern_palette(OCEAN_INDEX) * modern_light(vec3<f32>(0.0, 1.0, 0.0), true);
    return mix(fog, sea, FAR_SEA_KEEP);
}

// `colour` at the eye-relative point `surface` after the air: a blue-grey haze (warmer toward
// the sun, thinner with height above y = 0) that grows with distance, then the fog, which still
// takes everything to `FOG_INDEX` at its end (`modern_fog_amount`), so fogged land meets the sky with no seam;
// a fragment of the ocean (`sea`) goes to `modern_far_sea` instead. Off (`modern.fog.z`), the
// colour is left as it is.
fn modern_atmosphere(colour: vec3<f32>, surface: vec3<f32>, sea: bool) -> vec3<f32> {
    if (modern.fog.z != 0.0) {
        return colour;
    }
    let amount = modern_fog_amount(surface);
    let d = length(surface);
    let thin = exp(-max(surface.y + modern.eye.y, 0.0) / HAZE_THIN_HEIGHT);
    let h = HAZE_MAX * (1.0 - exp(-max(d / modern_fog_stretch() - HAZE_START, 0.0) / HAZE_SCALE)) * mix(0.6, 1.0, thin);
    let dir = surface / max(d, 1e-3);
    let fog = modern_tod_sky(modern_palette(FOG_INDEX), dir);
    let blue = modern_tod_sky(mix(modern_palette(FOG_INDEX), modern_palette(228), 0.5), dir);
    let toward_sun = pow(max(dot(dir, modern.sun.xyz), 0.0), 4.0);
    let haze = mix(blue, modern_tod_sky(modern_palette(i32(SUN_INDEX)), dir), 0.3 * toward_sun);
    let end = select(fog, modern_far_sea(dir), sea);
    return mix(mix(colour, haze, h * (1.0 - amount)), end, amount);
}

// Where a modern fragment of an OP_SPHERE (`disc.z` above -0.5, `VertexOutput::disc`) lies in
// the round disc the modern look draws for it: its offset from the disc's centre over the disc's
// radius, so beyond a length of 1 it lies outside. The disc is centred on the parity disc's box
// (`0xCF39`'s rows `-r` to `r - 1` about the top edge of its centre pixel, its spans about that
// pixel's middle), at the radius unfloored (`disc.w`, up to a pixel past the box), so a crown grows smoothly as it nears, not a Mode 13h pixel
// at a time. At a radius of 0, where the parity look plots the centre pixel, it is that pixel's
// inscribed disc. In the viewer looks the box stands about the true projected centre
// (`sphere_corner`, `unsnapped`), so the disc, and at a radius of 0 a disc a pixel across, is
// centred on it.
fn modern_disc(disc: vec4<f32>) -> vec2<f32> {
    let dot_only = disc.z < 0.5;
    let centre = select(vec2<f32>(0.5, 0.0), vec2<f32>(0.5), dot_only && !unsnapped());
    let radius = select(abs(disc.w), 0.5, dot_only);
    return (disc.xy - centre) / radius;
}

// The modern look's OP_BLOCKs (#1700), which the parity looks draw as `0xA405`'s square of
// half-side `h` (`outside_sphere`), mostly distant stand-ins for a town's masses. A block whose
// colour is vivid (at full brightness, its brightest channel at least `BLOCK_LAMP_VALUE` and its
// HSV saturation at least `BLOCK_LAMP_SATURATION`: the palette's pure hues, not its greys or sky
// blues) and neither pre-shaded nor a shadow is a lamp: a round blob of radius `h + 1` Mode 13h
// pixels whose centre takes white as an OP_DOT lamp's does (`LAMP_CORE`, no flicker), so the bloom
// takes a bright one's core. Any other block is a mass: the square with corners rounded to half
// its half-side (half a pixel at least), its outer `BLOCK_RIM_WIDTH` Mode 13h pixels mixed up to
// `BLOCK_RIM_FOG` toward the horizon's colour, so it softens into the haze; most blocks are a few
// pixels across, so a wider or stronger rim reads as a pale frame.
const BLOCK_LAMP_VALUE: f32 = 0.9;
const BLOCK_LAMP_SATURATION: f32 = 0.85;
const BLOCK_RIM_FOG: f32 = 0.3;
const BLOCK_RIM_WIDTH: f32 = 0.5;

// Whether `disc` is an OP_BLOCK fragment's (`sphere_corner`). A non-finite one is not
// (`is_lamp_disc`).
fn is_block_disc(disc: vec4<f32>) -> bool {
    let finite = !is_non_finite(disc.x) && !is_non_finite(disc.y) && !is_non_finite(disc.w);
    return finite && disc.z < -1.5;
}

// A block fragment's offset in Mode 13h pixels from the middle of the square's centre pixel.
fn block_offset(disc: vec4<f32>) -> vec2<f32> {
    return disc.xy - vec2<f32>(0.5);
}

// A block's half-side `h` in Mode 13h pixels.
fn block_half(disc: vec4<f32>) -> f32 {
    return round(-disc.z - 2.0);
}

// Whether the block fragment `disc`, of flat palette index `index`, belongs to a lamp block.
fn modern_block_is_lamp(disc: vec4<f32>, index: u32) -> bool {
    let colour = modern_palette(i32(index));
    let value = max(colour.r, max(colour.g, colour.b));
    let low = min(colour.r, min(colour.g, colour.b));
    return disc.w < 0.5 && value >= BLOCK_LAMP_VALUE
        && value - low >= BLOCK_LAMP_SATURATION * value;
}

// The share of white a lamp block's fragment mixes in: `LAMP_CORE` at the centre, falling as one
// less the squared offset over the radius to none at the rim; zero off a lamp block.
fn block_lamp_core(disc: vec4<f32>, index: u32) -> f32 {
    if (!is_block_disc(disc) || !modern_block_is_lamp(disc, index)) {
        return 0.0;
    }
    let p = block_offset(disc) / (block_half(disc) + 1.0);
    return LAMP_CORE * max(1.0 - dot(p, p), 0.0);
}

// A mass block fragment's signed distance in Mode 13h pixels from the edge of its rounded
// square, negative inside.
fn block_mass_edge(disc: vec4<f32>) -> f32 {
    let h = block_half(disc);
    let corner = max(0.5 * h, 0.5);
    let q = abs(block_offset(disc)) - vec2<f32>(h + 0.5 - corner);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - corner;
}

// The share of the horizon's colour a mass block's fragment mixes in at its rim: `BLOCK_RIM_FOG`
// at the edge, falling to none `BLOCK_RIM_WIDTH` Mode 13h pixels in; zero off a mass block.
fn block_rim_fog(disc: vec4<f32>, index: u32) -> f32 {
    if (!is_block_disc(disc) || modern_block_is_lamp(disc, index)) {
        return 0.0;
    }
    return BLOCK_RIM_FOG * clamp(1.0 + block_mass_edge(disc) / BLOCK_RIM_WIDTH, 0.0, 1.0);
}

// `outside_sphere` for the modern look, for a fragment of `disc` and flat palette index `index`:
// an OP_SPHERE's round disc (`modern_disc`) in place of `0xCF39`'s pixels; an OP_BLOCK's lamp
// blob or rounded square in place of `0xA405`'s; an OP_DOT lamp's core, the inner
// `LAMP_CORE_RADIUS` of its round disc (`lamp_disc`) and always the page pixel its centre lies in,
// whose glow `fs_modern_lamp_glow` draws. Takes derivatives: call it before any branch or discard.
fn modern_outside_sphere(disc: vec4<f32>, index: u32) -> bool {
    // A lamp's quad faces the eye, so `disc.xy` runs one radius per `1 / step` pixels.
    // A hair over half a pixel, so a centre on a pixel boundary cannot miss both.
    let step = vec2<f32>(abs(dpdx(disc.x)), abs(dpdy(disc.y)));
    if (is_lamp_disc(disc)) {
        return dot(disc.xy, disc.xy) > LAMP_CORE_RADIUS * LAMP_CORE_RADIUS
            && any(abs(disc.xy) > 0.501 * step);
    }
    if (disc.z > -0.5) {
        let d = modern_disc(disc);
        return dot(d, d) > 1.0;
    }
    if (is_block_disc(disc)) {
        if (modern_block_is_lamp(disc, index)) {
            let p = block_offset(disc);
            let radius = block_half(disc) + 1.0;
            return dot(p, p) > radius * radius;
        }
        return block_mass_edge(disc) > 0.0;
    }
    return outside_sphere(disc);
}

// Whether a modern fragment whose `disc` varying is `disc` lies on a lit OP_SPHERE's disc: a
// sphere's (`disc.z` above -0.5) whose radius (`disc.w`) is positive (`sphere_corner`).
fn lit_sphere(disc: vec4<f32>) -> bool {
    return disc.z > -0.5 && disc.w > 0.0;
}

// How much darker a lit OP_SPHERE's disc grows toward its limb in the modern look: a fragment
// whose normal makes `nz` with the view keeps `mix(1, 1 - SPHERE_RIM, (1 - nz)^SPHERE_RIM_POWER)`
// of its light after the sun and fill and before any cast shadow, so a crown reads as round on
// its sunlit side too.
const SPHERE_RIM: f32 = 0.25;
const SPHERE_RIM_POWER: f32 = 2.0;

// The share of its light a lit OP_SPHERE's fragment keeps at its offset `d` from the disc's
// centre over its radius (`modern_disc`): 1 at the centre, `1 - SPHERE_RIM` at the limb.
fn sphere_rim(d: vec2<f32>) -> f32 {
    let nz = sqrt(max(1.0 - dot(d, d), 0.0));
    return mix(1.0, 1.0 - SPHERE_RIM, pow(1.0 - nz, SPHERE_RIM_POWER));
}

// The eye-relative point a lit OP_SPHERE's fragment shows on the sphere, its unit normal `n`
// (`modern_light_normal`): the centre (`eye_pos`) moved `n` times the radius in metres, the disc's
// radius in pixels unfloored (`disc.w`) times the centre's clip `w` over the focal length in
// pixels, inverting `sphere_corner`'s `focal · R / w`.
fn sphere_surface_point(in: ModernVertexOutput, n: vec3<f32>) -> vec3<f32> {
    let centre = camera.rotation_proj * vec4<f32>(in.eye_pos, 1.0);
    let row_x = vec3<f32>(camera.rotation_proj[0][0], camera.rotation_proj[1][0], camera.rotation_proj[2][0]);
    let focal = length(row_x) * 0.5 / camera.line_half_ndc.x;
    return in.eye_pos + n * (in.disc.w * centre.w / focal);
}

// The modern look's OP_PERFDISK discs (#1701), which the other looks fill flat. A disc's corner
// carries in `disc` its eye-relative offset from the disc's centre over the radius, `xy` as they
// are and `z` as `w = -(3 + z)`, with `z` `NO_SPHERE` (`modern_perfdisk_disc`); the fragment
// finds its own offset `rel` from those, `length(rel)` its distance from the centre in radii.
// The disc's plane is the facet the fragment's position runs along (`dpdx`, `dpdy`).
// A plain disc, at least `DISC_PLAIN_RADIUS` metres in radius (LOCATION's ground circle, a
// cloud's puffs), or on scenery, within `DISC_GROUND_DEGREES` of level and at least
// `DISC_GROUND_RADIUS` metres, is lit as a flat facet: sun, fill, a cast sun shadow and fog, and no
// glint, even in the sky-water family (a UFO's belly drawn as scenery would be one). Any
// other is an actor's, such as a wheel's tyre and hub (or a UFO's 3 m belly drawn as an actor): lit
// the same, but its normal tilts outward by up to `DISC_RIM_TILT` over its outer
// `DISC_RIM_BAND` of radius (wider where that is under a pixel and a half), which darkens to
// `DISC_RIM_DARK` there, so it reads as rounded; FXAA smooths the edge itself. It also takes a
// Blinn-Phong sun highlight: weak and broad on a dark disc (luma under `DISC_RUBBER_LUMA`, a
// tyre), stronger and tighter on any other (a hub).
const DISC_GROUND_DEGREES: f32 = 15.0;
const DISC_GROUND_RADIUS: f32 = 2.5;
const DISC_PLAIN_RADIUS: f32 = 8.0;
const DISC_RIM_BAND: f32 = 0.12;
const DISC_RIM_TILT: f32 = 0.6;
const DISC_RIM_DARK: f32 = 0.7;
const DISC_RUBBER_LUMA: f32 = 0.2;
const DISC_RUBBER_SHINE: f32 = 0.08;
const DISC_RUBBER_POWER: f32 = 8.0;
const DISC_HUB_SHINE: f32 = 0.25;
const DISC_HUB_POWER: f32 = 32.0;

// `disc`, `vertex_output`'s varying, as the modern look carries it: an OP_PERFDISK corner's
// offset from its disc's centre (above), outside a shadow; `disc` itself in the other looks, for
// a pre-shaded disc (a `SHADE*` colour, already lit, keeps its flat colour) and for any other
// vertex.
fn modern_perfdisk_disc(in: VertexInput, disc: vec4<f32>) -> vec4<f32> {
    if (modern.raster.z == 0.0 || model.layer.y != 0u || !is_perfdisk(in.attr.y)
        || (in.attr.y & FLAG_PRESHADED) != 0u) {
        return disc;
    }
    // A corner's `normal` is its vector to the centre (tessellate.rs).
    let to_centre = (model.model_matrix * vec4<f32>(in.normal, 0.0)).xyz;
    let radius = length(to_centre);
    if (radius == 0.0) {
        return disc;
    }
    let rel = -to_centre / radius;
    return vec4<f32>(rel.x, rel.y, NO_SPHERE, -(3.0 + rel.z));
}

// Whether `disc` is a modern OP_PERFDISK fragment's (`modern_perfdisk_disc`). A non-finite one
// is not (`is_lamp_disc`).
fn is_perfdisk_disc(disc: vec4<f32>) -> bool {
    let finite = !is_non_finite(disc.x) && !is_non_finite(disc.y) && !is_non_finite(disc.w);
    return finite && disc.z > -1.5 && disc.z < -0.9 && disc.w < -1.5;
}

// A modern OP_PERFDISK fragment's offset from its disc's centre over the radius.
fn perfdisk_rel(disc: vec4<f32>) -> vec3<f32> {
    return vec3<f32>(disc.x, disc.y, -disc.w - 3.0);
}

// How a modern OP_PERFDISK fragment is lit: `normal` its light normal, eye-relative and turned
// toward the eye, `rim` its share of the rim band's tilt and darkening (0 for a plain disc),
// `shine` and `power` its highlight's (0 strength for a plain disc).
struct PerfdiskLight {
    normal: vec3<f32>,
    rim: f32,
    shine: f32,
    power: f32,
};

// The light of a modern OP_PERFDISK fragment at eye-relative `eye_pos` and disc offset `rel`,
// given the screen derivatives of both and `fwidth(length(rel))`, in palette colour `colour`, on
// an actor when `actor`; a zero `normal` where the derivatives give no plane.
fn modern_perfdisk_light(
    actor: bool,
    eye_pos: vec3<f32>,
    rel: vec3<f32>,
    pos_dx: vec3<f32>,
    pos_dy: vec3<f32>,
    rel_dx: vec3<f32>,
    rel_dy: vec3<f32>,
    d_width: f32,
    colour: vec3<f32>,
) -> PerfdiskLight {
    var out = PerfdiskLight(vec3<f32>(0.0), 0.0, 0.0, 1.0);
    let c = cross(pos_dx, pos_dy);
    let rel_step = max(length(rel_dx), length(rel_dy));
    if (dot(c, c) == 0.0 || rel_step == 0.0 || is_non_finite(c.x + c.y + c.z)) {
        return out;
    }
    var n = normalize(c);
    if (dot(n, eye_pos) > 0.0) {
        n = -n;
    }
    let radius = max(length(pos_dx), length(pos_dy)) / rel_step;
    let level = abs(n.y) >= cos(radians(DISC_GROUND_DEGREES));
    if (radius >= DISC_PLAIN_RADIUS || (level && !actor && radius >= DISC_GROUND_RADIUS)) {
        out.normal = n;
        return out;
    }
    let d = length(rel);
    let band = max(DISC_RIM_BAND, 1.5 * d_width);
    out.rim = smoothstep(1.0 - band, 1.0, d);
    if (d > 0.0) {
        n = normalize(n + DISC_RIM_TILT * out.rim * rel / d);
    }
    out.normal = n;
    let rubber = dot(colour, vec3<f32>(0.299, 0.587, 0.114)) < DISC_RUBBER_LUMA;
    out.shine = select(DISC_HUB_SHINE, DISC_RUBBER_SHINE, rubber);
    out.power = select(DISC_HUB_POWER, DISC_RUBBER_POWER, rubber);
    return out;
}

// The eye-relative unit normal a modern fragment is lit by, zero where it takes no light. On a lit
// OP_SPHERE's disc (`disc.w` positive) it is the sphere's at the point the fragment shows, the
// sphere seen along the view axis: the disc offset (`modern_disc`) along the camera's right and up
// axes, and the rest toward the eye. Any other fragment takes its facet's normal (`modern_normal`)
// turned toward the eye, so either winding is lit on the side it shows.
fn modern_light_normal(in: ModernVertexOutput) -> vec3<f32> {
    var toward_eye: vec3<f32>;
    if (lit_sphere(in.disc)) {
        let right = normalize(vec3<f32>(camera.rotation_proj[0][0], camera.rotation_proj[1][0], camera.rotation_proj[2][0]));
        let up = normalize(vec3<f32>(camera.rotation_proj[0][1], camera.rotation_proj[1][1], camera.rotation_proj[2][1]));
        let d = modern_disc(in.disc);
        toward_eye = cross(right, up);
        if (dot(toward_eye, in.eye_pos) > 0.0) {
            toward_eye = -toward_eye;
        }
        // The disc's `y` runs down the screen.
        let n = d.x * right - d.y * up + sqrt(max(1.0 - dot(d, d), 0.0)) * toward_eye;
        return normalize(n);
    }
    var n = in.normal;
    if (dot(n, n) > 0.0 && dot(in.smooth_normal, in.smooth_normal) > 1e-6) {
        // An open model's corner normals, interpolated, lit on the facet's side.
        let corner = normalize(in.smooth_normal);
        n = select(-corner, corner, dot(corner, n) >= 0.0);
    }
    if (dot(n, in.eye_pos) > 0.0) {
        n = -n;
    }
    return n;
}

// The night lights (#2484): `PLAYONE` switches palette entries 213 and 214 from dim greys to these
// colours, 6-bit DAC values over 63, at night (research/playone-exe/palette-fade.md § 3.1); the
// modern look fades a face painted in either toward its colour, with this share of white so it
// passes bloom's bright pass, by `modern.fill.w`; the light takes the film's fades (`film_light`).
// An open model's own colour takes none.
const NIGHT_LIGHT_AMBER: vec3<f32> = vec3<f32>(63.0, 46.0, 0.0) / 63.0;
const NIGHT_LIGHT_WHITE: vec3<f32> = vec3<f32>(56.0, 55.0, 55.0) / 63.0;
const NIGHT_LIGHT_EMISSIVE: f32 = 0.25;

// `colour` with the fragment `in`'s night light, where its face is painted in entry 213 or 214.
fn modern_night_light(colour: vec3<f32>, in: ModernVertexOutput) -> vec3<f32> {
    let k = modern.fill.w;
    let index = in.palette_index;
    if (k <= 0.0 || in.true_colour.a > 0.5 || (index != 213u && index != 214u)) {
        return colour;
    }
    let light = select(NIGHT_LIGHT_WHITE, NIGHT_LIGHT_AMBER, index == 213u);
    return mix(colour, modern_emissive(film_light(light), NIGHT_LIGHT_EMISSIVE), k);
}

// `c`, sRGB, as linear light.
fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

// `c`, linear light in `0..1`, as sRGB.
fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3<f32>(0.0031308));
}

// `colour` with the light of the fragment `in`'s own material (#2500), added as linear light and
// capped at white: all of it for one that always glows, else the frame's night share
// (`modern.fill.w`), under the film's saturation and brightness. With none to add the colour is returned as it came.
// Alpha is 1 where there is light to add, a face already at white included, else 0.
fn modern_glow(colour: vec3<f32>, in: ModernVertexOutput) -> vec4<f32> {
    let slot = in.light_level >> MATERIAL_SHIFT;
    if (slot == 0u) {
        return vec4<f32>(colour, 0.0);
    }
    let material = face_materials[slot];
    let light = film_fade(material.light.rgb, modern.film.w) * max(modern.fill.w, material.mode.x);
    if (all(light <= vec3<f32>(0.0))) {
        return vec4<f32>(colour, 0.0);
    }
    return vec4<f32>(linear_to_srgb(min(srgb_to_linear(colour) + light, vec3<f32>(1.0))), 1.0);
}

// The highlight on an actor's Gouraud polygon (#1476): Blinn-Phong against the sun about the
// polygon's interpolated authored normal (`gloss`), for the grey/white ramp (palette 32-63) and the
// slate grey/steel group (144-159) only, by the provoking vertex's index. Each family takes a
// strength (the share of full brightness the highlight's peak adds) and an exponent. An actor is a
// draw at layer 16 or more (stunt_core::frame); scenery, other colours and flat polygons take none,
// nor does a face with a sheen (`modern_colour`).
const SPECULAR_GREY: f32 = 0.35;
const SPECULAR_GREY_POWER: f32 = 24.0;
const SPECULAR_STEEL: f32 = 0.5;
const SPECULAR_STEEL_POWER: f32 = 48.0;
const ACTOR_LAYER: u32 = 16u;

// The palette entries, orange to yellow, of actors' vehicle lamps, jet exhausts and signs: an
// actor face, disc or line in one is drawn unlit (#3702, #3920).
const ACTOR_LIGHT_FIRST: u32 = 216u;
const ACTOR_LIGHT_LAST: u32 = 218u;

// The highlight `modern_colour` adds to an actor's Gouraud fragment, in RGB; zero elsewhere.
fn modern_specular(in: ModernVertexOutput) -> vec3<f32> {
    let index = in.palette_index;
    let grey = index >= 32u && index <= 63u;
    let steel = index >= 144u && index <= 159u;
    if (in.layer < ACTOR_LAYER || !(grey || steel) || dot(in.gloss, in.gloss) == 0.0) {
        return vec3<f32>(0.0);
    }
    let n = normalize(in.gloss);
    let sun = modern.sun.xyz;
    if (dot(n, sun) <= 0.0) {
        return vec3<f32>(0.0);
    }
    let half_way = normalize(sun - normalize(in.eye_pos));
    let strength = select(SPECULAR_GREY, SPECULAR_STEEL, steel);
    let power = select(SPECULAR_GREY_POWER, SPECULAR_STEEL_POWER, steel);
    let peak = pow(max(dot(n, half_way), 0.0), power);
    return strength * peak * modern_tint(modern_palette(239));
}

// The sun shadow map's depth pass: a vertex where the sun's orthographic view puts it, unsnapped.
// A line, a disc, a sphere, a block and a ground shadow cast nothing (each vertex sent behind the
// map, so their triangles are clipped).
@vertex
fn vs_sun_depth(in: VertexInput) -> @builtin(position) vec4<f32> {
    return sun_depth_vertex(in);
}

// `vs_sun_depth` for a shared mesh's vertex, one instance a copy.
@vertex
fn vs_sun_depth_instanced(v: SharedVertexInput, @builtin(instance_index) instance: u32) -> @builtin(position) vec4<f32> {
    return sun_depth_vertex(placed_input(v, prop_instances[instance]));
}

// `vs_sun_depth`'s work.
fn sun_depth_vertex(in: VertexInput) -> vec4<f32> {
    let flags = in.attr.y;
    if ((flags & FLAG_LINE) != 0u || (flags & FLAG_DISC) != 0u || model.layer.y != 0u) {
        return vec4<f32>(0.0, 0.0, -1.0, 1.0);
    }
    return sun_cascade * model.model_matrix * vec4<f32>(in.position, 1.0);
}

// The sun's PCF taps: a 3x3 grid one texel apart, each a 2x2 linear comparison.
const SUN_TAPS: i32 = 1;

// How much sun map `cascade` shadows the eye-relative point `p` on a facet of unit normal `n`
// facing the sun, in `0..1`, and where `p` lies in the map, the larger of its clip `x` and `y`
// magnitudes: the point is moved two and a half texels off its facet and a texel toward the sun
// first, so a facet does not shadow itself, nor one close under a face the view culls and the
// maps still hold (#3148).
fn sun_cascade_occlusion(cascade: u32, p: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let texel = modern.sun_texel[cascade];
    let q = modern.sun_view[cascade] * vec4<f32>(p + n * (2.5 * texel), 1.0);
    let edge = max(abs(q.x), abs(q.y));
    if (edge >= 1.0) {
        return vec2<f32>(0.0, edge);
    }
    let uv = vec2<f32>(0.5 + 0.5 * q.x, 0.5 - 0.5 * q.y);
    let reference = q.z - texel * modern.sun_shadow.z;
    let step = 1.0 / vec2<f32>(textureDimensions(sun_map));
    var lit = 0.0;
    for (var i = -SUN_TAPS; i <= SUN_TAPS; i = i + 1) {
        for (var j = -SUN_TAPS; j <= SUN_TAPS; j = j + 1) {
            lit = lit + textureSampleCompareLevel(sun_map, sun_sampler, uv + vec2<f32>(f32(i), f32(j)) * step, cascade, reference);
        }
    }
    let taps = f32((2 * SUN_TAPS + 1) * (2 * SUN_TAPS + 1));
    return vec2<f32>(1.0 - lit / taps, edge);
}

// How much the sun maps shadow the eye-relative point `p` on a facet of unit normal `n` facing
// the sun, in `0..1`: the nearest map that holds it, blended into the next over its outer fifth,
// and the far map's faded to none over its own outer fifth.
fn sun_occlusion(p: vec3<f32>, n: vec3<f32>) -> f32 {
    let near = sun_cascade_occlusion(0u, p, n);
    if (near.y < 0.8) {
        return near.x;
    }
    let middle = sun_cascade_occlusion(1u, p, n);
    var outer = middle.x;
    var edge = middle.y;
    if (middle.y >= 0.8) {
        let far = sun_cascade_occlusion(2u, p, n);
        let far_occlusion = far.x * (1.0 - smoothstep(0.8, 1.0, far.y));
        outer = mix(middle.x, far_occlusion, smoothstep(0.8, 1.0, middle.y));
    }
    return mix(near.x, outer, smoothstep(0.8, 1.0, near.y));
}

// How many explosion lights `ModernUniform::sprite_lights` holds (`SPRITE_LIGHTS` in
// `sprite_light.rs`).
const SPRITE_LIGHTS: u32 = 8u;

// The light the frame's explosions (#1715) cast on the eye-relative point `at` of a facet whose
// unit normal toward the eye is `n`, to be multiplied by the facet's unlit colour: each light's
// colour by the lambert toward it and a falloff `(1 - (d / reach)^2)^2` that is 1 at the light
// and 0 from its reach on. Zero for a zero `n` (a shadow, a line with neither facet, face under it nor ramp). No shadow.
fn sprite_light(at: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    if (dot(n, n) == 0.0) {
        return sum;
    }
    for (var i = 0u; i < SPRITE_LIGHTS; i = i + 1u) {
        let place = modern.sprite_lights[2u * i];
        if (place.w <= 0.0) {
            break;
        }
        let toward = place.xyz - at;
        let d = length(toward);
        let r = min(d / place.w, 1.0);
        let falloff = (1.0 - r * r) * (1.0 - r * r);
        if (falloff > 0.0 && d > 0.0) {
            let lambert = max(dot(n, toward / d), 0.0);
            sum = sum + modern.sprite_lights[2u * i + 1u].rgb * lambert * falloff;
        }
    }
    return sum;
}

// The master palette's runs of shades of one colour that a ramp may start in: first entry, last
// entry, and the entry of the run's unlit paint. That is the last one but on the blacks, which would
// turn mid-grey under a chosen sun (the film's own sun overrides their row, `modern_ramp_entry`),
// and on the sky blues of canopy glass, which would turn white; entry 239, past them, is the sun's
// yellow.
const RAMP_RUNS = array<vec3<i32>, 16>(
    vec3(0, 15, 12), vec3(16, 29, 29), vec3(30, 31, 31), vec3(32, 63, 63),
    vec3(64, 95, 95), vec3(96, 127, 127), vec3(128, 128, 128), vec3(129, 135, 135),
    vec3(136, 143, 143), vec3(144, 151, 151), vec3(152, 159, 159), vec3(160, 167, 167),
    vec3(168, 191, 191), vec3(192, 199, 199), vec3(200, 203, 203), vec3(224, 238, 234),
);

// The palette entry of the unlit paint of the ramp `lo..hi`: its run's, kept inside the ramp, or
// `max(hi, lo)` where `lo` is in no run. Under the film's own sun the blacks run to their own last
// entry, no further than 15: the game's shade says how far up a face goes, and a floor tile at the
// top of a 16-step ramp is the grey of the floor beside it (#3941).
fn modern_ramp_entry(lo: i32, hi: i32) -> i32 {
    if (lo <= 15 && modern.tod[0].w == 0.0) {
        return max(min(hi, 15), lo);
    }
    var runs = RAMP_RUNS;
    for (var i = 0; i < 16; i = i + 1) {
        if (lo >= runs[i].x && lo <= runs[i].y) {
            return max(min(runs[i].z, hi), lo);
        }
    }
    return max(hi, lo);
}

// The unlit paint of the palette ramp `c` (`is_ramp`).
fn modern_ramp_paint(c: vec4<f32>) -> vec3<f32> {
    return modern_palette(modern_ramp_entry(i32(round(c.g * 255.0)), i32(round(c.r * 255.0))));
}

// How brightly the game lit a fragment of the palette ramp `c` (`is_ramp`) at the baked shade `s`:
// 0 at the ramp's first entry, 1 at its last and on a ramp of one entry.
fn modern_ramp_facing(c: vec4<f32>, s: f32) -> f32 {
    let lo = round(c.g * 255.0);
    let hi = round(c.r * 255.0);
    return select(1.0, clamp((s - lo) / max(hi - lo, 1.0), 0.0, 1.0), hi > lo);
}

// Where a ramp's colour starts on the way from its first entry to its paint, on a side the game left
// dark: halfway, so the fill does not leave it too dark (#3844).
const RAMP_SOFT: f32 = 0.5;

// The colour of the palette ramp `c` (`is_ramp`) before the light, which the game lit by `facing`
// at the baked shade `s`: between its first entry and its unlit paint (`modern_ramp_entry`), from
// `RAMP_SOFT` up. The blacks and the sky blues start at the first entry: halfway up, black is
// brown, and a dusk sky's blue purple. A sky-blue ramp whose shade reaches the UI entries
// (`s >= 240`, #3810) takes that entry's own colour instead: those entries never fade and are
// not the run's paint.
fn modern_ramp_shade(c: vec4<f32>, facing: f32, s: f32) -> vec3<f32> {
    let lo = i32(round(c.g * 255.0));
    if (lo >= 224 && lo <= 238 && s >= 240.0) {
        let i0 = i32(floor(s));
        return mix(modern_palette(i0), modern_palette(min(i0 + 1, 255)), s - floor(s));
    }
    let paint = modern_ramp_entry(lo, i32(round(c.r * 255.0)));
    let soft = select(RAMP_SOFT, 0.0, lo <= 15 || (lo >= 224 && lo <= 238));
    let at = mix(f32(lo), f32(paint), mix(soft, 1.0, facing));
    let i0 = i32(floor(at));
    return mix(modern_palette(i0), modern_palette(min(i0 + 1, paint)), at - floor(at));
}

// The sheen of an open-model face (`FaceMaterial::mode.w`, #3152); 0 is matt.
const SHEEN_METAL: f32 = 1.0;
const SHEEN_GLASS: f32 = 2.0;
// Per sheen, in `FaceMaterial` order: the share of the sky reflected head on and at a grazing
// angle, then the sun highlight's strength and exponent.
const SHEENS = array<vec4<f32>, 3>(
    vec4<f32>(0.55, 0.9, 0.9, 40.0),
    vec4<f32>(0.25, 0.85, 0.9, 160.0),
    vec4<f32>(0.08, 0.6, 0.3, 60.0),
);
// The ground a sheen reflects below the horizon, as a share of the horizon colour.
const SHEEN_GROUND: f32 = 0.5;
// The share of its own colour a glass pane keeps.
const GLASS_BODY: f32 = 0.95;
// How far metal's reflection goes toward grey of the same brightness, so bare metal under a blue
// sky still reads as metal.
const METAL_NEUTRAL: f32 = 0.75;
// The same for glass, so a pane under a blue sky does not turn sky blue.
const GLASS_NEUTRAL: f32 = 0.75;
// How far glossy paint tints its reflection with its own colour, per unit of the paint's chroma,
// so red paint stays red and white and black paint reflect the sky's own colour.
const PAINT_TINT: f32 = 2.0;
// How far a highlight's colour goes from the sun's entry to white of the same brightness.
const GLINT_WHITE: f32 = 0.7;

fn modern_sheen_kind(in: ModernVertexOutput) -> f32 {
    if (lit_line(in)) {
        return 0.0;
    }
    return face_materials[in.light_level >> MATERIAL_SHIFT].mode.w;
}

// `lit`, the colour of a face of sheen `kind` and unit normal `n` showing the eye-relative point
// `surface`, with the sky it reflects (no sun glow and no objects) and the sun's highlight, of
// which `sun` in `0..1` of the direct sun reaches it. `paint` is its unlit colour, which tints
// metal and glossy paint. A matt face, and one with no normal, is returned as it came.
fn modern_sheen(
    lit: vec3<f32>,
    paint: vec3<f32>,
    kind: f32,
    n: vec3<f32>,
    surface: vec3<f32>,
    sun: f32,
) -> vec3<f32> {
    if (kind == 0.0 || dot(n, n) == 0.0) {
        return lit;
    }
    let sheen = SHEENS[u32(kind) - 1u];
    let v = -normalize(surface);
    let share = sheen.x + (sheen.y - sheen.x) * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0);
    let r = reflect(-v, n);
    let sky = modern_sky_reflection(normalize(vec3<f32>(r.x, max(r.y, 0.02), r.z)), false);
    let ground = modern_tod_sky(modern_palette(FOG_INDEX), r) * SHEEN_GROUND;
    let world = mix(ground, sky, smoothstep(-0.15, 0.1, r.y));
    var colour = lit;
    if (kind == SHEEN_METAL) {
        let peak = max(max(paint.r, max(paint.g, paint.b)), 0.05);
        let grey = vec3<f32>(dot(world, vec3<f32>(0.2126, 0.7152, 0.0722)));
        let neutral = mix(world, grey, METAL_NEUTRAL);
        colour = mix(lit, neutral * mix(vec3<f32>(1.0), paint / peak, 0.9), share);
    } else if (kind == SHEEN_GLASS) {
        let grey = vec3<f32>(dot(world, vec3<f32>(0.2126, 0.7152, 0.0722)));
        colour = mix(lit * GLASS_BODY, mix(world, grey, GLASS_NEUTRAL), share);
    } else {
        let peak = max(max(paint.r, max(paint.g, paint.b)), 0.05);
        let chroma = peak - min(paint.r, min(paint.g, paint.b));
        let tint = mix(vec3<f32>(1.0), paint / peak, clamp(PAINT_TINT * chroma, 0.0, 1.0));
        colour = lit + share * world * tint * (1.0 - lit);
    }
    let up = smoothstep(0.0, 0.1, modern.sun.y);
    if (dot(n, modern.sun.xyz) > 0.0 && up > 0.0) {
        let disc = modern_palette(i32(SUN_INDEX));
        let white = vec3<f32>(max(disc.r, max(disc.g, disc.b)));
        let peak = pow(max(dot(n, normalize(modern.sun.xyz + v)), 0.0), sheen.w);
        let glint = sheen.z * up * sun * peak;
        colour = mix(colour, mix(disc, white, GLINT_WHITE) * modern_sun_colour(), glint);
    }
    return colour;
}

// The alpha a fragment writes: the bloom mask `emits`, 1 where it shows something that gives
// light and 0 on paint, water, ground and sky (`bright_at` in `post.wgsl`), when bloom is on;
// else 1, the alpha a scene drawn straight to the page keeps.
fn bloom_mask(emits: f32) -> f32 {
    return select(1.0, emits, modern.eye.w != 0.0);
}

// The colour of a fragment under the sun, the sky fill and the fog. Lighting is in RGB, not a
// palette row: the base is the palette colour at full brightness, the blend of the two entries
// either side of the fractional index `s`, so a Gouraud ramp is smooth where the parity look
// steps; an integer `s` gives exactly that entry. A facet takes `modern_light_open` about its
// `modern_light_normal`, a lit OP_SPHERE's disc shaded as a sphere and darkened toward its limb
// (`sphere_rim`).
// The fill is a hemisphere term, more for a facet facing up than down, tinted by the zenith and
// horizon sky colours; the cap keeps a facet's sun and fill no brighter than its parity colour. An OP_PERFDISK not pre-shaded is lit about its plane (`modern_perfdisk_light`), an actor's
// disc darkened over its rim band and given its own highlight. A polygon with a paint ramp (`is_ramp`)
// takes, under the film's own sun, its ramp's colour (`modern_ramp_shade`) and the sun, both by how
// brightly the game lit it (`modern_ramp_facing`); under a chosen one it takes its ramp's one unlit
// paint (`modern_ramp_paint`) and the sun about its authored normal or facet. The fill is about that
// normal or facet under either. A ZLINETO drawn on a lit face takes that face's light
// (`modern_normal`). Any other pre-shaded fill, a shadow and a line with neither facet, face
// under it nor ramp
// have no sun and no fill, their ramp smoothed; an actor's grey or steel
// Gouraud polygon then takes `modern_specular`'s highlight, capped at white, unless its material
// has a sheen, which gives it `modern_sheen`'s reflection and highlight instead. Under
// `--sun-shadows` a pre-shaded polygon (and an actor's or a decal's outline) still darken, and lose that highlight, in a
// cast shadow, about their facet; at dawn and dusk a relit one also darkens where turned from the
// sun, about the normal it is lit by; a pre-shaded fragment with no facet never does. Distance, measured to the point the pixel
// shows on the facet's plane (`modern_surface_point`), not the interpolated `eye_pos`, then mixes
// the horizon sky in (`modern.fog.y` is past `modern.fog.x`, camera/modern.rs `ModernUniform`), except on a
// space backdrop (`model.cel_blend.z`), and `modern_finish` ends it. Besides the highlights, the light past the cap is the explosions' (`sprite_light`), times
// the unlit colour, about the lit normal or, on a pre-shaded polygon, about its facet turned toward
// the eye; the sum is capped at white with the highlight. A shadow and a line with neither facet,
// face under it nor ramp take none. What an actor draws in `ACTOR_LIGHT_FIRST` to
// `ACTOR_LIGHT_LAST`, not in an open model's own colour, drops all of the light above for its
// palette colour.
// Where the pixel ray of `in` meets the flat ocean plane (`camera.ground_y - 1.0`,
// stunt-core `world/mesh.rs:257`) for a flat sea-coloured actor shape (`cel_blend.w` bit 1,
// #3790). Returns `vec4(0.0)` when the fragment keeps its own shading and depth.
fn modern_sea_point(in: ModernVertexOutput) -> vec4<f32> {
    if ((model.cel_blend.w & 2u) == 0u || camera.rotation_proj[3][3] != 0.0
        || modern.view.z <= 0.0 || modern.view.w <= 0.0) {
        return vec4<f32>(0.0);
    }
    let ocean_y = camera.ground_y - 1.0;
    if (!(ocean_y < 0.0)) {
        return vec4<f32>(0.0);
    }
    let ndc = vec2<f32>(
        2.0 * (in.clip_position.x - modern.view.x) / modern.view.z - 1.0,
        1.0 - 2.0 * (in.clip_position.y - modern.view.y) / modern.view.w,
    );
    let ray = pixel_ray(ndc);
    let t = ocean_y / ray.y;
    if (!(t > 0.0)) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(ray * t, 1.0);
}

// Rewrites `raw` as an ocean fragment at eye-relative point `hit` (#3790).
fn modern_as_sea(raw: ModernVertexOutput, hit: vec3<f32>) -> ModernVertexOutput {
    var out = raw;
    out.palette_index = u32(OCEAN_INDEX);
    out.layer = LAYER_OCEAN;
    out.eye_pos = hit;
    out.normal = vec3<f32>(0.0, 1.0, 0.0);
    out.facet = vec3<f32>(0.0, 1.0, 0.0);
    out.gloss = vec3<f32>(0.0);
    out.smooth_normal = vec3<f32>(0.0);
    out.true_colour = vec4<f32>(0.0);
    out.disc = vec4<f32>(0.0, 0.0, NO_SPHERE, 0.0);
    out.light_level = raw.light_level & ((1u << MATERIAL_SHIFT) - 1u);
    return out;
}

fn modern_colour(raw_in: ModernVertexOutput, raw_s: f32) -> vec4<f32> {
    var in = raw_in;
    var s = raw_s;
    let sea = modern_sea_point(in);
    if (sea.w > 0.0) {
        in = modern_as_sea(in, sea.xyz);
        s = 208.0;
    }
    // Derivatives first, before any branch: they need uniform control flow.
    // A lit line keeps its own point: its widened quad's pixels can miss its face's plane by far.
    let surface = select(modern_surface_point(in), in.eye_pos, lit_line(in));
    let fw = fwidth(surface);
    let rel = perfdisk_rel(in.disc);
    let pos_dx = dpdx(in.eye_pos);
    let pos_dy = dpdy(in.eye_pos);
    let rel_dx = dpdx(rel);
    let rel_dy = dpdy(rel);
    let d_width = fwidth(length(rel));
    let i0 = i32(floor(s));
    let i1 = min(i0 + 1, 255);
    var base = mix(modern_palette(i0), modern_palette(i1), s - floor(s));
    // An open model's own colour stands in for the palette's (#1950); a shadow keeps its index.
    if (in.true_colour.a > 0.5) {
        base = film_tone(in.true_colour.rgb);
    }
    // A pre-shaded polygon's ramp supplies one unlit paint, which a chosen sun lights about the
    // authored normal (`gloss`), or the facet turned toward the eye where it has none, the baked
    // shade (`s`) left out. Under the film's own sun the baked shade gives both the colour and the
    // sun on it (`modern_ramp_shade`): the game lights a rotated actor by R · L
    // (research/playone-exe/light.md 1.3), which can be another side than the sun's.
    var facet = in.facet;
    if (dot(facet, in.eye_pos) > 0.0) {
        facet = -facet;
    }
    var relit = vec3<f32>(0.0);
    // How brightly the game lit a ramp, under the film's own sun; 1 otherwise.
    var game_facing = 1.0;
    let film_sun = modern.tod[0].w == 0.0;
    if (is_ramp(in.true_colour) && !is_perfdisk_disc(in.disc)) {
        relit = facet;
        if (dot(in.gloss, in.gloss) > 0.0) {
            relit = normalize(in.gloss);
        }
        if (dot(relit, relit) > 0.0) {
            base = modern_ramp_paint(in.true_colour);
            if (film_sun) {
                game_facing = modern_ramp_facing(in.true_colour, s);
            }
        }
    }
    let unlit = base;
    var emits = 0.0;
    let open = modern_openness(in);
    // The normal the explosions light: the lit normal, or a pre-shaded facet's turned toward the
    // eye; zero for a shadow and a line with neither facet, face under it nor ramp.
    var exploded = vec3<f32>(0.0);
    var shadowed = 0.0;
    var n = modern_light_normal(in);
    var disc = PerfdiskLight(vec3<f32>(0.0), 0.0, 0.0, 1.0);
    if (is_perfdisk_disc(in.disc) && dot(n, n) == 0.0) {
        disc = modern_perfdisk_light(in.layer >= ACTOR_LAYER, in.eye_pos, rel, pos_dx, pos_dy, rel_dx, rel_dy, d_width, base);
        n = disc.normal;
    }
    if (dot(n, n) > 0.0) {
        exploded = n;
        let lambert = max(dot(n, modern.sun.xyz), 0.0);
        base = base * modern_light_open(n, true, open);
        let sphere = lit_sphere(in.disc);
        if (sphere) {
            var rim = sphere_rim(modern_disc(in.disc));
            if (cel()) {
                rim = select(0.82, 1.0, rim > 0.88);
            }
            base = base * rim;
        }
        base = base * mix(1.0, DISC_RIM_DARK, disc.rim);
        if (modern.sun_shadow.x != 0.0) {
            // The direct sun a facet takes: none turned away or in a cast shadow, all from a
            // lambert of 0.25 up, so the terminator is soft. A sphere's disc tests the point it
            // shows on the sphere, not its centre, so a shadow's edge can cross a crown.
            var direct = smoothstep(0.0, 0.25, lambert);
            if (direct > 0.0) {
                var at = surface;
                if (sphere) {
                    at = sphere_surface_point(in, n);
                }
                direct = direct * (1.0 - sun_occlusion(at, n));
            }
            // Light measured against level ground is dim enough on a facet turned from the
            // sun, so only a cast shadow darkens it, as on a pre-shaded one. At dawn and dusk
            // a facet turned away darkens as much as a shadowed one.
            if (modern.glow.w != 0.0) {
                shadowed = smoothstep(0.0, 0.25, lambert) - direct;
            } else {
                shadowed = 1.0 - direct;
            }
            base = base * mix(1.0, modern.sun_shadow.y, shadowed);
        }
    } else {
        if (dot(relit, relit) > 0.0) {
            if (film_sun) {
                // The game's lambert stands in for the normal's on the sun; the fill keeps the normal.
                base = modern_ramp_shade(in.true_colour, game_facing, s)
                    * modern_light_by(relit, game_facing, true, open);
            } else {
                base = base * modern_light_open(relit, true, open);
            }
            exploded = relit;
        }
        if (dot(facet, facet) > 0.0) {
            // A pre-shaded fragment (a Gouraud polygon and its outline, a `SHADE*` fill) is
            // already shaded, by its light, its baked shade or the game's shade on its ramp, so except at
            // dawn and dusk only a cast shadow darkens it further, by the share a lit facet keeps,
            // about its facet.
            exploded = facet;
            let lambert = max(dot(facet, modern.sun.xyz), 0.0);
            if (modern.sun_shadow.x != 0.0) {
                let faced = smoothstep(0.0, 0.25, lambert);
                if (faced > 0.0) {
                    shadowed = faced * sun_occlusion(surface, facet);
                }
                // At dawn and dusk a relit one darkens where turned away too, as a lit facet does,
                // about the normal it is lit by.
                if (modern.glow.w == 0.0 && dot(relit, relit) > 0.0) {
                    shadowed = 1.0 - smoothstep(0.0, 0.25, dot(relit, modern.sun.xyz)) * (1.0 - shadowed);
                }
                base = base * mix(1.0, modern.sun_shadow.y, shadowed);
            }
        }
    }
    // A film's own OP_PERFDISK cloud puff is left as it was.
    if (dot(exploded, exploded) > 0.0 && !is_perfdisk_disc(in.disc)) {
        base = base * modern_cloud_shadow(surface + modern.eye.xyz);
    }
    // Past the sun's cap, so a fireball lights a wall beyond its palette colour (capped at white
    // below).
    base = base + unlit * sprite_light(surface, exploded);
    // A face with a sheen takes its own highlight (`modern_sheen`), not two.
    let sheen = modern_sheen_kind(in);
    var specular = vec3<f32>(0.0);
    if (sheen == 0.0) {
        specular = modern_specular(in);
    }
    if (disc.shine > 0.0 && dot(n, modern.sun.xyz) > 0.0) {
        let half_way = normalize(modern.sun.xyz - normalize(in.eye_pos));
        let peak = pow(max(dot(n, half_way), 0.0), disc.power);
        specular = specular + disc.shine * peak * modern_tint(modern_palette(239));
    }
    if (cel()) {
        // A highlight is a hard-edged spot, not a soft glow.
        let k = max(specular.r, max(specular.g, specular.b));
        specular = specular / max(k, 1e-4) * 0.3 * smoothstep(0.14, 0.18, k);
    }
    // Faded after cel shading, which would otherwise bring a faded highlight back to full.
    specular = specular * smoothstep(0.0, 0.25, game_facing);
    base = min(base + specular * (1.0 - shadowed) * modern.film.y, vec3<f32>(1.0));
    if (sheen != 0.0 && dot(exploded, exploded) > 0.0) {
        // The direct sun on the face: none turned away or in a cast shadow. Not `shadowed`, which
        // is 0 on a face turned from a high sun.
        var direct = smoothstep(0.0, 0.25, dot(exploded, modern.sun.xyz));
        if (modern.sun_shadow.x != 0.0 && direct > 0.0) {
            direct = direct * (1.0 - sun_occlusion(surface, exploded));
        }
        direct = direct * modern_cloud_shadow(surface + modern.eye.xyz);
        base = modern_sheen(base, unlit, sheen, exploded, surface, direct);
    }
    // Before the lamp core, which mixes into the lit colour.
    if (in.palette_index >= ACTOR_LIGHT_FIRST && in.palette_index <= ACTOR_LIGHT_LAST
        && in.layer >= ACTOR_LAYER && in.true_colour.a <= 0.5) {
        base = modern_palette(i32(in.palette_index));
        emits = 1.0;
    }
    let core = min((lamp_core(in.disc) * lamp_lit(base) + block_lamp_core(in.disc, in.palette_index)) * modern_lamp_boost(), 1.0);
    if (core > 0.0) { emits = 1.0; }
    base = modern_emissive(base, core);
    base = modern_night_light(base, in);
    if (modern.fill.w > 0.0 && in.true_colour.a <= 0.5 && (in.palette_index == 213u || in.palette_index == 214u)) { emits = 1.0; }
    let airless = model.cel_blend.z != 0u;
    let amount = select(modern_fog_amount(surface), 0.0, airless);
    if (modern.detail.x != 0.0) {
        let windows = modern_windows(base, in, surface, fw, 1.0 - amount);
        base = windows.rgb;
        emits = max(emits, windows.a);
        base = modern_detail(base, in, surface, fw, 1.0 - amount);
    }
    // After the windows, so a glowing face shines through the panes drawn on it.
    let glow = modern_glow(base, in);
    base = glow.rgb;
    emits = max(emits, glow.a);
    let fog = modern_palette(FOG_INDEX);
    let rim = select(block_rim_fog(in.disc, in.palette_index), 0.0, airless);
    let seen = select(modern_atmosphere(base, surface, in.layer == LAYER_OCEAN && modern.sea.x != 0.0), base, airless);
    return vec4<f32>(modern_finish(mix(seen, fog, rim), in.clip_position.xy), bloom_mask(emits));
}

// The depth a modern blackout shadow is tested at: its own, or just in front of the flat ground
// plane along the pixel's ray where that is nearer (reversed Z, ADR 0082), as `painted_depth`
// does for the parity look. Hills and props in front of the ground still hide it.
fn modern_over_depth(in: ModernVertexOutput) -> f32 {
    if (camera.rotation_proj[3][3] != 0.0 || modern.view.z <= 0.0 || modern.view.w <= 0.0) {
        return in.clip_position.z;
    }
    let ndc = vec2<f32>(
        2.0 * (in.clip_position.x - modern.view.x) / modern.view.z - 1.0,
        1.0 - 2.0 * (in.clip_position.y - modern.view.y) / modern.view.w,
    );
    let on_ray = pixel_ray(ndc);
    let t_ground = camera.ground_y / on_ray.y;
    if (!(camera.ground_y < 0.0 && t_ground > 0.0)) {
        return in.clip_position.z;
    }
    let g = camera.rotation_proj * vec4<f32>(on_ray * t_ground, 1.0);
    let ground = min(clamp(g.z / g.w, 0.0, 1.0) * 1.0001 + 1.2e-7, 1.0);
    return max(in.clip_position.z, ground);
}

struct ModernDepthOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

struct ModernPlaneDepthOutput {
    @location(0) color: vec4<f32>,
    @location(1) plane: vec2<u32>,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_modern(in: ModernVertexOutput) -> @location(0) vec4<f32> {
    let colour = modern_colour(in, modern_shade(in));
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return colour;
}

@fragment
fn fs_modern_plane(in: ModernVertexOutput) -> PlaneOutput {
    var out: PlaneOutput;
    let sea = modern_sea_point(in);
    let shade = modern_shade(in);
    let index = select(u32(floor(shade + 0.5)), 208u, sea.w > 0.0);
    let layer = select(in.layer, LAYER_OCEAN, sea.w > 0.0);
    let shape = select(in.shape, 0u, sea.w > 0.0);
    out.color = modern_colour(in, shade);
    out.plane = vec2<u32>((layer << 8u) | index, shape);
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return out;
}

@fragment
fn fs_modern_sea_lay(in: ModernVertexOutput) -> @builtin(frag_depth) f32 {
    let sea = modern_sea_point(in);
    var depth = in.clip_position.z;
    if (sea.w > 0.0) {
        let g = camera.rotation_proj * vec4<f32>(sea.xyz, 1.0);
        depth = clamp(g.z / g.w, 0.0, 1.0);
    }
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return depth;
}

@fragment
fn fs_modern_blackout_shadow(in: ModernVertexOutput) -> ModernDepthOutput {
    var out: ModernDepthOutput;
    out.color = modern_colour(in, modern_shade(in));
    out.depth = modern_over_depth(in);
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return out;
}

@fragment
fn fs_modern_blackout_shadow_plane(in: ModernVertexOutput) -> ModernPlaneDepthOutput {
    var out: ModernPlaneDepthOutput;
    let shade = modern_shade(in);
    let index = u32(floor(shade + 0.5));
    out.color = modern_colour(in, shade);
    out.plane = vec2<u32>((in.layer << 8u) | index, in.shape);
    out.depth = modern_over_depth(in);
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return out;
}

// The main pass's depth, which the lamp glow pass reads in place of a depth attachment.
@group(3) @binding(4) var lamp_depth: texture_depth_2d;
// The shadow mask's alpha marks a visible blackout draw; otherwise this is an empty texel.
@group(3) @binding(5) var lamp_blackout: texture_2d<f32>;

fn lamp_over_blackout(at: vec2<i32>) -> bool {
    return all(at < vec2<i32>(textureDimensions(lamp_blackout)))
        && textureLoad(lamp_blackout, at, 0).a != 0.0;
}

// The light round a lamp's core (`renderer/lamps.rs`), between the core's edge, which the main
// pass drew opaque (`modern_outside_sphere`), and the rim: the colour the disc takes there (white
// mixed in by `lamp_core`) laid over the finished scene, opaque by `LAMP_GLOW` at the core's edge
// and fading as one less the squared offset to nothing at the rim. Whatever draws behind a lamp
// shows through its glow, the lamp keeps its footprint, and no glow pixel is brighter than the
// colours it mixes.
// A lamp takes a glow only where the main pass's depth at its centre is still the core's
// (`LAMP_CORE_PULL`, `LAMP_SEEN_SLACK`): a lamp something nearer hides, or that a later ground slice
// paints over as `PLAYONE`'s painter does, leaves no ring. Past that, a glow pixel is hidden only
// by what stands nearer than the glow's own depth (`vs_modern_lamp`). A depth-tested lamp in a
// decal slice, whose core writes no depth, takes no glow.
@fragment
fn fs_modern_lamp_glow(in: ModernVertexOutput) -> @location(0) vec4<f32> {
    // Derivatives first, before any branch: they need uniform control flow. The quad faces the
    // eye, so `disc.xy` runs linearly across the page, one radius per `1 / step` pixels.
    let step = vec2<f32>(dpdx(in.disc.x), dpdy(in.disc.y));
    let colour = modern_colour(in, modern_shade(in)).rgb;
    let d2 = dot(in.disc.xy, in.disc.xy);
    let core2 = LAMP_CORE_RADIUS * LAMP_CORE_RADIUS;
    if (!is_lamp_disc(in.disc) || d2 >= 1.0 || d2 <= core2 || any(step == vec2<f32>(0.0))) {
        discard;
    }
    let size = vec2<i32>(textureDimensions(lamp_depth)) - 1;
    let here = clamp(vec2<i32>(floor(in.clip_position.xy)), vec2<i32>(0), size);
    let centre = clamp(vec2<i32>(floor(in.clip_position.xy - in.disc.xy / step)), vec2<i32>(0), size);
    let core = in.clip_position.z * (1.0 - LAMP_GLOW_REACH) / (1.0 - LAMP_CORE_PULL);
    let seen = abs(textureLoad(lamp_depth, centre, 0) - core) <= core * LAMP_SEEN_SLACK + LAMP_SEEN_FLOOR;
    if (!seen || lamp_over_blackout(here) || textureLoad(lamp_depth, here, 0) > in.clip_position.z) {
        discard;
    }
    let a = min(LAMP_GLOW * modern_lamp_boost() * (1.0 - d2) / (1.0 - core2), 1.0);
    return vec4<f32>(colour * a, a);
}

// The modern look's lamp pools (#2503): at night each lamp lays a soft warm pool of light on
// whatever surface the main pass left below it, deck, roof, slope or ground, found from the main
// pass's depth rather than the terrain's height. A fake pool, not lighting: no shadow, no normal
// (a wall inside the pool's cylinder brightens too, as spill), no light budget.
// The pool's radius round the point below the lamp, in metres; how far below the lamp a surface
// still takes it whole, and the share of that past which it has faded to none, so a mast or
// obstacle light high above the ground lights nothing; how far above the lamp a surface still
// takes it, so a runway lamp at ground level lights its ground.
const POOL_RADIUS: f32 = 6.0;
const POOL_DROP: f32 = 10.0;
const POOL_FADE: f32 = 1.5;
const POOL_ABOVE: f32 = 0.5;
// The pool's light at its centre, before the night share and the lamps' boost; and the farthest
// lamp, in metres from the eye, that lays one.
const POOL_STRENGTH: f32 = 0.25;
const POOL_FAR: f32 = 1500.0;
// The warm white half of a pool's colour; the lamp's own colour, at full brightness, is the rest.
const POOL_WARM: vec3<f32> = vec3<f32>(1.0, 0.82, 0.55);

struct PoolVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    // The quad's eye-relative point at the fragment, and its view depth (clip `w`).
    @location(0) @interpolate(perspective) ray: vec3<f32>,
    @location(1) @interpolate(perspective) w: f32,
    // The lamp's eye-relative position and palette index.
    @location(2) @interpolate(flat) lamp: vec3<f32>,
    @location(3) @interpolate(flat) palette_index: u32,
};

// A lamp corner's corner of a quad facing the view plane that covers, on the page, every point
// a lamp can light: the sphere round its cylinder (`radius` across, from `above` metres above
// the lamp to `POOL_FADE * POOL_DROP` below it), drawn at the sphere's nearest view depth and
// widened so that its rays enclose the sphere's. Any other vertex, a lamp past `POOL_FAR` or
// behind the eye, and every vertex of an orthographic view lie outside the clip volume. A sphere
// reaching the near plane takes a quad over the whole view.
fn lamp_patch(in: VertexInput, radius: f32, above: f32) -> PoolVertexOutput {
    var out: PoolVertexOutput;
    out.clip_position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    let m = camera.rotation_proj;
    if (!is_lamp(in) || m[3].w != 0.0) {
        return out;
    }
    let lamp = (model.model_matrix * vec4<f32>(in.position, 1.0)).xyz;
    if (length(lamp) > POOL_FAR) {
        return out;
    }
    // The view's rows: right and up scaled by the lens, then the view depth (ADR 0054).
    let row_x = vec3<f32>(m[0].x, m[1].x, m[2].x);
    let row_y = vec3<f32>(m[0].y, m[1].y, m[2].y);
    let right = normalize(row_x);
    let up = normalize(row_y);
    let forward = vec3<f32>(m[0].w, m[1].w, m[2].w);
    let below = POOL_FADE * POOL_DROP;
    let centre = lamp - vec3<f32>(0.0, 0.5 * (below - above), 0.0);
    let half_height = 0.5 * (below + above);
    let rho = sqrt(radius * radius + half_height * half_height);
    let z = dot(centre, forward);
    let near = m[3].z;
    if (z + rho <= near) {
        return out;
    }
    let corner = lamp_corner(in);
    let z0 = z - rho;
    var p: vec3<f32>;
    if (z0 > max(2.0 * near, 0.5)) {
        // The sphere's rays leave the centre's by at most `(|x| + rho) / (z - rho) - x / z`
        // on each axis, which a half side of `rho * (1 + |x| / z)` at depth `z - rho` covers.
        let off = max(abs(dot(centre, right)), abs(dot(centre, up)));
        let h = rho * (1.0 + off / z);
        p = centre * (z0 / z) + (corner.x * right + corner.y * up) * h;
    } else {
        // A quad one metre ahead a little past the view's edges.
        p = forward + right * (corner.x * 1.01 / length(row_x)) + up * (corner.y * 1.01 / length(row_y));
    }
    let clip = m * vec4<f32>(p, 1.0);
    out.clip_position = vec4<f32>(clip.xy, 0.5 * clip.w, clip.w);
    out.ray = p;
    out.w = clip.w;
    out.lamp = lamp;
    out.palette_index = vertex_output(in).palette_index;
    return out;
}

@vertex
fn vs_modern_lamp_pool(in: VertexInput) -> PoolVertexOutput {
    return lamp_patch(in, POOL_RADIUS, POOL_ABOVE);
}

// A lamp pool's light on the surface the main pass left at the fragment (`lamp_depth`; depth is
// `near / w`, ADR 0054): `(1 - (r / POOL_RADIUS)^2)^2` at `r` metres across from the point below
// the lamp, whole from `POOL_ABOVE` above the lamp to `POOL_DROP` below it and fading to none by
// `POOL_FADE * POOL_DROP`, scaled by the night share (`modern.fill.w`), the film's brightness, the
// lamps' boost and what the fog leaves. Its colour is half the lamp's own, brightest channel 1, half `POOL_WARM`.
// The pipeline screens it over the scene (`out = scene + light * (1 - scene)`), so a pool never
// darkens the scene nor passes white, and reads with the bloom off. Nothing over the sky.
@fragment
fn fs_modern_lamp_pool(in: PoolVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(lamp_depth)) - 1;
    let here = clamp(vec2<i32>(floor(in.clip_position.xy)), vec2<i32>(0), size);
    let depth = textureLoad(lamp_depth, here, 0);
    if (depth <= 0.0 || in.w <= 0.0 || lamp_over_blackout(here)) {
        discard;
    }
    let surface = in.ray * (camera.rotation_proj[3].z / depth / in.w);
    let d = surface - in.lamp;
    let r2 = dot(d.xz, d.xz) / (POOL_RADIUS * POOL_RADIUS);
    let drop = -d.y;
    if (r2 >= 1.0 || drop < -POOL_ABOVE || drop >= POOL_FADE * POOL_DROP) {
        discard;
    }
    let fall = (1.0 - r2) * (1.0 - r2);
    let fade = 1.0 - smoothstep(POOL_DROP, POOL_FADE * POOL_DROP, drop);
    let clear = 1.0 - modern_fog_amount(surface);
    let k = POOL_STRENGTH * fall * fade * clear * modern.fill.w * modern.film.y * modern_lamp_boost();
    let own = modern_palette(i32(in.palette_index));
    let warm = 0.5 * own / max(max(own.r, max(own.g, own.b)), 1e-4) + 0.5 * POOL_WARM;
    // Grey in a grey film; `k` holds the brightness.
    let tint = film_fade(warm, 1.0);
    return vec4<f32>(min(tint * k, vec3<f32>(1.0)), 0.0);
}

// The summed light pool (#2489, `renderer/lamps.rs`; `--no-lamp-lights` draws the pools): each
// lamp adds its patch of light to an off-screen light image by screen blending, so no sum of
// lamps passes full, and `lamp_light.wgsl` then lays that image over the scene's own colour.
// A patch is as a pool's, `LIGHT_RADIUS` across and `LIGHT_STRENGTH` at its centre, and also
// whole up to half of `LIGHT_ABOVE` above the lamp, none from `LIGHT_ABOVE` up.
const LIGHT_RADIUS: f32 = 7.0;
const LIGHT_STRENGTH: f32 = 0.6;
const LIGHT_ABOVE: f32 = 3.0;
// A surface takes a lamp's light by how it faces the point `LIGHT_LIFT` metres above the lamp (a
// lamp just off the ground would else only graze it): none from edge-on to turned away, whole
// from a cosine of `LIGHT_FACING`. Past `LIGHT_FACING_NEAR` metres from the eye the facing is not
// read from depth (tuned in 24 bits), and by `LIGHT_FACING_FAR` every surface takes it.
const LIGHT_LIFT: f32 = 1.5;
const LIGHT_FACING: f32 = 0.4;
const LIGHT_FACING_NEAR: f32 = 150.0;
const LIGHT_FACING_FAR: f32 = 400.0;
// A neighbouring texel lies on the same flat facet when the depth extrapolated through it misses
// by no more than this share of the depth, or than this many steps of a 24-bit depth buffer, an
// eighth of the 4 the 0.1 m near plane took (ADR 0082, modern look only); and
// past this share of the depth a pixel, a difference is a step between surfaces, not a slope.
const LIGHT_FLAT: f32 = 1e-4;
const LIGHT_FLAT_STEPS: f32 = 0.5 / 16777216.0;
const LIGHT_EDGE: f32 = 0.05;

@vertex
fn vs_modern_lamp_light(in: VertexInput) -> PoolVertexOutput {
    return lamp_patch(in, LIGHT_RADIUS, LIGHT_ABOVE);
}

// The main pass's depth at `at`, 0 (the sky's) off the page.
fn lamp_depth_at(at: vec2<i32>) -> f32 {
    if (any(at < vec2<i32>(0)) || any(at >= vec2<i32>(textureDimensions(lamp_depth)))) {
        return 0.0;
    }
    return textureLoad(lamp_depth, at, 0);
}

// The depth's change per pixel along `axis` of the surface at `at`, whose depth is `c`. Depth
// (`near / w`) runs linearly across the page over a flat facet, so a side of `at` lies on its
// facet when the texels 2 and `reach` pixels out stand on the line through `at` and the next.
// `reach` passes the stair an outline's brush stamps leave along a facet's edge (they keep the
// line's depth), and only such a side is read, so the stair does not read as a tilt. With no
// such side (on the stair, or a shape narrower than `reach`) the slope between two texels far out
// on both sides, when `at` is near their mean; at a silhouette, that of the one side that goes on;
// else (a thin pole) the gentler difference, or level with the view past `LIGHT_EDGE`.
fn lamp_slope(at: vec2<i32>, axis: vec2<i32>, reach: i32, c: f32) -> f32 {
    let flat_to = max(LIGHT_FLAT * c, LIGHT_FLAT_STEPS);
    let m2 = lamp_depth_at(at - 2 * axis);
    let m1 = lamp_depth_at(at - axis);
    let p1 = lamp_depth_at(at + axis);
    let p2 = lamp_depth_at(at + 2 * axis);
    let low = c - m1;
    let high = p1 - c;
    let low_miss = max(abs(c - 2.0 * low - m2), abs(c - f32(reach) * low - lamp_depth_at(at - reach * axis)));
    let high_miss = max(abs(c + 2.0 * high - p2), abs(c + f32(reach) * high - lamp_depth_at(at + reach * axis)));
    if (max(low_miss, high_miss) <= flat_to && abs(high - low) <= flat_to) {
        return 0.25 * (p2 - m2);
    }
    if (min(low_miss, high_miss) <= flat_to) {
        return select(high, low, low_miss < high_miss);
    }
    let span = 3 * reach - 1;
    let a = lamp_depth_at(at - span * axis);
    let b = lamp_depth_at(at + span * axis);
    if (abs(c - 0.5 * (a + b)) <= LIGHT_EDGE * c) {
        return (b - a) / f32(2 * span);
    }
    // A silhouette: the slope past the stair on the side that goes on from `at`.
    let q1 = lamp_depth_at(at - reach * axis);
    let q2 = lamp_depth_at(at + reach * axis);
    let toward_low = abs(q1 - c) < abs(q2 - c);
    let q = select(q2, q1, toward_low);
    let end = select(b, a, toward_low);
    if (max(abs(q - c), abs(end - q)) <= LIGHT_EDGE * c) {
        return select(end - q, q - end, toward_low) / f32(span - reach);
    }
    let gentler = select(high, low, abs(low) < abs(high));
    return select(gentler, 0.0, abs(gentler) > LIGHT_EDGE * c);
}

// One lamp's light on the surface the main pass left at the fragment, by the pool's falloff and
// fade with height, the night share, the film's brightness, what the fog leaves and how the surface faces the lamp, its
// normal estimated from the depth round the pixel. Its colour is the pool's. Screened into the
// light image; nothing over the sky.
@fragment
fn fs_modern_lamp_light(in: PoolVertexOutput) -> @location(0) vec4<f32> {
    // Derivatives first, before any branch: they need uniform control flow. `ray` is the
    // eye-relative point at view depth 1.
    let ray = in.ray / in.w;
    let ray_x = dpdx(ray);
    let ray_y = dpdy(ray);
    let here = vec2<i32>(in.clip_position.xy);
    let depth = lamp_depth_at(here);
    if (depth <= 0.0 || in.w <= 0.0 || lamp_over_blackout(here)) {
        discard;
    }
    let surface = ray * (camera.rotation_proj[3].z / depth);
    let d = surface - in.lamp;
    let r2 = dot(d.xz, d.xz) / (LIGHT_RADIUS * LIGHT_RADIUS);
    let drop = -d.y;
    if (r2 >= 1.0 || drop <= -LIGHT_ABOVE || drop >= POOL_FADE * POOL_DROP) {
        discard;
    }
    // The tangents of the plane through the point, from the ray's and the depth's slopes; `reach`
    // is two pixels past `edge_brush`'s stamps.
    let reach = i32(max(floor(modern.view.z / raster_columns() + 0.5), 1.0)) + 2;
    let along_x = ray_x * depth - ray * lamp_slope(here, vec2<i32>(1, 0), reach, depth);
    let along_y = ray_y * depth - ray * lamp_slope(here, vec2<i32>(0, 1), reach, depth);
    var n = normalize(cross(along_x, along_y));
    if (dot(n, ray) > 0.0) {
        n = -n;
    }
    let toward = normalize(in.lamp + vec3<f32>(0.0, LIGHT_LIFT, 0.0) - surface);
    let facing = mix(
        smoothstep(0.0, LIGHT_FACING, dot(n, toward)),
        1.0,
        smoothstep(LIGHT_FACING_NEAR, LIGHT_FACING_FAR, length(surface)),
    );
    let fall = (1.0 - r2) * (1.0 - r2);
    let fade = (1.0 - smoothstep(POOL_DROP, POOL_FADE * POOL_DROP, drop))
        * (1.0 - smoothstep(0.5 * LIGHT_ABOVE, LIGHT_ABOVE, -drop));
    let clear = 1.0 - modern_fog_amount(surface);
    let k = LIGHT_STRENGTH * fall * fade * facing * clear * modern.fill.w * modern.film.y;
    let own = modern_palette(i32(in.palette_index));
    let warm = 0.5 * own / max(max(own.r, max(own.g, own.b)), 1e-4) + 0.5 * POOL_WARM;
    // Grey in a grey film; `k` holds the brightness.
    let tint = film_fade(warm, 1.0);
    // Alpha carries the film's saturation to the apply pass, whose gain is warm.
    return vec4<f32>(min(tint * k, vec3<f32>(1.0)), modern.film.z);
}

// The modern look's ground shadow (`renderer/shadow.rs`): the main pass draws PLAYONE's shadow
// polygons into the plane only, a mask pass draws the masks below through these entry points, and
// `shadow.wgsl` darkens the colour under the softened mask. The mask's red is the shadow the main
// pass left showing, its blue the shadow's whole footprint, hidden or not, and its green marks the
// pixels of an actor that casts a shadow, which are never darkened (its own shadow flattened onto
// it reads as a smudge). Alpha marks visible blackouts for the lamp passes.
// The shadow channels hold the share of the shadow the fog leaves, so a far shadow fades with the
// ground under it.

// The box round every shadow fragment the mask pass shades, in target pixels, which the
// composite covers instead of the whole view: the bitwise complement of the least x and y, then
// one past the greatest x and y. Cleared to zero, it reads as empty until a fragment widens it.
// Binding 1: the mask passes' `vs_modern` reads `gouraud_corners` at binding 0.
@group(3) @binding(1) var<storage, read_write> shadow_box: array<atomic<u32>, 4>;

@fragment
fn fs_modern_shadow_mask(in: ModernVertexOutput) -> @location(0) vec4<f32> {
    let clear = 1.0 - modern_fog_amount(modern_surface_point(in));
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    // Each bound is read first and written only when the fragment widens it: an atomic write
    // per fragment contends across the rasteriser's threads (a third slower loop on lavapipe).
    let pixel = vec2<u32>(in.clip_position.xy);
    let bounds = vec4<u32>(~pixel, pixel + 1u);
    for (var i = 0u; i < 4u; i = i + 1u) {
        if (bounds[i] > atomicLoad(&shadow_box[i])) {
            atomicMax(&shadow_box[i], bounds[i]);
        }
    }
    return vec4<f32>(clear, 0.0, clear, 0.0);
}

// A caster's pixel (green), no soft shadow (red) where a draw covers it, and whether a backdrop
// covers the pixel (alpha). Each pipeline's write mask keeps the channels it sets.
@fragment
fn fs_modern_shadow_clear(in: ModernVertexOutput) -> @location(0) vec4<f32> {
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return vec4<f32>(0.0, 1.0, 0.0, select(0.0, 1.0, model.cel_blend.z != 0u));
}

// Zero in every channel: an instanced prop, which holds no disc, is no backdrop.
@fragment
fn fs_instanced_cover_clear() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0);
}

@fragment
fn fs_modern_blackout_mask(in: ModernVertexOutput) -> ModernDepthOutput {
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
    return ModernDepthOutput(vec4<f32>(0.0, 0.0, 0.0, 1.0), modern_over_depth(in));
}

// The modern look's OP_ANIMATE sprites (#1697, `pipeline/sprites.rs` `SpritePipelines`): each sprite is
// one quad (`sprite_atlas.rs` `quad_ir`) that samples its cel, the palette indices of the scene's
// atlas at the rectangle `sprite_cels[model.layer.w - 1]`. The 4x4 nearest texels are resolved to
// palette colours and coverage (index 0, or outside the cel, covers nothing) and filtered by hand
// with Gaussian weights, since an integer texture cannot be filtered: the colour, weighted by
// coverage, over `SPRITE_SOFT.x` texels, so the art upscales without hard texel steps; the
// coverage over the wider `SPRITE_SOFT.y`, then through `smoothstep(SPRITE_FEATHER)`, so the
// silhouette within the cel feathers over about a texel while solid art stays opaque. Fiery and
// white texels (`sprite_emissive`) take a little white, enough for white cores to clear the
// bloom's bright pass while most orange stays under it. No sun, sun shadow, detail or highlight
// touches the art; the fog does, then `modern_finish`, and the colour is laid over the scene
// premultiplied by the coverage. Near a frame switch a sprite fades its cel with the neighbouring
// frame's (#1718, `model.cel_blend`): both cels are filtered and their colour, glow and coverage
// mixed by the neighbour's weight before the white, fog and finish. The other looks keep
// `sprite_ir`'s run quads.
// Binding 1 is the shadow mask passes' `shadow_box`.
@group(3) @binding(2) var sprite_atlas: texture_2d<u32>;
// Each cel's rectangle in `sprite_atlas`: x, y of its top-left texel, then its width and height.
@group(3) @binding(3) var<storage, read> sprite_cels: array<vec4<u32>>;

// The Gaussian filters' standard deviations in cel texels: x the colour's, y the coverage's.
const SPRITE_SOFT: vec2<f32> = vec2<f32>(0.5, 0.7);
// The filtered coverage at which the silhouette starts to show and is fully opaque.
const SPRITE_FEATHER: vec2<f32> = vec2<f32>(0.25, 0.75);
// The share of white an emissive texel takes (`modern_emissive`).
const SPRITE_WHITE: f32 = 0.12;
// A texel counts as emissive from its chroma (fire) or its luma (a white core) between these.
const SPRITE_CHROMA: vec2<f32> = vec2<f32>(0.15, 0.45);
const SPRITE_LUMA: vec2<f32> = vec2<f32>(0.75, 0.90);
// The least coverage a fragment draws at: below it, it is discarded.
const SPRITE_MIN_ALPHA: f32 = 1.0 / 255.0;

struct SpriteVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) layer: u32,
    @location(1) @interpolate(flat) shape: u32,
    @location(2) @interpolate(perspective) eye_pos: vec3<f32>,
    // Across and down the cel, 0 to 1, 0 at its top-left corner.
    @location(3) @interpolate(perspective) uv: vec2<f32>,
};

@vertex
fn vs_modern_sprite(in: VertexInput) -> SpriteVertexOutput {
    let v = modern_vertex(in);
    var out: SpriteVertexOutput;
    out.clip_position = v.clip_position;
    out.layer = v.layer;
    out.shape = v.shape;
    out.eye_pos = v.eye_pos;
    out.uv = vec2<f32>(in.position.x + 0.5, 0.5 - in.position.y);
    return out;
}

// The palette index of texel `t` of `cel`, 0 outside it.
fn sprite_index(cel: vec4<u32>, t: vec2<i32>) -> u32 {
    if (any(t < vec2<i32>(0)) || t.x >= i32(cel.z) || t.y >= i32(cel.w)) {
        return 0u;
    }
    return textureLoad(sprite_atlas, vec2<i32>(cel.xy) + t, 0).r;
}

// How emissive a texel of colour `rgb` is, 0 to 1: the more of its chroma (fire) or its Rec. 709
// luma (a white core) past the thresholds, so mid-grey smoke takes none.
fn sprite_emissive(rgb: vec3<f32>) -> f32 {
    let chroma = max(max(rgb.r, rgb.g), rgb.b) - min(min(rgb.r, rgb.g), rgb.b);
    let luma = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    return max(
        smoothstep(SPRITE_CHROMA.x, SPRITE_CHROMA.y, chroma),
        smoothstep(SPRITE_LUMA.x, SPRITE_LUMA.y, luma),
    );
}

// The cel in slot `w - 1` of `sprite_cels`, or an empty one for `w` 0 or past the table.
fn sprite_slot_cel(w: u32) -> vec4<u32> {
    if (w == 0u || w > arrayLength(&sprite_cels)) {
        return vec4<u32>(0u);
    }
    return sprite_cels[w - 1u];
}

// The draw's cel, or an empty one for a draw that names none.
fn sprite_cel() -> vec4<u32> {
    return sprite_slot_cel(model.layer.w);
}

// The cel the draw fades with, or an empty one for no fade.
fn sprite_blend_cel() -> vec4<u32> {
    return sprite_slot_cel(model.cel_blend.x);
}

// One cel filtered at `uv`: the colour-filter sums of the covered texels' colour (`rgb`) and
// emissive share (`glow`) and their weight (`shown`), and the coverage filtered over the whole
// footprint (`cover`, 0 to 1, before the feather).
struct SpriteFilter {
    rgb: vec3<f32>,
    glow: f32,
    shown: f32,
    cover: f32,
};

fn sprite_filter(cel: vec4<u32>, uv: vec2<f32>) -> SpriteFilter {
    var f: SpriteFilter;
    if (cel.z == 0u || cel.w == 0u) {
        return f;
    }
    // `p` in texels, texel centres at whole numbers; the taps are the 4x4 centres round it.
    let p = clamp(uv, vec2<f32>(-1.0), vec2<f32>(2.0)) * vec2<f32>(cel.zw) - 0.5;
    let t0 = vec2<i32>(floor(p)) - 1;
    let k = vec2<f32>(-0.5) / (SPRITE_SOFT * SPRITE_SOFT);
    // The coverage's filtered and whole weights.
    var whole = 0.0;
    for (var i = 0; i < 16; i = i + 1) {
        let t = t0 + vec2<i32>(i & 3, i >> 2u);
        let d2 = dot(vec2<f32>(t) - p, vec2<f32>(t) - p);
        let w = exp(d2 * k);
        whole = whole + w.y;
        let index = sprite_index(cel, t);
        if (index != 0u) {
            let colour = modern_palette(i32(index));
            f.rgb = f.rgb + w.x * colour;
            f.glow = f.glow + w.x * sprite_emissive(colour);
            f.shown = f.shown + w.x;
            f.cover = f.cover + w.y;
        }
    }
    f.cover = f.cover / whole;
    return f;
}

// A sprite fragment's finished colour and, in `a`, its coverage, not yet premultiplied; `a` is 0
// off the art and where `uv` is not finite (lavapipe's clipper, as `fragment_index` notes).
fn sprite_colour(in: SpriteVertexOutput) -> vec4<f32> {
    if (is_non_finite(in.uv.x) || is_non_finite(in.uv.y)) {
        return vec4<f32>(0.0);
    }
    let drawn = sprite_filter(sprite_cel(), in.uv);
    var rgb = vec3<f32>(0.0);
    // The white the colour takes (`modern_emissive`).
    var white = 0.0;
    var cover = drawn.cover;
    let other = sprite_blend_cel();
    if (other.z == 0u || other.w == 0u) {
        if (drawn.shown <= 0.0) {
            return vec4<f32>(0.0);
        }
        rgb = drawn.rgb / drawn.shown;
        white = SPRITE_WHITE * drawn.glow / drawn.shown;
    } else {
        // Each cel's mean colour and glow, weighted by its share and its coverage.
        let next = sprite_filter(other, in.uv);
        let weight = bitcast<f32>(model.cel_blend.y);
        let a = select(0.0, (1.0 - weight) * drawn.cover, drawn.shown > 0.0);
        let b = select(0.0, weight * next.cover, next.shown > 0.0);
        if (a + b <= 0.0) {
            return vec4<f32>(0.0);
        }
        var glow = 0.0;
        if (a > 0.0) {
            rgb = a * drawn.rgb / drawn.shown;
            glow = a * drawn.glow / drawn.shown;
        }
        if (b > 0.0) {
            rgb = rgb + b * next.rgb / next.shown;
            glow = glow + b * next.glow / next.shown;
        }
        rgb = rgb / (a + b);
        white = SPRITE_WHITE * glow / (a + b);
        cover = mix(drawn.cover, next.cover, weight);
    }
    var colour = modern_emissive(rgb, white);
    colour = modern_atmosphere(colour, in.eye_pos, false);
    colour = modern_finish(colour, in.clip_position.xy);
    return vec4<f32>(colour, smoothstep(SPRITE_FEATHER.x, SPRITE_FEATHER.y, cover));
}

@fragment
fn fs_modern_sprite(in: SpriteVertexOutput) -> @location(0) vec4<f32> {
    let c = sprite_colour(in);
    if (c.a < SPRITE_MIN_ALPHA) {
        discard;
    }
    return vec4<f32>(c.rgb * c.a, c.a);
}

// The plane takes the drawn cel's nearest texel's index, or under a fade the neighbouring cel's
// where the drawn one's is 0: an integer target cannot blend, so a feathered fringe fragment
// writes the sprite's words whole.
@fragment
fn fs_modern_sprite_plane(in: SpriteVertexOutput) -> PlaneOutput {
    let c = sprite_colour(in);
    if (c.a < SPRITE_MIN_ALPHA) {
        discard;
    }
    let cel = sprite_cel();
    var index = sprite_index(cel, vec2<i32>(floor(in.uv * vec2<f32>(cel.zw))));
    let other = sprite_blend_cel();
    if (index == 0u) {
        index = sprite_index(other, vec2<i32>(floor(in.uv * vec2<f32>(other.zw))));
    }
    var out: PlaneOutput;
    out.color = vec4<f32>(c.rgb * c.a, c.a);
    out.plane = vec2<u32>((in.layer << 8u) | index, in.shape);
    return out;
}

// No shadow showing (the mask's red) where a sprite's art covers it.
@fragment
fn fs_modern_sprite_clear(in: SpriteVertexOutput) -> @location(0) vec4<f32> {
    if (sprite_colour(in).a < SPRITE_MIN_ALPHA) {
        discard;
    }
    return vec4<f32>(0.0, 1.0, 0.0, 0.0);
}

// The modern look's particle explosions (`particles/mod.rs`, `pipeline/actors.rs` `ParticlePipelines`):
// each explosion is lit 3D spheres of fire and smoke, one instanced icosphere (smooth normals,
// or each face's own for the faceted styles), drawn opaque in true depth, then additive spark
// streaks, depth-tested, writing no depth. Each
// sphere is textured by seeded 3D value noise taken at its normal, so a faceted sphere's facet
// takes one value. Fire emits along a heat ramp, limb-darkened, its white core past the bloom's
// bright pass; cooled fire turns to soot and smoke to a palette grey, both lit by the sun and the
// sky fill as `modern_colour` lights a facet (no cast shadow). The fog and `modern_finish` end
// both. Only the camera and palette groups are bound.

struct ParticleVertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // The sphere's eye-relative centre, then its radius.
    @location(2) centre_radius: vec4<f32>,
    // x: heat (fire) or grey (smoke); y: opacity (1: the spheres draw opaque); z: the
    // palette's fade; w: 1 to texture by the smooth sphere's normal, not the mesh's.
    @location(3) look: vec4<f32>,
    // x: the noise seed; y: 0 fire, 1 smoke; z: the plane's layer id; w: the smoke's palette
    // index.
    @location(4) info: vec4<u32>,
};

struct ParticleVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(perspective) eye_pos: vec3<f32>,
    @location(1) @interpolate(perspective) normal: vec3<f32>,
    @location(2) @interpolate(flat) look: vec4<f32>,
    @location(3) @interpolate(flat) info: vec4<u32>,
    @location(4) @interpolate(perspective) round: vec3<f32>,
};

@vertex
fn vs_modern_particle(in: ParticleVertexInput) -> ParticleVertexOutput {
    var out: ParticleVertexOutput;
    out.eye_pos = in.centre_radius.xyz + in.position * in.centre_radius.w;
    out.clip_position = camera.rotation_proj * vec4<f32>(out.eye_pos, 1.0);
    out.normal = in.normal;
    out.round = in.position;
    out.look = in.look;
    out.info = in.info;
    return out;
}

// A hash of the integer cell `c` under `seed`, in `0..1`.
fn particle_hash(c: vec3<i32>, seed: u32) -> f32 {
    var h = bitcast<u32>(c.x) * 747796405u + bitcast<u32>(c.y) * 2891336453u + bitcast<u32>(c.z) * 2654435769u + seed * 362437u;
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    h = h ^ (h >> 16u);
    return f32(h) * (1.0 / 4294967295.0);
}

// Value noise at `p` under `seed`, in `0..1`: the cell corners' hashes, smoothly interpolated.
fn particle_noise(p: vec3<f32>, seed: u32) -> f32 {
    let i = vec3<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let x00 = mix(particle_hash(i, seed), particle_hash(i + vec3<i32>(1, 0, 0), seed), u.x);
    let x10 = mix(particle_hash(i + vec3<i32>(0, 1, 0), seed), particle_hash(i + vec3<i32>(1, 1, 0), seed), u.x);
    let x01 = mix(particle_hash(i + vec3<i32>(0, 0, 1), seed), particle_hash(i + vec3<i32>(1, 0, 1), seed), u.x);
    let x11 = mix(particle_hash(i + vec3<i32>(0, 1, 1), seed), particle_hash(i + vec3<i32>(1, 1, 1), seed), u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// Three octaves of `particle_noise`, in `0..1`.
fn particle_texture(p: vec3<f32>, seed: u32) -> f32 {
    return 0.5 * particle_noise(p, seed) + 0.3 * particle_noise(p * 2.03 + 17.0, seed) + 0.2 * particle_noise(p * 4.1 + 31.0, seed);
}

// Fire's colour at heat `h`: dark red, orange, yellow, white (`fire_ramp` in `particles/mod.rs`).
fn particle_fire(h: f32) -> vec3<f32> {
    let x = clamp(h, 0.0, 1.0);
    if (x < 0.35) {
        return mix(vec3<f32>(0.25, 0.05, 0.02), vec3<f32>(0.9, 0.25, 0.04), x / 0.35);
    }
    if (x < 0.6) {
        return mix(vec3<f32>(0.9, 0.25, 0.04), vec3<f32>(1.0, 0.6, 0.1), (x - 0.35) / 0.25);
    }
    if (x < 0.8) {
        return mix(vec3<f32>(1.0, 0.6, 0.1), vec3<f32>(1.0, 0.88, 0.45), (x - 0.6) / 0.2);
    }
    return mix(vec3<f32>(1.0, 0.88, 0.45), vec3<f32>(1.0, 1.0, 0.95), (x - 0.8) / 0.2);
}

// A sphere fragment's finished colour, multiplied by its opacity, then the bloom mask: 1 for fire,
// 0 for smoke (spheres do not blend).
fn particle_colour(in: ParticleVertexOutput) -> vec4<f32> {
    let n = normalize(in.normal);
    let seed = in.info.x;
    let offset = vec3<f32>(f32(seed & 255u), f32((seed >> 8u) & 255u), f32((seed >> 16u) & 255u)) * 0.37;
    let tn = select(n, normalize(in.round), in.look.w > 0.5);
    let tex = smoothstep(0.25, 0.75, particle_texture(tn * 2.5 + offset, seed));
    let view = normalize(-in.eye_pos);
    let facing = max(dot(n, view), 0.0);
    let light = modern_light(n, true);
    var colour: vec3<f32>;
    if (in.info.y == 0u) {
        let heat = in.look.x;
        let glow = clamp(heat * 1.1 * (0.45 + 0.55 * facing) * (0.65 + 0.6 * tex), 0.0, 1.0);
        let emitted = film_light(particle_fire(glow));
        let soot = film_tone(vec3<f32>(0.30, 0.27, 0.25) * (0.7 + 0.6 * tex) * light);
        colour = mix(emitted, soot, clamp((0.45 - heat) / 0.35, 0.0, 1.0));
    } else {
        let grey = modern_palette(i32(in.info.w)) * (in.look.x / 0.45) * (0.75 + 0.5 * tex);
        colour = grey * light;
    }
    colour = modern_atmosphere(colour, in.eye_pos, false);
    colour = modern_finish(colour, in.clip_position.xy);
    return vec4<f32>(colour * in.look.y, bloom_mask(select(0.0, 1.0, in.info.y == 0u)));
}

@fragment
fn fs_modern_particle(in: ParticleVertexOutput) -> @location(0) vec4<f32> {
    return particle_colour(in);
}

@fragment
fn fs_modern_particle_plane(in: ParticleVertexOutput) -> PlaneOutput {
    var out: PlaneOutput;
    out.color = particle_colour(in);
    out.plane = vec2<u32>(in.info.z << 8u, 0u);
    return out;
}

// A smoke column's soft disc (`Smoke::Billboards` in `particles/mod.rs`): a quad facing the eye,
// `vertex_index` 0 to 3 as a strip, `SMOKE_CARD_SCALE` times the sphere's radius either way, read
// from the spheres' instance layout. Its fragments are a sphere's front half seen from the eye,
// lit as a smoke sphere is, its opacity falling to 0 at the rim and broken up by the sphere's
// noise; blended premultiplied over the scene, depth-tested, writing no depth.
struct SmokeCardOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(perspective) eye_pos: vec3<f32>,
    // -1 to 1 along the disc's right and up.
    @location(1) @interpolate(perspective) corner: vec2<f32>,
    @location(2) @interpolate(flat) look: vec4<f32>,
    @location(3) @interpolate(flat) info: vec4<u32>,
    // The disc's right, up and toward-the-eye axes.
    @location(4) @interpolate(flat) right: vec3<f32>,
    @location(5) @interpolate(flat) up: vec3<f32>,
    @location(6) @interpolate(flat) toward: vec3<f32>,
};

const SMOKE_CARD_SCALE: f32 = 1.5;

@vertex
fn vs_modern_smoke_card(
    @builtin(vertex_index) vertex_index: u32,
    @location(2) centre_radius: vec4<f32>,
    @location(3) look: vec4<f32>,
    @location(4) info: vec4<u32>,
) -> SmokeCardOutput {
    let centre = centre_radius.xyz;
    let toward = normalize(-centre);
    var right = cross(vec3<f32>(0.0, 1.0, 0.0), toward);
    if (dot(right, right) < 1e-8) {
        right = vec3<f32>(1.0, 0.0, 0.0);
    }
    right = normalize(right);
    let up = cross(toward, right);
    let corner = vec2<f32>(
        select(-1.0, 1.0, (vertex_index & 1u) != 0u),
        select(-1.0, 1.0, (vertex_index & 2u) != 0u),
    );
    let half = centre_radius.w * SMOKE_CARD_SCALE;
    var out: SmokeCardOutput;
    out.eye_pos = centre + (right * corner.x + up * corner.y) * half;
    out.clip_position = camera.rotation_proj * vec4<f32>(out.eye_pos, 1.0);
    out.corner = corner;
    out.look = look;
    out.info = info;
    out.right = right;
    out.up = up;
    out.toward = toward;
    return out;
}

// A smoke disc fragment's sphere height over the disc (0 at the rim) and its noise; discards
// outside the disc.
fn smoke_card_texture(in: SmokeCardOutput) -> vec2<f32> {
    let r2 = dot(in.corner, in.corner);
    if (r2 >= 1.0) {
        discard;
    }
    let depth = sqrt(1.0 - r2);
    let seed = in.info.x;
    let offset = vec3<f32>(f32(seed & 255u), f32((seed >> 8u) & 255u), f32((seed >> 16u) & 255u)) * 0.37;
    let tex = particle_texture(vec3<f32>(in.corner * 2.2, depth) + offset, seed);
    return vec2<f32>(depth, tex);
}

// The disc fragment's opacity, its noise `tex`.
fn smoke_card_alpha(in: SmokeCardOutput, tex: f32) -> f32 {
    let rim = smoothstep(0.0, 0.6, 1.0 - dot(in.corner, in.corner));
    return clamp(in.look.y * rim * smoothstep(0.2, 0.6, tex) * 1.4, 0.0, 1.0);
}

// A smoke disc fragment's finished colour, premultiplied by its opacity, and the opacity.
fn smoke_card_colour(in: SmokeCardOutput) -> vec4<f32> {
    let surface = smoke_card_texture(in);
    let depth = surface.x;
    let tex = surface.y;
    let n = normalize(in.right * in.corner.x + in.up * in.corner.y + in.toward * depth);
    let light = modern_light(n, true);
    let grey = modern_palette(i32(in.info.w)) * (in.look.x / 0.45) * (0.8 + 0.4 * tex);
    var colour = modern_atmosphere(grey * light, in.eye_pos, false);
    colour = modern_finish(colour, in.clip_position.xy);
    let alpha = smoke_card_alpha(in, tex);
    return vec4<f32>(colour * alpha, alpha);
}

// The disc fragment's opacity alone, for the ink mask: premultiplied-over blending adds
// overlapping discs up as the scene's colour does.
@fragment
fn fs_modern_smoke_card_cover(in: SmokeCardOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(smoke_card_alpha(in, smoke_card_texture(in).y));
}

@fragment
fn fs_modern_smoke_card(in: SmokeCardOutput) -> @location(0) vec4<f32> {
    return smoke_card_colour(in);
}

@fragment
fn fs_modern_smoke_card_plane(in: SmokeCardOutput) -> PlaneOutput {
    var out: PlaneOutput;
    out.color = smoke_card_colour(in);
    out.plane = vec2<u32>(0u);
    return out;
}

// A spinning rotor's blended triangles (`rotors.rs`): its smeared blades and blur disc, lit by the
// sun and fill on whichever face looks at the eye, premultiplied over the scene, depth-tested,
// writing no depth.
struct RotorOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(perspective) eye_pos: vec3<f32>,
    @location(1) @interpolate(perspective) radial: f32,
    @location(2) @interpolate(flat) normal: vec3<f32>,
    @location(3) @interpolate(perspective) alpha: f32,
    @location(4) @interpolate(flat) info: vec4<u32>,
};

@vertex
fn vs_modern_rotor(
    @location(0) position_alpha: vec4<f32>,
    @location(1) normal_radial: vec4<f32>,
    @location(2) info: vec4<u32>,
) -> RotorOutput {
    var out: RotorOutput;
    out.eye_pos = position_alpha.xyz;
    out.clip_position = camera.rotation_proj * vec4<f32>(out.eye_pos, 1.0);
    out.radial = normal_radial.w;
    out.normal = normal_radial.xyz;
    out.alpha = position_alpha.w;
    out.info = info;
    return out;
}

// A disc's opacity over its radius `t` (0 at the axis, 1 at the tips): a thin veil, denser at
// the hub and in a ring just inside the tips, where the blade ends sweep.
fn rotor_disc_profile(t: f32) -> f32 {
    let hub = 1.0 - smoothstep(0.0, 0.22, t);
    let tip = smoothstep(0.78, 0.94, t) * (1.0 - smoothstep(0.96, 1.0, t));
    let edge = 1.0 - smoothstep(0.95, 1.0, t);
    return (0.55 + 0.6 * tip + 0.5 * hub) * edge;
}

fn rotor_colour(in: RotorOutput) -> vec4<f32> {
    var n = normalize(in.normal);
    if (dot(n, -in.eye_pos) < 0.0) {
        n = -n;
    }
    let light = modern_light(n, false);
    var colour = modern_atmosphere(modern_palette(i32(in.info.x)) * light, in.eye_pos, false);
    colour = modern_finish(colour, in.clip_position.xy);
    var alpha = in.alpha;
    if (in.info.y == 1u) {
        alpha = alpha * rotor_disc_profile(in.radial);
    }
    alpha = clamp(alpha, 0.0, 1.0);
    return vec4<f32>(colour * alpha, alpha);
}

@fragment
fn fs_modern_rotor(in: RotorOutput) -> @location(0) vec4<f32> {
    return rotor_colour(in);
}

@fragment
fn fs_modern_rotor_plane(in: RotorOutput) -> PlaneOutput {
    var out: PlaneOutput;
    out.color = rotor_colour(in);
    out.plane = vec2<u32>(0u);
    return out;
}

struct SparkVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(perspective) eye_pos: vec3<f32>,
    // -1 to 1 across the streak.
    @location(1) @interpolate(perspective) across: f32,
    @location(2) @interpolate(flat) alpha: f32,
};

// A spark streak as a quad from its tail to its head, `vertex_index` 0 to 3 as a strip, a width
// across facing the eye and half a width past each end.
@vertex
fn vs_modern_spark(
    @builtin(vertex_index) vertex_index: u32,
    @location(0) from_width: vec4<f32>,
    @location(1) to_alpha: vec4<f32>,
) -> SparkVertexOutput {
    return spark_quad(vertex_index, from_width, to_alpha, 1.0);
}

// The spark's dark halo (`--sparks halo`): its quad `SPARK_HALO_WIDTH` times as wide.
@vertex
fn vs_modern_spark_halo(
    @builtin(vertex_index) vertex_index: u32,
    @location(0) from_width: vec4<f32>,
    @location(1) to_alpha: vec4<f32>,
) -> SparkVertexOutput {
    return spark_quad(vertex_index, from_width, to_alpha, SPARK_HALO_WIDTH);
}

const SPARK_HALO_WIDTH: f32 = 3.0;

fn spark_quad(
    vertex_index: u32,
    from_width: vec4<f32>,
    to_alpha: vec4<f32>,
    widen: f32,
) -> SparkVertexOutput {
    let tail = from_width.xyz;
    let head_at = to_alpha.xyz;
    let width = from_width.w * widen;
    var along = head_at - tail;
    if (dot(along, along) < 1e-12) {
        along = vec3<f32>(0.0, 1e-3, 0.0);
    }
    let dir = normalize(along);
    var side = cross(dir, normalize(0.5 * (tail + head_at)));
    if (dot(side, side) < 1e-12) {
        side = cross(dir, vec3<f32>(1.0, 0.0, 0.0));
    }
    side = normalize(side) * width;
    let head = (vertex_index & 2u) != 0u;
    let right = (vertex_index & 1u) != 0u;
    let end = select(tail - dir * 0.5 * width, head_at + dir * 0.5 * width, head);
    let across = select(-1.0, 1.0, right);
    var out: SparkVertexOutput;
    out.eye_pos = end + side * across;
    out.clip_position = camera.rotation_proj * vec4<f32>(out.eye_pos, 1.0);
    out.across = across;
    out.alpha = to_alpha.w;
    return out;
}

// A spark's light, added: hot yellow-white, fading across the streak and with the fog.
fn spark_colour(in: SparkVertexOutput) -> vec4<f32> {
    let k = max(1.0 - in.across * in.across, 0.0);
    let clear = 1.0 - modern_fog_amount(in.eye_pos);
    return vec4<f32>(film_light(vec3<f32>(1.0, 0.85, 0.5)) * in.alpha * k * clear, min(4.0 * in.alpha * k * clear, 1.0));
}

// A spark's coverage: 1 on the streak's axis, 0 at its edges, faded with the fog.
fn spark_cover(in: SparkVertexOutput) -> f32 {
    let k = max(1.0 - in.across * in.across, 0.0);
    return in.alpha * k * (1.0 - modern_fog_amount(in.eye_pos));
}

// `--sparks over`: premultiplied over, a white-hot core and a deep orange rim, at twice the
// added spark's coverage, so the spark hides what is behind it rather than lighting it.
fn spark_over_colour(in: SparkVertexOutput) -> vec4<f32> {
    let a = min(2.0 * spark_cover(in), 1.0);
    let core = max(1.0 - abs(in.across) * 3.0, 0.0);
    let rgb = mix(vec3<f32>(0.85, 0.24, 0.03), vec3<f32>(1.0, 0.97, 0.85), core);
    return vec4<f32>(film_light(rgb) * a, a);
}

// `--sparks halo`: the dark halo, drawn over what is there before the added core.
fn spark_halo_colour(in: SparkVertexOutput) -> vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 0.6 * spark_cover(in));
}

// `--sparks hot`: added, white-hot and twice as bright, so bloom's bright pass takes it.
fn spark_hot_colour(in: SparkVertexOutput) -> vec4<f32> {
    return vec4<f32>(film_light(vec3<f32>(2.0, 1.95, 1.8)) * spark_cover(in), min(4.0 * spark_cover(in), 1.0));
}

fn spark_plane(color: vec4<f32>) -> PlaneOutput {
    var out: PlaneOutput;
    out.color = color;
    out.plane = vec2<u32>(0u);
    return out;
}

@fragment
fn fs_modern_spark(in: SparkVertexOutput) -> @location(0) vec4<f32> {
    return spark_colour(in);
}

@fragment
fn fs_modern_spark_plane(in: SparkVertexOutput) -> PlaneOutput {
    return spark_plane(spark_colour(in));
}

@fragment
fn fs_modern_spark_over(in: SparkVertexOutput) -> @location(0) vec4<f32> {
    return spark_over_colour(in);
}

@fragment
fn fs_modern_spark_over_plane(in: SparkVertexOutput) -> PlaneOutput {
    return spark_plane(spark_over_colour(in));
}

@fragment
fn fs_modern_spark_halo(in: SparkVertexOutput) -> @location(0) vec4<f32> {
    return spark_halo_colour(in);
}

@fragment
fn fs_modern_spark_halo_plane(in: SparkVertexOutput) -> PlaneOutput {
    return spark_plane(spark_halo_colour(in));
}

@fragment
fn fs_modern_spark_hot(in: SparkVertexOutput) -> @location(0) vec4<f32> {
    return spark_hot_colour(in);
}

@fragment
fn fs_modern_spark_hot_plane(in: SparkVertexOutput) -> PlaneOutput {
    return spark_plane(spark_hot_colour(in));
}

// The tangent of the elevation of the last sky band edge, 256 / 14336 (sky.rs `LAST_EDGE`: edge
// 14 is the point 14336 out and 256 up): at or below it the sky is the horizon colour, or the far sea (`is_far_sea`).
const SKY_HORIZON_TAN: f32 = 0.017857143;

// The modern sky's colour on the Mode 13h raster at `ndc`, unfloored so the gradient is smooth at
// any output resolution. PLAYONE's band edge `j` is the point `1024 j` out and `2048 - 128 j` up,
// so a ray at elevation `t` (its tangent) lies on the continuous edge `j = 2048 / (1024 t + 128)`,
// and its colour is the blend of the palette entries either side of `224 + j`: the zenith colour
// straight up, `FOG_INDEX`'s colour at and below edge 14's elevation, with no seam where fogged
// land meets it, a low sun's glow included: the glow tints only the sky above that elevation. In
// a frame with an ocean the sky there is the far sea instead (`is_far_sea`). The
// elevation is tested first: the formula's denominator reaches zero at
// `t = -0.125`, where a clamp would turn steep downward rays zenith-coloured. The edges are the
// view's centre column's bands; under pitch PLAYONE's straight edges differ away from it. The sun
// is a soft glow of its colour (index 239), not a hard disc.
fn modern_sky(ndc: vec2<f32>) -> vec3<f32> {
    let horizon = modern_palette(FOG_INDEX);
    if (modern.sky_ray[0].w == 0.0) {
        return horizon;
    }
    let raster = vec2<f32>(
        (ndc.x + 1.0) * 0.5 / camera.line_half_ndc.x,
        (1.0 - ndc.y) * 0.5 / camera.line_half_ndc.y,
    );
    let ray = normalize(
        modern.sky_ray[0].xyz + raster.x * modern.sky_ray[1].xyz + raster.y * modern.sky_ray[2].xyz,
    );
    if (is_far_sea(ray)) {
        return modern_far_sea(ray);
    }
    return modern_sky_ray(ray);
}

// Whether the sky along the unit `ray` shows the sea: a frame with an ocean, at or below the last
// sky band edge, under which PLAYONE's sky fills with the ocean's colour (sky.rs
// `SKY_GROUND_INDEX`). Like PLAYONE's the edge is a straight line on screen, through the point
// straight ahead of the view's heading, not a circle of constant elevation.
fn is_far_sea(ray: vec3<f32>) -> bool {
    if (modern.sea.x == 0.0) {
        return false;
    }
    let column = 0.5 / camera.line_half_ndc.x;
    let row = 0.5 / camera.line_half_ndc.y;
    let ahead = modern.sky_ray[0].xz + column * modern.sky_ray[1].xz + row * modern.sky_ray[2].xz;
    let along = dot(ray.xz, ahead) / max(length(ahead), 1e-6);
    return ray.y <= SKY_HORIZON_TAN * max(along, 0.0);
}

// The sky's bloom mask at `ndc`: within the sun glow's outer angle, the share of the sun the
// clouds leave showing; 0 elsewhere.
fn sky_emits(ndc: vec2<f32>) -> f32 {
    if (modern.sky_ray[0].w == 0.0) { return 0.0; }
    let raster = vec2<f32>(
        (ndc.x + 1.0) * 0.5 / camera.line_half_ndc.x,
        (1.0 - ndc.y) * 0.5 / camera.line_half_ndc.y,
    );
    let ray = normalize(modern.sky_ray[0].xyz + raster.x * modern.sky_ray[1].xyz + raster.y * modern.sky_ray[2].xyz);
    if (dot(ray, modern.sun.xyz) <= modern.glow.y || is_far_sea(ray)) { return 0.0; }
    return 1.0 - modern_cloud_cover(modern_cloud_hit(ray));
}

// The modern sky's colour along the world-space unit `ray` (`modern_sky`), which water reflects.
fn modern_sky_ray(ray: vec3<f32>) -> vec3<f32> {
    return modern_sky_reflection(ray, true);
}

// `modern_sky_ray`, without the sun's glow unless `glow`.
fn modern_sky_reflection(ray: vec3<f32>, glow: bool) -> vec3<f32> {
    let horizon = modern_palette(FOG_INDEX);
    let ground = length(ray.xz);
    var colour = horizon;
    if (ray.y > SKY_HORIZON_TAN * ground) {
        var j = 0.0;
        if (ground > 0.0) {
            j = 2048.0 / (1024.0 * ray.y / ground + 128.0);
        }
        let s = 224.0 + clamp(j, 0.0, 14.0);
        let i0 = i32(floor(s));
        colour = mix(modern_palette(i0), modern_palette(min(i0 + 1, 255)), s - floor(s));
        if (glow) {
            let toward = smoothstep(modern.glow.y, modern.glow.x, dot(ray, modern.sun.xyz));
            colour = mix(colour, modern_palette(i32(SUN_INDEX)), toward * modern.glow.z);
        }
    }
    return modern_clouds(ray, modern_tod_sky(colour, ray));
}

// The cloud cover at world `xz` on the layer, 0 (clear) to 1 (thickest): three octaves of value
// noise from the base cell down, drifting with the film tick so a tick draws the same sky [I4].
fn modern_cloud_density(xz: vec2<f32>) -> f32 {
    let cell = modern.clouds.z;
    let p = xz + vec2<f32>(6.0, 2.0) * (modern.detail.z / 50.0);
    let n = 0.6 * detail_noise(p / cell) + 0.28 * detail_noise(p / (0.37 * cell) + vec2<f32>(17.0, 5.0))
        + 0.12 * detail_noise(p / (0.13 * cell) + vec2<f32>(3.0, 41.0));
    return smoothstep(0.12, 0.5, n);
}

// `sky` (the colour along the unit `ray`) behind the cloud layer, when the clouds are on: the ray
// meets the layer, and a cloud, white on its sunward side and grey where thick before the film's
// fades, fades into the
// horizon colour with distance so the horizon stays the fog's.
fn modern_clouds(ray: vec3<f32>, sky: vec3<f32>) -> vec3<f32> {
    let hit = modern_cloud_hit(ray);
    let d = hit.x;
    let t = hit.y;
    if (d == 0.0) {
        return sky;
    }
    let lit = mix(vec3<f32>(1.0, 0.99, 0.96), vec3<f32>(0.72, 0.75, 0.80), d * d);
    let sunward = pow(max(dot(ray, modern.sun.xyz), 0.0), 8.0);
    let c = mix(film_tone(min(lit + 0.15 * sunward, vec3<f32>(1.0))), modern_palette(FOG_INDEX), smoothstep(3000.0, 20000.0, t));
    return mix(sky, c, modern_cloud_cover(hit));
}

// Where the unit `ray` meets the cloud layer: the layer's density there, then the distance to it;
// (0, 0) when the clouds are off or the ray misses the layer.
fn modern_cloud_hit(ray: vec3<f32>) -> vec2<f32> {
    if (modern.clouds.x == 0.0 || ray.y <= 0.0) {
        return vec2<f32>(0.0);
    }
    let t = (modern.clouds.y - modern.eye.y) / ray.y;
    if (t <= 0.0) {
        return vec2<f32>(0.0);
    }
    return vec2<f32>(modern_cloud_density(modern.eye.xz + ray.xz * t), t);
}

// The share of the sky behind it the cloud layer hides at `hit` (`modern_cloud_hit`).
fn modern_cloud_cover(hit: vec2<f32>) -> f32 {
    return 0.9 * hit.x * (1.0 - smoothstep(6000.0, 30000.0, hit.y));
}

// The share of its colour a lit point at world position `world` keeps under the cloud layer: the
// layer's cover where the sun's ray from the point meets it, darkening by up to
// `modern.clouds.w`; 1 when the clouds are off.
fn modern_cloud_shadow(world: vec3<f32>) -> f32 {
    if (modern.clouds.x == 0.0) {
        return 1.0;
    }
    let q = world.xz + modern.sun.xz / max(modern.sun.y, 0.2) * (modern.clouds.y - world.y);
    return 1.0 - modern.clouds.w * modern_cloud_density(q);
}

@fragment
fn fs_sky_modern(in: SkyVertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(modern_finish(modern_sky(in.ndc), in.clip_position.xy), bloom_mask(sky_emits(in.ndc)));
}

// The plane keeps the parity sky's index (`fs_sky_plane`), so picking and the layer plane see it.
@fragment
fn fs_sky_modern_plane(in: SkyVertexOutput) -> PlaneOutput {
    var out: PlaneOutput;
    out.color = vec4<f32>(modern_finish(modern_sky(in.ndc), in.clip_position.xy), bloom_mask(sky_emits(in.ndc)));
    out.plane = vec2<u32>(sky_index(in.ndc), 0u);
    return out;
}

// The diagnostic look (`--look diagnostic`): each object in a colour of its own, outlined, over a
// world-space ground grid, drawn through entry points of its own beside the parity and modern
// ones, which keep their code. Viewer-only: never scored or stored (docs/SPEC.md [I3]). It reuses
// `modern_vertex`, so it draws unsnapped as the modern look does, culls as the parity look does,
// and its plane variants write
// the true index and shape word as `fs_modern_plane` does. It has no lighting, fog, grade or
// vignette. The colour key is docs/howto/render-a-film.md "See what each pixel is".

// `ModernVertexOutput` with the draw facts the colour key reads.
struct DiagnosticVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) @interpolate(perspective) eye_pos: vec3<f32>,
    @location(8) @interpolate(flat) normal: vec3<f32>,
    // The vertex's decal tie, nonzero for a decal.
    @location(9) @interpolate(flat) decal_tie: u32,
    @location(10) @interpolate(flat) scenery_class: u32,
    // Nonzero for a shadow draw (`ModelUniform` `layer.y`).
    @location(11) @interpolate(flat) shadow: u32,
    // 1 for an outline pass vertex.
    @location(12) @interpolate(flat) edge: u32,
    @location(13) disc: vec4<f32>,
};

struct DiagnosticEdgeVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(linear) shade: f32,
    @location(4) @interpolate(perspective) shade_w: f32,
    @location(5) @interpolate(perspective) w: f32,
    @location(6) @interpolate(flat) shape: u32,
    @location(7) @interpolate(perspective) eye_pos: vec3<f32>,
    @location(8) @interpolate(flat) normal: vec3<f32>,
    @location(9) @interpolate(flat) decal_tie: u32,
    @location(10) @interpolate(flat) scenery_class: u32,
    @location(11) @interpolate(flat) shadow: u32,
    @location(12) @interpolate(flat) edge: u32,
    @location(13) disc: vec4<f32>,
    @builtin(clip_distances) clip_distances: array<f32, 4>,
};

fn diagnostic_vertex(in: VertexInput) -> DiagnosticVertexOutput {
    let v = modern_vertex(in);
    var out: DiagnosticVertexOutput;
    out.clip_position = v.clip_position;
    out.palette_index = v.palette_index;
    out.light_level = v.light_level;
    out.layer = v.layer;
    out.shade = v.shade;
    out.shade_w = v.shade_w;
    out.w = v.w;
    out.shape = v.shape;
    out.eye_pos = v.eye_pos;
    out.normal = v.normal;
    // The diagnostic look has no light, so a `lit_line` keeps a line's own colour.
    if (lit_line(v)) {
        out.normal = vec3<f32>(0.0);
    }
    out.disc = v.disc;
    out.decal_tie = in.attr.w & 1u;
    out.scenery_class = in.attr.z;
    out.shadow = model.layer.y;
    out.edge = 0u;
    return out;
}

@vertex
fn vs_diagnostic(in: VertexInput) -> DiagnosticVertexOutput {
    return diagnostic_vertex(in);
}

// `vs_diagnostic` for the outline line lists, clipped as `vs_edge` clips them.
@vertex
fn vs_diagnostic_edge(in: VertexInput, @builtin(instance_index) instance: u32) -> DiagnosticEdgeVertexOutput {
    let v = diagnostic_vertex(in);
    var out: DiagnosticEdgeVertexOutput;
    out.clip_position = edge_brush(v.clip_position, instance);
    out.palette_index = v.palette_index;
    out.light_level = v.light_level;
    out.layer = v.layer;
    out.shade = v.shade;
    out.shade_w = v.shade_w;
    out.w = v.w;
    out.shape = v.shape;
    out.eye_pos = v.eye_pos;
    out.normal = v.normal;
    out.disc = v.disc;
    out.decal_tie = v.decal_tie;
    out.scenery_class = v.scenery_class;
    out.shadow = v.shadow;
    out.edge = 1u;
    let c = out.clip_position;
    let band = EDGE_CLIP_BAND * c.w;
    out.clip_distances = viewer_edge_clip(in, array<f32, 4>(band - c.x, band + c.x, band - c.y, band + c.y));
    return out;
}

// The layer ids the plane target carries (stunt-core frame.rs `LAYER_*`).
const LAYER_OCEAN: u32 = 1u;
const LAYER_TERRAIN: u32 = 2u;
const LAYER_PROP: u32 = 3u;
const LAYER_OVERLAY: u32 = 4u;

// The sky, ocean, terrain and grid colours, as 8-bit values over 255.
const DIAG_SKY: vec3<f32> = vec3<f32>(16.0, 16.0, 24.0) / 255.0;
const DIAG_OCEAN: vec3<f32> = vec3<f32>(40.0, 70.0, 140.0) / 255.0;
const DIAG_TERRAIN: vec3<f32> = vec3<f32>(110.0, 120.0, 110.0) / 255.0;
const DIAG_GRID: vec3<f32> = vec3<f32>(170.0, 200.0, 255.0) / 255.0;
// World-space grid spacings in metres: the world defines no terrain cell size.
const GRID_MINOR: f32 = 100.0;
const GRID_MAJOR: f32 = 1000.0;
// A flat world prop's share of terrain grey.
const DIAG_FLAT_PROP_GREY: f32 = 0.65;
// An outline's share of its object's colour.
const DIAG_EDGE: f32 = 0.25;
// A shadow's share of its actor's colour, and the share the hatch lines mix back.
const DIAG_SHADOW: f32 = 0.2;
const DIAG_HATCH: f32 = 0.3;
const DIAG_STRIPE: f32 = 0.35;

// The stable colour of key `k`: HSV with hue `fract(k * 0.618034)` (successive keys sit a golden
// ratio apart, so neighbours differ), saturation 0.6, value 1.
fn diagnostic_hue(k: u32) -> vec3<f32> {
    let h = fract(f32(k) * 0.618034);
    let rgb = clamp(abs(fract(vec3<f32>(h) + vec3<f32>(1.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0) - 1.0,
        vec3<f32>(0.0), vec3<f32>(1.0));
    return mix(vec3<f32>(1.0), rgb, 0.6);
}

// How much a grid line of spacing `spacing` covers a fragment at world x/z `world`, whose screen
// derivative is `fw`: about one pixel wide, faded out once a cell is only a few pixels across.
fn diagnostic_line(world: vec2<f32>, fw: vec2<f32>, spacing: f32) -> f32 {
    let d = abs(fract(world / spacing + 0.5) - 0.5) * spacing;
    let px = d / max(fw, vec2<f32>(1e-6));
    let line = 1.0 - clamp(min(px.x, px.y), 0.0, 1.0);
    return line * (1.0 - smoothstep(0.1 * spacing, 0.4 * spacing, max(fw.x, fw.y)));
}

// `colour` with the world grid over it: minor lines at 0.25, major at 0.5, toward `DIAG_GRID`.
fn diagnostic_grid(colour: vec3<f32>, world: vec2<f32>, fw: vec2<f32>) -> vec3<f32> {
    var rgb = mix(colour, DIAG_GRID, 0.25 * diagnostic_line(world, fw, GRID_MINOR));
    rgb = mix(rgb, DIAG_GRID, 0.5 * diagnostic_line(world, fw, GRID_MAJOR));
    return rgb;
}

// The colour a fragment's object has, before facing, stripes, hatching or the grid: white for the
// overlay, ocean or terrain blue and grey, an actor's or sprite's by its layer, a prop's by its
// shape word (a world prop's from its vertex, `VertexInput::prop_shape`).
fn diagnostic_object(in: DiagnosticVertexOutput) -> vec3<f32> {
    if (in.layer == LAYER_OVERLAY) {
        return vec3<f32>(1.0);
    }
    if (in.layer == LAYER_OCEAN) {
        return DIAG_OCEAN;
    }
    if (in.layer == LAYER_TERRAIN) {
        return DIAG_TERRAIN;
    }
    if (in.layer == LAYER_PROP) {
        return diagnostic_hue(in.shape);
    }
    return diagnostic_hue(in.layer);
}

// `modern_shade` for a diagnostic fragment: the unrounded palette index, in perspective for a
// shape of ours, with its lavapipe guard.
fn diagnostic_shade(in: DiagnosticVertexOutput) -> f32 {
    var shade = in.shade;
    if ((model.cel_blend.w & 1u) != 0u) {
        shade = in.shade_w / in.w;
    }
    if (is_non_finite(shade)) {
        let screen_linear = in.shade_w / in.w;
        if (is_non_finite(screen_linear)) {
            return f32(in.palette_index);
        }
        shade = screen_linear;
    }
    return clamp(shade, 0.0, 255.0);
}

fn diagnostic_colour(in: DiagnosticVertexOutput) -> vec3<f32> {
    // The gridded layers key the grid and `facing` on the point the pixel shows, not the
    // interpolated `eye_pos` (`modern_surface_point`); the other layers keep `eye_pos`.
    let gridded = in.layer == LAYER_OCEAN || in.layer == LAYER_TERRAIN
        || (in.layer == LAYER_PROP && in.scenery_class == SCENERY_PROP
            && abs(in.normal.y) > 0.95 && in.decal_tie == 0u);
    let surface = modern_surface_point(modern_diagnostic_input(in));
    var seen = in.eye_pos;
    if (gridded) {
        seen = surface;
    }
    // Derivatives first, before any branch (uniform control flow).
    let world = seen.xz + modern.eye.xz;
    let fw = fwidth(world);
    let object = diagnostic_object(in);
    if (in.edge != 0u) {
        return DIAG_EDGE * object;
    }
    // Raw page pixels scale with the page: a 640-wide view draws each base-page (320-wide)
    // pixel as 2x2, so the hatch and the stripes divide by the page's scale (`1` at one page
    // pixel to a raster column or fewer; `raster_columns`, wider than 320 on a wide page).
    let s = max(modern.view.z / raster_columns(), 1.0);
    let pixel = vec2<u32>(in.clip_position.xy / s);
    if (in.shadow != 0u) {
        var shadow = DIAG_SHADOW * object;
        if (pixel.x % 6u == 0u || pixel.y % 6u == 0u) {
            shadow = mix(shadow, object, DIAG_HATCH);
        }
        return shadow;
    }
    if (in.layer == LAYER_OVERLAY) {
        return object;
    }
    var facing: f32;
    if (dot(in.normal, in.normal) > 0.0) {
        facing = 0.55 + 0.45 * abs(dot(in.normal, normalize(-seen)));
    } else {
        let luma = dot(modern_palette(i32(round(diagnostic_shade(in)))), vec3<f32>(0.299, 0.587, 0.114));
        facing = min(0.45 + 0.75 * luma, 1.2);
    }
    var rgb = object * facing;
    if (in.layer == LAYER_PROP && gridded) {
        rgb = mix(rgb, DIAG_TERRAIN * facing, DIAG_FLAT_PROP_GREY);
    }
    if (gridded) {
        rgb = diagnostic_grid(rgb, world, fw);
    }
    if (in.decal_tie != 0u && ((pixel.x + pixel.y) / 4u) % 2u == 0u) {
        rgb = mix(rgb, vec3<f32>(1.0), DIAG_STRIPE);
    }
    return rgb;
}

@fragment
fn fs_diagnostic(in: DiagnosticVertexOutput) -> @location(0) vec4<f32> {
    let colour = vec4<f32>(diagnostic_colour(in), 1.0);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return colour;
}

@fragment
fn fs_diagnostic_plane(in: DiagnosticVertexOutput) -> PlaneOutput {
    var out: PlaneOutput;
    let index = u32(floor(diagnostic_shade(in) + 0.5));
    out.color = vec4<f32>(diagnostic_colour(in), 1.0);
    out.plane = vec2<u32>((in.layer << 8u) | index, in.shape);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

// The `ModernVertexOutput` `modern_surface_point` reads, rebuilt from `in`.
fn modern_diagnostic_input(in: DiagnosticVertexOutput) -> ModernVertexOutput {
    var m: ModernVertexOutput;
    m.clip_position = in.clip_position;
    m.palette_index = in.palette_index;
    m.light_level = in.light_level;
    m.layer = in.layer;
    m.shade = in.shade;
    m.shade_w = in.shade_w;
    m.w = in.w;
    m.shape = in.shape;
    m.eye_pos = in.eye_pos;
    m.normal = in.normal;
    m.disc = in.disc;
    return m;
}

// `fs_modern` and `fs_diagnostic` and their plane variants for terrain, which takes its depth
// from its own plane as `fs_terrain` does (the `vs_terrain` vertex stage serves every look).
fn modern_terrain_input(in: TerrainVertexOutput) -> ModernVertexOutput {
    var m: ModernVertexOutput;
    m.clip_position = in.clip_position;
    m.palette_index = in.palette_index;
    m.light_level = in.light_level;
    m.layer = in.layer;
    m.shade = in.shade;
    m.shade_w = in.shade_w;
    m.w = in.w;
    m.shape = in.shape;
    m.eye_pos = in.eye_pos;
    m.normal = in.normal;
    if (dot(in.normal, in.normal) > 0.0) {
        m.normal = normalize(in.normal);
    }
    m.disc = in.disc;
    m.facet = in.facet;
    if (in.tie_class_shadow.w != 0u) {
        m.true_colour = unpack4x8unorm(in.tie_class_shadow.w);
    }
    return m;
}

fn diagnostic_terrain_input(in: TerrainVertexOutput) -> DiagnosticVertexOutput {
    var d: DiagnosticVertexOutput;
    d.clip_position = in.clip_position;
    d.palette_index = in.palette_index;
    d.light_level = in.light_level;
    d.layer = in.layer;
    d.shade = in.shade;
    d.shade_w = in.shade_w;
    d.w = in.w;
    d.shape = in.shape;
    d.eye_pos = in.eye_pos;
    // As `diagnostic_vertex`: no normal for a `lit_line`.
    d.normal = in.normal;
    if (dot(in.facet, in.facet) == 0.0) {
        d.normal = vec3<f32>(0.0);
    }
    d.decal_tie = in.tie_class_shadow.x;
    d.scenery_class = in.tie_class_shadow.y;
    d.shadow = in.tie_class_shadow.z;
    d.edge = 0u;
    d.disc = in.disc;
    return d;
}

@fragment
fn fs_modern_terrain(in: TerrainVertexOutput) -> TerrainOutput {
    let m = modern_terrain_input(in);
    var out: TerrainOutput;
    out.color = modern_colour(m, modern_shade(m));
    out.depth = terrain_depth(in);
    if (modern_outside_sphere(in.disc, in.palette_index)) {
        discard;
    }
    return out;
}

@fragment
fn fs_modern_terrain_plane(in: TerrainVertexOutput) -> TerrainPlaneOutput {
    let m = modern_terrain_input(in);
    var out: TerrainPlaneOutput;
    let index = fragment_index(terrain_input(in));
    out.color = modern_colour(m, modern_shade(m));
    out.plane = vec2<u32>((in.layer << 8u) | index, in.shape);
    out.depth = terrain_depth(in);
    if (modern_outside_sphere(in.disc, in.palette_index)) {
        discard;
    }
    return out;
}

@fragment
fn fs_diagnostic_terrain(in: TerrainVertexOutput) -> TerrainOutput {
    var out: TerrainOutput;
    out.color = vec4<f32>(diagnostic_colour(diagnostic_terrain_input(in)), 1.0);
    out.depth = terrain_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

@fragment
fn fs_diagnostic_terrain_plane(in: TerrainVertexOutput) -> TerrainPlaneOutput {
    var out: TerrainPlaneOutput;
    let index = fragment_index(terrain_input(in));
    out.color = vec4<f32>(diagnostic_colour(diagnostic_terrain_input(in)), 1.0);
    out.plane = vec2<u32>((in.layer << 8u) | index, in.shape);
    out.depth = terrain_depth(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
    return out;
}

@fragment
fn fs_sky_diagnostic(in: SkyVertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(DIAG_SKY, 1.0);
}

// The plane keeps the parity sky's index, as `fs_sky_modern_plane` does.
@fragment
fn fs_sky_diagnostic_plane(in: SkyVertexOutput) -> PlaneOutput {
    var out: PlaneOutput;
    out.color = vec4<f32>(DIAG_SKY, 1.0);
    out.plane = vec2<u32>(sky_index(in.ndc), 0u);
    return out;
}

// The modern look's ambient occlusion (`--ambient-occlusion`, `renderer/occlusion.rs`): the
// horizon search of Jimenez and others, "Practical Realtime Strategies for Accurate Indirect
// Occlusion" (2016), over the depth and facet normals of the opaque scene.
// The share of the sky fill a facet that sees no sky loses.
const OCCLUSION_STRENGTH: f32 = 0.6;
// The farthest the search reaches, as a share of the view's height, so it stays bounded up close.
const OCCLUSION_REACH: f32 = 0.2;
// The page pixels across one texel of the occlusion images, which are half the page's size each
// way: at full size the passes and the main pass's lookup cost about 8 to 11 ms a frame at 1920x1080
// on an RTX 4070 in Chrome.
const OCCLUSION_SCALE: f32 = 2.0;
// The radius in pixels at and below which there is no occlusion, and from which it is full.
const OCCLUSION_FADE: vec2<f32> = vec2<f32>(2.0, 8.0);
// How far, as a share of the expected depth, a texel may lie from the facet and still be on it,
// and the least cosine between its normal and the facet's.
const OCCLUSION_MATCH: f32 = 0.0005;
const OCCLUSION_MATCH_NORMAL: f32 = 0.99;
// Directions searched either way, and depth reads each way.
const OCCLUSION_SLICES: i32 = 3;
const OCCLUSION_STEPS: i32 = 4;

// The openness image, read by the main pass, and the depth and normals it was found from.
@group(0) @binding(6) var openness_map: texture_2d<f32>;
@group(0) @binding(7) var occlusion_depth: texture_depth_2d;
@group(0) @binding(8) var occlusion_normals: texture_2d<f32>;

struct OcclusionVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) facet: vec3<f32>,
};

// A line, a disc, a sphere, a block and a ground shadow occlude nothing (each vertex sent
// outside the clip volume).
fn occlusion_vertex(in: VertexInput) -> OcclusionVertexOutput {
    var out: OcclusionVertexOutput;
    let flags = in.attr.y;
    if ((flags & FLAG_LINE) != 0u || (flags & FLAG_DISC) != 0u || model.layer.y != 0u) {
        out.clip_position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
        return out;
    }
    let v = modern_vertex(in);
    out.clip_position = v.clip_position;
    out.facet = v.facet;
    return out;
}

@vertex
fn vs_occlusion_depth(in: VertexInput) -> OcclusionVertexOutput {
    return occlusion_vertex(in);
}

// `vs_occlusion_depth` for a shared mesh's vertex, one instance a copy.
@vertex
fn vs_occlusion_depth_instanced(v: SharedVertexInput, @builtin(instance_index) instance: u32) -> OcclusionVertexOutput {
    return occlusion_vertex(placed_input(v, prop_instances[instance]));
}

// The facet's normal, `0.5 + 0.5 * n`, with alpha 1; alpha 0 where there is no facet. A facet's
// side toward the eye is settled by the reader.
@fragment
fn fs_occlusion_depth(in: OcclusionVertexOutput) -> @location(0) vec4<f32> {
    let has_facet = select(0.0, 1.0, dot(in.facet, in.facet) > 0.0);
    return vec4<f32>(0.5 + 0.5 * in.facet, has_facet);
}

@vertex
fn vs_occlusion_search(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((vertex_index << 1u) & 2u), f32(vertex_index & 2u));
    return vec4<f32>(2.0 * corner - 1.0, 0.0, 1.0);
}

// The projection's `w` row: its dot with an eye-relative point is that point's view depth; zero
// for a parallel view.
fn view_depth_row() -> vec3<f32> {
    return vec3<f32>(camera.rotation_proj[0][3], camera.rotation_proj[1][3], camera.rotation_proj[2][3]);
}

// The eye-relative ray through the target pixel position `at`, scaled to a view depth of 1.
fn occlusion_ray(at: vec2<f32>) -> vec3<f32> {
    let ndc = vec2<f32>(
        2.0 * (at.x - modern.view.x) / modern.view.z - 1.0,
        1.0 - 2.0 * (at.y - modern.view.y) / modern.view.w,
    );
    let ray = pixel_ray(ndc);
    return ray / dot(view_depth_row(), ray);
}

// The page position the middle of the texel `at` of an occlusion image shows.
fn occlusion_centre(at: vec2<i32>) -> vec2<f32> {
    return OCCLUSION_SCALE * (vec2<f32>(at) + 0.5);
}

// Whether the texel `at` lies in the view rectangle.
fn occlusion_in_view(at: vec2<i32>) -> bool {
    let p = occlusion_centre(at);
    return all(p >= modern.view.xy) && all(p < modern.view.xy + modern.view.zw);
}

// The eye-relative point the depth texel `at` shows, `w` 0 where it shows nothing. Depth is
// `near / view depth` (ADR 0054).
fn occlusion_point(at: vec2<i32>) -> vec4<f32> {
    let depth = textureLoad(occlusion_depth, at, 0);
    if (depth <= 0.0) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(occlusion_ray(occlusion_centre(at)) * (camera.rotation_proj[3][2] / depth), 1.0);
}

// Whether the texel `at` shows the plane of unit normal `n`, `plane` its points' dot with `n`.
fn occlusion_on_plane(at: vec2<i32>, n: vec3<f32>, plane: f32) -> bool {
    let stored = textureLoad(occlusion_normals, at, 0);
    if (stored.a < 0.5 || abs(dot(2.0 * stored.xyz - 1.0, n)) < OCCLUSION_MATCH_NORMAL) {
        return false;
    }
    let facing = dot(n, occlusion_ray(occlusion_centre(at)));
    if (facing == 0.0 || plane / facing <= 0.0) {
        return false;
    }
    // The ray has a view depth of 1, so `plane / facing` is the plane's view depth here.
    let expected = camera.rotation_proj[3][2] * facing / plane;
    return abs(textureLoad(occlusion_depth, at, 0) - expected) <= OCCLUSION_MATCH * expected;
}

// A 4x4 ordered pattern's value at `at`, in `0..1`: it turns the directions and shifts the
// steps, and `fs_occlusion_average`'s 4x4 average takes it out again. It depends on the pixel alone.
fn occlusion_pattern(at: vec2<i32>) -> f32 {
    let x = u32(at.x) & 3u;
    let y = u32(at.y) & 3u;
    let low = ((x ^ y) & 1u) * 2u + (y & 1u);
    let high = (((x ^ y) >> 1u) & 1u) * 2u + ((y >> 1u) & 1u);
    return (f32(low * 4u + high) + 0.5) / 16.0;
}

// The share of the hemisphere's sky light, weighted by the cosine, the facet at this pixel
// takes past what stands round it; 1 on a lone plane.
@fragment
fn fs_occlusion_search(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let at = vec2<i32>(position.xy);
    let here = occlusion_centre(at);
    let centre = occlusion_point(at);
    let stored = textureLoad(occlusion_normals, at, 0);
    let w_row = view_depth_row();
    if (centre.w == 0.0 || stored.a < 0.5 || modern.raster.w <= 0.0 || dot(w_row, w_row) == 0.0) {
        return vec4<f32>(1.0);
    }
    let p = centre.xyz;
    var n = normalize(2.0 * stored.xyz - 1.0);
    if (dot(n, p) > 0.0) {
        n = -n;
    }
    let radius = modern.raster.w;
    let depth = dot(w_row, p);
    // The radius in pixels down the view at this depth.
    let row_y = vec3<f32>(camera.rotation_proj[0][1], camera.rotation_proj[1][1], camera.rotation_proj[2][1]);
    let pixels = min(radius * length(row_y) * 0.5 * modern.view.w / depth, OCCLUSION_REACH * modern.view.w);
    let fade = clamp((pixels - OCCLUSION_FADE.x) / (OCCLUSION_FADE.y - OCCLUSION_FADE.x), 0.0, 1.0);
    if (fade <= 0.0) {
        return vec4<f32>(1.0);
    }
    let v = -normalize(p);
    let turn = occlusion_pattern(at);
    let shift = occlusion_pattern(vec2<i32>(at.y + 1, at.x + 2));
    var seen = 0.0;
    var whole = 0.0;
    for (var slice = 0; slice < OCCLUSION_SLICES; slice = slice + 1) {
        let angle = (f32(slice) + turn) * 3.14159265 / f32(OCCLUSION_SLICES);
        let step = vec2<f32>(cos(angle), sin(angle));
        // The slice's direction, at right angles to the view vector, and the normal in the
        // slice's plane.
        let along = occlusion_ray(here + step) * depth - p;
        let tangent = normalize(along - v * dot(along, v));
        let axis = normalize(cross(tangent, v));
        let projected = n - axis * dot(n, axis);
        let len = length(projected);
        if (len < 1e-4) {
            continue;
        }
        let cos_n = clamp(dot(projected, v) / len, -1.0, 1.0);
        let gamma = select(-1.0, 1.0, dot(tangent, projected) >= 0.0) * acos(cos_n);
        var arcs = 0.0;
        for (var side = 0; side < 2; side = side + 1) {
            let way = select(-1.0, 1.0, side == 0);
            // The horizon of the facet itself, where nothing rises above it.
            let flat_horizon = cos(gamma + way * 1.57079633);
            var horizon = flat_horizon;
            for (var k = 0; k < OCCLUSION_STEPS; k = k + 1) {
                let t = (f32(k) + shift) / f32(OCCLUSION_STEPS);
                let reach = max(t * t * pixels / OCCLUSION_SCALE, 1.0);
                let texel = vec2<i32>(floor(position.xy + way * step * reach));
                if (!occlusion_in_view(texel)) {
                    continue;
                }
                let other = occlusion_point(texel);
                if (other.w == 0.0) {
                    continue;
                }
                let delta = other.xyz - p;
                // What lies on the facet's own plane hides no sky; the depth's rounding would
                // otherwise ripple a level plane.
                if (dot(delta, n) <= OCCLUSION_MATCH * depth) {
                    continue;
                }
                let distance = length(delta);
                // Whole within half the radius and nothing beyond it, so a thing high over far
                // ground leaves no halo.
                let weight = clamp(2.0 * (radius - distance) / radius, 0.0, 1.0);
                let rise = mix(flat_horizon, dot(delta / max(distance, 1e-6), v), weight);
                horizon = max(horizon, rise);
            }
            let limit = acos(clamp(horizon, -1.0, 1.0));
            let h = gamma + clamp(way * limit - gamma, -1.57079633, 1.57079633);
            arcs = arcs + 0.25 * (cos_n + 2.0 * h * sin(gamma) - cos(2.0 * h - gamma));
        }
        seen = seen + len * arcs;
        // What the same slice takes with nothing above the facet.
        whole = whole + len * (cos_n + gamma * sin(gamma));
    }
    if (whole <= 1e-4) {
        return vec4<f32>(1.0);
    }
    // A little over, so rounding does not darken an open facet.
    let open = clamp(seen / whole + 1.0 / 255.0, 0.0, 1.0);
    return vec4<f32>(mix(1.0, open, fade));
}

// The search's result averaged over the 4x4 texels round each one that lie on its own facet,
// which takes its ordered pattern out; 1 where there is no facet.
@fragment
fn fs_occlusion_average(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let here = vec2<i32>(position.xy);
    let centre = occlusion_point(here);
    let stored = textureLoad(occlusion_normals, here, 0);
    if (centre.w == 0.0 || stored.a < 0.5 || modern.raster.w <= 0.0) {
        return vec4<f32>(1.0);
    }
    let n = normalize(2.0 * stored.xyz - 1.0);
    let plane = dot(n, centre.xyz);
    var sum = 0.0;
    var count = 0.0;
    for (var j = -1; j < 3; j = j + 1) {
        for (var i = -1; i < 3; i = i + 1) {
            let at = here + vec2<i32>(i, j);
            if (occlusion_in_view(at) && occlusion_on_plane(at, n, plane)) {
                sum = sum + textureLoad(openness_map, at, 0).r;
                count = count + 1.0;
            }
        }
    }
    if (count == 0.0) {
        return textureLoad(openness_map, here, 0);
    }
    return vec4<f32>(sum / count);
}

// The share of its sky the fragment `in`'s facet sees: the averaged openness of the four texels
// round the pixel that lie on that facet, weighted by nearness; 1 with occlusion off, where there
// is no facet, and where none of them lies on it. A `lit_line` reads its face's.
fn modern_openness(in: ModernVertexOutput) -> f32 {
    var n = in.facet;
    if (lit_line(in)) {
        n = normalize(in.normal);
    }
    if (modern.raster.w <= 0.0 || dot(n, n) == 0.0) {
        return 1.0;
    }
    if (dot(n, in.eye_pos) > 0.0) {
        n = -n;
    }
    let plane = dot(n, in.eye_pos);
    let between = in.clip_position.xy / OCCLUSION_SCALE - 0.5;
    let base = vec2<i32>(floor(between));
    let part = between - floor(between);
    var sum = 0.0;
    var total = 0.0;
    for (var j = 0; j < 2; j = j + 1) {
        for (var i = 0; i < 2; i = i + 1) {
            let at = base + vec2<i32>(i, j);
            if (!occlusion_in_view(at) || !occlusion_on_plane(at, n, plane)) {
                continue;
            }
            let weight = select(1.0 - part.x, part.x, i == 1) * select(1.0 - part.y, part.y, j == 1);
            sum = sum + weight * textureLoad(openness_map, at, 0).r;
            total = total + weight;
        }
    }
    if (total <= 0.0) {
        return 1.0;
    }
    return sum / total;
}

// The decal depth draw (`RenderPipelines::decal_depth_pipeline`, ADR 0080): each decal's depth
// alone, pushed away from the eye by the `[I5]` bias, before the decal pass. A base under the
// decal is nearer than the pushed depth and stays; where the decal overhangs its base or has none,
// it then hides what is drawn later behind it. Each look places the vertex as its colour draw does.

// `clip` for the decal depth draw. A widened line quad does not lie in its face, and its own
// depth would hide a later decal in the face's plane beside the line. So an outline corner takes
// the farthest depth of the triangle its edge bounds. A line that bounds no face (a ZLINETO, a
// lamp) writes no depth.
fn decal_depth_clip(in: VertexInput, clip: vec4<f32>) -> vec4<f32> {
    if ((in.attr.y & FLAG_LINE) == 0u) {
        return clip;
    }
    if (all(in.apex.xyz == in.position)) {
        return vec4<f32>(0.0);
    }
    // Depth is reversed, so smaller is farther.
    var far = 1.0;
    let points = array<vec3<f32>, 3>(in.position, in.position + in.normal, in.apex.xyz);
    for (var k = 0u; k < 3u; k++) {
        let p = camera.rotation_proj * (model.model_matrix * vec4<f32>(points[k], 1.0));
        if (p.w > 0.0) {
            far = min(far, p.z / p.w);
        }
    }
    return vec4<f32>(clip.xy, far * clip.w, clip.w);
}

@vertex
fn vs_decal_depth(in: VertexInput) -> VertexOutput {
    var out = vertex_output(in);
    out.clip_position = decal_depth_clip(in, out.clip_position);
    return out;
}

// Discards what `fs_main` discards: outside a walked Gouraud polygon's span, or off a disc.
@fragment
fn fs_decal_depth(in: VertexOutput) {
    _ = drawn_index(in);
    if (outside_sphere(in.disc)) {
        discard;
    }
}

@vertex
fn vs_modern_decal_depth(in: VertexInput) -> ModernVertexOutput {
    var out = modern_lamp_vertex(in);
    out.clip_position = decal_depth_clip(in, out.clip_position);
    return out;
}

@fragment
fn fs_modern_decal_depth(in: ModernVertexOutput) {
    // Also the ground outlines' and the cel ink's depth draws. An outline the colour pass drops writes no depth,
    // a decal node's (among its triangles) or a ground one.
    if (modern_outside_sphere(in.disc, in.palette_index)
        || is_dropped_outline(in.disc, in.clip_position.xy, in.gloss)) {
        discard;
    }
}

@vertex
fn vs_diagnostic_decal_depth(in: VertexInput) -> DiagnosticVertexOutput {
    var out = diagnostic_vertex(in);
    out.clip_position = decal_depth_clip(in, out.clip_position);
    return out;
}

@fragment
fn fs_diagnostic_decal_depth(in: DiagnosticVertexOutput) {
    if (outside_sphere(in.disc)) {
        discard;
    }
}
