/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `UIPasteboard`.

use crate::objc::{id, nil, objc_classes, ClassExports};

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation UIPasteboard: NSObject
// Diagnostic implementation: an unknown named pasteboard does not exist.
// Do not access the host device's clipboard.
+ (id)pasteboardWithName:(id)_name create:(bool)create {
    assert!(!create, "Named pasteboard creation is not implemented");
    nil
}
@end

};
