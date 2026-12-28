//! Akses Android Framework lewat JNI.
use jni::{errors::Result, objects::{JObject, JString, JValue}, JNIEnv, JavaVM};
use std::ffi::c_void;

pub struct Droid { vm: JavaVM, activity: *mut c_void }

impl Droid {
    pub fn new(vm: *mut c_void, activity: *mut c_void) -> Self {
        // Pointer berasal dari android-activity dan hidup selama proses.
        Self { vm: unsafe { JavaVM::from_raw(vm.cast()) }.expect("vm"), activity }
    }
    fn with<T>(&self, f: impl FnOnce(&mut JNIEnv, &JObject) -> Result<T>) -> Option<T> {
        let mut env = self.vm.attach_current_thread_permanently().ok()?;
        let activity = unsafe { JObject::from_raw(self.activity.cast()) };
        let r = env.with_local_frame(32, |e| f(e, &activity));
        if r.is_err() { let _ = env.exception_clear(); }
        r.ok()
    }
    pub fn device(&self) -> String {
        self.with(|e, _| {
            let mut field = |class: &str, name: &str| -> Result<String> {
                let s = JString::from(e.get_static_field(class, name, "Ljava/lang/String;")?.l()?);
                let v: String = e.get_string(&s)?.into();
                Ok(v)
            };
            Ok(format!("{} • Android {}", field("android/os/Build", "MODEL")?, field("android/os/Build$VERSION", "RELEASE")?))
        }).unwrap_or_else(|| "Tidak tersedia".into())
    }
    /// (persen, suhu x10, sedang mengisi)
    pub fn battery(&self) -> Option<(i32, i32, bool)> {
        self.with(|e, a| {
            let action = e.new_string("android.intent.action.BATTERY_CHANGED")?;
            let filter = e.new_object("android/content/IntentFilter", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
            let intent = e.call_method(a, "registerReceiver", "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
                &[JValue::Object(&JObject::null()), JValue::Object(&filter)])?.l()?;
            let mut get = |k: &str| -> Result<i32> {
                let k = e.new_string(k)?;
                e.call_method(&intent, "getIntExtra", "(Ljava/lang/String;I)I", &[JValue::Object(&k), JValue::Int(0)])?.i()
            };
            Ok((get("level")? * 100 / get("scale")?.max(1), get("temperature")?, get("status")? == 2))
        })
    }
    /// (GB kosong, GB total) partisi data.
    pub fn storage(&self) -> Option<(f64, f64)> {
        self.with(|e, a| {
            let file = e.call_method(a, "getFilesDir", "()Ljava/io/File;", &[])?.l()?;
            let free = e.call_method(&file, "getUsableSpace", "()J", &[])?.j()?;
            let total = e.call_method(&file, "getTotalSpace", "()J", &[])?.j()?;
            Ok((free as f64 / 1e9, total as f64 / 1e9))
        })
    }
    pub fn thermal(&self) -> &'static str {
        let code = self.with(|e, a| {
            let name = e.new_string("power")?;
            let pm = e.call_method(a, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])?.l()?;
            e.call_method(&pm, "getCurrentThermalStatus", "()I", &[])?.i()
        });
        match code { Some(0) => "Tidak ada throttling", Some(1) => "Ringan", Some(2) => "Sedang", Some(3..) => "Berat: hentikan game, dinginkan HP", _ => "Tidak tersedia (perlu Android 10+)" }
    }
    pub fn open_settings(&self, action: &str) -> bool {
        self.with(|e, a| {
            let action = e.new_string(action)?;
            let intent = e.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
            e.call_method(a, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?.v()
        }).is_some()
    }
    pub fn launch(&self, package: &str) -> bool {
        self.with(|e, a| {
            let pm = e.call_method(a, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?.l()?;
            let name = e.new_string(package)?;
            let intent = e.call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&name)])?.l()?;
            e.call_method(a, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?.v()
        }).is_some()
    }
}
