// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The app's icon and version, in its resources: what Explorer, the taskbar's
//! jump list and Settings › Apps show for glint.exe.

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=../../branding/glint.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../branding/glint.ico");
        res.set("ProductName", "Glint");
        res.set("FileDescription", "Glint");
        res.set("LegalCopyright", "Copyright (c) 2026 Glint");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon not embedded in glint.exe: {e}");
        }
    }
}
