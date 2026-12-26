//! Bounded sculpture geometry, software rasterization and material simulation.
//! Use the constructors to keep vertex indices and parallel buffers consistent.

use serde_json::Value;
use std::{f64::consts::PI, fmt::Write};

/// Maximum vertices after flattening scene instances.
pub const SCULPTURE_MAX_VERTICES: usize = 16_000;
/// Maximum faces per sculpture.
pub const SCULPTURE_MAX_TRIANGLES: usize = 20_000;
/// Local file size limit before decoding.
pub const SCULPTURE_MAX_FILE_BYTES: usize = 8 * 1024 * 1024;
/// Maximum decoded image area.
pub const SCULPTURE_MAX_IMAGE_PIXELS: usize = 4_000_000;
/// Maximum size of a vector silhouette.
pub const SCULPTURE_MAX_SVG_BYTES: usize = 128_000;

/// Use a fallback for missing or non-finite values and bound finite inputs.
pub fn sculpture_number(value: Option<f64>, fallback: f64, min: f64, max: f64) -> f64 {
    value
        .filter(|v| v.is_finite())
        .map_or(fallback, |v| v.min(max).max(min))
}

/// Mesh data before centering and normalization.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SculptureGeometryInput {
    /// Interleaved object-space XYZ coordinates.
    pub positions: Vec<f32>,
    /// Triangle indices, defaulting to consecutive vertices.
    pub triangles: Option<Vec<u32>>,
    /// Optional XYZ normals, one per vertex.
    pub normals: Option<Vec<f32>>,
}

/// Indexed surface shared by the print and material renderers.
#[derive(Clone, Debug, PartialEq)]
pub struct SculptureGeometry {
    /// Interleaved XYZ coordinates.
    pub positions: Vec<f32>,
    /// Three vertex indices per face.
    pub triangles: Vec<u16>,
    /// Unit directions in vertex order.
    pub normals: Vec<f32>,
}
type Point = [f64; 3];
fn point(p: &[f32], i: usize) -> Point {
    [p[i] as f64, p[i + 1] as f64, p[i + 2] as f64]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross([x, y, z]: Point, [a, b, c]: Point) -> Point {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length([x, y, z]: Point) -> f64 {
    x.hypot(y).hypot(z)
}

fn face(p: &[f32], t: &[u16]) -> [Point; 3] {
    [t[0], t[1], t[2]].map(|v| point(p, v as usize * 3))
}

fn normal([a, b, c]: [Point; 3]) -> Point {
    cross(sub(b, a), sub(c, a))
}

/// Validate a mesh, fit its bounding-box center to a unit sphere and normalize normals.
pub fn sculpture_geometry(input: &SculptureGeometryInput) -> Result<SculptureGeometry, String> {
    let p = &input.positions;
    if !(9..=SCULPTURE_MAX_VERTICES * 3).contains(&p.len()) || !p.len().is_multiple_of(3) {
        return Err("Use 3–16,000 vertices, with three coordinates per vertex.".into());
    }
    if !p.iter().all(|v| v.is_finite()) {
        return Err("The geometry contains a non-finite coordinate.".into());
    }
    let count = p.len() / 3;
    let n = input.triangles.as_ref().map_or(count, Vec::len);
    if n == 0 || !n.is_multiple_of(3) || n > SCULPTURE_MAX_TRIANGLES * 3 {
        return Err("Use a triangle mesh with at most 20,000 triangles.".into());
    }
    let mut triangles = Vec::with_capacity(n);
    for i in 0..n {
        let v = input.triangles.as_ref().map_or(i, |t| t[i] as usize);
        if v >= count {
            return Err("A triangle refers to a missing vertex.".into());
        }
        triangles.push(v as u16);
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for (i, &v) in p.iter().enumerate() {
        lo[i % 3] = lo[i % 3].min(v as f64);
        hi[i % 3] = hi[i % 3].max(v as f64);
    }
    let center = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.);
    let radius = p
        .as_chunks::<3>()
        .0
        .iter()
        .map(|v| length(sub(point(v, 0), center)))
        .fold(0., f64::max);
    if !radius.is_finite() || radius < 1e-9 {
        return Err("The geometry has no visible extent.".into());
    }
    let positions: Vec<_> = p
        .iter()
        .enumerate()
        .map(|(i, &v)| ((v as f64 - center[i % 3]) / radius) as f32)
        .collect();
    let mut normals = if let Some(ns) = &input.normals {
        if ns.len() != p.len() {
            return Err("Provide one normal for every vertex.".into());
        }
        if !ns.iter().all(|v| v.is_finite()) {
            return Err("The geometry contains a non-finite normal.".into());
        }
        ns.clone()
    } else {
        let mut ns = vec![0f32; p.len()];
        for t in triangles.as_chunks::<3>().0 {
            let direction = normal(face(&positions, t));
            for &v in t {
                for (axis, d) in direction.into_iter().enumerate() {
                    let a = &mut ns[v as usize * 3 + axis];
                    *a = (*a as f64 + d) as f32;
                }
            }
        }
        ns
    };
    for v in normals.as_chunks_mut::<3>().0 {
        let size = length(point(v, 0));
        if size < 1e-8 {
            v[2] = 1.;
        } else {
            for a in v {
                *a = (*a as f64 / size) as f32;
            }
        }
    }
    Ok(SculptureGeometry {
        positions,
        triangles,
        normals,
    })
}

/// Sample a luminance relief, omitting triangles touching transparent pixels.
pub fn sculpture_from_pixels(
    width: usize,
    height: usize,
    data: &[u8],
    relief: f64,
) -> Result<SculptureGeometry, String> {
    if width < 2
        || height < 2
        || width.saturating_mul(height) > SCULPTURE_MAX_IMAGE_PIXELS
        || data.len() != width * height * 4
    {
        return Err("Use an RGBA image from 2×2 up to 4 million pixels.".into());
    }
    let (cols, rows) = (width.min(72), height.min(72));
    let aspect = width as f64 / height as f64;
    let depth = sculpture_number(Some(relief), 0.22, 0., 0.6);
    let mut positions = Vec::with_capacity(cols * rows * 3);
    let mut alpha = Vec::with_capacity(cols * rows);
    let mut triangles = Vec::new();
    for y in 0..rows {
        for x in 0..cols {
            let u = x as f64 / (cols - 1) as f64;
            let v = y as f64 / (rows - 1) as f64;
            let i = ((v * (height - 1) as f64).round() as usize * width
                + (u * (width - 1) as f64).round() as usize)
                * 4;
            let light = (data[i] as f64 * 0.2126
                + data[i + 1] as f64 * 0.7152
                + data[i + 2] as f64 * 0.0722)
                / 255.;
            positions.extend(
                [
                    (u * 2. - 1.) * aspect.min(1.),
                    (1. - v * 2.) / aspect.max(1.),
                    (light - 0.5) * depth,
                ]
                .map(|v| v as f32),
            );
            alpha.push(data[i + 3] >= 128);
        }
    }
    for y in 0..rows - 1 {
        for x in 0..cols - 1 {
            let a = y * cols + x;
            let c = a + cols;
            for t in [[a, c, a + 1], [a + 1, c, c + 1]] {
                if t.iter().all(|&i| alpha[i]) {
                    triangles.extend(t.map(|v| v as u32));
                }
            }
        }
    }
    if triangles.is_empty() {
        return Err("The image is transparent or too small to form a surface. Choose an opaque image or a larger silhouette.".into());
    }
    sculpture_geometry(&SculptureGeometryInput {
        positions,
        triangles: Some(triangles),
        normals: None,
    })
}

/// Read PNG or JPEG dimensions and MIME type before allocating decoded pixels.
pub fn image_dimensions(bytes: &[u8]) -> Option<(u32, u32, &'static str)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some((
            u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?),
            u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?),
            "image/png",
        ));
    }
    let mut b = bytes.strip_prefix(&[255, 216])?;
    while b.len() >= 10 && b[0] == 255 {
        let marker = b[1];
        match marker {
            255 => {
                b = &b[1..];
                continue;
            }
            217 | 218 => break,
            _ => {}
        }
        b = &b[2..];
        let word = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
        let size = word(0) as usize;
        if size < 2 || size > b.len() {
            break;
        }
        if (192..=194).contains(&marker) {
            return Some((word(5).into(), word(3).into(), "image/jpeg"));
        }
        b = &b[size..];
    }
    None
}

// GLB matrices are column-major.
type Matrix = [f64; 16];
const IDENTITY: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
const BAD_TRANSFORM: &str = "A model transform is invalid.";
fn transform<const N: usize>(value: &Value, mut fallback: [f64; N]) -> Result<[f64; N], String> {
    if !value.is_null() {
        let items = value
            .as_array()
            .filter(|a| a.len() == N)
            .ok_or(BAD_TRANSFORM)?;
        for (target, v) in fallback.iter_mut().zip(items) {
            *target = v.as_f64().filter(|n| n.is_finite()).ok_or(BAD_TRANSFORM)?;
        }
    }
    Ok(fallback)
}

