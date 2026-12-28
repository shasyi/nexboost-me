pub mod core;
slint::include_modules!();

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    use slint::{ComponentHandle, Timer, TimerMode};
    use std::{cell::Cell, rc::Rc, time::Duration};
    let dir = app.internal_data_path().unwrap_or_default();
    let droid = Rc::new(bridge::Droid::new(app.vm_as_ptr(), app.activity_as_ptr()));
    slint::android::init(app).expect("slint");
    let ui = App::new().expect("ui");

    let notes = dir.join("catatan.txt");
    ui.set_notes(std::fs::read_to_string(&notes).unwrap_or_default().into());
    let w = ui.as_weak();
    ui.on_save(move |s| {
        let ok = std::fs::write(&notes, s.as_str()).is_ok();
        if let Some(ui) = w.upgrade() { ui.set_message(if ok { "Tersimpan" } else { "Gagal menyimpan" }.into()); }
    });
    let (d, w) = (droid.clone(), ui.as_weak());
    ui.on_open(move |a| if !d.open_settings(&a) {
        if let Some(ui) = w.upgrade() { ui.set_message("Pengaturan tidak tersedia".into()); }
    });
    let (d, w) = (droid.clone(), ui.as_weak());
    ui.on_launch(move |p| if !d.launch(&p) {
        if let Some(ui) = w.upgrade() { ui.set_message("Game belum terpasang".into()); }
    });

    let pomo = Rc::new(Cell::new((1500u32, false)));
    let (p, w) = (pomo.clone(), ui.as_weak());
    ui.on_pomodoro(move |reset| {
        let (s, run) = p.get();
        p.set(if reset { (1500, false) } else { (if s == 0 { 1500 } else { s }, !run) });
        if let Some(ui) = w.upgrade() { ui.set_timer(core::clock(p.get().0).into()); }
    });

    let w = ui.as_weak();
    let refresh = move || {
        let Some(ui) = w.upgrade() else { return };
        ui.set_device(droid.device().into());
        ui.set_ram(std::fs::read_to_string("/proc/meminfo").ok().and_then(|m| core::ram(&m))
            .map_or("Tidak tersedia".into(), |(t, a)| format!("{} / {} MB terpakai", t - a, t)).into());
        ui.set_storage(droid.storage().map_or("Tidak tersedia".into(), |(f, t)| format!("{f:.1} GB kosong dari {t:.1} GB")).into());
        ui.set_battery(droid.battery().map_or("Tidak tersedia".into(), |(pct, t, charging)| format!(
            "{pct}% • {:.1} °C ({}){}", t as f32 / 10.0, core::heat(t), if charging { " • mengisi" } else { "" })).into());
        ui.set_thermal(droid.thermal().into());
    };
    refresh();
    let monitor = Timer::default();
    monitor.start(TimerMode::Repeated, Duration::from_secs(5), refresh);
    let w = ui.as_weak();
    let tick = Timer::default();
    let mut last = std::time::Instant::now();
    tick.start(TimerMode::Repeated, Duration::from_millis(250), move || {
        if last.elapsed().as_secs() < 1 { return; }
        last = std::time::Instant::now();
        let (s, run) = pomo.get();
        if run {
            pomo.set((s.saturating_sub(1), s > 1));
            if let Some(ui) = w.upgrade() {
                ui.set_timer(core::clock(s.saturating_sub(1)).into());
                if s <= 1 { ui.set_message("Sesi fokus selesai".into()); }
            }
        }
    });
    ui.run().expect("run");
}
