//! Triangle overlap shared by the recipes' coplanarity tests.

/// The 2D area of the overlap of triangles `a` and `b` (either winding).
pub(crate) fn tri_overlap_2d(mut a: [[f32; 2]; 3], mut b: [[f32; 2]; 3]) -> f32 {
    let area2 = |t: &[[f32; 2]; 3]| {
        (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])
    };
    if area2(&b) < 0.0 {
        b.swap(1, 2);
    }
    if area2(&a) < 0.0 {
        a.swap(1, 2);
    }
    let mut poly: Vec<[f32; 2]> = a.to_vec();
    for k in 0..3 {
        let p = b[k];
        let q = b[(k + 1) % 3];
        let inside =
            |x: [f32; 2]| (q[0] - p[0]) * (x[1] - p[1]) - (q[1] - p[1]) * (x[0] - p[0]) >= -1e-9;
        let mut next = Vec::new();
        for i in 0..poly.len() {
            let cur = poly[i];
            let prev = poly[(i + poly.len() - 1) % poly.len()];
            match (inside(cur), inside(prev)) {
                (true, true) => next.push(cur),
                (true, false) | (false, true) => {
                    let d = [cur[0] - prev[0], cur[1] - prev[1]];
                    let e = [q[0] - p[0], q[1] - p[1]];
                    let denom = d[0] * e[1] - d[1] * e[0];
                    if denom.abs() > 1e-12 {
                        let t = ((p[0] - prev[0]) * e[1] - (p[1] - prev[1]) * e[0]) / denom;
                        let hit = [prev[0] + d[0] * t, prev[1] + d[1] * t];
                        next.push(hit);
                    }
                    if inside(cur) {
                        next.push(cur);
                    }
                }
                (false, false) => {}
            }
        }
        poly = next;
        if poly.is_empty() {
            return 0.0;
        }
    }
    let mut twice = 0.0;
    for i in 0..poly.len() {
        let p = poly[i];
        let q = poly[(i + 1) % poly.len()];
        twice += p[0] * q[1] - q[0] * p[1];
    }
    twice.abs() / 2.0
}
