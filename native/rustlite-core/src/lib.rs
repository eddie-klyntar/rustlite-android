use jni::objects::JClass;
use jni::sys::jstring;
use jni::JNIEnv;

/// Small proof that the Android UI can call into a Rust shared library.
/// Keep Android-specific platform work in the Kotlin layer; portable logic
/// belongs in this crate or in future Rust workspace crates.
#[no_mangle]
pub extern "system" fn Java_dev_rustlite_app_RustBridge_nativeGreeting(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    env.new_string("Rust core online · native JNI bridge connected")
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
