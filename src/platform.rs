use std::{io, path::PathBuf};

#[cfg(not(target_os = "android"))]
pub async fn pick_saksham() -> Result<Option<Vec<u8>>,String> {
    let Some(file)=rfd::AsyncFileDialog::new().add_filter("Saksham learning file",&["saksham"]).pick_file().await else{return Ok(None)};
    use std::io::Read;
    let mut bytes=Vec::new();std::fs::File::open(file.path()).map_err(|e|e.to_string())?.take(crate::pack_archive::MAX_ARCHIVE as u64+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len()>crate::pack_archive::MAX_ARCHIVE{return Err("This Saksham file is too large.".into());}Ok(Some(bytes))
}
#[cfg(not(target_os = "android"))]
pub async fn share_saksham(name:&str,bytes:Vec<u8>)->Result<(),String>{
    if let Some(file)=rfd::AsyncFileDialog::new().set_file_name(name).add_filter("Saksham learning file",&["saksham"]).save_file().await{
        std::fs::write(file.path(),bytes).map_err(|e|e.to_string())?;
    }Ok(())
}

#[cfg(target_os = "android")]
pub async fn pick_saksham()->Result<Option<Vec<u8>>,String>{
    android::document_action("chooseSakshamFile",None)?;
    loop {
        let result=android::document_result("takeSakshamFile")?;
        if result=="pending"{tokio::time::sleep(std::time::Duration::from_millis(200)).await;continue;}
        if let Some(error)=result.strip_prefix("error:"){return Err(error.into());}
        let Some(path)=result.strip_prefix("file:")else{return Ok(None)};
        use std::io::Read;let mut bytes=Vec::new();
        std::fs::File::open(path).map_err(|e|e.to_string())?.take(crate::pack_archive::MAX_ARCHIVE as u64+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
        if bytes.len()>crate::pack_archive::MAX_ARCHIVE{return Err("This Saksham file is too large.".into());}return Ok(Some(bytes));
    }
}
#[cfg(target_os = "android")]
pub async fn share_saksham(name:&str,bytes:Vec<u8>)->Result<(),String>{
    if !name.ends_with(".saksham")||!name.trim_end_matches(".saksham").bytes().all(|c|c.is_ascii_alphanumeric()||b"-_".contains(&c)){return Err("Invalid learning file name.".into());}
    let root=android::state_path().map_err(|e|e.to_string())?.parent().ok_or("Missing app storage.")?.join("shared-saksham");
    std::fs::create_dir_all(&root).map_err(|e|e.to_string())?;std::fs::write(root.join(name),bytes).map_err(|e|e.to_string())?;
    android::document_action("shareSakshamFile",Some(name))?;
    loop{let result=android::document_result("takeSakshamShare")?;if result=="pending"{tokio::time::sleep(std::time::Duration::from_millis(200)).await;continue;}return if result=="ok"{Ok(())}else{Err(result.trim_start_matches("error:").to_owned())};}
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[derive(Clone, Copy, PartialEq)]
pub enum Focus {
    Off,
    Pinned,
    Locked,
}

#[cfg(not(target_os = "android"))]
pub fn state_path() -> io::Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .ok_or_else(|| io::Error::other("No application data directory"))?;
    Ok(base.join("Saksham").join("progress.json"))
}

#[cfg(not(target_os = "android"))]
pub fn focus() -> Result<Focus, String> {
    Ok(Focus::Off)
}

#[cfg(not(target_os = "android"))]
pub fn set_focus(_: bool) -> Result<(), String> {
    Err("Focus Mode is available in the Android app.".into())
}

#[cfg(not(target_os = "android"))]
pub fn landscape() {}

#[cfg(target_os = "android")]
pub use android::{focus, landscape, set_focus, state_path};

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use jni::{
        objects::{JObject, JString},
        JNIEnv, JavaVM,
    };

    fn activity<T>(
        action: impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> jni::errors::Result<T>,
    ) -> Result<T, String> {
        let context = ndk_context::android_context();
        // The Dioxus Android host retains the JVM and Activity for the event loop lifetime.
        let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|err| err.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|err| err.to_string())?;
        let activity = unsafe { JObject::from_raw(context.context().cast()) };
        let result = env.with_local_frame(16, |env| action(env, &activity));
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
            return Err(
                "Android rejected the request. Check screen pinning or device policy.".into(),
            );
        }
        result.map_err(|err| err.to_string())
    }

    pub fn document_action(method:&str,value:Option<&str>)->Result<(),String>{
        activity(|env,activity|{if let Some(value)=value{let text=env.new_string(value)?;env.call_method(activity,method,"(Ljava/lang/String;)V",&[(&text).into()])?;}else{env.call_method(activity,method,"()V",&[])?;}Ok(())})
    }
    pub fn document_result(method:&str)->Result<String,String>{
        activity(|env,activity|{let value=env.call_method(activity,method,"()Ljava/lang/String;",&[])?.l()?;let value=JString::from(value);let text:String=env.get_string(&value)?.into();Ok(text)})
    }

    pub fn state_path() -> io::Result<PathBuf> {
        activity(|env, activity| {
            let dir = env
                .call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])?
                .l()?;
            let path = env
                .call_method(dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
                .l()?;
            let path = JString::from(path);
            let path: String = env.get_string(&path)?.into();
            Ok(PathBuf::from(path).join("progress.json"))
        })
        .map_err(io::Error::other)
    }

    pub fn landscape() {
        // ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        let _ = activity(|env, activity| {
            env.call_method(activity, "setRequestedOrientation", "(I)V", &[6.into()])?;
            Ok(())
        });
    }

    pub fn focus() -> Result<Focus, String> {
        activity(|env, activity| {
            let name = env.new_string("activity")?;
            let manager = env
                .call_method(
                    activity,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[(&name).into()],
                )?
                .l()?;
            let state = env
                .call_method(manager, "getLockTaskModeState", "()I", &[])?
                .i()?;
            Ok(match state {
                1 => Focus::Locked,
                2 => Focus::Pinned,
                _ => Focus::Off,
            })
        })
    }

    pub fn set_focus(enabled: bool) -> Result<(), String> {
        activity(|env, activity| {
            let method = if enabled {
                "startLockTask"
            } else {
                "stopLockTask"
            };
            env.call_method(activity, method, "()V", &[])?;
            Ok(())
        })
    }
}