fn matrix_for(node: &Value) -> Result<Matrix, String> {
    if !node["matrix"].is_null() {
        return transform(&node["matrix"], IDENTITY);
    }
    let [tx, ty, tz] = transform(&node["translation"], [0.; 3])?;
    let [sx, sy, sz] = transform(&node["scale"], [1.; 3])?;
    let q = transform(&node["rotation"], [0., 0., 0., 1.])?;
    let size = q.into_iter().fold(0., f64::hypot);
    if size < 1e-8 {
        return Err("A model rotation has no orientation.".into());
    }
    let [x, y, z, w] = q.map(|v| v / size);
    Ok([
        (1. - 2. * (y * y + z * z)) * sx,
        2. * (x * y + z * w) * sx,
        2. * (x * z - y * w) * sx,
        0.,
        2. * (x * y - z * w) * sy,
        (1. - 2. * (x * x + z * z)) * sy,
        2. * (y * z + x * w) * sy,
        0.,
        2. * (x * z + y * w) * sz,
        2. * (y * z - x * w) * sz,
        (1. - 2. * (x * x + y * y)) * sz,
        0.,
        tx,
        ty,
        tz,
        1.,
    ])
}

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|i| (0..4).map(|k| a[k * 4 + i % 4] * b[i / 4 * 4 + k]).sum())
}

fn word(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn glb_chunks(bytes: &[u8]) -> Result<(Value, &[u8]), String> {
    if !(28..=SCULPTURE_MAX_FILE_BYTES).contains(&bytes.len()) {
        return Err("Use a self-contained GLB file under 8 MiB.".into());
    }
    if word(bytes) != 0x46546c67
        || word(&bytes[4..]) != 2
        || word(&bytes[8..]) as usize != bytes.len()
    {
        return Err("Use a valid GLB 2.0 file.".into());
    }
    let mut rest = &bytes[12..];
    let mut json: Option<Value> = None;
    let mut binary = None;
    while !rest.is_empty() {
        let (header, body) = rest
            .split_at_checked(8)
            .ok_or("The GLB chunk header is incomplete.")?;
        let size = word(header) as usize;
        let (chunk, next) = body
            .split_at_checked(size)
            .filter(|_| size.is_multiple_of(4))
            .ok_or("The GLB chunk length is invalid.")?;
        match word(&header[4..]) {
            0x4e4f534a => {
                if json.is_some() || size > 1024 * 1024 {
                    return Err("The model metadata is too large or duplicated.".into());
                }
                json = Some(
                    serde_json::from_slice(chunk)
                        .map_err(|_| "The model metadata could not be read.")?,
                );
            }
            0x004e4942 if binary.is_some() => return Err("Use one embedded GLB buffer.".into()),
            0x004e4942 => binary = Some(chunk),
            _ => {}
        }
        rest = next;
    }
    match (json, binary) {
        (Some(j), Some(b)) if j["asset"]["version"] == "2.0" => Ok((j, b)),
        _ => Err("The GLB must contain its own geometry buffer.".into()),
    }
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn integer(value: &Value, max: usize) -> Option<usize> {
    value
        .as_f64()
        .filter(|&n| n >= 0. && n <= max as f64 && n.fract() == 0.)
        .map(|n| n as usize)
}

fn optional_integer(value: &Value, default: usize, max: usize) -> Option<usize> {
    if value.is_null() {
        Some(default)
    } else {
        integer(value, max)
    }
}

fn external(v: &Value) -> bool {
    v["uri"].as_str().is_some_and(|s| !s.is_empty())
}

struct Model<'a> {
    json: &'a Value,
    bin: &'a [u8],
}
const BAD_BUFFER: &str = "A model buffer is invalid or exceeds the geometry budget.";
const BAD_TREE: &str = "The model hierarchy is cyclic or too large.";
impl Model<'_> {
    fn accessor(&self, index: &Value, vector: bool) -> Result<Vec<f64>, String> {
        let index = integer(index, 511).ok_or("A model accessor is missing.")?;
        let a = &self.json["accessors"][index];
        let view = integer(&a["bufferView"], 511).map(|i| &self.json["bufferViews"][i]);
        let Some(b) = view.filter(|b| {
            integer(&b["buffer"], 0).is_some()
                && b["extensions"].is_null()
                && a["sparse"].is_null()
                && !a["normalized"].as_bool().unwrap_or(false)
                && a["type"] == if vector { "VEC3" } else { "SCALAR" }
        }) else {
            return Err("Use ordinary, uncompressed vertex and index buffers.".into());
        };
        let bytes = match (vector, integer(&a["componentType"], 5126)) {
            (true, Some(5126)) | (false, Some(5125)) => 4,
            (false, Some(5121)) => 1,
            (false, Some(5123)) => 2,
            _ => return Err("Use float positions and unsigned integer triangle indices.".into()),
        };
        let components = if vector { 3 } else { 1 };
        let size = bytes * components;
        let limit = if vector {
            SCULPTURE_MAX_VERTICES
        } else {
            SCULPTURE_MAX_TRIANGLES * 3
        };
        let count = integer(&a["count"], limit)
            .filter(|&n| n > 0)
            .ok_or(BAD_BUFFER)?;
        let stride = optional_integer(&b["byteStride"], size, 252)
            .filter(|&n| n >= size && n.is_multiple_of(bytes))
            .ok_or(BAD_BUFFER)?;
        let len = self.bin.len();
        let start = optional_integer(&b["byteOffset"], 0, len).ok_or(BAD_BUFFER)?;
        let offset = optional_integer(&a["byteOffset"], 0, len).ok_or(BAD_BUFFER)?;
        let span = integer(&b["byteLength"], len).ok_or(BAD_BUFFER)?;
        // Each operand is bounded above, including on 32-bit targets.
        if start + span > len || offset + (count - 1) * stride + size > span {
            return Err(BAD_BUFFER.into());
        }
        let mut values = Vec::with_capacity(count * components);
        for item in self.bin[start + offset..start + span]
            .chunks(stride)
            .take(count)
        {
            for v in item[..size].chunks_exact(bytes) {
                values.push(match bytes {
                    1 => v[0] as f64,
                    2 => u16::from_le_bytes([v[0], v[1]]) as f64,
                    _ if vector => f32::from_bits(word(v)) as f64,
                    _ => word(v) as f64,
                });
            }
        }
        Ok(values)
    }

    fn append(&self, primitive: &Value, m: Matrix, out: &mut Scene) -> Result<(), String> {
        if optional_integer(&primitive["mode"], 4, 4) != Some(4)
            || !list(&primitive["targets"]).is_empty()
            || !primitive["extensions"].is_null()
        {
            return Err(
                "Export static triangle geometry without compression or morph targets.".into(),
            );
        }
        let source = self.accessor(&primitive["attributes"]["POSITION"], true)?;
        let count = source.len() / 3;
        let offset = out.positions.len() / 3;
        let indices = if let Some(index) = primitive.get("indices") {
            self.accessor(index, false)?
        } else {
            (0..count).map(|i| i as f64).collect()
        };
        if offset + count > SCULPTURE_MAX_VERTICES
            || out.triangles.len() + indices.len() > SCULPTURE_MAX_TRIANGLES * 3
        {
            return Err("Reduce the model to 16,000 vertices and 20,000 triangles.".into());
        }
        if !indices.len().is_multiple_of(3) || indices.iter().any(|&v| v >= count as f64) {
            return Err("A model triangle refers to a missing vertex.".into());
        }
        for p in source.as_chunks::<3>().0 {
            out.positions.extend(
                (0..3)
                    .map(|i| (m[i] * p[0] + m[i + 4] * p[1] + m[i + 8] * p[2] + m[i + 12]) as f32),
            );
        }
        out.triangles
            .extend(indices.into_iter().map(|i| i as u32 + offset as u32));
        Ok(())
    }

    fn visit(&self, index: usize, parent: Matrix, out: &mut Scene) -> Result<(), String> {
        let node = &self.json["nodes"][index];
        if !node.is_object() || out.visiting[index] || out.visits >= 128 {
            return Err(BAD_TREE.into());
        }
        out.visiting[index] = true;
        out.visits += 1;
        if node.get("skin").is_some() {
            return Err("Export a static mesh without skinning.".into());
        }
        let m = multiply(parent, matrix_for(node)?);
        if let Some(mesh) = node.get("mesh") {
            let primitives = integer(mesh, 31)
                .and_then(|i| self.json["meshes"][i]["primitives"].as_array())
                .filter(|p| p.len() <= 64)
                .ok_or("A model mesh is missing or too complex.")?;
            for primitive in primitives {
                self.append(primitive, m, out)?;
            }
        }
        for child in list(&node["children"]) {
            self.visit(integer(child, 127).ok_or(BAD_TREE)?, m, out)?;
        }
        out.visiting[index] = false;
        Ok(())
    }
}

struct Scene {
    positions: Vec<f32>,
    triangles: Vec<u32>,
    visits: usize,
    visiting: [bool; 128],
}

