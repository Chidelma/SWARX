use swarx_core::HostSummary;
use swarx_probe::HostInfo;

#[test]
fn builds_display_text_from_host_info() {
    let info = HostInfo::new("Mac16,10".to_owned(), 12, 25_769_803_776);
    let summary = HostSummary::from_info(&info);
    assert_eq!(summary.model(), "Mac16,10");
    assert_eq!(summary.processor_count_text(), "12");
    assert_eq!(summary.memory_text(), "24 GB");
}
