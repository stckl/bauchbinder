//! macOS-Anbindung: Programmsymbol im Dock und Projektdateien, die das System öffnen lässt.
//!
//! Doppelklick auf eine .bbr-Datei bzw. „Öffnen mit“. Das System schickt die Dateien an den
//! Delegate der App (`application:openURLs:`). Den Delegate legt winit erst beim Start an und kennt diese
//! Nachricht nicht; deshalb bekommt NSObject die Methode, bevor die App läuft – so ist sie auch beim Start
//! mit einer Datei schon da. Die Dateien landen in der Warteschlange des Kerns.

use std::ffi::{c_char, CStr};

use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{class, msg_send, sel};

unsafe extern "C" fn open_urls(_this: *mut AnyObject, _sel: Sel, _app: *mut AnyObject, urls: *mut AnyObject) {
    if urls.is_null() {
        return;
    }
    let n: usize = msg_send![urls, count];
    for i in 0..n {
        let url: *mut AnyObject = msg_send![urls, objectAtIndex: i];
        if url.is_null() {
            continue;
        }
        let path: *mut AnyObject = msg_send![url, path];
        if path.is_null() {
            continue;
        }
        let s: *const c_char = msg_send![path, UTF8String];
        if s.is_null() {
            continue;
        }
        let p = CStr::from_ptr(s).to_string_lossy().into_owned();
        crate::core::push_open_request(std::path::PathBuf::from(p));
    }
}

/// Programmsymbol im Dock (für Prozesse ohne eframe, z. B. die Ausgabe-Fenster). Erst aufrufen, wenn die App läuft.
pub fn set_dock_icon() {
    unsafe {
        let bytes = crate::APP_ICON_PNG;
        let data: *mut AnyObject = msg_send![class!(NSData), dataWithBytes: bytes.as_ptr().cast::<std::ffi::c_void>(), length: bytes.len()];
        if data.is_null() {
            return;
        }
        let img: *mut AnyObject = msg_send![class!(NSImage), alloc];
        let img: *mut AnyObject = msg_send![img, initWithData: data];
        if img.is_null() {
            return;
        }
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, setApplicationIconImage: img];
    }
}

/// Öffnen-Anfragen des Systems annehmen (vor dem Start der App aufrufen)
pub fn install_open_handler() {
    unsafe {
        let cls = class!(NSObject) as *const AnyClass as *mut objc2::ffi::objc_class;
        let sel = sel!(application:openURLs:).as_ptr();
        let imp: unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject, *mut AnyObject) = open_urls;
        objc2::ffi::class_addMethod(cls, sel, std::mem::transmute(imp), c"v@:@@".as_ptr());
    }
}