/// Flatten a self-contained GLB 2.0 scene without loading textures or external resources.
pub fn sculpture_from_glb(bytes: &[u8]) -> Result<SculptureGeometry, String> {
    let (json, bin) = glb_chunks(bytes)?;
    if !list(&json["extensionsRequired"]).is_empty() {
        return Err("Export an uncompressed GLB without required extensions. Draco and mesh compression are not supported.".into());
    }
    let buffers = list(&json["buffers"]);
    if buffers.len() != 1
        || external(&buffers[0])
        || integer(&buffers[0]["byteLength"], bin.len()).is_none()
    {
        return Err("Export a self-contained GLB without external buffers.".into());
    }
    let nodes = list(&json["nodes"]);
    if !json["meshes"].is_array()
        || list(&json["meshes"]).len() > 32
        || !json["nodes"].is_array()
        || nodes.len() > 128
        || list(&json["accessors"]).len() > 512
        || list(&json["bufferViews"]).len() > 512
    {
        return Err("Use a model with at most 32 meshes and 128 nodes.".into());
    }
    if list(&json["images"]).iter().any(external) {
        return Err("Embed image assets in the GLB or remove them before exporting.".into());
    }
    let model = Model { json: &json, bin };
    let mut scene = Scene {
        positions: vec![],
        triangles: vec![],
        visits: 0,
        visiting: [false; 128],
    };
    let scenes = list(&json["scenes"]);
    if let Some(roots) = optional_integer(&json["scene"], 0, scenes.len())
        .and_then(|i| scenes.get(i))
        .and_then(|s| s["nodes"].as_array())
    {
        for root in roots {
            model.visit(integer(root, 127).ok_or(BAD_TREE)?, IDENTITY, &mut scene)?;
        }
    } else {
        let mut children = [false; 128];
        for child in nodes.iter().flat_map(|n| list(&n["children"])) {
            if let Some(i) = integer(child, 127) {
                children[i] = true;
            }
        }
        for (i, &child) in children.iter().take(nodes.len()).enumerate() {
            if !child {
                model.visit(i, IDENTITY, &mut scene)?;
            }
        }
    }
    sculpture_geometry(&SculptureGeometryInput {
        positions: scene.positions,
        triangles: Some(scene.triangles),
        normals: None,
    })
}

/// Parametric sculpture shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GlyphForm {
    /// The `seed` option.
    Seed,
    /// The `bloom` option.
    #[default]
    Bloom,
    /// The `pebble` option.
    Pebble,
}

impl GlyphForm {
    /// Return the lowercase public name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Seed => "seed",
            Self::Bloom => "bloom",
            Self::Pebble => "pebble",
        }
    }

    /// Recognize a lowercase public name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "seed" => Some(Self::Seed),
            "bloom" => Some(Self::Bloom),
            "pebble" => Some(Self::Pebble),
            _ => None,
        }
    }
}

/// Foreground palette for a glyph sculpture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GlyphTone {
    /// The `ink` option.
    Ink,
    /// The `rose` option.
    #[default]
    Rose,
    /// The `moss` option.
    Moss,
    /// The `sky` option.
    Sky,
}

impl GlyphTone {
    /// Return the lowercase public name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ink => "ink",
            Self::Rose => "rose",
            Self::Moss => "moss",
            Self::Sky => "sky",
        }
    }

    /// Recognize a lowercase public name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ink" => Some(Self::Ink),
            "rose" => Some(Self::Rose),
            "moss" => Some(Self::Moss),
            "sky" => Some(Self::Sky),
            _ => None,
        }
    }
}

/// Thresholding method for a dot print.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DitherPattern {
    /// The `ordered` option.
    #[default]
    Ordered,
    /// The `halftone` option.
    Halftone,
    /// The `diffusion` option.
    Diffusion,
    /// The `stipple` option.
    Stipple,
}

impl DitherPattern {
    /// Return the lowercase public name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ordered => "ordered",
            Self::Halftone => "halftone",
            Self::Diffusion => "diffusion",
            Self::Stipple => "stipple",
        }
    }

    /// Recognize a lowercase public name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ordered" => Some(Self::Ordered),
            "halftone" => Some(Self::Halftone),
            "diffusion" => Some(Self::Diffusion),
            "stipple" => Some(Self::Stipple),
            _ => None,
        }
    }
}

/// Engraved line style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InkTreatment {
    /// The `hatch` option.
    #[default]
    Hatch,
    /// The `crosshatch` option.
    Crosshatch,
    /// The `contour` option.
    Contour,
}

impl InkTreatment {
    /// Return the lowercase public name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hatch => "hatch",
            Self::Crosshatch => "crosshatch",
            Self::Contour => "contour",
        }
    }

    /// Recognize a lowercase public name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "hatch" => Some(Self::Hatch),
            "crosshatch" => Some(Self::Crosshatch),
            "contour" => Some(Self::Contour),
            _ => None,
        }
    }
}

/// Family of print marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PrintKind {
    /// The `dither` option.
    #[default]
    Dither,
    /// The `ink` option.
    Ink,
}

impl PrintKind {
    /// Return the lowercase public name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dither => "dither",
            Self::Ink => "ink",
        }
    }

    /// Recognize a lowercase public name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "dither" => Some(Self::Dither),
            "ink" => Some(Self::Ink),
            _ => None,
        }
    }
}

/// Alphabet used to encode brightness.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GlyphSet {
    /// The `density` option.
    #[default]
    Density,
    /// The `digits` option.
    Digits,
    /// The `letters` option.
    Letters,
}

impl GlyphSet {
    /// Return the lowercase public name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Density => "density",
            Self::Digits => "digits",
            Self::Letters => "letters",
        }
    }

    /// Recognize a lowercase public name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "density" => Some(Self::Density),
            "digits" => Some(Self::Digits),
            "letters" => Some(Self::Letters),
            _ => None,
        }
    }
}

/// Bounded glyph animation and layout controls.
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct GlyphOptions {
    /// Animation multiplier.
    pub speed: f64,
    /// Preferred cell height in CSS pixels.
    pub cell_size: f64,
    /// Initial turn in degrees.
    pub turn: f64,
}

/// Raster dimensions and corresponding CSS measurements.
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SculptureGrid {
    /// Cells per row.
    pub columns: usize,
    /// Number of scan lines.
    pub rows: usize,
    /// Horizontal pitch in CSS pixels.
    pub cell_width: f64,
    /// Vertical pitch in CSS pixels.
    pub cell_height: f64,
    /// CSS viewport width.
    pub width: f64,
    /// CSS viewport height.
    pub height: f64,
}

/// Depth-tested samples in row-major order.
#[derive(Clone, Debug, PartialEq)]
pub struct SculptureFrame {
    /// Destination grid.
    pub grid: SculptureGrid,
    /// One for visible cells and zero outside.
    pub coverage: Vec<u8>,
    /// Interpolated brightness.
    pub light: Vec<f32>,
    /// Frontmost depth or negative infinity.
    pub depth: Vec<f32>,
    /// Combined linear upsampling factor.
    pub sampling: f64,
}

/// Normalize animation and text size requests.
pub fn normalize_glyph_options(
    speed: Option<f64>,
    cell_size: Option<f64>,
    turn: Option<f64>,
) -> GlyphOptions {
    GlyphOptions {
        speed: sculpture_number(speed, 1., 0., 3.),
        cell_size: sculpture_number(cell_size, 10., 7., 20.),
        turn: sculpture_number(turn, 0., -180., 180.),
    }
}

fn dimension(value: f64) -> f64 {
    sculpture_number(Some(value), 1., 1., 20000.)
}

fn grid(width: f64, height: f64, columns: f64, rows: f64) -> SculptureGrid {
    let columns = columns.floor().max(1.) as usize;
    let rows = rows.floor().max(1.) as usize;
    SculptureGrid {
        columns,
        rows,
        width,
        height,
        cell_width: width / columns as f64,
        cell_height: height / rows as f64,
    }
}

/// Fit text cells to at most 140 columns and 90 rows.
pub fn glyph_grid(width: f64, height: f64, cell_size: f64) -> SculptureGrid {
    let (w, h) = (dimension(width), dimension(height));
    let size = sculpture_number(Some(cell_size), 10., 7., 20.)
        .max(w / (140. * 0.62))
        .max(h / 90.);
    grid(w, h, (w / (size * 0.62)).min(140.), (h / size).min(90.))
}

/// Fit a print grid to the viewport and sampling budget.
pub fn sculpture_grid(width: f64, height: f64, step: f64) -> SculptureGrid {
    let (w, h) = (dimension(width), dimension(height));
    let step = sculpture_number(Some(step), 2., 1.5, 12.)
        .max(w / 280.)
        .max(h / 220.);
    grid(w, h, w / step, h / step)
}

fn surface(form: GlyphForm, u: f64, v: f64) -> Point {
    let (ring, h) = v.sin_cos();
    let (z, x) = u.sin_cos();
    match form {
        GlyphForm::Seed => [
            0.69 * ring * x * (1. + 0.2 * h),
            1.08 * h,
            0.5 * ring * z * (1. - 0.18 * h),
        ],
        GlyphForm::Bloom => {
            let r = 0.83 + 0.19 * (5. * u).cos();
            [
                r * ring * x,
                r * ring * z,
                0.44 * h * (1. - 0.28 * (-ring * ring * 12.).exp()),
            ]
        }
        GlyphForm::Pebble => {
            let r = 1. + 0.09 * (3. * u + 0.3).cos() * ring;
            [
                0.94 * ring * x * r,
                0.79 * h + 0.05 * ring * (2. * u).sin(),
                0.66 * ring * z * r,
            ]
        }
    }
}

