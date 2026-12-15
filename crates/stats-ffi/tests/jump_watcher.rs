use stats_ffi::JumpWatcher;

#[test]
fn reports_a_jump_through_the_bridge() {
    let watcher = JumpWatcher::new();
    assert!(!watcher.observe(0.0));
    assert!(watcher.observe(0.5));
}
