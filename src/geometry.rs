//! Procedural geometry for the board, plinth and chess pieces.
//!
//! The pieces are turned on a virtual lathe. The knights are a beveled,
//! hand-drawn silhouette, which gives the set its slightly sculptural character.

use bevy::math::{Vec2, Vec3};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;

fn mesh_from_parts(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Catmull-Rom interpolation for an open 2D polyline.
pub fn smooth_polyline(control: &[Vec2], samples_per_segment: usize) -> Vec<Vec2> {
    if control.len() < 2 {
        return control.to_vec();
    }
    let mut points = Vec::with_capacity(control.len() * samples_per_segment);
    for i in 0..control.len() - 1 {
        let p0 = control[i.saturating_sub(1)];
        let p1 = control[i];
        let p2 = control[i + 1];
        let p3 = control[(i + 2).min(control.len() - 1)];
        for step in 0..samples_per_segment {
            let t = step as f32 / samples_per_segment as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let p = 0.5
                * ((2.0 * p1)
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
            points.push(p);
        }
    }
    points.push(*control.last().unwrap());
    points
}

/// Catmull-Rom interpolation for a lathe profile given as (height, radius).
pub fn smooth_profile(control: &[(f32, f32)], samples_per_segment: usize) -> Vec<(f32, f32)> {
    let points: Vec<Vec2> = control.iter().map(|(y, r)| Vec2::new(*y, *r)).collect();
    smooth_polyline(&points, samples_per_segment)
        .into_iter()
        .map(|p| (p.x.max(0.0), p.y.max(0.0)))
        .collect()
}

/// Build a surface of revolution around the Y axis.
pub fn lathe(profile: &[(f32, f32)], segments: usize) -> Mesh {
    let profile = profile.to_vec();
    let profile_len = profile.len();

    // Normal of each profile segment, in (radial, up) space.
    let mut segment_normals = Vec::with_capacity(profile_len.saturating_sub(1));
    for pair in profile.windows(2) {
        let (y0, r0) = pair[0];
        let (y1, r1) = pair[1];
        let dy = y1 - y0;
        let dr = r1 - r0;
        let len = (dy * dy + dr * dr).sqrt().max(1e-6);
        segment_normals.push((dy / len, -dr / len));
    }

    let mut normals_2d = Vec::with_capacity(profile_len);
    for i in 0..profile_len {
        let before = segment_normals[i.saturating_sub(1)];
        let after = segment_normals[i.min(segment_normals.len().saturating_sub(1))];
        let mut n = Vec2::new(before.0 + after.0, before.1 + after.1);
        if n.length_squared() < 1e-8 {
            n = Vec2::new(0.0, 1.0);
        }
        n = n.normalize();
        if profile[i].1 < 1e-5 {
            n = Vec2::new(0.0, if n.y >= 0.0 { 1.0 } else { -1.0 });
        }
        normals_2d.push(n);
    }

    // Arc length for V coordinates.
    let mut arc = vec![0.0f32; profile_len];
    for i in 1..profile_len {
        let dy = profile[i].0 - profile[i - 1].0;
        let dr = profile[i].1 - profile[i - 1].1;
        arc[i] = arc[i - 1] + (dy * dy + dr * dr).sqrt();
    }
    let total_arc = arc.last().copied().unwrap_or(1.0).max(1e-5);

    let mut positions = Vec::with_capacity(profile_len * (segments + 1));
    let mut normals = Vec::with_capacity(profile_len * (segments + 1));
    let mut uvs = Vec::with_capacity(profile_len * (segments + 1));

    for (ring, (y, r)) in profile.iter().enumerate() {
        for segment in 0..=segments {
            let angle = segment as f32 / segments as f32 * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();
            positions.push([r * cos, *y, r * sin]);
            let n = normals_2d[ring];
            normals.push([n.x * cos, n.y, n.x * sin]);
            uvs.push([segment as f32 / segments as f32, arc[ring] / total_arc]);
        }
    }

    let mut indices = Vec::new();
    for ring in 0..profile_len.saturating_sub(1) {
        for segment in 0..segments {
            let a = (ring * (segments + 1) + segment) as u32;
            let b = a + 1;
            let c = ((ring + 1) * (segments + 1) + segment) as u32;
            let d = c + 1;
            if profile[ring].1 > 1e-5 || profile[ring + 1].1 > 1e-5 {
                indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }

    mesh_from_parts(positions, normals, uvs, indices)
}

fn signed_area(points: &[Vec2]) -> f32 {
    let mut area = 0.0;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        area += a.x * b.y - b.x * a.y;
    }
    area * 0.5
}

/// Ear-clipping triangulation for a simple polygon. Works for concave shapes.
pub fn triangulate_polygon(points: &[Vec2]) -> Vec<[usize; 3]> {
    if points.len() < 3 {
        return Vec::new();
    }
    let mut indices: Vec<usize> = (0..points.len()).collect();
    if signed_area(points) < 0.0 {
        indices.reverse();
    }
    let mut result = Vec::with_capacity(points.len().saturating_sub(2));
    let mut guard = 0;
    while indices.len() > 3 && guard < points.len() * points.len() {
        guard += 1;
        let n = indices.len();
        let mut clipped = false;
        for i in 0..n {
            let i0 = indices[(i + n - 1) % n];
            let i1 = indices[i];
            let i2 = indices[(i + 1) % n];
            let a = points[i0];
            let b = points[i1];
            let c = points[i2];
            let cross = (b - a).perp_dot(c - b);
            if cross <= 1e-6 {
                continue;
            }
            let mut contains = false;
            for &j in &indices {
                if j == i0 || j == i1 || j == i2 {
                    continue;
                }
                let p = points[j];
                let d1 = (b - a).perp_dot(p - a);
                let d2 = (c - b).perp_dot(p - b);
                let d3 = (a - c).perp_dot(p - c);
                if d1 >= -1e-6 && d2 >= -1e-6 && d3 >= -1e-6 {
                    contains = true;
                    break;
                }
            }
            if contains {
                continue;
            }
            result.push([i0, i1, i2]);
            indices.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            // Degenerate polygon: fall back to a fan so something is still drawn.
            for i in 1..indices.len() - 1 {
                result.push([indices[0], indices[i], indices[i + 1]]);
            }
            return result;
        }
    }
    if indices.len() == 3 {
        result.push([indices[0], indices[1], indices[2]]);
    }
    result
}

/// Move an outline inward by a distance, used for bevels.
fn inset_outline(points: &[Vec2], distance: f32) -> Vec<Vec2> {
    if distance <= 1e-6 {
        return points.to_vec();
    }
    let n = points.len();
    let centroid = points.iter().copied().sum::<Vec2>() / n as f32;
    let mut edge_normals = Vec::with_capacity(n);
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        let edge = b - a;
        let mut normal = Vec2::new(edge.y, -edge.x).normalize_or_zero();
        let midpoint = (a + b) * 0.5;
        if normal.dot(midpoint - centroid) < 0.0 {
            normal = -normal;
        }
        edge_normals.push(normal);
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let prev = edge_normals[(i + n - 1) % n];
        let next = edge_normals[i];
        let mut bisector = (prev + next).normalize_or_zero();
        if bisector.length_squared() < 1e-6 {
            bisector = next;
        }
        let denom = bisector.dot(next).abs().max(0.35);
        out.push(points[i] - bisector * (distance / denom));
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ExtrudeUp {
    /// Extrusion runs along +Z, outline lies in XY.
    Z,
    /// Extrusion runs along +Y, outline lies in XZ (used by the board and plinth).
    Y,
}

/// A beveled extrusion of a closed 2D outline.
///
/// With `ExtrudeUp::Z`, outline is XY and thickness is centered on Z.
/// With `ExtrudeUp::Y`, outline is mapped into the XZ plane and thickness
/// becomes height.
pub fn extrude_outline(outline: &[Vec2], depth: f32, bevel: f32, up: ExtrudeUp) -> Mesh {
    if outline.len() < 3 {
        return Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
    }
    let bevel = bevel.min(depth * 0.45).max(0.0);
    let inset = if bevel > 1e-5 {
        inset_outline(outline, bevel)
    } else {
        outline.to_vec()
    };
    let cap_outline = if bevel > 1e-5 { &inset } else { outline };
    let layer_data: Vec<(f32, &[Vec2])> = if bevel > 1e-5 {
        vec![
            (-depth * 0.5, cap_outline),
            (-depth * 0.5 + bevel, outline),
            (depth * 0.5 - bevel, outline),
            (depth * 0.5, cap_outline),
        ]
    } else {
        vec![(-depth * 0.5, outline), (depth * 0.5, outline)]
    };
    let cap_indices_bottom = triangulate_polygon(cap_outline);
    let cap_indices_top = triangulate_polygon(cap_outline);

    let min = outline
        .iter()
        .fold(Vec2::splat(f32::MAX), |acc, p| acc.min(*p));
    let max = outline
        .iter()
        .fold(Vec2::splat(f32::MIN), |acc, p| acc.max(*p));
    let span = (max - min).max(Vec2::splat(1e-5));

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();

    let push_vertex = |positions: &mut Vec<[f32; 3]>,
                       normals: &mut Vec<[f32; 3]>,
                       uvs: &mut Vec<[f32; 2]>,
                       p: Vec3,
                       n: Vec3,
                       uv: Vec2| {
        positions.push([p.x, p.y, p.z]);
        normals.push([n.x, n.y, n.z]);
        uvs.push([uv.x, uv.y]);
    };

    // Side walls.
    for layer in 0..layer_data.len().saturating_sub(1) {
        let (z0, outline0) = layer_data[layer];
        let (z1, outline1) = layer_data[layer + 1];
        for i in 0..outline.len() {
            let j = (i + 1) % outline.len();
            let a2 = outline0[i];
            let b2 = outline0[j];
            let c2 = outline1[j];
            let d2 = outline1[i];
            let a = Vec3::new(a2.x, a2.y, z0);
            let b = Vec3::new(b2.x, b2.y, z0);
            let c = Vec3::new(c2.x, c2.y, z1);
            let d = Vec3::new(d2.x, d2.y, z1);
            let tris = [[a, b, c], [a, c, d]];
            for tri in tris {
                let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                let uv_for = |p: Vec3| {
                    Vec2::new(
                        (p.x - min.x) / span.x,
                        (p.z + depth * 0.5) / depth.max(1e-5),
                    )
                };
                let uv_a = uv_for(tri[0]);
                let uv_b = uv_for(tri[1]);
                let uv_c = uv_for(tri[2]);
                push_vertex(&mut positions, &mut normals, &mut uvs, tri[0], normal, uv_a);
                push_vertex(&mut positions, &mut normals, &mut uvs, tri[1], normal, uv_b);
                push_vertex(&mut positions, &mut normals, &mut uvs, tri[2], normal, uv_c);
            }
        }
    }

    // Caps.
    for (z, indices, normal_sign) in [
        (-depth * 0.5, &cap_indices_bottom, -1.0),
        (depth * 0.5, &cap_indices_top, 1.0),
    ] {
        let normal = Vec3::new(0.0, 0.0, normal_sign);
        for tri in indices {
            let a = Vec3::new(cap_outline[tri[0]].x, cap_outline[tri[0]].y, z);
            let b = Vec3::new(cap_outline[tri[1]].x, cap_outline[tri[1]].y, z);
            let c = Vec3::new(cap_outline[tri[2]].x, cap_outline[tri[2]].y, z);
            let geometric = (b - a).cross(c - a).normalize_or_zero();
            let (a, b, c, normal) = if geometric.z * normal_sign < 0.0 {
                (a, c, b, -normal)
            } else {
                (a, b, c, normal)
            };
            for p in [a, b, c] {
                let uv = Vec2::new((p.x - min.x) / span.x, (p.y - min.y) / span.y);
                push_vertex(&mut positions, &mut normals, &mut uvs, p, normal, uv);
            }
        }
    }

    if up == ExtrudeUp::Y {
        // Rotate -90 degrees about X: local (x, y, z) -> (x, z, -y).
        for p in &mut positions {
            let (x, y, z) = (p[0], p[1], p[2]);
            *p = [x, z, -y];
        }
        for n in &mut normals {
            let (x, y, z) = (n[0], n[1], n[2]);
            *n = [x, z, -y];
        }
    }

    let indices: Vec<u32> = (0..positions.len() as u32).collect();
    mesh_from_parts(positions, normals, uvs, indices)
}

/// Rounded rectangle outline centered on the origin.
pub fn rounded_rect(width: f32, depth: f32, radius: f32, corner_steps: usize) -> Vec<Vec2> {
    let r = radius.min(width * 0.5).min(depth * 0.5);
    let hw = width * 0.5 - r;
    let hd = depth * 0.5 - r;
    let mut points = Vec::new();
    let corners = [
        (Vec2::new(hw, -hd), -std::f32::consts::FRAC_PI_2),
        (Vec2::new(hw, hd), 0.0),
        (Vec2::new(-hw, hd), std::f32::consts::FRAC_PI_2),
        (Vec2::new(-hw, -hd), std::f32::consts::PI),
    ];
    for (center, start) in corners {
        for i in 0..=corner_steps {
            let angle = start + i as f32 / corner_steps as f32 * std::f32::consts::FRAC_PI_2;
            points.push(center + Vec2::new(angle.cos(), angle.sin()) * r);
        }
    }
    points
}

/// A base profile shared by the taller pieces, expressed as (height, radius).
pub fn pawn_profile() -> Vec<(f32, f32)> {
    smooth_profile(
        &[
            (0.0, 0.0),
            (0.006, 0.12),
            (0.022, 0.18),
            (0.045, 0.198),
            (0.062, 0.198),
            (0.078, 0.17),
            (0.095, 0.125),
            (0.145, 0.108),
            (0.22, 0.093),
            (0.275, 0.080),
            (0.305, 0.086),
            (0.322, 0.13),
            (0.34, 0.146),
            (0.36, 0.14),
            (0.382, 0.10),
            (0.41, 0.078),
            (0.45, 0.08),
            (0.49, 0.092),
            (0.525, 0.11),
            (0.555, 0.14),
            (0.59, 0.17),
            (0.625, 0.185),
            (0.66, 0.175),
            (0.69, 0.148),
            (0.715, 0.104),
            (0.733, 0.058),
            (0.745, 0.018),
            (0.75, 0.0),
        ],
        5,
    )
}

pub fn rook_profile() -> Vec<(f32, f32)> {
    smooth_profile(
        &[
            (0.0, 0.0),
            (0.006, 0.13),
            (0.024, 0.215),
            (0.05, 0.238),
            (0.072, 0.236),
            (0.088, 0.205),
            (0.105, 0.165),
            (0.15, 0.145),
            (0.22, 0.132),
            (0.32, 0.123),
            (0.43, 0.118),
            (0.51, 0.122),
            (0.56, 0.132),
            (0.59, 0.165),
            (0.605, 0.178),
            (0.625, 0.16),
            (0.64, 0.137),
            (0.67, 0.138),
            (0.695, 0.16),
            (0.71, 0.185),
            (0.725, 0.19),
            (0.742, 0.176),
            (0.75, 0.153),
            (0.755, 0.145),
            (0.77, 0.145),
            (0.785, 0.15),
            (0.79, 0.0),
        ],
        4,
    )
}

pub fn bishop_profile() -> Vec<(f32, f32)> {
    smooth_profile(
        &[
            (0.0, 0.0),
            (0.006, 0.12),
            (0.024, 0.19),
            (0.05, 0.213),
            (0.07, 0.212),
            (0.086, 0.185),
            (0.10, 0.155),
            (0.15, 0.135),
            (0.24, 0.113),
            (0.32, 0.095),
            (0.39, 0.082),
            (0.425, 0.088),
            (0.445, 0.115),
            (0.46, 0.128),
            (0.48, 0.118),
            (0.50, 0.092),
            (0.53, 0.082),
            (0.58, 0.087),
            (0.64, 0.10),
            (0.69, 0.125),
            (0.73, 0.16),
            (0.765, 0.178),
            (0.80, 0.166),
            (0.835, 0.135),
            (0.87, 0.103),
            (0.91, 0.075),
            (0.945, 0.047),
            (0.972, 0.022),
            (0.985, 0.0),
        ],
        5,
    )
}

pub fn queen_profile() -> Vec<(f32, f32)> {
    smooth_profile(
        &[
            (0.0, 0.0),
            (0.006, 0.14),
            (0.026, 0.23),
            (0.052, 0.255),
            (0.073, 0.255),
            (0.088, 0.225),
            (0.105, 0.19),
            (0.16, 0.16),
            (0.25, 0.135),
            (0.34, 0.112),
            (0.42, 0.092),
            (0.47, 0.09),
            (0.495, 0.115),
            (0.51, 0.14),
            (0.53, 0.132),
            (0.55, 0.098),
            (0.59, 0.085),
            (0.65, 0.095),
            (0.71, 0.118),
            (0.77, 0.15),
            (0.82, 0.183),
            (0.86, 0.2),
            (0.895, 0.19),
            (0.925, 0.17),
            (0.95, 0.185),
            (0.972, 0.205),
            (0.99, 0.195),
            (1.005, 0.155),
            (1.015, 0.11),
            (1.02, 0.0),
        ],
        5,
    )
}

pub fn king_profile() -> Vec<(f32, f32)> {
    smooth_profile(
        &[
            (0.0, 0.0),
            (0.006, 0.15),
            (0.026, 0.245),
            (0.052, 0.268),
            (0.074, 0.268),
            (0.09, 0.235),
            (0.108, 0.20),
            (0.17, 0.168),
            (0.27, 0.14),
            (0.37, 0.116),
            (0.46, 0.098),
            (0.515, 0.092),
            (0.54, 0.12),
            (0.555, 0.15),
            (0.575, 0.14),
            (0.60, 0.10),
            (0.64, 0.087),
            (0.70, 0.10),
            (0.76, 0.125),
            (0.82, 0.16),
            (0.88, 0.195),
            (0.93, 0.215),
            (0.975, 0.205),
            (1.01, 0.18),
            (1.035, 0.195),
            (1.055, 0.218),
            (1.075, 0.205),
            (1.09, 0.16),
            (1.10, 0.11),
            (1.105, 0.0),
        ],
        5,
    )
}

/// A large inward-facing sphere for the procedural sky. Rendering it with the
/// normal back-face culling rules works because the triangles are reversed.
pub fn inverted_sphere(radius: f32, segments: usize, rings: usize) -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    for ring in 0..=rings {
        let v = ring as f32 / rings as f32;
        let phi = v * std::f32::consts::PI;
        let y = phi.cos();
        let r = phi.sin();
        for segment in 0..=segments {
            let u = segment as f32 / segments as f32;
            let theta = u * std::f32::consts::TAU;
            let dir = Vec3::new(r * theta.sin(), y, r * theta.cos());
            positions.push([dir.x * radius, dir.y * radius, dir.z * radius]);
            normals.push([-dir.x, -dir.y, -dir.z]);
            uvs.push([u, v]);
        }
    }
    let mut indices = Vec::new();
    for ring in 0..rings {
        for segment in 0..segments {
            let a = (ring * (segments + 1) + segment) as u32;
            let b = a + 1;
            let c = ((ring + 1) * (segments + 1) + segment) as u32;
            let d = c + 1;
            // Reversed compared with an outward-facing sphere.
            indices.extend_from_slice(&[a, b, c, b, d, c, a, c, b, b, c, d]);
        }
    }
    mesh_from_parts(positions, normals, uvs, indices)
}

/// A rounded loft of a closed 2D outline. Unlike the flat extrusion used for
/// the board, this gives the knight a carved, fully three-dimensional head.
/// A small pointed leaf used for the knight's carved ears.
pub fn ear_outline() -> Vec<Vec2> {
    let control = [
        Vec2::new(-0.055, -0.015),
        Vec2::new(-0.048, 0.045),
        Vec2::new(-0.032, 0.11),
        Vec2::new(-0.005, 0.175),
        Vec2::new(0.026, 0.205),
        Vec2::new(0.044, 0.13),
        Vec2::new(0.052, 0.055),
        Vec2::new(0.046, -0.008),
    ];
    let mut points = smooth_polyline(&control, 8);
    // Close the base with a gentle curve.
    points.insert(0, Vec2::new(-0.055, -0.015));
    let mut outline = points;
    if signed_area(&outline) < 0.0 {
        outline.reverse();
    }
    outline
}

/// A silhouette with a gentle chamfer and a large, softly recessed face.
/// Unlike a fully rounded loft, this keeps a crisp, readable profile while
/// catching a highlight around the edge.
pub fn chamfered_silhouette(
    outline: &[Vec2],
    depth: f32,
    cap_scale: f32,
    edge_fraction: f32,
) -> Mesh {
    if outline.len() < 3 {
        return Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
    }
    let mut outline = outline.to_vec();
    if signed_area(&outline) < 0.0 {
        outline.reverse();
    }
    let n = outline.len();
    let centroid = outline.iter().copied().sum::<Vec2>() / n as f32;
    let min = outline.iter().fold(Vec2::splat(f32::MAX), |a, p| a.min(*p));
    let max = outline.iter().fold(Vec2::splat(f32::MIN), |a, p| a.max(*p));
    let span = (max - min).max(Vec2::splat(1e-5));
    let cap_scale = cap_scale.clamp(0.2, 0.99);
    let edge = edge_fraction.clamp(0.02, 0.45);
    let zs = [
        -depth * 0.5,
        -depth * 0.5 + depth * edge * 0.55,
        -depth * 0.5 + depth * edge,
        depth * 0.5 - depth * edge,
        depth * 0.5 - depth * edge * 0.55,
        depth * 0.5,
    ];
    let scaled_outline = |scale: f32| -> Vec<Vec2> {
        outline
            .iter()
            .map(|p| centroid + (*p - centroid) * scale)
            .collect()
    };
    let cap_outline = scaled_outline(cap_scale);
    let shoulder_a = scaled_outline(0.90);
    let full = outline.clone();
    let layer_outlines = [
        &cap_outline,
        &shoulder_a,
        &full,
        &full,
        &shoulder_a,
        &cap_outline,
    ];

    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut rings = Vec::new();
    for (ring, &z) in zs.iter().enumerate() {
        rings.push(positions.len() as u32);
        for p in layer_outlines[ring] {
            positions.push([p.x, p.y, z]);
            uvs.push([(p.x - min.x) / span.x, (p.y - min.y) / span.y]);
        }
    }
    let mut indices = Vec::new();
    for ring in 0..zs.len() - 1 {
        let lo = rings[ring];
        let hi = rings[ring + 1];
        for i in 0..n {
            let j = (i + 1) % n;
            let a = lo + i as u32;
            let b = lo + j as u32;
            let c = hi + j as u32;
            let d = hi + i as u32;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    let caps = triangulate_polygon(&cap_outline);
    let bottom = rings[0];
    let top = rings[zs.len() - 1];
    for tri in &caps {
        indices.extend_from_slice(&[
            bottom + tri[0] as u32,
            bottom + tri[2] as u32,
            bottom + tri[1] as u32,
        ]);
        indices.extend_from_slice(&[
            top + tri[0] as u32,
            top + tri[1] as u32,
            top + tri[2] as u32,
        ]);
    }

    let mut normals = vec![Vec3::ZERO; positions.len()];
    for tri in indices.chunks(3) {
        let a = Vec3::from(positions[tri[0] as usize]);
        let b = Vec3::from(positions[tri[1] as usize]);
        let c = Vec3::from(positions[tri[2] as usize]);
        let face = (b - a).cross(c - a);
        for index in tri {
            normals[*index as usize] += face;
        }
    }
    let normals = normals
        .into_iter()
        .map(|v| {
            let v = v.normalize_or_zero();
            [v.x, v.y, v.z]
        })
        .collect();
    mesh_from_parts(positions, normals, uvs, indices)
}

/// A graceful horse's head in profile, facing +X. The ears are separate carved
/// shapes so the cap triangulation stays clean.
pub fn knight_outline() -> Vec<Vec2> {
    let control = [
        (-0.12, 0.02),
        (-0.16, 0.14),
        (-0.17, 0.28),
        (-0.155, 0.42),
        (-0.18, 0.53),
        (-0.15, 0.62),
        (-0.12, 0.71),
        (-0.085, 0.79),
        (-0.02, 0.825),
        (0.06, 0.83),
        (0.14, 0.79),
        (0.22, 0.72),
        (0.30, 0.64),
        (0.36, 0.56),
        (0.415, 0.50),
        (0.437, 0.46),
        (0.415, 0.425),
        (0.37, 0.42),
        (0.32, 0.448),
        (0.275, 0.423),
        (0.235, 0.445),
        (0.205, 0.40),
        (0.19, 0.34),
        (0.215, 0.28),
        (0.22, 0.20),
        (0.185, 0.11),
        (0.12, 0.05),
        (0.03, 0.015),
    ];
    let points: Vec<Vec2> = control.iter().map(|(x, y)| Vec2::new(*x, *y)).collect();
    let mut outline = smooth_polyline(&points, 10);
    if signed_area(&outline) < 0.0 {
        outline.reverse();
    }
    outline
}

pub fn knight_base_profile() -> Vec<(f32, f32)> {
    smooth_profile(
        &[
            (0.0, 0.0),
            (0.006, 0.13),
            (0.020, 0.205),
            (0.043, 0.245),
            (0.066, 0.255),
            (0.086, 0.248),
            (0.102, 0.22),
            (0.118, 0.19),
            (0.14, 0.172),
            (0.163, 0.18),
            (0.182, 0.202),
            (0.198, 0.213),
            (0.214, 0.19),
            (0.228, 0.15),
            (0.244, 0.12),
            (0.255, 0.105),
        ],
        5,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangulates_concave_shape() {
        let outline = knight_outline();
        let triangles = triangulate_polygon(&outline);
        assert_eq!(triangles.len(), outline.len() - 2);
    }

    #[test]
    fn lathe_builds_nonempty_mesh() {
        let mesh = lathe(&pawn_profile(), 48);
        assert!(mesh.count_vertices() > 100);
    }

    #[test]
    fn slab_builds() {
        let outline = rounded_rect(8.8, 8.8, 0.3, 8);
        let mesh = extrude_outline(&outline, 0.46, 0.06, ExtrudeUp::Y);
        assert!(mesh.count_vertices() > 100);
    }
}
