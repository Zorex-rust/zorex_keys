use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::ReadProcessMemory;

#[derive(Clone, Copy, Debug)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }

#[derive(Clone, Debug)]
pub struct Entity {
    pub addr: usize,
    pub pos: Vec3,
    pub hp: i32,
    pub team: i32,
}

pub struct EspConfig {
    pub entity_list_off: usize,
    pub entity_size: usize,
    pub max_entities: usize,
    pub pos_off: usize,
    pub hp_off: usize,
    pub team_off: usize,
}

pub fn read<T: Copy>(handle: HANDLE, addr: usize) -> Option<T> {
    unsafe {
        let mut buf: T = zeroed();
        let mut n = 0usize;
        ReadProcessMemory(
            handle,
            addr as *const c_void,
            &mut buf as *mut T as *mut c_void,
            size_of::<T>(),
            Some(&mut n),
        ).ok()?;
        if n == size_of::<T>() { Some(buf) } else { None }
    }
}

pub fn collect_entities(handle: HANDLE, base: usize, cfg: &EspConfig, local_team: i32) -> Vec<Entity> {
    let mut out = Vec::new();
    let list = read::<usize>(handle, base + cfg.entity_list_off).unwrap_or(0);
    if list == 0 { return out; }
    for i in 0..cfg.max_entities {
        let ent = list + i * cfg.entity_size;
        let addr = read::<usize>(handle, ent).unwrap_or(0);
        if addr == 0 { continue; }
        let hp = read::<i32>(handle, addr + cfg.hp_off).unwrap_or(0);
        if hp <= 0 || hp > 100 { continue; }
        let team = read::<i32>(handle, addr + cfg.team_off).unwrap_or(0);
        if team == local_team { continue; }
        let pos = read::<Vec3>(handle, addr + cfg.pos_off).unwrap_or(Vec3{x:0.0,y:0.0,z:0.0});
        out.push(Entity { addr, pos, hp, team });
    }
    out
}

pub fn world_to_screen(pos: Vec3, local: Vec3, view_angles: [f32; 2], fov: f32, screen: (f32, f32)) -> Option<(f32, f32)> {
    let dx = pos.x - local.x;
    let dy = pos.y - local.y;
    let dz = pos.z - local.z;
    let dist = (dx*dx + dy*dy + dz*dz).sqrt();
    if dist < 0.1 { return None; }
    let yaw = dx.atan2(dy).to_degrees();
    let pitch = (dz / dist).asin().to_degrees();
    let mut a = yaw - view_angles[0];
    while a > 180.0 { a -= 360.0; }
    while a < -180.0 { a += 360.0; }
    if a.abs() > fov { return None; }
    let sx = screen.0 / 2.0 + a / fov * (screen.0 / 2.0);
    let sy = screen.1 / 2.0 - (pitch - view_angles[1]) / fov * (screen.1 / 2.0);
    Some((sx, sy))
}
