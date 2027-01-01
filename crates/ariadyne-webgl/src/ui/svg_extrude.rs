//! Bounded SVG fill geometry shared by ShapeScene and sculpture imports.
//! Rings close implicitly. Their first vertex is stored only once.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};

type Point = [f32; 2];
type Ring = Vec<Point>;
type Vertex = [f32; 3];
const EPS: f32 = 1e-4;
const MAX_POINTS: usize = 16_000 / 12;

/// Sampling, bevel and object-space transforms for a filled SVG.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtrudeOptions {
    /// Distance between the two side-wall rims.
    pub depth: f32,
    /// Round both cap edges.
    pub bevel_enabled: bool,
    /// Bands on each rounded edge.
    pub bevel_segments: usize,
    /// Outward expansion at the wall.
    pub bevel_size: f32,
    /// Additional axial extent beyond each rim.
    pub bevel_thickness: f32,
    /// Line segments per Bézier or arc.
    pub curve_segments: usize,
    /// Reflect SVG coordinates into Y-up space.
    pub flip_y: bool,
    /// Place the bounds midpoint at the origin.
    pub center: bool,
    /// Uniform final scale.
    pub scale: f32,
    /// Maximum angle between faces sharing a smoothed normal.
    pub crease_angle_rad: f32,
}

impl Default for ExtrudeOptions {
    fn default() -> Self {
        Self {
            depth: 18.,
            bevel_enabled: true,
            bevel_segments: 5,
            bevel_size: 2.4,
            bevel_thickness: 6.,
            curve_segments: 8,
            flip_y: true,
            center: true,
            scale: 0.018,
            crease_angle_rad: FRAC_PI_3,
        }
    }
}

/// ShapeScene's centered, beveled silhouette preset.
pub fn shape_scene_extrude_options() -> ExtrudeOptions {
    ExtrudeOptions::default()
}

/// Indexed triangle mesh with parallel XYZ buffers.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtrudedMesh {
    /// Packed object-space coordinates.
    pub positions: Vec<f32>,
    /// Packed unit normals, split at creases.
    pub normals: Vec<f32>,
    /// Counterclockwise triangles viewed from outside.
    pub indices: Vec<u16>,
}

fn delta(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn length([x, y]: Point) -> f32 {
    x.hypot(y)
}

fn turn(a: Point, b: Point, c: Point) -> f64 {
    let [x, y] = delta(b, a).map(f64::from);
    let [u, v] = delta(c, a).map(f64::from);
    x * v - y * u
}

fn edges<T>(points: &[T]) -> impl Iterator<Item = (&T, &T)> {
    points.iter().zip(points.iter().cycle().skip(1))
}

fn area(r: &[Point]) -> f64 {
    edges(r).map(|(&a, &b)| turn(r[0], a, b)).sum::<f64>() / 2.
}

fn push(r: &mut Ring, p: Point) -> Result<(), String> {
    if !p.iter().all(|v| v.is_finite() && v.abs() <= 1e12) {
        return Err("Invalid SVG coordinate".into());
    }
    if r.last().is_none_or(|&q| length(delta(p, q)) > EPS) {
        if r.len() > MAX_POINTS {
            return Err("Too many SVG points".into());
        }
        r.push(p);
    }
    Ok(())
}

fn finish(mut r: Ring, rings: &mut Vec<Ring>) -> Result<(), String> {
    if r.len() > 1 && length(delta(r[0], r[r.len() - 1])) <= EPS {
        r.pop();
    }
    if r.len() >= 3 && area(&r).abs() > 1e-10 {
        if rings.iter().map(Vec::len).sum::<usize>() + r.len() > MAX_POINTS {
            return Err("Too many sampled SVG points".into());
        }
        rings.push(r);
    }
    Ok(())
}

// Consume exactly one flag in arc context, even in runs such as "0110".
struct Numbers<'a>(&'a str);
impl Numbers<'_> {
    fn peek(&mut self) -> Option<u8> {
        self.0 = self
            .0
            .trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        self.0.as_bytes().first().copied()
    }
    fn flag(&mut self) -> Result<bool, String> {
        let Some(c @ (b'0' | b'1')) = self.peek() else {
            return Err("Expected SVG arc flag".into());
        };
        self.0 = &self.0[1..];
        Ok(c == b'1')
    }
    fn number(&mut self) -> Result<f32, String> {
        let _ = self.peek();
        let b = self.0.as_bytes();
        let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1
        }
        if b.get(i) == Some(&b'.') {
            i += 1;
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1
            }
        }
        if matches!(b.get(i), Some(b'e' | b'E')) {
            i += 1;
            i += usize::from(matches!(b.get(i), Some(b'+' | b'-')));
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1
            }
        }
        let value = scalar(&self.0[..i])?;
        self.0 = &self.0[i..];
        Ok(value)
    }
    fn point(&mut self, origin: Point) -> Result<Point, String> {
        Ok([origin[0] + self.number()?, origin[1] + self.number()?])
    }
}