/// Tessellate a closed organic surface with outward finite-difference normals.
pub fn create_glyph_mesh(form: GlyphForm) -> SculptureGeometry {
    let mut positions = Vec::with_capacity(65 * 33 * 3);
    let mut normals = Vec::with_capacity(65 * 33 * 3);
    let mut triangles = Vec::with_capacity(64 * 32 * 6);
    for row in 0_u16..=32 {
        for col in 0_u16..=64 {
            let u = col as f64 / 64. * PI * 2.;
            let v = row as f64 / 32. * PI;
            let p = surface(form, u, v);
            let n = if row == 0 || row == 32 {
                p
            } else {
                let du = sub(surface(form, u + 0.001, v), surface(form, u - 0.001, v));
                let dv = sub(surface(form, u, v + 0.001), surface(form, u, v - 0.001));
                cross(du, dv)
            };
            let size = length(n);
            let unit = n.map(|a| if size == 0. { a } else { a / size });
            let sign = if dot(unit, p) < 0. { -1. } else { 1. };
            positions.extend(p.map(|a| a as f32));
            normals.extend(unit.map(|a| (a * sign) as f32));
            if row < 32 && col < 64 {
                let a = row * 65 + col;
                let b = a + 65;
                triangles.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    SculptureGeometry {
        positions,
        normals,
        triangles,
    }
}

type Projected = [f64; 4];
fn project(
    mesh: &SculptureGeometry,
    g: SculptureGrid,
    yaw: f64,
    pitch: f64,
    zoom: f64,
) -> Vec<Projected> {
    let (sy, cy) = yaw.sin_cos();
    let (sx, cx) = pitch.sin_cos();
    let (sz, cz) = (-0.14_f64).sin_cos();
    let scale = g.width.min(g.height) * 0.39 * sculpture_number(Some(zoom), 1., 0.6, 1.15);
    let rotate = |[x, y, z]: Point| {
        let a = cy * x + sy * z;
        let b = -sy * x + cy * z;
        let c = cx * y - sx * b;
        [cz * a - sz * c, sz * a + cz * c, sx * y + cx * b]
    };
    mesh.positions
        .as_chunks::<3>()
        .0
        .iter()
        .zip(mesh.normals.as_chunks::<3>().0.iter())
        .map(|(p, n)| {
            let [x, y, z] = rotate(point(p, 0));
            let n = rotate(point(n, 0));
            let light = 0.12 + 0.8 * dot(n, [-0.42, 0.58, 0.69]).max(0.) + 0.12 * n[2].abs();
            // Round once at the projected-buffer boundary before interpolation.
            [
                g.columns as f64 / 2. + x * scale / g.cell_width,
                g.rows as f64 / 2. - y * scale / g.cell_height,
                z,
                light.min(1.),
            ]
            .map(|v| v as f32 as f64)
        })
        .collect()
}

fn bounds([a, b, c]: [Projected; 3], axis: usize, limit: usize) -> std::ops::Range<usize> {
    let lo = a[axis].min(b[axis]).min(c[axis]).floor() as usize;
    let hi = (a[axis].max(b[axis]).max(c[axis]).ceil() + 1.) as usize;
    lo..hi.min(limit)
}

/// Project and shade the frontmost surface, reducing resolution for heavy overdraw.
/// Yaw and pitch are in radians.
pub fn rasterize_sculpture(
    mesh: &SculptureGeometry,
    g: SculptureGrid,
    yaw: f64,
    pitch: f64,
    zoom: f64,
) -> SculptureFrame {
    let projected = project(mesh, g, yaw, pitch, zoom);
    let faces = mesh.triangles.as_chunks::<3>().0.iter().map(|t| {
        let vertices = [t[0], t[1], t[2]].map(|v| projected[v as usize]);
        (
            vertices,
            bounds(vertices, 0, g.columns),
            bounds(vertices, 1, g.rows),
        )
    });
    let work: f64 = faces
        .clone()
        .map(|(_, x, y)| x.len() as f64 * y.len() as f64)
        .sum();
    let n = g.columns * g.rows;
    let mut frame = SculptureFrame {
        grid: g,
        coverage: vec![0; n],
        depth: vec![f32::NEG_INFINITY; n],
        light: vec![0.; n],
        sampling: 1.,
    };
    if work > 350_000. && (g.columns > 1 || g.rows > 1) {
        let factor = (work / 350_000.).sqrt() * 1.15;
        let small = grid(
            g.width,
            g.height,
            g.columns as f64 / factor,
            g.rows as f64 / factor,
        );
        let low = rasterize_sculpture(mesh, small, yaw, pitch, zoom);
        let rescale = |x: usize, from: usize, to: usize| {
            ((x as f64 / from as f64 * to as f64) as usize).min(to - 1)
        };
        for i in 0..n {
            let at = rescale(i / g.columns, g.rows, small.rows) * small.columns
                + rescale(i % g.columns, g.columns, small.columns);
            frame.coverage[i] = low.coverage[at];
            frame.depth[i] = low.depth[at];
            frame.light[i] = low.light[at];
        }
        frame.sampling = (g.columns as f64 / small.columns as f64)
            .max(g.rows as f64 / small.rows as f64)
            * low.sampling;
        return frame;
    }
    for ([a, b, c], xs, ys) in faces {
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-7 {
            continue;
        }
        let inv_den = 1. / den;
        let by_cy = b[1] - c[1];
        let cx_bx = c[0] - b[0];
        let cy_ay = c[1] - a[1];
        let ax_cx = a[0] - c[0];
        for y in ys {
            let dy = y as f64 + 0.5 - c[1];
            let row = y * g.columns;
            for x in xs.clone() {
                let dx = x as f64 + 0.5 - c[0];
                let wa = (by_cy * dx + cx_bx * dy) * inv_den;
                let wb = (cy_ay * dx + ax_cx * dy) * inv_den;
                let wc = 1. - wa - wb;
                if wa < -0.001 || wb < -0.001 || wc < -0.001 {
                    continue;
                }
                let i = row + x;
                let z = wa * a[2] + wb * b[2] + wc * c[2];
                if z <= frame.depth[i] as f64 {
                    continue;
                }
                frame.depth[i] = z as f32;
                frame.coverage[i] = 1;
                frame.light[i] = (wa * a[3] + wb * b[3] + wc * c[3]) as f32;
            }
        }
    }
    frame
}

/// Dot and engraved-line controls.
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PrintOptions {
    /// Rendering family.
    pub kind: PrintKind,
    /// Threshold pattern for dither prints.
    pub pattern: DitherPattern,
    /// Line arrangement for ink prints.
    pub treatment: InkTreatment,
    /// Line spacing in CSS pixels.
    pub mark_size: f64,
    /// Shade multiplier.
    pub density: f64,
    /// Line rotation in degrees.
    pub angle: f64,
    /// Strength of depth-induced bending.
    pub relief: f64,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            kind: PrintKind::Dither,
            pattern: DitherPattern::Ordered,
            treatment: InkTreatment::Hatch,
            mark_size: 8.,
            density: 1.,
            angle: -25.,
            relief: 0.55,
        }
    }
}

fn fract(x: f64) -> f64 {
    x - x.floor()
}

fn noise(x: f64, y: f64) -> f64 {
    fract((x * 127.1 + y * 311.7).sin() * 43758.5453)
}

fn diffuse(errors: &mut [f32], g: SculptureGrid, i: usize, shade: f64) -> bool {
    let value = shade + errors[i] as f64;
    let hit = value >= 0.5;
    let error = value - if hit { 1. } else { 0. };
    let mut add =
        |j: usize, weight: f64| errors[j] = (errors[j] as f64 + error * weight / 16.) as f32;
    let w = g.columns;
    let x = i % w;
    if x + 1 < w {
        add(i + 1, 7.);
    }
    if i + w < w * g.rows {
        if x > 0 {
            add(i + w - 1, 3.);
        }
        add(i + w, 5.);
        if x + 1 < w {
            add(i + w + 1, 1.);
        }
    }
    hit
}

/// Return a binary alpha mask using the same coverage and depth for every treatment.
pub fn sculpture_print(frame: &SculptureFrame, options: PrintOptions) -> Vec<u8> {
    const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let g = frame.grid;
    let w = g.columns;
    let coverage = &frame.coverage;
    let density = sculpture_number(Some(options.density), 1., 0.5, 1.6);
    let spacing = sculpture_number(Some(options.mark_size), 8., 4., 16.);
    let angle = sculpture_number(Some(options.angle), -25., -180., 180.) * PI / 180.;
    let (sin, cos) = angle.sin_cos();
    let relief = sculpture_number(Some(options.relief), 0.55, 0., 1.);
    let mut errors = if options.pattern == DitherPattern::Diffusion {
        vec![0.; coverage.len()]
    } else {
        vec![]
    };
    let mut marks = vec![0; coverage.len()];
    for (i, mark) in marks.iter_mut().enumerate() {
        if coverage[i] == 0 {
            continue;
        }
        let (x, y) = (i % w, i / w);
        let shade = ((0.18 + (1. - frame.light[i] as f64) * 0.85) * density).clamp(0.06, 0.98);
        let hit = match options.kind {
            PrintKind::Dither => match options.pattern {
                DitherPattern::Ordered => shade > (BAYER[(y % 4) * 4 + x % 4] as f64 + 0.5) / 16.,
                DitherPattern::Halftone => {
                    shade > (fract(x as f64 / 5.) - 0.5).hypot(fract(y as f64 / 5.) - 0.5) * 1.42
                }
                DitherPattern::Stipple => shade > noise(x as f64, y as f64),
                DitherPattern::Diffusion => diffuse(&mut errors, g, i, shade),
            },
            PrintKind::Ink => {
                let px = (x as f64 + 0.5) * g.cell_width;
                let py = (y as f64 + 0.5) * g.cell_height;
                let u = px * cos + py * sin;
                let v = -px * sin + py * cos;
                let depth = frame.depth[i] as f64;
                let bend = depth * spacing * 2.2 * relief;
                let wobble = (u / 37.).sin() * 0.1 * spacing;
                let line = (fract((v + bend + wobble) / spacing) - 0.5).abs();
                let cross = (fract((u - bend * 0.7) / (spacing * 1.2)) - 0.5).abs();
                let draw = if options.treatment == InkTreatment::Contour {
                    let edge = x == 0
                        || y == 0
                        || x + 1 == w
                        || y + 1 == g.rows
                        || [i - 1, i + 1, i - w, i + w]
                            .iter()
                            .any(|&j| coverage[j] == 0);
                    (fract(depth * (96. / spacing)) - 0.5).abs() < 0.055 + shade * 0.08 || edge
                } else {
                    let broken = shade > 0.5
                        || noise((u / 12.).floor(), ((v + bend) / spacing).floor()) < shade + 0.35;
                    (line < 0.05 + shade * 0.33 && broken)
                        || (options.treatment == InkTreatment::Crosshatch
                            && shade > 0.42
                            && cross < (shade - 0.38) * 0.32)
                };
                draw && noise(x as f64, y as f64) > 0.035
            }
        };
        if hit {
            *mark = 255;
        }
    }
    marks
}

/// Combine horizontal runs of opaque cells into an SVG path.
pub fn sculpture_print_path(marks: &[u8], columns: usize) -> String {
    let mut path = String::new();
    for (y, row) in marks.chunks(columns.max(1)).enumerate() {
        let mut x = 0;
        while x < row.len() {
            if row[x] == 0 {
                x += 1;
                continue;
            }
            let start = x;
            while x < row.len() && row[x] != 0 {
                x += 1;
            }
            let len = x - start;
            let _ = write!(path, "M{start} {y}h{len}v1h-{len}z");
        }
    }
    path
}

/// Brightness ramp from empty to solid.
pub const GLYPH_RAMP: &str = " .,:;=+*#%@";
/// Punctuation and symbols ordered by density.
pub const SCULPTURE_GLYPHS_DENSITY: &str = GLYPH_RAMP;
/// Numerical brightness ramp.
pub const SCULPTURE_GLYPHS_DIGITS: &str = " .1273456890";
/// Alphabetic brightness ramp.
pub const SCULPTURE_GLYPHS_LETTERS: &str = " .iltrcoEXMW";
fn ramp_index(light: f32, len: usize) -> usize {
    ((light as f64 * (len - 2) as f64).round() + 1.).clamp(1., (len - 1) as f64) as usize
}

/// Render density indices with zero reserved for empty cells.
pub fn rasterize_glyphs(
    mesh: &SculptureGeometry,
    grid: SculptureGrid,
    yaw: f64,
    pitch: f64,
) -> Vec<u8> {
    let frame = rasterize_sculpture(mesh, grid, yaw, pitch, 1.);
    frame
        .coverage
        .into_iter()
        .zip(frame.light)
        .map(|(covered, light)| {
            if covered == 0 {
                0
            } else {
                ramp_index(light, GLYPH_RAMP.len()) as u8
            }
        })
        .collect()
}

/// Format density indices as newline-separated rows, preserving spaces.
pub fn glyph_text(cells: &[u8], columns: usize) -> String {
    let mut text = String::new();
    for (y, row) in cells.chunks(columns.max(1)).enumerate() {
        if y > 0 {
            text.push('\n');
        }
        text.extend(row.iter().filter_map(|&i| {
            GLYPH_RAMP
                .as_bytes()
                .get(i as usize)
                .copied()
                .map(char::from)
        }));
    }
    text
}

fn edge_character(frame: &SculptureFrame, i: usize) -> Option<char> {
    let g = frame.grid;
    let sample = |dx: isize, dy: isize| {
        let x = (i % g.columns).wrapping_add_signed(dx);
        let y = (i / g.columns).wrapping_add_signed(dy);
        if x < g.columns && y < g.rows {
            frame.coverage[y * g.columns + x] as f64
        } else {
            0.
        }
    };
    let gx = sample(1, -1) + 2. * sample(1, 0) + sample(1, 1)
        - sample(-1, -1)
        - 2. * sample(-1, 0)
        - sample(-1, 1);
    let gy = sample(-1, 1) + 2. * sample(0, 1) + sample(1, 1)
        - sample(-1, -1)
        - 2. * sample(0, -1)
        - sample(1, -1);
    if gx.abs() + gy.abs() < 3. {
        None
    } else if gx.abs() > gy.abs() * 1.7 {
        Some('|')
    } else if gy.abs() > gx.abs() * 1.7 {
        Some('_')
    } else if gx * gy > 0. {
        Some('/')
    } else {
        Some('\\')
    }
}

/// Select characters by brightness, optionally following density silhouettes.
pub fn sculpture_characters(
    frame: &SculptureFrame,
    set: GlyphSet,
    edge_matching: bool,
) -> Vec<char> {
    let ramp = match set {
        GlyphSet::Density => SCULPTURE_GLYPHS_DENSITY,
        GlyphSet::Letters => SCULPTURE_GLYPHS_LETTERS,
        GlyphSet::Digits => SCULPTURE_GLYPHS_DIGITS,
    }
    .as_bytes();
    frame
        .coverage
        .iter()
        .enumerate()
        .map(|(i, &covered)| {
            if covered == 0 {
                return ' ';
            }
            if edge_matching
                && set == GlyphSet::Density
                && let Some(ch) = edge_character(frame, i)
            {
                return ch;
            }
            ramp[ramp_index(frame.light[i], ramp.len())] as char
        })
        .collect()
}

/// Stage dimensions after applying texture and pixel budgets.
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct MaterialPixelSize {
    /// Logical width.
    pub css_width: f64,
    /// Logical height.
    pub css_height: f64,
    /// Effective device pixel ratio.
    pub ratio: f64,
    /// Texture width.
    pub width: u32,
    /// Texture height.
    pub height: u32,
}

/// Orient faces toward their supplied normals without mutating the mesh.
pub fn orient_sculpture_triangles(mesh: &SculptureGeometry) -> Vec<u16> {
    let mut indices = mesh.triangles.clone();
    for t in indices.as_chunks_mut::<3>().0 {
        let n = normal(face(&mesh.positions, t));
        let [a, b, c] = face(&mesh.normals, t);
        if dot(n, std::array::from_fn(|i| a[i] + b[i] + c[i])) < 0. {
            t.swap(1, 2);
        }
    }
    indices
}

/// Cap backing stores at one megapixel and 2048 pixels per side.
pub fn material_pixel_size(width: f64, height: f64, dpr: f64) -> MaterialPixelSize {
    let (css_width, css_height) = (dimension(width), dimension(height));
    let ratio = sculpture_number(Some(dpr), 1., 0.1, 1.5)
        .min(2048. / css_width.max(css_height))
        .min((1e6 / (css_width * css_height)).sqrt());
    MaterialPixelSize {
        css_width,
        css_height,
        ratio,
        width: (css_width * ratio).floor().max(1.) as u32,
        height: (css_height * ratio).floor().max(1.) as u32,
    }
}

/// Double-buffered surface flow and its RGBA representation.
#[derive(Clone, Debug, PartialEq)]
pub struct VelocityField {
    /// Horizontal sample count.
    pub width: usize,
    /// Vertical sample count.
    pub height: usize,
    /// Horizontal velocity.
    pub x: Vec<f32>,
    /// Vertical velocity.
    pub y: Vec<f32>,
    /// Horizontal transport scratch buffer.
    pub next_x: Vec<f32>,
    /// Vertical transport scratch buffer.
    pub next_y: Vec<f32>,
    /// Biased velocities, magnitude and opaque alpha.
    pub texture: Vec<u8>,
    /// Peak motion used to detect rest.
    pub energy: f64,
}

/// Allocate a bounded, initially neutral velocity texture.
pub fn create_velocity_field(width: f64, height: f64) -> VelocityField {
    let width = sculpture_number(Some(width), 80., 24., 96.).round() as usize;
    let height = sculpture_number(Some(height), 60., 18., 72.).round() as usize;
    let n = width * height;
    let mut field = VelocityField {
        width,
        height,
        x: vec![0.; n],
        y: vec![0.; n],
        next_x: vec![0.; n],
        next_y: vec![0.; n],
        texture: vec![0; n * 4],
        energy: 0.,
    };
    clear_velocity_field(&mut field);
    field
}

/// Restore both transport buffers and the exact neutral texture.
pub fn clear_velocity_field(field: &mut VelocityField) {
    field.x.fill(0.);
    field.y.fill(0.);
    field.next_x.fill(0.);
    field.next_y.fill(0.);
    field.energy = 0.;
    for pixel in field.texture.as_chunks_mut::<4>().0 {
        pixel.copy_from_slice(&[128, 128, 0, 255]);
    }
}

/// Apply a localized impulse at normalized texture coordinates.
pub fn stir_velocity_field(
    field: &mut VelocityField,
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    radius: f64,
    swirl: f64,
) {
    if ![x, y, dx, dy].into_iter().all(f64::is_finite) {
        return;
    }
    let (x, y) = (x.clamp(0., 1.), y.clamp(0., 1.));
    let (dx, dy) = (dx.clamp(-1., 1.), dy.clamp(-1., 1.));
    let radius = sculpture_number(Some(radius), 0.12, 0.035, 0.3);
    let swirl = sculpture_number(Some(swirl), 0.35, 0., 1.);
    let (w, h) = (field.width, field.height);
    let aspect = w as f64 / h as f64;
    let force = dx.hypot(dy);
    let size = radius * radius;
    for row in 1..h - 1 {
        for col in 1..w - 1 {
            let ox = (col as f64 / (w - 1) as f64 - x) * aspect;
            let oy = row as f64 / (h - 1) as f64 - y;
            let r2 = ox * ox + oy * oy;
            if r2 > size * 9. {
                continue;
            }
            let weight = (-r2 / (size * 0.65)).exp();
            let i = row * w + col;
            field.x[i] = (field.x[i] as f64 + (dx - oy / radius * force * swirl) * weight)
                .clamp(-1., 1.) as f32;
            field.y[i] = (field.y[i] as f64 + (dy + ox / radius * force * swirl) * weight)
                .clamp(-1., 1.) as f32;
        }
    }
    field.energy = field.energy.max(force);
}

fn timestep(seconds: f64) -> f64 {
    sculpture_number(Some(seconds), 1. / 30., 0., 1. / 30.)
}

/// Backtrace velocities, blend neighboring samples and decay toward rest.
pub fn advance_velocity_field(field: &mut VelocityField, seconds: f64, settle: f64) {
    let dt = timestep(seconds);
    let decay = (-dt * sculpture_number(Some(settle), 1., 0.25, 3.) * 2.3).exp();
    let (w, h) = (field.width, field.height);
    let mut energy = 0_f64;
    for row in 1..h - 1 {
        for col in 1..w - 1 {
            let i = row * w + col;
            let x =
                (col as f64 - field.x[i] as f64 * dt * w as f64 * 1.4).clamp(0., w as f64 - 1.001);
            let y =
                (row as f64 - field.y[i] as f64 * dt * h as f64 * 1.4).clamp(0., h as f64 - 1.001);
            let j = y as usize * w + x as usize;
            let (fx, fy) = (x.fract(), y.fract());
            let transport = |values: &[f32]| {
                let v = |k: usize| values[k] as f64;
                let lerp = |k| v(k) * (1. - fx) + v(k + 1) * fx;
                let sample = lerp(j) * (1. - fy) + lerp(j + w) * fy;
                let smooth = (v(i - 1) + v(i + 1) + v(i - w) + v(i + w)) * 0.25;
                ((sample * 0.94 + smooth * 0.06) * decay) as f32
            };
            field.next_x[i] = transport(&field.x);
            field.next_y[i] = transport(&field.y);
            energy = energy.max(field.next_x[i].abs() as f64 + field.next_y[i].abs() as f64);
        }
    }
    std::mem::swap(&mut field.x, &mut field.next_x);
    std::mem::swap(&mut field.y, &mut field.next_y);
    field.energy = energy;
    if energy < 0.00008 {
        clear_velocity_field(field);
        return;
    }
    for (i, pixel) in field.texture.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (field.x[i] as f64, field.y[i] as f64);
        pixel.copy_from_slice(&[
            (128. + x * 127.).round() as u8,
            (128. + y * 127.).round() as u8,
            ((x.abs() + y.abs()) * 180.).round() as u8,
            255,
        ]);
    }
}

