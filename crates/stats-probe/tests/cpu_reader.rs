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

#[test]
fn reads_one_set_of_times_per_core() {
    let cores = stats_probe::CpuReader
        .read_cores()
        .expect("the cores should be readable");
    assert!(!cores.is_empty());
}
