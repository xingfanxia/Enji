//! The color of a TV's tab titles.

use objc2::{
    MainThreadMarker, class, ffi, msg_send,
    runtime::{AnyObject, Sel},
    sel,
};

#[link(name = "UIKit", kind = "framework")]
unsafe extern "C" {
    static NSForegroundColorAttributeName: *mut AnyObject;
}

/// `UIControlStateSelected`.
const SELECTED: usize = 1 << 2;

/// Writes the chosen tab in white while the remote is in its page. UIKit
/// takes the window's accent for it, too dark to read on the bar's gray.
pub fn use_white_selection() {
    if MainThreadMarker::new().is_some() {
        apply();
    } else {
        dispatch2::DispatchQueue::main().exec_async(apply);
    }
}

fn apply() {
    // SAFETY: called on the main thread, as UIKit asks. The class methods
    // return live objects, and the types match the setter's: a dictionary of
    // text attributes and a `UIControlState`. The proxy forwards the setter
    // and does not declare it, which `msg_send!` refuses in a debug build.
    unsafe {
        let items: *mut AnyObject = msg_send![class!(UITabBarItem), appearance];
        let white: *mut AnyObject = msg_send![class!(UIColor), whiteColor];
        let attributes: *mut AnyObject = msg_send![
            class!(NSDictionary),
            dictionaryWithObject: white,
            forKey: NSForegroundColorAttributeName
        ];
        let send: unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, usize) =
            std::mem::transmute(ffi::objc_msgSend as unsafe extern "C-unwind" fn());
        send(
            items,
            sel!(setTitleTextAttributes:forState:),
            attributes,
            SELECTED,
        );
    }
}
