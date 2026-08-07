use std::env;
use std::fs;
use std::io;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use cpustat::{sample_from_proc_stat, usage_delta, CpuTimes};

const DEFAULT_INTERVAL: u64 = 1;
const DEFAULT_COUNT: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Options {
    interval: u64,
    count: u32,
}

fn usage() -> String {
    format!(
        r#"cpustat {}

USAGE:
    cpustat [--interval SECONDS] [--count SAMPLES]

OPTIONS:
    --interval SECONDS   Delay between samples, default {}
    --count SAMPLES      Number of samples to print, default {}
    -h, --help           Show this help
"#,
        env!("CARGO_PKG_VERSION"),
        DEFAULT_INTERVAL,
        DEFAULT_COUNT
    )
}

fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut interval = DEFAULT_INTERVAL;
    let mut count = DEFAULT_COUNT;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--interval" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--interval needs a value".to_string())?;
                interval = value
                    .parse()
                    .map_err(|_| format!("invalid interval: {value}"))?;
            }
            "--count" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--count needs a value".to_string())?;
                count = value
                    .parse()
                    .map_err(|_| format!("invalid count: {value}"))?;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    if interval == 0 {
        return Err("interval must be greater than zero".to_string());
    }
    if count == 0 {
        return Err("count must be greater than zero".to_string());
    }

    Ok(Options { interval, count })
}

fn read_cpu_times() -> io::Result<CpuTimes> {
    let text = fs::read_to_string("/proc/stat")?;
    sample_from_proc_stat(&text).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}

fn run(args: Vec<String>) -> Result<(), String> {
    let options = parse_args(args)?;
    let mut previous = read_cpu_times().map_err(|err| format!("/proc/stat: {err}"))?;

    for index in 1..=options.count {
        thread::sleep(Duration::from_secs(options.interval));
        let current = read_cpu_times().map_err(|err| format!("/proc/stat: {err}"))?;
        let delta = usage_delta(&previous, &current);
        match delta.usage_percent() {
            Some(percent) => println!(
                "{index:>2} {percent:>6.2}% busy total={} idle={}",
                delta.total, delta.idle
            ),
            None => println!("{index:>2}    n/a busy total=0 idle=0"),
        }
        previous = current;
    }

    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }

    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("cpustat: {message}");
            ExitCode::from(2)
        }
    }
}
