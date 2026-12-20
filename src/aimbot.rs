use crate::esp::{Entity, Vec3};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEINPUT,
};

pub struct AimbotConfig {
    pub fov: f32,
    pub smooth: f32,
    pub max_dist: f32,
    pub key_vk: u16,
}

pub fn angle_to(local: Vec3, target: Vec3) -> (f32, f32) {
    let dx = target.x - local.x;
    let dy = target.y - local.y;
    let dz = target.z - local.z;
    let dist = (dx*dx + dy*dy + dz*dz).sqrt();
    let yaw = dx.atan2(dy).to_degrees();
    let pitch = (dz / dist).asin().to_degrees();
    (yaw, pitch)
}

fn mouse_move(dx: i32, dy: i32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
            mi: MOUSEINPUT {
                dx, dy,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32); }
}

pub fn aim_step(local: Vec3, target: Vec3, cur_angles: [f32; 2], cfg: &AimbotConfig) {
    let (ty, tp) = angle_to(local, target);
    let mut dyaw = ty - cur_angles[0];
    while dyaw > 180.0 { dyaw -= 360.0; }
    while dyaw < -180.0 { dyaw += 360.0; }
    let dpitch = tp - cur_angles[1];

    let mx = (dyaw / cfg.smooth) as i32;
    let my = (dpitch / cfg.smooth) as i32;

    if mx != 0 || my != 0 {
        mouse_move(mx, my);
    }
}

pub fn pick_target(entities: &[Entity], local: Vec3, view_angles: [f32; 2], cfg: &AimbotConfig) -> Option<Entity> {
    let mut best: Option<(f32, Entity)> = None;
    for e in entities {
        let (ty, tp) = angle_to(local, e.pos);
        let mut dyaw = ty - view_angles[0];
        while dyaw > 180.0 { dyaw -= 360.0; }
        while dyaw < -180.0 { dyaw += 360.0; }
        let dpitch = tp - view_angles[1];
        let dist_ang = (dyaw*dyaw + dpitch*dpitch).sqrt();
        if dist_ang > cfg.fov { continue; }
        let dx = e.pos.x - local.x;
        let dy = e.pos.y - local.y;
        let dz = e.pos.z - local.z;
        let dist = (dx*dx + dy*dy + dz*dz).sqrt();
        if dist > cfg.max_dist { continue; }
        if best.map_or(true, |(d, _)| dist_ang < d) {
            best = Some((dist_ang, e.clone()));
        }
    }
    best.map(|(_, e)| e)
}