fn scalar(s: &str) -> Result<f32, String> {
    s.trim()
        .parse::<f32>()
        .ok()
        .filter(|x| x.is_finite() && x.abs() <= 1e12)
        .ok_or_else(|| "Invalid SVG number".into())
}

fn arc(
    input: &mut Numbers<'_>,
    r: &mut Ring,
    start: Point,
    origin: Point,
    n: usize,
) -> Result<Point, String> {
    let [mut rx, mut ry] = input.point([0.; 2])?.map(|v| f64::from(v.abs()));
    let (sin, cos) = f64::from(input.number()?).to_radians().sin_cos();
    let large = input.flag()?;
    let sweep = input.flag()?;
    let end = input.point(origin)?;
    if rx == 0. || ry == 0. || start == end {
        push(r, end)?;
        return Ok(end);
    }
    // Work in the rotated unit ellipse. Expand radii when the chord is too long.
    let [dx, dy] = delta(start, end).map(f64::from);
    let mut x = (cos * dx + sin * dy) / (2. * rx);
    let mut y = (cos * dy - sin * dx) / (2. * ry);
    let factor = x.hypot(y).max(1.);
    rx *= factor;
    ry *= factor;
    x /= factor;
    y /= factor;
    let k = ((1. / (x * x + y * y) - 1.).max(0.)).sqrt() * if large == sweep { -1. } else { 1. };
    let (cx, cy) = (k * y, -k * x);
    let a = (y - cy).atan2(x - cx);
    let mut span = (-y - cy).atan2(-x - cx) - a;
    if sweep && span < 0. {
        span += std::f64::consts::TAU
    }
    if !sweep && span > 0. {
        span -= std::f64::consts::TAU
    }
    for i in 1..n {
        let (s, c) = (a + span * i as f64 / n as f64).sin_cos();
        let (u, v) = (rx * (cx + c), ry * (cy + s));
        push(
            r,
            [
                (start[0] + end[0]) * 0.5 + (cos * u - sin * v) as f32,
                (start[1] + end[1]) * 0.5 + (sin * u + cos * v) as f32,
            ],
        )?;
    }
    push(r, end)?;
    Ok(end)
}

/// Flatten filled path data, including implicit closing edges and relative commands.
pub fn parse_svg_path_contours(
    d: &str,
    curve_segments: usize,
) -> Result<Vec<Vec<[f32; 2]>>, String> {
    if d.len() > 128_000 {
        return Err("SVG path too long".into());
    }
    let n = curve_segments.clamp(1, 128);
    let mut input = Numbers(d);
    let mut rings = Vec::new();
    let mut ring = Ring::new();
    let mut p = [0.; 2];
    let mut start = p;
    let mut cmd = b' ';
    let mut control: Option<(bool, Point)> = None;
    let mut moved = false;
    while let Some(c) = input.peek() {
        if c.is_ascii_alphabetic() {
            cmd = c;
            input.0 = &input.0[1..];
        }
        let op = cmd.to_ascii_uppercase();
        if !moved && op != b'M' {
            return Err("Expected SVG moveto".into());
        }
        let origin = if cmd.is_ascii_lowercase() { p } else { [0.; 2] };
        let prev = control.take();
        if op == b'M' {
            finish(std::mem::take(&mut ring), &mut rings)?;
            p = input.point(origin)?;
            start = p;
            moved = true;
            cmd = if cmd == b'm' { b'l' } else { b'L' };
            push(&mut ring, p)?;
            continue;
        }
        if op == b'Z' {
            finish(std::mem::take(&mut ring), &mut rings)?;
            p = start;
            cmd = b' ';
            continue;
        }
        if ring.is_empty() {
            push(&mut ring, p)?;
        }
        p = match op {
            b'L' => input.point(origin)?,
            b'H' => [origin[0] + input.number()?, p[1]],
            b'V' => [p[0], origin[1] + input.number()?],
            b'A' => arc(&mut input, &mut ring, p, origin, n)?,
            b'C' | b'S' | b'Q' | b'T' => {
                let cubic = matches!(op, b'C' | b'S');
                let a = if matches!(op, b'S' | b'T') {
                    match prev {
                        Some((kind, q)) if kind == cubic => delta(p, delta(q, p)),
                        _ => p,
                    }
                } else {
                    input.point(origin)?
                };
                let b = if cubic { input.point(origin)? } else { a };
                control = Some((cubic, b));
                let end = input.point(origin)?;
                for i in 1..n {
                    let t = i as f32 / n as f32;
                    let u = 1. - t;
                    push(
                        &mut ring,
                        [0, 1].map(|j| {
                            if cubic {
                                u * u * u * p[j]
                                    + 3. * u * u * t * a[j]
                                    + 3. * u * t * t * b[j]
                                    + t * t * t * end[j]
                            } else {
                                u * u * p[j] + 2. * u * t * a[j] + t * t * end[j]
                            }
                        }),
                    )?;
                }
                end
            }
            _ => return Err("Invalid SVG path command".into()),
        };
        push(&mut ring, p)?;
    }
    finish(ring, &mut rings)?;
    Ok(rings)
}