/// Object-space particles tethered to the sampled mesh.
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSpring {
    /// Interleaved rest positions.
    pub rest: Vec<f32>,
    /// Current XYZ coordinates.
    pub positions: Vec<f32>,
    /// Current XYZ velocities.
    pub velocities: Vec<f32>,
    /// Peak displacement plus speed.
    pub energy: f64,
}

/// Local repulsion and swirl in object space.
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ParticlePointer {
    /// Horizontal location.
    pub x: f64,
    /// Vertical location.
    pub y: f64,
    /// Pointer depth.
    pub z: f64,
    /// Influence radius.
    pub radius: f64,
    /// Repulsion multiplier.
    pub strength: f64,
    /// Tangential force fraction.
    pub swirl: f64,
}

/// Sample triangles in proportion to area using a reproducible 32-bit generator.
pub fn sample_sculpture_surface(
    mesh: &SculptureGeometry,
    count: f64,
    seed: f64,
) -> Result<Vec<f32>, String> {
    let count = sculpture_number(Some(count), 3600., 300., 8000.).round() as usize;
    let mut seed = sculpture_number(Some(seed), 1., 0., u32::MAX as f64) as u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f64 / 4294967296.
    };
    let mut total = 0.;
    let mut cumulative = Vec::with_capacity(mesh.triangles.len() / 3);
    for t in mesh.triangles.as_chunks::<3>().0 {
        total += length(normal(face(&mesh.positions, t))) * 0.5;
        cumulative.push(total);
    }
    if !total.is_finite() || total < 1e-8 {
        return Err("Use geometry with a nonzero triangle surface for particles.".into());
    }
    let mut points = Vec::with_capacity(count * 3);
    for _ in 0..count {
        let target = random() * total;
        let index = cumulative.partition_point(|&area| area < target);
        let [a, b, c] = face(&mesh.positions, &mesh.triangles[index * 3..]);
        let r = random().sqrt();
        let v = random();
        let (wa, wb, wc) = (1. - r, r * (1. - v), r * v);
        points.extend((0..3).map(|i| (a[i] * wa + b[i] * wb + c[i] * wc) as f32));
    }
    Ok(points)
}

