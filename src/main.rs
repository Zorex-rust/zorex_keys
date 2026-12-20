use std::path::Path;
use zorex_keys::key;
use zorex_keys::esp::{self, collect_entities, EspConfig, Vec3};
use zorex_keys::aimbot::{self, aim_step, pick_target, AimbotConfig};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

fn main() {
    // 1) ключ
    let key_arg = std::env::args().nth(1).unwrap_or_default();
    if key_arg.is_empty() {
        eprintln!("usage: zorex <key>");
        return;
    }
    let info = match key::verify(&key_arg, Path::new("keys.json")) {
        Ok(i) => i,
        Err(e) => { eprintln!("❌ {e}"); return; }
    };
    println!("✅ key ok: tier={} expires={}", info.tier, info.expires);

    // 2) процесс
    let pid = find_pid("game.exe").unwrap_or(0);
    if pid == 0 { eprintln!("process not found"); return; }
    let handle: HANDLE = unsafe {
        OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid).unwrap()
    };
    let base = module_base(pid, "game.exe").unwrap_or(0);
    if base == 0 { eprintln!("module not found"); return; }

    // 3) конфиги (TODO: offsets под игру)
    let esp_cfg = EspConfig {
        entity_list_off: 0x0,
        entity_size: 0x0,
        max_entities: 64,
        pos_off: 0x0,
        hp_off: 0x0,
        team_off: 0x0,
    };
    let aim_cfg = AimbotConfig {
        fov: 8.0,
        smooth: 4.0,
        max_dist: 200.0,
        key_vk: 0x02,
    };

    // 4) цикл
    loop {
        let local = Vec3 { x: 0.0, y: 0.0, z: 0.0 }; // TODO
        let view_angles = [0.0, 0.0];                // TODO
        let local_team = 0;                          // TODO

        let entities = collect_entities(handle, base, &esp_cfg, local_team);

        for e in &entities {
            println!("ESP ent={:#x} hp={} pos=({:.1},{:.1},{:.1})",
                e.addr, e.hp, e.pos.x, e.pos.y, e.pos.z);
        }

        let active = unsafe { GetAsyncKeyState(aim_cfg.key_vk as i32) } & 0x8000 != 0;
        if active {
            if let Some(target) = pick_target(&entities, local, view_angles, &aim_cfg) {
                aim_step(local, target.pos, view_angles, &aim_cfg);
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn find_pid(name: &str) -> Option<u32> {
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut pe: PROCESSENTRY32 = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;
        if Process32First(snap, &mut pe).is_err() { return None; }
        loop {
            let exe = String::from_utf16_lossy(
                &pe.szExeFile[..pe.szExeFile.iter().position(|&c| c==0).unwrap_or(pe.szExeFile.len())]
            );
            if exe.eq_ignore_ascii_case(name) { return Some(pe.th32ProcessID); }
            if Process32Next(snap, &mut pe).is_err() { break; }
        }
        None
    }
}

fn module_base(pid: u32, module: &str) -> Option<usize> {
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid).ok()?;
        let mut me: MODULEENTRY32 = std::mem::zeroed();
        me.dwSize = std::mem::size_of::<MODULEENTRY32>() as u32;
        if Module32First(snap, &mut me).is_err() { return None; }
        loop {
            let name = String::from_utf16_lossy(
                &me.szModule[..me.szModule.iter().position(|&c| c==0).unwrap_or(me.szModule.len())]
            );
            if name.eq_ignore_ascii_case(module) { return Some(me.modBaseAddr as usize); }
            if Module32Next(snap, &mut me).is_err() { break; }
        }
        None
    }
}