type Attributes<'a> = std::collections::BTreeMap<&'a str, &'a str>;

fn attributes<'a>(source: &mut &'a str) -> Result<(Attributes<'a>, bool), String> {
    let mut attrs = Attributes::new();
    loop {
        let text = source.trim_start();
        for (suffix, closed) in [("/>", true), (">", false)] {
            if let Some(rest) = text.strip_prefix(suffix) {
                *source = rest;
                return Ok((attrs, closed));
            }
        }
        if text.len() == source.len() {
            return Err("Expected attribute separator".into());
        }
        let (key, tail) = text.split_once('=').ok_or("Expected SVG attribute")?;
        let key = key.trim_end();
        if key.is_empty()
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_:.-".contains(&b))
        {
            return Err("Invalid SVG attribute".into());
        }
        let tail = tail.trim_start();
        let Some(quote @ ('\'' | '"')) = tail.chars().next() else {
            return Err("Expected quoted SVG value".into());
        };
        let (value, rest) = tail[1..]
            .split_once(quote)
            .ok_or("Unclosed SVG attribute")?;
        let name = key.to_ascii_lowercase();
        let compact: String = value
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if name.starts_with("on")
            || name.contains("href")
            || name.contains("src")
            || value.contains(['&', '<'])
            || ["url(", "@import", "javascript:"]
                .iter()
                .any(|&pattern| compact.contains(pattern))
        {
            return Err("Active content or external SVG reference".into());
        }
        if attrs.insert(key, value).is_some() {
            return Err("Duplicate SVG attribute".into());
        }
        *source = rest;
    }
}

fn primitive(name: &str, a: &Attributes<'_>, segments: usize) -> Result<Vec<Ring>, String> {
    let value = |key: &str| a.get(key).map_or(Ok(0.), |s| scalar(s));
    let n = segments.clamp(1, 128);
    let mut r = Ring::new();
    match name {
        "path" => return parse_svg_path_contours(a.get("d").copied().unwrap_or_default(), n),
        "polygon" | "polyline" => {
            let mut nums = Numbers(a.get("points").copied().unwrap_or_default());
            while nums.peek().is_some() {
                push(&mut r, nums.point([0.; 2])?)?;
            }
        }
        "ellipse" | "circle" => {
            let (x, y) = (value("cx")?, value("cy")?);
            let (rx, ry) = if name == "circle" {
                let radius = value("r")?;
                (radius, radius)
            } else {
                (value("rx")?, value("ry")?)
            };
            if rx > 0. && ry > 0. {
                let count = 2 * n.max(3);
                for i in 0..count {
                    let (s, c) = (TAU * i as f32 / count as f32).sin_cos();
                    push(&mut r, [x + rx * c, y + ry * s])?;
                }
            }
        }
        "rect" => {
            let (x, y, w, h) = (value("x")?, value("y")?, value("width")?, value("height")?);
            if w <= 0. || h <= 0. {
                return Ok(Vec::new());
            }
            let rx = value(if a.contains_key("rx") { "rx" } else { "ry" })?.min(w / 2.);
            let ry = value(if a.contains_key("ry") { "ry" } else { "rx" })?.min(h / 2.);
            if rx <= 0. || ry <= 0. {
                for p in [[x, y], [x + w, y], [x + w, y + h], [x, y + h]] {
                    push(&mut r, p)?;
                }
            } else {
                for (cx, cy, angle) in [
                    (x + w - rx, y + ry, -FRAC_PI_2),
                    (x + w - rx, y + h - ry, 0.),
                    (x + rx, y + h - ry, FRAC_PI_2),
                    (x + rx, y + ry, PI),
                ] {
                    for i in 0..=n {
                        let (s, c) = (angle + FRAC_PI_2 * i as f32 / n as f32).sin_cos();
                        push(&mut r, [cx + rx * c, cy + ry * s])?;
                    }
                }
            }
        }
        _ => {}
    }
    let mut rings = Vec::new();
    finish(r, &mut rings)?;
    Ok(rings)
}