/// Start particles at rest using interleaved XYZ samples.
pub fn create_particle_spring(rest: Vec<f32>) -> ParticleSpring {
    ParticleSpring {
        positions: rest.clone(),
        velocities: vec![0.; rest.len()],
        rest,
        energy: 0.,
    }
}

/// Return every particle to its exact rest position.
pub fn reset_particle_spring(state: &mut ParticleSpring) {
    state.positions.copy_from_slice(&state.rest);
    state.velocities.fill(0.);
    state.energy = 0.;
}

/// Add a radial impulse with a deterministic angular variation.
pub fn pulse_particle_spring(state: &mut ParticleSpring, strength: f64) {
    let strength = sculpture_number(Some(strength), 1., 0., 2.);
    for (n, p) in state.rest.as_chunks::<3>().0.iter().enumerate() {
        let angle = (n * 3) as f64 * 0.61803398875;
        let [x, y, z] = point(p, 0);
        let size = length([x, y, z]);
        let size = if size == 0. { 1. } else { size };
        let impulse = [
            x / size * 0.9 + angle.sin() * 0.35,
            y / size * 0.9 + angle.cos() * 0.35,
            z / size * 0.8 + (angle * 1.7).sin() * 0.5,
        ];
        for (axis, d) in impulse.into_iter().enumerate() {
            let v = &mut state.velocities[n * 3 + axis];
            *v = (*v as f64 + d * strength * 2.) as f32;
        }
    }
    state.energy = 2. * strength;
}

