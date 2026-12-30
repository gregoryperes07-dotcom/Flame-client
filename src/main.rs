use macroquad::models::Vertex;
use macroquad::prelude::*;

const W: i32 = 64; // 4 x 4 chunks
const PURPLE_UI: Color = Color::new(0.55, 0.17, 0.96, 0.6);

fn height(x: i32, z: i32) -> i32 {
    (6.0 + (x as f32 * 0.17).sin() * 3.0 + (z as f32 * 0.13).cos() * 3.0) as i32
}

fn solid(x: i32, y: i32, z: i32) -> bool {
    x >= 0 && x < W && z >= 0 && z < W && y <= height(x, z)
}

fn build_world() -> Vec<Mesh> {
    let faces: [([i32; 3], [[f32; 3]; 4], f32); 5] = [
        ([0, 1, 0], [[0., 1., 0.], [1., 1., 0.], [1., 1., 1.], [0., 1., 1.]], 1.0),
        ([1, 0, 0], [[1., 0., 0.], [1., 1., 0.], [1., 1., 1.], [1., 0., 1.]], 0.8),
        ([-1, 0, 0], [[0., 0., 0.], [0., 1., 0.], [0., 1., 1.], [0., 0., 1.]], 0.8),
        ([0, 0, 1], [[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]], 0.65),
        ([0, 0, -1], [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]], 0.65),
    ];
    let mut meshes = Vec::new();
    let mut v: Vec<Vertex> = Vec::new();
    let mut i: Vec<u16> = Vec::new();
    for x in 0..W {
        for z in 0..W {
            let top = height(x, z);
            for y in 0..=top {
                for (n, corners, shade) in faces.iter() {
                    if solid(x + n[0], y + n[1], z + n[2]) { continue; }
                    let base = if y == top { (0.36, 0.62, 0.24) } else { (0.48, 0.33, 0.22) };
                    let tint = shade * if (x + y + z) % 2 == 0 { 1.0 } else { 0.92 };
                    let color = Color::new(base.0 * tint, base.1 * tint, base.2 * tint, 1.0);
                    let start = v.len() as u16;
                    for c in corners {
                        let p = vec3(x as f32 + c[0], y as f32 + c[1], z as f32 + c[2]);
                        v.push(Vertex::new2(p, vec2(0.0, 0.0), color));
                    }
                    for k in [0u16, 1, 2, 0, 2, 3] { i.push(start + k); }
                    if i.len() >= 4800 {
                        meshes.push(Mesh { vertices: std::mem::take(&mut v), indices: std::mem::take(&mut i), texture: None });
                    }
                }
            }
        }
    }
    if !i.is_empty() { meshes.push(Mesh { vertices: v, indices: i, texture: None }); }
    meshes
}

fn conf() -> Conf {
    Conf { window_title: "Flame Client".to_owned(), fullscreen: true, ..Default::default() }
}

#[macroquad::main(conf)]
async fn main() {
    simulate_mouse_with_touch(false);
    let world = build_world();
    let mut pos = vec3(32.0, 18.0, 4.0);
    let mut yaw: f32 = 1.57;
    let mut pitch: f32 = -0.3;
    let mut stick: Option<(u64, Vec2)> = None;
    let mut look: Option<(u64, Vec2)> = None;
    let mut movement = Vec2::ZERO;

    loop {
        let dt = get_frame_time().min(0.05);
        let (sw, sh) = (screen_width(), screen_height());
        for t in touches() {
            match t.phase {
                TouchPhase::Started => {
                    if t.position.x < sw * 0.5 { stick = Some((t.id, t.position)); }
                    else { look = Some((t.id, t.position)); }
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some((id, origin)) = stick {
                        if id == t.id { movement = ((t.position - origin) / (sh * 0.15)).clamp_length_max(1.0); }
                    }
                    if let Some((id, last)) = look {
                        if id == t.id {
                            let d = (t.position - last) / sh;
                            yaw += d.x * 3.0;
                            pitch = (pitch - d.y * 3.0).clamp(-1.5, 1.5);
                            look = Some((id, t.position));
                        }
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if stick.map_or(false, |s| s.0 == t.id) { stick = None; movement = Vec2::ZERO; }
                    if look.map_or(false, |l| l.0 == t.id) { look = None; }
                }
            }
        }
        let front = vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos()).normalize();
        let flat = vec3(yaw.cos(), 0.0, yaw.sin());
        let right = vec3(-yaw.sin(), 0.0, yaw.cos());
        pos += (flat * -movement.y + right * movement.x) * 12.0 * dt;
        clear_background(Color::new(0.45, 0.65, 0.95, 1.0));
        set_camera(&Camera3D { position: pos, target: pos + front, up: vec3(0.0, 1.0, 0.0), ..Default::default() });
        for m in &world { draw_mesh(m); }
        set_default_camera();
        let size = sh * 0.06;
        draw_text(&format!("Flame Client  |  FPS: {}", get_fps()), size * 0.5, size * 1.2, size, WHITE);
        if let Some((_, o)) = stick {
            draw_circle_lines(o.x, o.y, sh * 0.15, 4.0, PURPLE_UI);
            let knob = o + movement * sh * 0.15;
            draw_circle(knob.x, knob.y, sh * 0.05, PURPLE_UI);
        }
        next_frame().await
    }
}
