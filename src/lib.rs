use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CpuTimes {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl CpuTimes {
    pub fn total(&self) -> u64 {
        self.user
            .saturating_add(self.nice)
            .saturating_add(self.system)
            .saturating_add(self.idle)
            .saturating_add(self.iowait)
            .saturating_add(self.irq)
            .saturating_add(self.softirq)
            .saturating_add(self.steal)
    }

    pub fn idle_total(&self) -> u64 {
        self.idle.saturating_add(self.iowait)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuDelta {
    pub total: u64,
    pub idle: u64,
}

impl CpuDelta {
    pub fn usage_percent(&self) -> Option<f64> {
        if self.total == 0 {
            return None;
        }
        let idle = self.idle.min(self.total);
        let busy = self.total - idle;
        Some((busy as f64 / self.total as f64) * 100.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    MissingCpuLine,
    WrongLabel,
    MissingField,
    InvalidNumber,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            ParseError::MissingCpuLine => "no aggregate cpu line found",
            ParseError::WrongLabel => "expected a line beginning with cpu",
            ParseError::MissingField => "cpu line has fewer than four counters",
            ParseError::InvalidNumber => "cpu counter is not a valid integer",
        };
        f.write_str(message)
    }
}

impl Error for ParseError {}

pub fn parse_cpu_line(line: &str) -> Result<CpuTimes, ParseError> {
    let mut fields = line.split_whitespace();
    match fields.next() {
        Some("cpu") => {}
        _ => return Err(ParseError::WrongLabel),
    }

    let mut values = [0u64; 8];
    let mut count = 0usize;
    for field in fields.take(values.len()) {
        values[count] = field.parse().map_err(|_| ParseError::InvalidNumber)?;
        count += 1;
    }

    if count < 4 {
        return Err(ParseError::MissingField);
    }

    Ok(CpuTimes {
        user: values[0],
        nice: values[1],
        system: values[2],
        idle: values[3],
        iowait: values[4],
        irq: values[5],
        softirq: values[6],
        steal: values[7],
    })
}

pub fn sample_from_proc_stat(text: &str) -> Result<CpuTimes, ParseError> {
    let line = text
        .lines()
        .find(|candidate| candidate.starts_with("cpu "))
        .ok_or(ParseError::MissingCpuLine)?;
    parse_cpu_line(line)
}

pub fn usage_delta(previous: &CpuTimes, current: &CpuTimes) -> CpuDelta {
    let total = current.total().saturating_sub(previous.total());
    let idle = current.idle_total().saturating_sub(previous.idle_total());
    CpuDelta { total, idle }
}