/// Advance damped particle motion with bounded frame time, speed and displacement.
pub fn step_particle_spring(
    state: &mut ParticleSpring,
    seconds: f64,
    spring: f64,
    damping: f64,
    pointer: Option<ParticlePointer>,
) {
    let dt = timestep(seconds);
    let k = sculpture_number(Some(spring), 1., 0.25, 3.) * 38.;
    let drag = (-dt * (6. + sculpture_number(Some(damping), 1., 0.25, 2.) * 5.)).exp();
    let pointer = pointer.filter(|p| [p.x, p.y, p.z].into_iter().all(f64::is_finite));
    let radius = sculpture_number(pointer.map(|p| p.radius), 0.35, 0.1, 0.8);
    let radius_sq = radius * radius;
    let force = sculpture_number(pointer.map(|p| p.strength), 1., 0., 2.) * 24.;
    let swirl = sculpture_number(pointer.map(|p| p.swirl), 0.35, 0., 1.);
    let mut energy = 0_f64;
    for (n, xyz) in state
        .positions
        .as_chunks_mut::<3>()
        .0
        .iter_mut()
        .enumerate()
    {
        let (away, falloff) = if let Some(p) = pointer {
            let dx = xyz[0] as f64 - p.x;
            let dy = xyz[1] as f64 - p.y;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= radius_sq {
                ([0.; 3], 0.)
            } else {
                let distance = dist_sq.sqrt();
                let inv_unit = 1. / distance.max(0.001);
                let nx = dx * inv_unit;
                let ny = dy * inv_unit;
                (
                    [nx - ny * swirl, ny + nx * swirl, 0.22],
                    (1. - distance / radius).powi(2),
                )
            }
        } else {
            ([0.; 3], 0.)
        };
        for (axis, pos) in xyz.iter_mut().enumerate() {
            let j = n * 3 + axis;
            let rest = state.rest[j] as f64;
            let acceleration = (rest - *pos as f64) * k + away[axis] * falloff * force;
            let velocity = ((state.velocities[j] as f64 + acceleration * dt) * drag).clamp(-8., 8.);
            let displacement = (*pos as f64 + velocity * dt - rest).clamp(-1.35, 1.35);
            *pos = (rest + displacement) as f32;
            state.velocities[j] = velocity as f32;
            energy = energy.max(displacement.abs() + velocity.abs());
        }
    }
    state.energy = energy;
    if pointer.is_none() && energy < 0.00008 {
        reset_particle_spring(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashSet;

    fn triangle() -> SculptureGeometryInput {
        SculptureGeometryInput {
            positions: vec![0., 0., 0., 2., 0., 0., 0., 2., 0.],
            triangles: Some(vec![0, 1, 2]),
            normals: None,
        }
    }

    fn centered() -> SculptureGeometryInput {
        SculptureGeometryInput {
            positions: vec![-1., -1., 0., 1., -1., 0., 0., 1., 0.],
            ..Default::default()
        }
    }

    #[test]
    fn geometry_is_copied_bounded_and_lit() -> Result<(), String> {
        let input = triangle();
        let mesh = sculpture_geometry(&input)?;
        assert_eq!(input.positions, [0., 0., 0., 2., 0., 0., 0., 2., 0.]);
        assert!(
            mesh.positions
                .as_chunks::<3>()
                .0
                .iter()
                .all(|p| length(point(p, 0)) <= 1.000001)
        );
        assert_eq!(mesh.normals[2], 1.);
        for bad in [
            SculptureGeometryInput {
                positions: vec![f32::NAN, 0., 0., 1., 0., 0., 0., 1., 0.],
                ..Default::default()
            },
            SculptureGeometryInput {
                triangles: Some(vec![0, 1, 7]),
                ..triangle()
            },
            SculptureGeometryInput {
                normals: Some(vec![1.]),
                ..triangle()
            },
            SculptureGeometryInput {
                positions: vec![0.; (SCULPTURE_MAX_VERTICES + 1) * 3],
                ..Default::default()
            },
            SculptureGeometryInput {
                positions: vec![0.; 9],
                ..Default::default()
            },
        ] {
            assert!(sculpture_geometry(&bad).is_err());
        }
        Ok(())
    }

    fn make_glb(change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut model = json!({
            "asset":{"version":"2.0"},
            "buffers":[{"byteLength":44}],
            "bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":6}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"},{"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1}]}],
            "nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}],"scene":0
        });
        change(&mut model);
        let mut metadata = model.to_string().into_bytes();
        metadata.resize(metadata.len().next_multiple_of(4), b' ');
        let padded = metadata.len() as u32;
        let mut bytes = Vec::new();
        for word in [0x46546c67, 2, 28 + padded + 44, padded, 0x4e4f534a] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(metadata);
        bytes.extend(44_u32.to_le_bytes());
        bytes.extend(0x004e4942_u32.to_le_bytes());
        for n in triangle().positions {
            bytes.extend(n.to_le_bytes());
        }
        for n in [0_u16, 1, 2, 0] {
            bytes.extend(n.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn glb_flattens_rotated_and_scaled_instances() -> Result<(), String> {
        let simple = sculpture_from_glb(&make_glb(|_| {}))?;
        assert_eq!(simple.positions.len(), 9);
        assert_eq!(simple.triangles.len(), 3);
        let mesh = sculpture_from_glb(&make_glb(|j| {
            j["nodes"] = json!([{"children":[1,2],"rotation":[0,0,0.3_f64.sin(),0.3_f64.cos()]},{"mesh":0,"translation":[-2,0,0]},{"mesh":0,"translation":[2,0,0],"scale":[1,2,1]}]);
        }))?;
        assert_eq!(mesh.positions.len(), 18);
        assert_eq!(mesh.triangles, [0, 1, 2, 3, 4, 5]);
        assert_ne!(&mesh.positions[..9], &mesh.positions[9..]);
        let edge = sub(point(&mesh.positions, 3), point(&mesh.positions, 0));
        assert!((edge[1].atan2(edge[0]) - 0.6).abs() < 1e-6);
        let tall = sub(point(&mesh.positions, 15), point(&mesh.positions, 9));
        assert!((length(tall) / length(edge) - 2.).abs() < 1e-6);
        Ok(())
    }

    #[test]
    fn glb_rejects_external_compressed_cyclic_and_invalid_inputs() {
        let changes: [fn(&mut Value); 10] = [
            |j| j["buffers"][0]["uri"] = json!("https://example.invalid/model.bin"),
            |j| j["images"] = json!([{"uri":"https://example.invalid/image.png"}]),
            |j| j["extensionsRequired"] = json!(["KHR_draco_mesh_compression"]),
            |j| j["nodes"][0]["children"] = json!([0]),
            |j| j["nodes"][0]["skin"] = json!(0),
            |j| j["accessors"][0]["count"] = json!(9999999),
            |j| j["accessors"][0]["byteOffset"] = json!(-10),
            |j| j["bufferViews"][0]["byteStride"] = json!(13),
            |j| j["meshes"][0]["primitives"][0]["targets"] = json!([{}]),
            |j| j["nodes"][0]["rotation"] = json!([0, 0, 0, 0]),
        ];
        for (i, change) in changes.into_iter().enumerate() {
            assert!(sculpture_from_glb(&make_glb(change)).is_err(), "case {i}");
        }
        let mut bytes = make_glb(|_| {});
        bytes.pop();
        assert!(sculpture_from_glb(&bytes).is_err());
    }

    #[test]
    fn image_headers_are_bounded() {
        let mut png = [0; 24];
        png[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
        png[16..20].copy_from_slice(&9000_u32.to_be_bytes());
        png[20..].copy_from_slice(&3000_u32.to_be_bytes());
        assert_eq!(image_dimensions(&png), Some((9000, 3000, "image/png")));
        assert_eq!(image_dimensions(&png[..23]), None);
        for marker in 192..=194 {
            let jpg = [
                255, 216, 255, 224, 0, 2, 255, 255, marker, 0, 8, 8, 0, 60, 0, 80, 1,
            ];
            assert_eq!(image_dimensions(&jpg), Some((80, 60, "image/jpeg")));
            assert_eq!(image_dimensions(&jpg[..16]), None);
        }
    }

    #[test]
    fn relief_preserves_alpha_and_limits_sampling() -> Result<(), String> {
        let mut data = Vec::new();
        for y in 0..80 {
            for x in 0..100 {
                data.extend([x * 2, y * 3, 120, if x > 12 && x < 85 { 255 } else { 0 }]);
            }
        }
        let mesh = sculpture_from_pixels(100, 80, &data, 0.22)?;
        assert!(mesh.positions.len() <= 72 * 72 * 3);
        assert!(mesh.triangles.len() < 71 * 71 * 6);
        assert!(
            mesh.positions
                .as_chunks::<3>()
                .0
                .iter()
                .map(|p| p[2].to_bits())
                .collect::<HashSet<_>>()
                .len()
                > 50
        );
        assert!(
            sculpture_from_pixels(2, 2, &[0; 16], 0.22).is_err_and(|e| e.contains("transparent"))
        );
        Ok(())
    }

    #[test]
    fn glyph_controls_stay_within_budget() {
        assert_eq!(
            normalize_glyph_options(Some(f64::INFINITY), Some(f64::NAN), Some(-900.)),
            GlyphOptions {
                speed: 1.,
                cell_size: 10.,
                turn: -180.
            }
        );
        assert_eq!(
            normalize_glyph_options(Some(0.), Some(1.), Some(720.)),
            GlyphOptions {
                speed: 0.,
                cell_size: 7.,
                turn: 180.
            }
        );
        for (w, h) in [
            (0., 0.),
            (390., 340.),
            (20000., 10000.),
            (f64::NAN, f64::INFINITY),
        ] {
            let g = glyph_grid(w, h, 7.);
            assert!((1..=140).contains(&g.columns) && (1..=90).contains(&g.rows));
            assert!(g.cell_width.is_finite() && g.cell_height.is_finite());
        }
    }

    fn ink(bytes: &[u8]) -> usize {
        bytes.iter().filter(|&&v| v != 0).count()
    }

    #[test]
    fn meshes_have_distinct_shaded_rotating_silhouettes() {
        let mut silhouettes = HashSet::new();
        for form in [GlyphForm::Seed, GlyphForm::Bloom, GlyphForm::Pebble] {
            let mesh = create_glyph_mesh(form);
            assert!(mesh.positions.len() > 1000 && mesh.positions.iter().all(|v| v.is_finite()));
            let g = glyph_grid(420., 340., 10.);
            let cells = rasterize_glyphs(&mesh, g, 0.35, -0.2);
            assert!(ink(&cells) > 250);
            assert!(
                cells
                    .iter()
                    .filter(|&&v| v != 0)
                    .collect::<HashSet<_>>()
                    .len()
                    >= 5
            );
            assert_eq!(cells.len(), g.columns * g.rows);
            let text = glyph_text(&cells, g.columns);
            assert_eq!(text.lines().count(), g.rows);
            let render = |yaw| glyph_text(&rasterize_glyphs(&mesh, g, yaw, -0.2), g.columns);
            assert_ne!(text, render(1.25));
            assert_eq!(text, render(0.35));
            silhouettes.insert(text);
        }
        assert_eq!(silhouettes.len(), 3);
    }

    #[test]
    fn seven_prints_follow_the_same_surface() -> Result<(), String> {
        let raw = create_glyph_mesh(GlyphForm::Bloom);
        let mesh = sculpture_geometry(&SculptureGeometryInput {
            positions: raw.positions,
            triangles: Some(raw.triangles.into_iter().map(u32::from).collect()),
            normals: Some(raw.normals),
        })?;
        let g = sculpture_grid(420., 360., 2.);
        let frame = rasterize_sculpture(&mesh, g, 0.7, -0.3, 1.15);
        let mut signatures = HashSet::new();
        let mut record = |marks: Vec<u8>, minimum| {
            assert!(ink(&marks) > minimum);
            assert!(
                marks
                    .iter()
                    .zip(&frame.coverage)
                    .all(|(&m, &c)| m == 0 || c != 0)
            );
            signatures.insert(marks);
        };
        for pattern in [
            DitherPattern::Ordered,
            DitherPattern::Halftone,
            DitherPattern::Diffusion,
            DitherPattern::Stipple,
        ] {
            record(
                sculpture_print(
                    &frame,
                    PrintOptions {
                        pattern,
                        ..Default::default()
                    },
                ),
                500,
            );
        }
        for treatment in [
            InkTreatment::Hatch,
            InkTreatment::Crosshatch,
            InkTreatment::Contour,
        ] {
            let opts = PrintOptions {
                kind: PrintKind::Ink,
                treatment,
                ..Default::default()
            };
            let marks = sculpture_print(&frame, opts);
            assert_ne!(
                marks,
                sculpture_print(
                    &frame,
                    PrintOptions {
                        angle: 40.,
                        relief: 0.,
                        mark_size: 12.,
                        ..opts
                    }
                )
            );
            record(marks, 300);
        }
        assert_eq!(signatures.len(), 7);
        assert_eq!(ink(&frame.coverage[..g.columns]), 0);
        assert_eq!(ink(&frame.coverage[frame.coverage.len() - g.columns..]), 0);
        let glyphs = rasterize_sculpture(&mesh, glyph_grid(420., 340., 10.), 0.35, -0.2, 1.);
        let edged = sculpture_characters(&glyphs, GlyphSet::Density, true);
        assert_ne!(
            edged,
            sculpture_characters(&glyphs, GlyphSet::Density, false)
        );
        assert!(edged.iter().any(|&ch| "/\\|_".contains(ch)));
        assert!(
            sculpture_characters(&glyphs, GlyphSet::Digits, true)
                .iter()
                .all(|&ch| " .0123456789".contains(ch))
        );
        use crate::ui::{SculptureView, normalize_sculpture_view};
        assert_eq!(
            normalize_sculpture_view(SculptureView {
                turn: 725.,
                pitch: 999.,
                zoom: f64::INFINITY
            }),
            SculptureView {
                turn: 5.,
                pitch: 80.,
                zoom: 1.
            }
        );
        assert_eq!(
            sculpture_print_path(&[0, 255, 255, 255, 0, 0], 3),
            "M1 0h2v1h-2zM0 1h1v1h-1z"
        );
        Ok(())
    }

    #[test]
    fn overdraw_reduces_sampling_before_rasterization() -> Result<(), String> {
        let mesh = sculpture_geometry(&SculptureGeometryInput {
            triangles: Some([0, 1, 2].repeat(2000)),
            ..centered()
        })?;
        let frame = rasterize_sculpture(&mesh, sculpture_grid(420., 360., 2.), 0.35, -0.2, 1.);
        assert!(frame.sampling > 2.);
        assert!(ink(&frame.coverage) > 500);
        assert_eq!(frame.coverage.len(), frame.grid.columns * frame.grid.rows);
        Ok(())
    }

    #[test]
    fn stage_respects_normals_and_pixel_limits() -> Result<(), String> {
        let mesh = sculpture_geometry(&SculptureGeometryInput {
            positions: vec![0., 0., 0., 0., 1., 0., 1., 0., 0.],
            normals: Some([0., 0., 1.].repeat(3)),
            triangles: None,
        })?;
        assert_eq!(orient_sculpture_triangles(&mesh), [0, 2, 1]);
        assert_eq!(mesh.triangles, [0, 1, 2]);
        for (w, h, dpr) in [
            (1200., 420., 3.),
            (390., 300., 2.),
            (1e7, 1e7, 10.),
            (f64::NAN, f64::INFINITY, f64::NAN),
        ] {
            let size = material_pixel_size(w, h, dpr);
            assert!(size.width * size.height <= 1_000_000);
            assert!((1..=2048).contains(&size.width) && (1..=2048).contains(&size.height));
        }
        Ok(())
    }

    #[test]
    fn local_stir_advects_then_settles() {
        let mut field = create_velocity_field(80., 60.);
        stir_velocity_field(&mut field, 0.35, 0.55, 0.4, -0.3, 0.12, 0.35);
        let energy = |f: &VelocityField| {
            f.x.iter()
                .zip(&f.y)
                .map(|(x, y)| x.abs() as f64 + y.abs() as f64)
                .sum::<f64>()
        };
        let initial = energy(&field);
        assert!(initial > 1.);
        let before = field.x.clone();
        advance_velocity_field(&mut field, 1. / 30., 1.);
        assert_ne!(field.x, before);
        for _ in 0..700 {
            advance_velocity_field(&mut field, 1. / 30., 1.);
        }
        assert!(energy(&field) < initial * 0.001);
        stir_velocity_field(
            &mut field,
            f64::NAN,
            f64::INFINITY,
            f64::NAN,
            f64::INFINITY,
            f64::INFINITY,
            0.35,
        );
        assert!(field.x.iter().chain(&field.y).all(|v| v.is_finite()));
        clear_velocity_field(&mut field);
        assert_eq!(energy(&field), 0.);
    }

    #[test]
    fn velocity_allocation_is_bounded_and_neutral() {
        let mut f = create_velocity_field(f64::INFINITY, 1e9);
        assert!(f.width * f.height <= 96 * 72);
        assert_eq!(f.texture.len(), f.width * f.height * 4);
        advance_velocity_field(&mut f, f64::NAN, f64::NAN);
        assert!(
            f.texture
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| *p == [128, 128, 0, 255])
        );
    }

    #[test]
    fn reproducible_particles_return_after_pulse() -> Result<(), String> {
        let mesh = sculpture_geometry(&centered())?;
        let a = sample_sculpture_surface(&mesh, 800., 9.)?;
        assert_eq!(a, sample_sculpture_surface(&mesh, 800., 9.)?);
        assert_eq!(a.len(), 2400);
        for p in a.as_chunks::<3>().0 {
            assert_eq!(p[2], 0.);
            assert!((-0.9..=0.9).contains(&p[0]));
        }
        let mut state = create_particle_spring(a);
        pulse_particle_spring(&mut state, 1.);
        step_particle_spring(&mut state, 1. / 30., 1., 1., None);
        let distance = |s: &ParticleSpring| {
            s.positions
                .iter()
                .zip(&s.rest)
                .map(|(&x, &r)| (x as f64 - r as f64).abs())
                .sum::<f64>()
        };
        let displaced = distance(&state);
        assert!(displaced > 1.);
        for _ in 0..800 {
            step_particle_spring(&mut state, 1. / 30., 1., 1., None);
        }
        assert!(distance(&state) < displaced * 0.001);
        reset_particle_spring(&mut state);
        assert_eq!(state.positions, state.rest);
        Ok(())
    }

    #[test]
    fn particles_survive_extreme_inputs() -> Result<(), String> {
        let mesh = sculpture_geometry(&centered())?;
        let particles = sample_sculpture_surface(&mesh, 1e9, f64::NAN)?;
        assert_eq!(particles.len(), 8000 * 3);
        let mut state = create_particle_spring(particles);
        let pointer = ParticlePointer {
            x: 0.,
            y: 0.,
            z: 0.,
            radius: f64::INFINITY,
            strength: f64::INFINITY,
            swirl: f64::INFINITY,
        };
        for _ in 0..30 {
            pulse_particle_spring(&mut state, f64::INFINITY);
            step_particle_spring(&mut state, 1e6, f64::INFINITY, f64::NAN, Some(pointer));
        }
        assert!(
            state
                .positions
                .iter()
                .chain(&state.velocities)
                .all(|v| v.is_finite())
        );
        assert!(state.positions.iter().all(|v| v.abs() < 4.));
        Ok(())
    }
}
