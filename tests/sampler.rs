use cpustat::{parse_cpu_line, sample_from_proc_stat, usage_delta, CpuTimes, ParseError};

#[test]
fn parses_aggregate_cpu_line() {
    let times = parse_cpu_line("cpu  10 2 30 400 5 6 7 8 0 0").unwrap();
    assert_eq!(times.user, 10);
    assert_eq!(times.nice, 2);
    assert_eq!(times.system, 30);
    assert_eq!(times.idle, 400);
    assert_eq!(times.iowait, 5);
    assert_eq!(times.irq, 6);
    assert_eq!(times.softirq, 7);
    assert_eq!(times.steal, 8);
}

#[test]
fn fills_missing_optional_counters() {
    let times = parse_cpu_line("cpu 1 2 3 4").unwrap();
    assert_eq!(times.iowait, 0);
    assert_eq!(times.steal, 0);
}

#[test]
fn finds_aggregate_line_in_proc_stat() {
    let text = "cpu0 1 1 1 1\ncpu  5 0 5 90 0 0 0 0\nintr 1\n";
    let times = sample_from_proc_stat(text).unwrap();
    assert_eq!(times.user, 5);
    assert_eq!(times.idle, 90);
}

#[test]
fn rejects_wrong_label() {
    assert_eq!(parse_cpu_line("cpu0 1 2 3 4"), Err(ParseError::WrongLabel));
}

#[test]
fn rejects_short_line() {
    assert_eq!(parse_cpu_line("cpu 1 2 3"), Err(ParseError::MissingField));
}

#[test]
fn rejects_bad_counter() {
    assert_eq!(parse_cpu_line("cpu 1 2 x 4"), Err(ParseError::InvalidNumber));
}

#[test]
fn computes_busy_percentage() {
    let previous = CpuTimes {
        user: 10,
        nice: 0,
        system: 10,
        idle: 70,
        iowait: 10,
        irq: 0,
        softirq: 0,
        steal: 0,
    };
    let current = CpuTimes {
        user: 30,
        nice: 0,
        system: 20,
        idle: 130,
        iowait: 20,
        irq: 0,
        softirq: 0,
        steal: 0,
    };
    let delta = usage_delta(&previous, &current);
    assert_eq!(delta.total, 100);
    assert_eq!(delta.idle, 70);
    assert!((delta.usage_percent().unwrap() - 30.0).abs() < 0.001);
}

#[test]
fn handles_empty_delta() {
    let sample = CpuTimes {
        user: 1,
        nice: 0,
        system: 1,
        idle: 8,
        iowait: 0,
        irq: 0,
        softirq: 0,
        steal: 0,
    };
    let delta = usage_delta(&sample, &sample);
    assert_eq!(delta.usage_percent(), None);
}

#[test]
fn saturates_on_counter_reset() {
    let previous = CpuTimes {
        user: 100,
        nice: 0,
        system: 100,
        idle: 100,
        iowait: 0,
        irq: 0,
        softirq: 0,
        steal: 0,
    };
    let current = CpuTimes {
        user: 10,
        nice: 0,
        system: 10,
        idle: 10,
        iowait: 0,
        irq: 0,
        softirq: 0,
        steal: 0,
    };
    let delta = usage_delta(&previous, &current);
    assert_eq!(delta.total, 0);
    assert_eq!(delta.idle, 0);
}
