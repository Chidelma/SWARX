use stats_probe::CpuReader;

#[test]
fn reads_some_cpu_time() {
    let times = CpuReader.read().expect("cpu times should be readable");
    assert!(times.user() + times.system() + times.idle() > 0);
}

#[test]
fn cpu_time_never_goes_backwards() {
    let first = CpuReader.read().expect("cpu times should be readable");
    let second = CpuReader.read().expect("cpu times should be readable");
    assert!(
        second.user() + second.system() + second.idle()
            >= first.user() + first.system() + first.idle()
    );
}