// Preserve element boundaries. Only subpaths of the same fill can cut holes.
fn document(mut source: &str, n: usize) -> Result<Vec<Vec<Ring>>, String> {
    if source.len() > 128_000 || source.bytes().filter(u8::is_ascii_alphabetic).count() > 6000 {
        return Err("SVG exceeds byte or command limit".into());
    }
    let lower = source.to_ascii_lowercase();
    if lower.contains("<!doctype") || lower.contains("<!entity") {
        return Err("SVG declarations forbidden".into());
    }
    let mut stack: Vec<(&str, bool)> = Vec::new();
    let mut groups = Vec::new();
    let mut elements = 0;
    let mut budget = 0;
    let mut shapes = 0;
    source = source.trim_start();
    if source
        .strip_prefix("<?xml")
        .is_some_and(|tail| tail.starts_with(char::is_whitespace))
    {
        source = source.split_once("?>").ok_or("Invalid XML declaration")?.1;
    }
    while !source.is_empty() {
        let (text, tag) = source.split_once('<').unwrap_or((source, ""));
        if stack.is_empty() && !text.trim().is_empty() {
            return Err("Text outside SVG".into());
        }
        if tag.is_empty() {
            if source.contains('<') {
                return Err("Incomplete SVG tag".into());
            }
            break;
        }
        if let Some(comment) = tag.strip_prefix("!--") {
            source = comment.split_once("-->").ok_or("Unclosed SVG comment")?.1;
            continue;
        }
        if let Some(close) = tag.strip_prefix('/') {
            let (name, rest) = close.split_once('>').ok_or("Invalid SVG end tag")?;
            if stack.pop().map(|(key, _)| key) != Some(name.trim_end()) {
                return Err("Mismatched SVG tags".into());
            }
            source = rest;
            continue;
        }
        let end = tag
            .find(|c: char| c.is_whitespace() || c == '/' || c == '>')
            .ok_or("Incomplete SVG tag")?;
        let name = &tag[..end];
        if stack.is_empty() && (elements != 0 || name != "svg") {
            return Err("Expected one svg root".into());
        }
        elements += 1;
        if elements > 64 {
            return Err("More than 64 SVG elements".into());
        }
        if !matches!(
            name,
            "svg"
                | "g"
                | "path"
                | "circle"
                | "ellipse"
                | "rect"
                | "polygon"
                | "polyline"
                | "title"
                | "desc"
        ) {
            return Err(format!("Unsupported SVG element <{name}>"));
        }
        source = &tag[end..];
        let (attrs, closed) = attributes(&mut source)?;
        let inherited = stack.last().is_none_or(|&(_, filled)| filled);
        let style = attrs.get("style").and_then(|style| {
            style
                .split(';')
                .rev()
                .filter_map(|s| s.split_once(':'))
                .find(|(k, _)| k.trim().eq_ignore_ascii_case("fill"))
                .map(|(_, v)| v)
        });
        let filled = style
            .or(attrs.get("fill").copied())
            .map(str::trim)
            .filter(|v| !v.eq_ignore_ascii_case("inherit"))
            .map_or(inherited, |v| !v.eq_ignore_ascii_case("none"));
        if filled {
            let rings = primitive(name, &attrs, n)?;
            budget += rings.iter().map(Vec::len).sum::<usize>();
            if budget > MAX_POINTS {
                return Err("SVG exceeds vertex budget".into());
            }
            if !rings.is_empty() {
                let holes = classify(&rings).iter().filter(|info| info.hole).count();
                shapes += rings.len() - holes;
                budget += holes;
                if budget > MAX_POINTS || shapes > 64 {
                    return Err("Too many SVG shapes or vertices".into());
                }
                groups.push(rings);
            }
        }
        if !closed {
            stack.push((name, filled));
        }
    }
    if !stack.is_empty() || groups.is_empty() {
        return Err("Expected a complete SVG with closed filled shapes".into());
    }
    Ok(groups)
}

/// Validate the restricted SVG import format and sample all filled outlines.
pub fn parse_svg_document_contours(
    source: &str,
    curve_segments: usize,
) -> Result<Vec<Vec<[f32; 2]>>, String> {
    Ok(document(source, curve_segments)?
        .into_iter()
        .flatten()
        .collect())
}

fn inside(p: Point, r: &[Point]) -> bool {
    edges(r).fold(false, |odd, (&a, &b)| {
        odd ^ ((a[1] > p[1]) != (b[1] > p[1]) && (turn(a, b, p) > 0.) == (b[1] > a[1]))
    })
}

struct Nesting {
    parent: Option<usize>,
    hole: bool,
}

fn classify(rings: &[Ring]) -> Vec<Nesting> {
    let sizes: Vec<_> = rings.iter().map(|r| area(r).abs()).collect();
    rings
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let parents =
                (0..rings.len()).filter(|&j| sizes[j] > sizes[i] && inside(r[0], &rings[j]));
            let mut parent = None;
            let mut hole = false;
            for j in parents {
                hole = !hole;
                if parent.is_none_or(|k: usize| sizes[j] < sizes[k]) {
                    parent = Some(j)
                }
            }
            Nesting { parent, hole }
        })
        .collect()
}

fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    if [c, d].contains(&a) || [c, d].contains(&b) {
        return false;
    }
    let (x, y) = (turn(a, b, c), turn(a, b, d));
    let (u, v) = (turn(c, d, a), turn(c, d, b));
    if x == 0. && y == 0. {
        return (0..2)
            .all(|j| a[j].min(b[j]) <= c[j].max(d[j]) && c[j].min(d[j]) <= a[j].max(b[j]));
    }
    x * y <= 0. && u * v <= 0.
}

// Process holes from the right so the ray can also land on a previous bridge.
// Reuse both endpoint indices across the cut to keep the side walls watertight.
fn bridge(poly: &mut Vec<usize>, hole: &[usize], points: &[Point]) -> Result<(), String> {
    let h = points[hole[0]];
    let ray = edges(poly)
        .filter_map(|(&a, &b)| {
            let (p, q) = (points[a], points[b]);
            if (p[1] > h[1]) == (q[1] > h[1]) {
                return None;
            }
            let x = p[0] + (h[1] - p[1]) * (q[0] - p[0]) / (q[1] - p[1]);
            (x >= h[0]).then_some((x, a, b))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .ok_or("Hole has no enclosing edge")?;
    let mut candidates: Vec<_> = (0..poly.len())
        .filter(|&i| points[poly[i]][0] >= h[0])
        .collect();
    candidates.sort_by(|&i, &j| {
        let rank = |k: usize| poly[k] != ray.1 && poly[k] != ray.2;
        rank(i).cmp(&rank(j)).then_with(|| {
            length(delta(points[poly[i]], h)).total_cmp(&length(delta(points[poly[j]], h)))
        })
    });
    let boundary: Ring = poly.iter().map(|&i| points[i]).collect();
    let i = candidates
        .into_iter()
        .find(|&i| {
            let p = boundary[i];
            p != h
                && inside([(p[0] + h[0]) / 2., (p[1] + h[1]) / 2.], &boundary)
                && !edges(&boundary).any(|(&a, &b)| intersects(h, p, a, b))
        })
        .ok_or("Cannot bridge SVG hole")?;
    let end = poly[i];
    poly.splice(i + 1..i + 1, hole.iter().copied().chain([hole[0], end]));
    Ok(())
}

fn triangulate(mut poly: Vec<usize>, points: &[Point]) -> Result<Vec<[usize; 3]>, String> {
    let mut faces = Vec::new();
    let mut cursor = 0;
    let mut misses = 0;
    for _ in 0..poly.len() * poly.len() + 64 {
        let n = poly.len();
        if n < 3 {
            return Ok(faces);
        }
        cursor %= n;
        let tri = [
            poly[(cursor + n - 1) % n],
            poly[cursor],
            poly[(cursor + 1) % n],
        ];
        let [a, b, c] = tri.map(|i| points[i]);
        if turn(a, b, c) > 0.
            && !poly.iter().any(|&i| {
                let p = points[i];
                !tri.contains(&i)
                    && turn(a, b, p) >= 0.
                    && turn(b, c, p) >= 0.
                    && turn(c, a, p) >= 0.
            })
        {
            faces.push(tri);
            poly.remove(cursor);
            misses = 0;
        } else {
            cursor += 1;
            misses += 1;
            if misses >= n {
                break;
            }
        }
    }
    Err("Degenerate or intersecting SVG contour".into())
}

// Discard the least significant local triangle first. Keeping at most 160
// samples preserves sharp tips while bounding even fully split bevel faces.
// The default 12 rings need at most 72 triangle corners per contour point.
fn simplify(r: &mut Ring, limit: usize) {
    while r.len() > limit {
        let cost =
            |i: usize| turn(r[(i + r.len() - 1) % r.len()], r[i], r[(i + 1) % r.len()]).abs();
        if let Some(i) = (0..r.len()).min_by(|&i, &j| cost(i).total_cmp(&cost(j))) {
            r.remove(i);
        }
    }
}

fn miter(a: Point, b: Point, c: Point, radius: f32) -> Point {
    let perpendicular = |v: Point| {
        let len = length(v).max(EPS);
        [v[1] / len, -v[0] / len]
    };
    let u = perpendicular(delta(b, a));
    let v = perpendicular(delta(c, b));
    let sum = [u[0] + v[0], u[1] + v[1]];
    let len = length(sum);
    let mut gain = (2. / len.max(EPS)).min(1.5) / len.max(EPS);
    // At a reentrant corner the offset can consume a whole neighboring
    // edge. Reserve at least half of each edge for its opposite endpoint.
    for [x, y] in [delta(a, b), delta(c, b)] {
        let advance = radius * (sum[0] * x + sum[1] * y);
        if advance > 0. {
            gain = gain.min(0.49 * (x * x + y * y) / advance);
        }
    }
    [sum[0] * gain, sum[1] * gain]
}

#[derive(Default)]
struct Geometry {
    vertices: Vec<Vertex>,
    faces: Vec<[usize; 3]>,
}

fn profile(o: &ExtrudeOptions) -> Result<Vec<Point>, String> {
    if ![o.depth, o.scale, o.crease_angle_rad]
        .iter()
        .all(|x| x.is_finite())
        || o.depth <= 0.
        || o.scale <= 0.
    {
        return Err("Invalid extrusion transform".into());
    }
    if !o.bevel_enabled || o.bevel_segments == 0 || o.bevel_size == 0. || o.bevel_thickness == 0. {
        return Ok(vec![[0., 0.], [0., o.depth]]);
    }
    if o.bevel_segments > 64
        || ![o.bevel_size, o.bevel_thickness]
            .iter()
            .all(|v| v.is_finite() && *v > 0.)
    {
        return Err("Invalid bevel".into());
    }
    let mut rings = Vec::new();
    for i in 0..o.bevel_segments {
        let (s, c) = (FRAC_PI_2 * i as f32 / o.bevel_segments as f32).sin_cos();
        rings.push([s * o.bevel_size, -c * o.bevel_thickness]);
    }
    rings.push([o.bevel_size, 0.]);
    for i in (0..rings.len()).rev() {
        let [offset, z] = rings[i];
        rings.push([offset, o.depth - z]);
    }
    Ok(rings)
}

impl Geometry {
    fn add<'a>(
        &mut self,
        outer: &[Point],
        holes: impl Iterator<Item = &'a Ring>,
        layers: &[Point],
    ) -> Result<(), String> {
        let mut points = outer.to_vec();
        let mut boundary: Vec<_> = (0..outer.len()).collect();
        let mut walls = vec![boundary.clone()];
        for hole in holes {
            let mut indices: Vec<_> = (points.len()..points.len() + hole.len()).collect();
            points.extend_from_slice(hole);
            let right = (0..indices.len())
                .max_by(|&i, &j| points[indices[i]][0].total_cmp(&points[indices[j]][0]))
                .ok_or("Empty hole")?;
            indices.rotate_left(right);
            walls.push(indices);
        }
        walls[1..].sort_by(|a, b| points[b[0]][0].total_cmp(&points[a[0]][0]));
        let stride = points.len();
        let base = self.vertices.len();
        if base + layers.len() * stride > 16_000
            || self.faces.len() + 2 * layers.len() * stride + 4 * (walls.len() - 1) > 20_004
        {
            return Err("Extrusion exceeds mesh budget".into());
        }
        for hole in &walls[1..] {
            bridge(&mut boundary, hole, &points)?;
        }
        let top = base + (layers.len() - 1) * stride;
        for [a, b, c] in triangulate(boundary, &points)? {
            self.faces.push([base + c, base + b, base + a]);
            self.faces.push([top + a, top + b, top + c]);
        }
        let radius = layers[layers.len() / 2][0];
        let mut offsets = vec![[0.; 2]; stride];
        for wall in &walls {
            for (i, &j) in wall.iter().enumerate() {
                let before = wall[(i + wall.len() - 1) % wall.len()];
                let after = wall[(i + 1) % wall.len()];
                offsets[j] = miter(points[before], points[j], points[after], radius);
            }
        }
        for (layer, &[radius, z]) in layers.iter().enumerate() {
            for (&[x, y], &[dx, dy]) in points.iter().zip(&offsets) {
                self.vertices.push([x + dx * radius, y + dy * radius, z]);
            }
            if layer == 0 {
                continue;
            }
            let prev = base + (layer - 1) * stride;
            for wall in &walls {
                for (&i, &j) in edges(wall) {
                    let (a, b) = (prev + i, prev + j);
                    self.faces.push([a, b, b + stride]);
                    self.faces.push([a, b + stride, a + stride]);
                }
            }
        }
        Ok(())
    }
}

fn dot(a: Vertex, b: Vertex) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross([x, y, z]: Vertex, [u, v, w]: Vertex) -> Vertex {
    [y * w - z * v, z * u - x * w, x * v - y * u]
}

fn unit(v: Vertex) -> Vertex {
    let len = v[0].hypot(v[1]).hypot(v[2]);
    if len < 1e-8 || !len.is_finite() {
        [0., 0., 1.]
    } else {
        v.map(|x| x / len)
    }
}

fn bounds<const N: usize>(points: impl Iterator<Item = [f32; N]>) -> ([f32; N], [f32; N]) {
    let mut low = [f32::INFINITY; N];
    let mut high = [f32::NEG_INFINITY; N];
    for p in points {
        for (i, x) in p.into_iter().enumerate() {
            low[i] = low[i].min(x);
            high[i] = high[i].max(x);
        }
    }
    (low, high)
}

fn smooth(g: Geometry, o: &ExtrudeOptions) -> Result<ExtrudedMesh, String> {
    let (low, high) = bounds(g.vertices.iter().copied());
    let center = [0, 1, 2].map(|i| {
        if o.center {
            low[i] * 0.5 + high[i] * 0.5
        } else {
            0.
        }
    });
    let mut incident = vec![Vec::new(); g.vertices.len()];
    let mut normals = Vec::new();
    for &face in &g.faces {
        let [a, b, c] = face.map(|i| g.vertices[i]);
        let edge = |v: Vertex| [0, 1, 2].map(|i| v[i] - a[i]);
        let normal = unit(cross(edge(b), edge(c)));
        for i in face {
            incident[i].push(normal);
        }
        normals.push(normal);
    }
    let threshold = o.crease_angle_rad.clamp(0., PI).cos();
    let mut mesh = ExtrudedMesh {
        positions: Vec::new(),
        normals: Vec::new(),
        indices: Vec::new(),
    };
    let mut splits: Vec<Vec<(Vertex, u16)>> = vec![Vec::new(); g.vertices.len()];
    for (face, normal) in g.faces.into_iter().zip(normals) {
        for i in face {
            let mut sum = [0.; 3];
            for &other in &incident[i] {
                if other == normal || dot(normal, other) >= threshold {
                    sum = [0, 1, 2].map(|j| sum[j] + other[j]);
                }
            }
            let result = unit(sum);
            let index = if let Some(&(_, index)) = splits[i].iter().find(|(n, _)| *n == result) {
                index
            } else {
                let count = mesh.positions.len() / 3;
                if count >= 16_000.min(usize::from(u16::MAX)) {
                    return Err("Too many split vertices".into());
                }
                let index = u16::try_from(count).map_err(|_| "Index overflow")?;
                let position = [0, 1, 2].map(|j| (g.vertices[i][j] - center[j]) * o.scale);
                if !position.iter().all(|v| v.is_finite()) {
                    return Err("Coordinate overflow".into());
                }
                mesh.positions.extend(position);
                mesh.normals.extend(result);
                splits[i].push((result, index));
                index
            };
            mesh.indices.push(index);
        }
    }
    Ok(mesh)
}

fn extrude(groups: Vec<Vec<Ring>>, o: &ExtrudeOptions) -> Result<ExtrudedMesh, String> {
    let layers = profile(o)?;
    let mut g = Geometry::default();
    for mut rings in groups {
        let nesting = classify(&rings);
        for (r, info) in rings.iter_mut().zip(&nesting) {
            if layers.len() > 2 {
                simplify(r, 160.min(16_000 / (6 * layers.len())));
            }
            if o.flip_y {
                for p in &mut *r {
                    p[1] = -p[1];
                }
            }
            // Normalize after reflection so both caps and walls wind outward.
            if (area(r) > 0.) == info.hole {
                r.reverse();
            }
        }
        for (i, info) in nesting.iter().enumerate() {
            if info.hole {
                continue;
            }
            let holes = rings
                .iter()
                .zip(&nesting)
                .filter(|(_, child)| child.parent == Some(i))
                .map(|(r, _)| r);
            g.add(&rings[i], holes, &layers)?;
        }
    }
    if g.faces.is_empty() {
        return Err("No filled SVG geometry".into());
    }
    smooth(g, o)
}

/// Extrude a single SVG path, treating alternating nesting levels as cutouts.
pub fn extrude_svg_path_d(d: &str, options: &ExtrudeOptions) -> Result<ExtrudedMesh, String> {
    extrude(
        vec![parse_svg_path_contours(d, options.curve_segments)?],
        options,
    )
}

/// Validate and extrude a simple filled SVG document.
pub fn extrude_svg_document(svg: &str, options: &ExtrudeOptions) -> Result<ExtrudedMesh, String> {
    extrude(document(svg, options.curve_segments)?, options)
}

/// Extrude an imported sculpture in SVG units with depth relative to its longest side.
pub fn extrude_shape_for_sculpture(source: &str, depth_ratio: f32) -> Result<ExtrudedMesh, String> {
    let groups = document(source, 6)?;
    let (low, high) = bounds(groups.iter().flatten().flatten().copied());
    let [w, h] = delta(high, low);
    let ratio = if depth_ratio.is_finite() {
        depth_ratio.clamp(0.01, 0.5)
    } else {
        0.14
    };
    extrude(
        groups,
        &ExtrudeOptions {
            depth: w.max(h) * ratio,
            bevel_enabled: false,
            curve_segments: 6,
            center: false,
            scale: 1.,
            ..ExtrudeOptions::default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertex(v: &[f32]) -> Vertex {
        [v[0], v[1], v[2]]
    }
    fn volume(m: &ExtrudedMesh) -> f32 {
        let point = |i: u16| vertex(&m.positions[usize::from(i) * 3..]);
        m.indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| dot(point(t[0]), cross(point(t[1]), point(t[2]))) / 6.)
            .sum()
    }
    fn validate(m: &ExtrudedMesh) {
        assert_eq!(m.positions.len(), m.normals.len());
        assert!(m.positions.iter().all(|v| v.is_finite()));
        for n in m.normals.as_chunks::<3>().0 {
            assert!((dot(vertex(n), vertex(n)).sqrt() - 1.).abs() < 1e-3);
        }
        assert_eq!(m.indices.len() % 3, 0);
        assert!(
            m.indices
                .iter()
                .all(|&i| usize::from(i) < m.positions.len() / 3)
        );
        assert!(m.positions.len() / 3 <= 16_000);
        assert!(m.indices.len() / 3 <= 20_000);
        let (lo, hi) = bounds(m.positions.as_chunks::<3>().0.iter().map(|v| vertex(v)));
        assert!(lo.into_iter().zip(hi).all(|(a, b)| a < b));
        assert!(volume(m) > 0.);
    }
    #[test]
    fn scene_silhouettes_fit_mesh_limits() -> Result<(), String> {
        for name in [
            "star-4",
            "blob-4",
            "heart",
            "crescent",
            "daisy-12",
            "petal-7",
            "aster-9",
            "sunburst-24",
            "clover-soft",
            "cloud-3",
            "pebble-soft",
            "pebble-tall",
            "ribbon-soft",
            "scalloped-square",
            "cushion",
            "seed-wing",
        ] {
            let shape = crate::motion::shapes::find(name).ok_or(name)?;
            let mesh = extrude_svg_path_d(&shape.path(), &shape_scene_extrude_options())
                .map_err(|e| format!("{name}: {e}"))?;
            validate(&mesh);
        }
        Ok(())
    }
    #[test]
    fn rejects_active_and_oversized_input() {
        let square = "<rect width='10' height='10'/>";
        for content in [
            "<!DoCtYpE svg>",
            "<!ENTITY x>",
            "<script/>",
            "<g onClick='x'/>",
            "<g xlink:href='#id'/>",
            "<g src='a'/>",
            "<g fill='URL (#x)'/>",
            "<g style='@Import x'/>",
            "<g data-x='JavaScript:x'/>",
            "<g></svg>",
        ] {
            assert!(
                parse_svg_document_contours(&format!("<svg>{square}{content}</svg>"), 6).is_err(),
                "{content}"
            );
        }
        for extra in [" ".repeat(128_000), "x".repeat(6001), "<g/>".repeat(63)] {
            assert!(
                parse_svg_document_contours(&format!("<svg>{square}{extra}</svg>"), 6).is_err()
            );
        }
        assert!(
            parse_svg_document_contours(&format!("<svg fill='none'>{square}</svg>"), 6).is_err()
        );
    }
    #[test]
    fn primitives_and_inherited_fill() -> Result<(), String> {
        for tag in [
            "<circle cx='6' cy='5' r='3'/>",
            "<ellipse rx='8' ry='5'/>",
            "<rect width='10' height='20' rx='2'/>",
            "<polygon points='0,0 5,0 5,5'/>",
            "<polyline points='0,0 5,0 5,5'/>",
        ] {
            let svg = format!(
                "<?xml version='1.0'?><!--fill--><svg><g fill='none'><circle r='50'/><g fill='red'>{tag}</g></g></svg>"
            );
            assert_eq!(parse_svg_document_contours(&svg, 6)?.len(), 1);
            validate(&extrude_shape_for_sculpture(&svg, 0.2)?);
        }
        Ok(())
    }
    #[test]
    fn ring_volume_excludes_cutout_in_either_winding() -> Result<(), String> {
        for hole in ["M2 2H8V8H2Z", "M2 2V8H8V2Z"] {
            let svg = format!("<svg><path d='M0 0H10V10H0Z{hole}'/></svg>");
            let mesh = extrude_shape_for_sculpture(&svg, 0.2)?;
            validate(&mesh);
            assert!((volume(&mesh) - 128.).abs() < 0.001);
        }
        Ok(())
    }
    #[test]
    fn sculpture_depth_tracks_longest_side() -> Result<(), String> {
        let svg = "<svg><path d='M0 0h20v20h-20z'/></svg>";
        for (ratio, depth) in [(0.2, 4.), (1., 10.), (-1., 0.2), (f32::NAN, 2.8)] {
            let m = extrude_shape_for_sculpture(svg, ratio)?;
            validate(&m);
            let (lo, hi) = bounds(m.positions.as_chunks::<3>().0.iter().map(|v| vertex(v)));
            assert_eq!(lo, [0., -20., 0.]);
            assert!((hi[2] - depth).abs() < 1e-5);
        }
        Ok(())
    }
    #[test]
    fn packed_flags_and_implicit_commands() -> Result<(), String> {
        let rings = parse_svg_path_contours("m.5.3 1e1-5a5 5 0 0110 0l0 10z", 8)?;
        assert_eq!(rings[0][1], [10.5, -4.7]);
        assert_eq!(rings[0][9], [20.5, -4.7]);
        assert!(parse_svg_path_contours("M0 0A2 2 0 21 2 3", 8).is_err());
        Ok(())
    }
}
