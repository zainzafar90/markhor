/* main thread only */
#[cfg(target_os = "macos")]
pub fn set_dock_badge(label: Option<&str>) -> Result<(), String> {
    use objc2_app_kit::NSApplication;
    use objc2_foundation::{MainThreadMarker, NSString};

    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    let tile = NSApplication::sharedApplication(mtm).dockTile();

    tile.setBadgeLabel(label.map(NSString::from_str).as_deref());

    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn set_dock_badge(_label: Option<&str>) -> Result<(), String> {
    Ok(())
}
