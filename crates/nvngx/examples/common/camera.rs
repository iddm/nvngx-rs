//! Camera transforms shared by the examples. Matrices are row-major and
//! multiply row vectors on the left, as required by the NGX guides.

pub type Matrix = [[f32; 4]; 4];
pub const IDENTITY: Matrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
pub const NEAR: f32 = 0.1;
pub const FAR: f32 = 1000.0;
pub const FOV: f32 = 0.9;

pub struct Camera {
    pub position: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub forward: [f32; 3],
    pub world_to_view: Matrix,
    pub view_to_world: Matrix,
    pub view_to_clip: Matrix,
    pub clip_to_view: Matrix,
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length = dot(v, v).sqrt();
    v.map(|x| x / length)
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn multiply(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|col| (0..4).map(|k| a[row][k] * b[k][col]).sum())
    })
}

impl Camera {
    /// Matches make_camera in scene_restir.wgsl and depth_mv.wgsl, and the
    /// static camera in scene.wgsl when angle is zero. View depth is positive.
    pub fn orbit(angle: f32, aspect: f32) -> Self {
        let position = [angle.sin() * 5.0, 1.5, angle.cos() * 5.0];
        let forward = normalize([-position[0], 1.0 - position[1], -position[2]]);
        let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        let world_to_view = [
            [right[0], up[0], forward[0], 0.0],
            [right[1], up[1], forward[1], 0.0],
            [right[2], up[2], forward[2], 0.0],
            [
                -dot(position, right),
                -dot(position, up),
                -dot(position, forward),
                1.0,
            ],
        ];
        let view_to_world = [
            [right[0], right[1], right[2], 0.0],
            [up[0], up[1], up[2], 0.0],
            [forward[0], forward[1], forward[2], 0.0],
            [position[0], position[1], position[2], 1.0],
        ];
        let sy = 1.0 / (0.5 * FOV).tan();
        let sx = sy / aspect;
        let q = FAR / (FAR - NEAR);
        // Perspective divide produces hardware depth q - q * near / view_z.
        let view_to_clip = [
            [sx, 0.0, 0.0, 0.0],
            [0.0, sy, 0.0, 0.0],
            [0.0, 0.0, q, 1.0],
            [0.0, 0.0, -q * NEAR, 0.0],
        ];
        let clip_to_view = [
            [1.0 / sx, 0.0, 0.0, 0.0],
            [0.0, 1.0 / sy, 0.0, 0.0],
            [0.0, 0.0, 0.0, -1.0 / (q * NEAR)],
            [0.0, 0.0, 1.0, 1.0 / NEAR],
        ];
        Self {
            position,
            right,
            up,
            forward,
            world_to_view,
            view_to_world,
            view_to_clip,
            clip_to_view,
        }
    }

    pub fn clip_to(&self, other: &Self) -> Matrix {
        multiply(
            multiply(
                multiply(self.clip_to_view, self.view_to_world),
                other.world_to_view,
            ),
            other.view_to_clip,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_identity(matrix: Matrix) {
        for (row, expected) in matrix.iter().zip(IDENTITY) {
            for (value, expected) in row.iter().zip(expected) {
                assert!((value - expected).abs() < 0.0001, "{matrix:?}");
            }
        }
    }

    #[test]
    fn camera_transforms_round_trip() {
        let current = Camera::orbit(0.31, 16.0 / 9.0);
        let previous = Camera::orbit(0.30, 16.0 / 9.0);
        assert_identity(multiply(current.world_to_view, current.view_to_world));
        assert_identity(multiply(current.view_to_clip, current.clip_to_view));
        assert_identity(multiply(
            current.clip_to(&previous),
            previous.clip_to(&current),
        ));
    }

    #[test]
    fn projection_maps_near_and_far_to_hardware_depth() {
        let camera = Camera::orbit(0.0, 1.0);
        for (z, expected) in [(NEAR, 0.0), (FAR, 1.0)] {
            let clip_z = z * camera.view_to_clip[2][2] + camera.view_to_clip[3][2];
            assert!((clip_z / z - expected).abs() < 0.00001);
        }
    }
}
